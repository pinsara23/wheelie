//! X11 backend, using the EWMH hints that X11 window managers publish.

use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use wheelie_core::{Window, WindowId};
use x11rb::connection::Connection;
use x11rb::properties::WmClass;
use x11rb::protocol::Event;
use x11rb::protocol::xproto::{
    Atom, AtomEnum, ChangeWindowAttributesAux, ClientMessageEvent, ConfigureWindowAux,
    ConnectionExt as _, EventMask, GetPropertyReply, KeyButMask, Window as XWindow,
};
use x11rb::rust_connection::RustConnection;

use crate::{BackendError, WindowBackend, WindowEvent};

/// `_NET_WM_DESKTOP` value meaning "shown on all workspaces".
const ALL_WORKSPACES: u32 = 0xFFFF_FFFF;

/// The X11 atoms (named IDs) this backend uses, fetched once at startup.
mod atoms {
    x11rb::atom_manager! {
        pub Atoms: AtomsCookie {
            _NET_CLIENT_LIST_STACKING,
            _NET_ACTIVE_WINDOW,
            _NET_CLOSE_WINDOW,
            _NET_WM_NAME,
            _NET_WM_DESKTOP,
            _NET_WM_STATE,
            _NET_WM_STATE_SKIP_TASKBAR,
            _NET_WM_WINDOW_TYPE,
            _NET_WM_WINDOW_TYPE_NORMAL,
            _NET_WM_WINDOW_TYPE_DIALOG,
            UTF8_STRING,
        }
    }
}

use atoms::Atoms;

/// Turns any X11 error into a [`BackendError::Connection`].
fn conn_err(err: impl std::fmt::Display) -> BackendError {
    BackendError::Connection(err.to_string())
}

/// The mouse pointer's position and the Alt key's state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pointer {
    /// Horizontal position in screen pixels.
    pub x: i32,
    /// Vertical position in screen pixels.
    pub y: i32,
    /// `true` while an Alt key is held down.
    pub alt_held: bool,
}

/// Window backend for X11 sessions (e.g. "Ubuntu on Xorg").
pub struct X11Backend {
    conn: RustConnection,
    root: XWindow,
    atoms: Atoms,
}

impl X11Backend {
    /// Connects to the X server named in the `DISPLAY` environment variable.
    pub fn connect() -> Result<Self, BackendError> {
        let (conn, screen_num) = x11rb::connect(None).map_err(conn_err)?;
        let root = conn
            .setup()
            .roots
            .get(screen_num)
            .ok_or_else(|| BackendError::Connection("no X11 screen found".to_string()))?
            .root;
        let atoms = Atoms::new(&conn)
            .map_err(conn_err)?
            .reply()
            .map_err(conn_err)?;
        Ok(Self { conn, root, atoms })
    }

    /// Reads one property of a window.
    fn property(
        &self,
        window: XWindow,
        property: Atom,
        kind: impl Into<Atom>,
    ) -> Result<GetPropertyReply, BackendError> {
        self.conn
            .get_property(false, window, property, kind, 0, u32::MAX)
            .map_err(conn_err)?
            .reply()
            .map_err(conn_err)
    }

    /// Reads a property made of 32-bit values (window IDs, atoms, numbers).
    fn property32(
        &self,
        window: XWindow,
        property: Atom,
        kind: impl Into<Atom>,
    ) -> Result<Vec<u32>, BackendError> {
        let reply = self.property(window, property, kind)?;
        Ok(reply
            .value32()
            .map(|values| values.collect())
            .unwrap_or_default())
    }

    /// All managed windows, top of the stack (most recently raised) first.
    fn client_ids(&self) -> Result<Vec<XWindow>, BackendError> {
        let mut ids = self.property32(
            self.root,
            self.atoms._NET_CLIENT_LIST_STACKING,
            AtomEnum::WINDOW,
        )?;
        ids.reverse();
        Ok(ids)
    }

    /// `true` for windows that belong on the wheel (not docks, panels, etc.).
    fn is_switchable(&self, window: XWindow) -> Result<bool, BackendError> {
        let types = self.property32(window, self.atoms._NET_WM_WINDOW_TYPE, AtomEnum::ATOM)?;
        let state = self.property32(window, self.atoms._NET_WM_STATE, AtomEnum::ATOM)?;
        let normal_type = [
            self.atoms._NET_WM_WINDOW_TYPE_NORMAL,
            self.atoms._NET_WM_WINDOW_TYPE_DIALOG,
        ];
        Ok(is_switchable(
            &types,
            &normal_type,
            state.contains(&self.atoms._NET_WM_STATE_SKIP_TASKBAR),
        ))
    }

