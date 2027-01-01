//! Wayland backend for wlroots compositors (Sway, Hyprland, etc.) using the
//! `zwlr_foreign_toplevel_manager_v1` protocol.
//!
//! Wayland has no global window IDs, so this backend assigns its own
//! monotonic `u64` [`WindowId`] to each toplevel handle and runs a blocking
//! Wayland event-queue thread to keep the window list and live event
//! subscribers up to date with 0% idle CPU.

use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;

use wayland_client::protocol::wl_registry::{self, WlRegistry};
use wayland_client::protocol::wl_seat::{self, WlSeat};
use wayland_client::{Connection, Dispatch, QueueHandle, event_created_child};
use wayland_protocols_wlr::foreign_toplevel::v1::client::{
    zwlr_foreign_toplevel_handle_v1::{self, ZwlrForeignToplevelHandleV1},
    zwlr_foreign_toplevel_manager_v1::{self, ZwlrForeignToplevelManagerV1},
};
use wheelie_core::{Window, WindowId};

use crate::{BackendError, WindowBackend, WindowEvent};

/// Turns any Wayland error into a [`BackendError::Connection`].
fn conn_err(err: impl std::fmt::Display) -> BackendError {
    BackendError::Connection(err.to_string())
}

/// Window backend for wlroots-based Wayland compositors (Sway, Hyprland, etc.).
pub struct WlrootsBackend {
    conn: Connection,
    shared: Arc<Mutex<SharedState>>,
}

struct SharedState {
    tracker: WindowTracker<ZwlrForeignToplevelHandleV1>,
    seat: Option<WlSeat>,
    subscribers: Vec<Sender<WindowEvent>>,
}

impl SharedState {
    fn new() -> Self {
        Self {
            tracker: WindowTracker::new(),
            seat: None,
            subscribers: Vec::new(),
        }
    }

    /// Sends every event to all active subscribers, pruning closed channels.
    fn broadcast(&mut self, events: Vec<WindowEvent>) {
        for event in events {
            self.subscribers.retain(|tx| tx.send(event).is_ok());
        }
    }
}

/// State owned by the Wayland event queue thread.
struct QueueState {
    shared: Arc<Mutex<SharedState>>,
    manager: Option<ZwlrForeignToplevelManagerV1>,
    finished: bool,
}

impl QueueState {
    fn lock_shared(&self) -> Option<MutexGuard<'_, SharedState>> {
        self.shared.lock().ok()
    }
}

impl WlrootsBackend {
    /// Connects to the Wayland display named in `WAYLAND_DISPLAY` and binds
    /// `zwlr_foreign_toplevel_manager_v1` + `wl_seat`.
    pub fn connect() -> Result<Self, BackendError> {
        let conn = Connection::connect_to_env().map_err(conn_err)?;
        let display = conn.display();
        let mut event_queue = conn.new_event_queue::<QueueState>();
        let qh = event_queue.handle();

        let shared = Arc::new(Mutex::new(SharedState::new()));
        let mut queue_state = QueueState {
            shared: Arc::clone(&shared),
            manager: None,
            finished: false,
        };

        let _registry = display.get_registry(&qh, ());

        // Roundtrip 1: discover globals and bind foreign-toplevel manager + seat.
        event_queue.roundtrip(&mut queue_state).map_err(conn_err)?;
        if queue_state.manager.is_none() {
            return Err(BackendError::Connection(
                "compositor does not advertise zwlr_foreign_toplevel_manager_v1".into(),
            ));
        }

        // Roundtrip 2: receive initial toplevel handles and their metadata.
        event_queue.roundtrip(&mut queue_state).map_err(conn_err)?;

        // Keep dispatching incoming Wayland events in the background.
        // `blocking_dispatch` sleeps in the kernel until an event arrives.
        thread::spawn(move || {
            while !queue_state.finished {
                if event_queue.blocking_dispatch(&mut queue_state).is_err() {
                    break;
                }
            }
        });

        Ok(Self { conn, shared })
    }

    fn lock(&self) -> Result<MutexGuard<'_, SharedState>, BackendError> {
        self.shared
            .lock()
            .map_err(|_| BackendError::Connection("wlroots state lock poisoned".into()))
    }
}