    /// Builds a [`Window`] from an X11 window's properties.
    fn read_window(&self, window: XWindow) -> Result<Window, BackendError> {
        let class = WmClass::get(&self.conn, window)
            .map_err(conn_err)?
            .reply()
            .map_err(conn_err)?;
        let app_id = class
            .map(|c| app_id_from_class(c.instance(), c.class()))
            .unwrap_or_default();

        let mut title = self
            .property(window, self.atoms._NET_WM_NAME, self.atoms.UTF8_STRING)?
            .value;
        if title.is_empty() {
            title = self
                .property(window, AtomEnum::WM_NAME.into(), AtomEnum::STRING)?
                .value;
        }

        let desktop = self
            .property32(window, self.atoms._NET_WM_DESKTOP, AtomEnum::CARDINAL)?
            .first()
            .copied();

        Ok(Window {
            id: WindowId(u64::from(window)),
            app_id,
            title: String::from_utf8_lossy(&title).into_owned(),
            workspace: workspace_from(desktop),
        })
    }

    /// Converts our ID to an X11 window ID, checking the window still exists.
    fn x11_id(&self, id: WindowId) -> Result<XWindow, BackendError> {
        let window = u32::try_from(id.0).map_err(|_| BackendError::WindowNotFound(id))?;
        if self.client_ids()?.contains(&window) {
            Ok(window)
        } else {
            Err(BackendError::WindowNotFound(id))
        }
    }

    /// Sends an EWMH request about `window` to the window manager.
    fn send_request(
        &self,
        window: XWindow,
        message: Atom,
        data: [u32; 5],
    ) -> Result<(), BackendError> {
        let event = ClientMessageEvent::new(32, window, message, data);
        self.conn
            .send_event(
                false,
                self.root,
                EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
                event,
            )
            .map_err(conn_err)?;
        self.conn.flush().map_err(conn_err)
    }

    /// Where the mouse pointer is, and whether Alt is held down.
    pub fn pointer(&self) -> Result<Pointer, BackendError> {
        let reply = self
            .conn
            .query_pointer(self.root)
            .map_err(conn_err)?
            .reply()
            .map_err(conn_err)?;
        Ok(Pointer {
            x: i32::from(reply.root_x),
            y: i32::from(reply.root_y),
            alt_held: reply.mask.contains(KeyButMask::MOD1),
        })
    }

    /// Moves one of Wheelie's own windows to (`x`, `y`) and gives it
    /// keyboard focus. `window` is its raw X11 ID (from GTK).
    pub fn place_and_focus(&self, window: u32, x: i32, y: i32) -> Result<(), BackendError> {
        let position = ConfigureWindowAux::new().x(x).y(y);
        self.conn
            .configure_window(window, &position)
            .map_err(conn_err)?;
        let data = [2, x11rb::CURRENT_TIME, 0, 0, 0];
        self.send_request(window, self.atoms._NET_ACTIVE_WINDOW, data)
    }

    /// The currently focused window, or `None` if nothing is focused.
    fn active_window(&self) -> Result<Option<XWindow>, BackendError> {
        let ids = self.property32(self.root, self.atoms._NET_ACTIVE_WINDOW, AtomEnum::WINDOW)?;
        Ok(ids.first().copied().filter(|&w| w != 0))
    }

    /// Runs on the watcher thread: turns X11 property changes on the root
    /// window into [`WindowEvent`]s. Returns when the X connection fails or
    /// the receiver is dropped.
    fn watch(self, tx: Sender<WindowEvent>) {
        let mut clients = self.client_ids().unwrap_or_default();
        let mut active = self.active_window().unwrap_or_default();

        loop {
            let Ok(event) = self.conn.wait_for_event() else {
                return;
            };
            let Event::PropertyNotify(change) = event else {
                continue;
            };

            let mut events = Vec::new();
            if change.atom == self.atoms._NET_CLIENT_LIST_STACKING {
                let Ok(now) = self.client_ids() else { return };
                events = diff_clients(&clients, &now);
                clients = now;
            } else if change.atom == self.atoms._NET_ACTIVE_WINDOW {
                let Ok(now) = self.active_window() else {
                    return;
                };
                if now != active {
                    if let Some(window) = now {
                        events.push(WindowEvent::Focused(WindowId(u64::from(window))));
                    }
                    active = now;
                }
            }

            for event in events {
                if tx.send(event).is_err() {
                    return; // Nobody is listening any more.
                }
            }
        }
    }
}