impl WindowBackend for WlrootsBackend {
    fn name(&self) -> &'static str {
        "wlroots"
    }

    fn list_windows(&self) -> Result<Vec<Window>, BackendError> {
        Ok(self.lock()?.tracker.windows())
    }

    fn activate(&mut self, id: WindowId) -> Result<(), BackendError> {
        let (handle, seat) = {
            let state = self.lock()?;
            let handle = state
                .tracker
                .handle_for(id)
                .cloned()
                .ok_or(BackendError::WindowNotFound(id))?;
            let seat = state
                .seat
                .clone()
                .ok_or_else(|| BackendError::Connection("no wl_seat available".into()))?;
            (handle, seat)
        };
        handle.activate(&seat);
        self.conn.flush().map_err(conn_err)
    }

    fn close(&mut self, id: WindowId) -> Result<(), BackendError> {
        let handle = {
            let state = self.lock()?;
            state
                .tracker
                .handle_for(id)
                .cloned()
                .ok_or(BackendError::WindowNotFound(id))?
        };
        handle.close();
        self.conn.flush().map_err(conn_err)
    }

    fn subscribe(&self) -> Result<Receiver<WindowEvent>, BackendError> {
        let (tx, rx) = mpsc::channel();
        self.lock()?.subscribers.push(tx);
        Ok(rx)
    }
}

impl Dispatch<WlRegistry, ()> for QueueState {
    fn event(
        state: &mut Self,
        registry: &WlRegistry,
        event: wl_registry::Event,
        _data: &(),
        _conn: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        let wl_registry::Event::Global {
            name,
            interface,
            version,
        } = event
        else {
            return;
        };

        if interface == "zwlr_foreign_toplevel_manager_v1" && state.manager.is_none() {
            let manager: ZwlrForeignToplevelManagerV1 = registry.bind(name, version.min(3), qh, ());
            state.manager = Some(manager);
        } else if interface == "wl_seat"
            && let Some(mut shared) = state.lock_shared()
            && shared.seat.is_none()
        {
            let seat: WlSeat = registry.bind(name, version.min(1), qh, ());
            shared.seat = Some(seat);
        }
    }
}

impl Dispatch<WlSeat, ()> for QueueState {
    fn event(
        _state: &mut Self,
        _proxy: &WlSeat,
        _event: wl_seat::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ZwlrForeignToplevelManagerV1, ()> for QueueState {
    fn event(
        state: &mut Self,
        _manager: &ZwlrForeignToplevelManagerV1,
        event: zwlr_foreign_toplevel_manager_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        match event {
            zwlr_foreign_toplevel_manager_v1::Event::Toplevel { toplevel } => {
                if let Some(mut shared) = state.lock_shared() {
                    shared.tracker.on_toplevel(toplevel);
                }
            }
            zwlr_foreign_toplevel_manager_v1::Event::Finished => {
                state.finished = true;
            }
            _ => {}
        }
    }

    event_created_child!(QueueState, ZwlrForeignToplevelManagerV1, [
        zwlr_foreign_toplevel_manager_v1::EVT_TOPLEVEL_OPCODE => (ZwlrForeignToplevelHandleV1, ()),
    ]);
}

impl Dispatch<ZwlrForeignToplevelHandleV1, ()> for QueueState {
    fn event(
        state: &mut Self,
        handle: &ZwlrForeignToplevelHandleV1,
        event: zwlr_foreign_toplevel_handle_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        let Some(mut shared) = state.lock_shared() else {
            return;
        };
        match event {
            zwlr_foreign_toplevel_handle_v1::Event::Title { title } => {
                shared.tracker.on_title(handle, title);
            }
            zwlr_foreign_toplevel_handle_v1::Event::AppId { app_id } => {
                shared.tracker.on_app_id(handle, app_id);
            }
            zwlr_foreign_toplevel_handle_v1::Event::State { state: bytes } => {
                shared.tracker.on_state(handle, state_has_activated(&bytes));
            }
            zwlr_foreign_toplevel_handle_v1::Event::Done => {
                let events = shared.tracker.on_done(handle);
                shared.broadcast(events);
            }
            zwlr_foreign_toplevel_handle_v1::Event::Closed => {
                if let Some(event) = shared.tracker.on_closed(handle) {
                    shared.broadcast(vec![event]);
                }
                handle.destroy();
            }
            _ => {}
        }
    }
}

/// Checks whether a Wayland `wl_array` of `zwlr_foreign_toplevel_handle_v1::State`
/// values contains `Activated`.
fn state_has_activated(bytes: &[u8]) -> bool {
    let activated = zwlr_foreign_toplevel_handle_v1::State::Activated as u32;
    bytes
        .as_chunks::<4>()
        .0
        .iter()
        .any(|chunk| u32::from_ne_bytes(*chunk) == activated)
}

/// One window tracked by [`WindowTracker`].
struct TrackedWindow<H> {
    id: WindowId,
    handle: H,
    app_id: String,
    title: String,
    activated: bool,
    pending_activated: bool,
    ready: bool,
}

/// Pure, compositor-free state tracker that maps foreign-toplevel handles to
/// our own [`WindowId`]s and computes [`WindowEvent`]s on protocol commits.
struct WindowTracker<H> {
    next_id: u64,
    entries: Vec<TrackedWindow<H>>,
}

impl<H: PartialEq> WindowTracker<H> {
    fn new() -> Self {
        Self {
            next_id: 1,
            entries: Vec::new(),
        }
    }

    /// Registers a newly announced toplevel handle and assigns its [`WindowId`].
    fn on_toplevel(&mut self, handle: H) -> WindowId {
        if let Some(existing) = self.entries.iter().find(|e| e.handle == handle) {
            return existing.id;
        }
        let id = WindowId(self.next_id);
        self.next_id += 1;
        self.entries.push(TrackedWindow {
            id,
            handle,
            app_id: String::new(),
            title: String::new(),
            activated: false,
            pending_activated: false,
            ready: false,
        });
        id
    }

    fn on_title(&mut self, handle: &H, title: String) {
        if let Some(entry) = self.entries.iter_mut().find(|e| &e.handle == handle) {
            entry.title = title;
        }
    }

    fn on_app_id(&mut self, handle: &H, app_id: String) {
        if let Some(entry) = self.entries.iter_mut().find(|e| &e.handle == handle) {
            entry.app_id = app_id;
        }
    }

    fn on_state(&mut self, handle: &H, activated: bool) {
        if let Some(entry) = self.entries.iter_mut().find(|e| &e.handle == handle) {
            entry.pending_activated = activated;
        }
    }

    /// Commits pending metadata/state changes for `handle` (protocol `done`)
    /// and returns any [`WindowEvent`]s caused by the update.
    fn on_done(&mut self, handle: &H) -> Vec<WindowEvent> {
        let Some(entry) = self.entries.iter_mut().find(|e| &e.handle == handle) else {
            return Vec::new();
        };
        let was_ready = entry.ready;
        let was_activated = entry.activated;
        entry.ready = true;
        entry.activated = entry.pending_activated;

        let mut events = Vec::new();
        if !was_ready {
            events.push(WindowEvent::Opened(entry.id));
            if entry.activated {
                events.push(WindowEvent::Focused(entry.id));
            }
        } else if !was_activated && entry.activated {
            events.push(WindowEvent::Focused(entry.id));
        }
        events
    }

    /// Forgets `handle` and returns `Closed` if it had already been announced.
    fn on_closed(&mut self, handle: &H) -> Option<WindowEvent> {
        let pos = self.entries.iter().position(|e| &e.handle == handle)?;
        let removed = self.entries.remove(pos);
        removed.ready.then_some(WindowEvent::Closed(removed.id))
    }

    /// Looks up the compositor handle for a ready window ID.
    fn handle_for(&self, id: WindowId) -> Option<&H> {
        self.entries
            .iter()
            .find(|e| e.ready && e.id == id)
            .map(|e| &e.handle)
    }

    /// Returns all ready windows, with currently activated window(s) first.
    fn windows(&self) -> Vec<Window> {
        let to_window = |e: &TrackedWindow<H>| Window {
            id: e.id,
            app_id: e.app_id.clone(),
            title: e.title.clone(),
            workspace: None,
        };
        let active = self
            .entries
            .iter()
            .filter(|e| e.ready && e.activated)
            .map(to_window);
        let rest = self
            .entries
            .iter()
            .filter(|e| e.ready && !e.activated)
            .map(to_window);
        active.chain(rest).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state_bytes(states: &[zwlr_foreign_toplevel_handle_v1::State]) -> Vec<u8> {
        states
            .iter()
            .flat_map(|&s| (s as u32).to_ne_bytes())
            .collect()
    }

    #[test]
    fn decodes_activated_flag_from_state_bytes() {
        use zwlr_foreign_toplevel_handle_v1::State;

        assert!(!state_has_activated(&[]));
        assert!(!state_has_activated(&state_bytes(&[
            State::Maximized,
            State::Fullscreen
        ])));
        assert!(state_has_activated(&state_bytes(&[
            State::Maximized,
            State::Activated
        ])));
        // Trailing incomplete bytes are safely ignored.
        assert!(!state_has_activated(&[1, 2, 3]));
    }

    #[test]
    fn assigns_monotonic_ids_and_maps_handles() {
        let mut tracker = WindowTracker::new();
        let a = tracker.on_toplevel("handle-a");
        let b = tracker.on_toplevel("handle-b");
        assert_eq!(a, WindowId(1));
        assert_eq!(b, WindowId(2));

        // Not visible until `done`.
        assert_eq!(tracker.handle_for(a), None);
        assert!(tracker.windows().is_empty());

        tracker.on_app_id(&"handle-a", "firefox".into());
        tracker.on_title(&"handle-a", "Docs".into());
        let events = tracker.on_done(&"handle-a");
        assert_eq!(events, vec![WindowEvent::Opened(WindowId(1))]);
        assert_eq!(tracker.handle_for(a), Some(&"handle-a"));

        // Closing never reuses an old ID.
        assert_eq!(
            tracker.on_closed(&"handle-a"),
            Some(WindowEvent::Closed(WindowId(1)))
        );
        assert_eq!(tracker.handle_for(a), None);
        let c = tracker.on_toplevel("handle-c");
        assert_eq!(c, WindowId(3));
    }

    #[test]
    fn tracks_focus_and_puts_active_window_first() {
        let mut tracker = WindowTracker::new();
        let id1 = tracker.on_toplevel(10_u32);
        tracker.on_app_id(&10, "foot".into());
        tracker.on_title(&10, "shell".into());
        tracker.on_state(&10, false);
        assert_eq!(tracker.on_done(&10), vec![WindowEvent::Opened(id1)]);

        let id2 = tracker.on_toplevel(20_u32);
        tracker.on_app_id(&20, "firefox".into());
        tracker.on_title(&20, "GitHub".into());
        tracker.on_state(&20, true);
        assert_eq!(
            tracker.on_done(&20),
            vec![WindowEvent::Opened(id2), WindowEvent::Focused(id2)]
        );

        // Active window ("firefox") appears first in list_windows().
        let listed: Vec<WindowId> = tracker.windows().into_iter().map(|w| w.id).collect();
        assert_eq!(listed, vec![id2, id1]);

        // Title change while already active does NOT re-emit Focused.
        tracker.on_title(&20, "GitHub - Wheelie".into());
        assert!(tracker.on_done(&20).is_empty());

        // Switching focus to window 1 emits Focused(id1).
        tracker.on_state(&20, false);
        assert!(tracker.on_done(&20).is_empty());
        tracker.on_state(&10, true);
        assert_eq!(tracker.on_done(&10), vec![WindowEvent::Focused(id1)]);

        let listed: Vec<WindowId> = tracker.windows().into_iter().map(|w| w.id).collect();
        assert_eq!(listed, vec![id1, id2]);
    }

    #[test]
    fn closing_unannounced_toplevel_emits_no_event() {
        let mut tracker = WindowTracker::new();
        tracker.on_toplevel(99_u32);
        assert_eq!(tracker.on_closed(&99), None);
    }
}