impl WindowBackend for X11Backend {
    fn name(&self) -> &'static str {
        "x11"
    }

    fn list_windows(&self) -> Result<Vec<Window>, BackendError> {
        let mut windows = Vec::new();
        for id in self.client_ids()? {
            if self.is_switchable(id)? {
                windows.push(self.read_window(id)?);
            }
        }
        Ok(windows)
    }

    fn activate(&mut self, id: WindowId) -> Result<(), BackendError> {
        let window = self.x11_id(id)?;
        // data: [source = 2 (pager/switcher), timestamp, currently active window, 0, 0]
        let data = [2, x11rb::CURRENT_TIME, 0, 0, 0];
        self.send_request(window, self.atoms._NET_ACTIVE_WINDOW, data)
    }

    fn close(&mut self, id: WindowId) -> Result<(), BackendError> {
        let window = self.x11_id(id)?;
        // data: [timestamp, source = 2 (pager/switcher), 0, 0, 0]
        let data = [x11rb::CURRENT_TIME, 2, 0, 0, 0];
        self.send_request(window, self.atoms._NET_CLOSE_WINDOW, data)
    }

    fn subscribe(&self) -> Result<Receiver<WindowEvent>, BackendError> {
        // The watcher gets its own connection, so it can wait for events
        // without blocking this one.
        let watcher = X11Backend::connect()?;
        let attributes = ChangeWindowAttributesAux::new().event_mask(EventMask::PROPERTY_CHANGE);
        watcher
            .conn
            .change_window_attributes(watcher.root, &attributes)
            .map_err(conn_err)?;
        watcher.conn.flush().map_err(conn_err)?;

        let (tx, rx) = mpsc::channel();
        thread::spawn(move || watcher.watch(tx));
        Ok(rx)
    }
}

/// Compares two client lists and reports which windows opened or closed.
fn diff_clients(old: &[XWindow], new: &[XWindow]) -> Vec<WindowEvent> {
    let opened = new
        .iter()
        .filter(|w| !old.contains(w))
        .map(|&w| WindowEvent::Opened(WindowId(u64::from(w))));
    let closed = old
        .iter()
        .filter(|w| !new.contains(w))
        .map(|&w| WindowEvent::Closed(WindowId(u64::from(w))));
    opened.chain(closed).collect()
}

/// Picks the app ID from `WM_CLASS`: the class (e.g. `"firefox"`), or the
/// instance name if the class is empty.
fn app_id_from_class(instance: &[u8], class: &[u8]) -> String {
    let name = if class.is_empty() { instance } else { class };
    String::from_utf8_lossy(name).into_owned()
}

/// Converts a `_NET_WM_DESKTOP` value to a workspace number.
fn workspace_from(desktop: Option<u32>) -> Option<u32> {
    desktop.filter(|&d| d != ALL_WORKSPACES)
}

/// A window is switchable if it isn't hidden from the taskbar and its type
/// is unset or one of the allowed types.
fn is_switchable(types: &[Atom], allowed: &[Atom], skip_taskbar: bool) -> bool {
    !skip_taskbar && (types.is_empty() || types.iter().any(|t| allowed.contains(t)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_id_prefers_class() {
        assert_eq!(app_id_from_class(b"Navigator", b"firefox"), "firefox");
        assert_eq!(app_id_from_class(b"code", b""), "code");
    }

    #[test]
    fn all_workspaces_becomes_none() {
        assert_eq!(workspace_from(Some(2)), Some(2));
        assert_eq!(workspace_from(Some(ALL_WORKSPACES)), None);
        assert_eq!(workspace_from(None), None);
    }

    #[test]
    fn switchable_rules() {
        let normal = 10;
        let dock = 20;
        assert!(is_switchable(&[], &[normal], false));
        assert!(is_switchable(&[normal], &[normal], false));
        assert!(!is_switchable(&[dock], &[normal], false));
        assert!(!is_switchable(&[normal], &[normal], true));
    }

    #[test]
    fn diff_finds_opened_and_closed_windows() {
        let events = diff_clients(&[1, 2, 3], &[3, 1, 4]);
        assert_eq!(
            events,
            vec![
                WindowEvent::Opened(WindowId(4)),
                WindowEvent::Closed(WindowId(2)),
            ]
        );
    }

    #[test]
    fn diff_of_reordered_list_is_empty() {
        assert!(diff_clients(&[1, 2, 3], &[3, 2, 1]).is_empty());
    }
}
