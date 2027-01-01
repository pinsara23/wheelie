//! The GTK side of the daemon: opens the wheel on `Show`, handles the
//! keys, and switches to the chosen window.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gdk4_x11::X11Surface;
use gtk::prelude::*;
use gtk::{gdk, glib};
use wheelie_backends::IconFinder;
use wheelie_core::{Config, Slice, Theme, Wheel};
use wheelie_ui::{KeyAction, KeyMap, SliceView, WheelWidget};

use crate::Shared;

/// How often to check whether Alt is still held while the wheel is open.
const ALT_POLL: Duration = Duration::from_millis(25);
/// Frame step for the open animation (~60 fps).
const ANIM_FRAME: Duration = Duration::from_millis(16);

/// Messages from the socket server to the GTK side.
pub enum UiCommand {
    /// Open the wheel (or, if it's already open, move to the next slice).
    Show {
        /// The wheel to show.
        wheel: Wheel,
        /// When the `wheelie show` request arrived, for timing.
        requested: Instant,
    },
    /// Stop the daemon.
    Quit,
}

/// Long-lived GTK-side state.
pub struct Ui {
    app: gtk::Application,
    daemon: Shared,
    icons: IconFinder,
    config: Config,
    theme: Theme,
    keys: KeyMap,
    open: RefCell<Option<OpenWheel>>,
}

/// The wheel while it's on screen.
struct OpenWheel {
    wheel: Wheel,
    views: Vec<SliceView>,
    view: WheelWidget,
    window: gtk::ApplicationWindow,
}

impl Ui {
    /// Creates the GTK-side state. Scans `.desktop` files once, up front.
    pub fn new(
        app: gtk::Application,
        daemon: Shared,
        config: Config,
        theme: Theme,
        keys: KeyMap,
    ) -> Rc<Self> {
        Rc::new(Self {
            app,
            daemon,
            icons: IconFinder::new(),
            config,
            theme,
            keys,
            open: RefCell::new(None),
        })
    }

    /// Builds, maps invisibly, and discards one hidden wheel so GTK, CSS,
    /// fonts, the renderer, and the icon theme are warm before the first
    /// `Alt+Tab`.
    pub fn prewarm(&self) {
        let dummy = [SliceView {
            label: String::new(),
            icon: None,
        }];
        let size = self.config.wheel.window_size();
        let view = WheelWidget::new(&dummy, &self.config.wheel, &self.theme);
        view.show_selection(Some(0), " ");
        let window = gtk::ApplicationWindow::builder()
            .application(&self.app)
            .decorated(false)
            .resizable(false)
            .focusable(false)
            .can_focus(false)
            .opacity(0.0)
            .default_width(size)
            .default_height(size)
            .child(view.widget())
            .build();
        window.connect_map(|window| {
            let window = window.clone();
            glib::idle_add_local_once(move || window.close());
        });
        window.present();
    }

    /// Handles one message from the socket server.
    pub fn run_command(self: &Rc<Self>, command: UiCommand) {
        match command {
            UiCommand::Show { wheel, requested } => self.show(wheel, requested),
            UiCommand::Quit => self.app.quit(),
        }
    }

    /// Opens the wheel, or moves to the next slice if it's already open.
    fn show(self: &Rc<Self>, wheel: Wheel, requested: Instant) {
        if self.open.borrow().is_some() {
            self.handle(KeyAction::Next);
            return;
        }

        let views = slice_views(&self.icons, &wheel);
        let size = self.config.wheel.window_size();
        let view = WheelWidget::new(&views, &self.config.wheel, &self.theme);
        let window = gtk::ApplicationWindow::builder()
            .application(&self.app)
            .title("Wheelie")
            .decorated(false)
            .resizable(false)
            .default_width(size)
            .default_height(size)
            .child(view.widget())
            .build();

        let keys = gtk::EventControllerKey::new();
        let ui = Rc::clone(self);
        keys.connect_key_pressed(move |_, key, _, _| match ui.keys.on_press(key) {
            Some(action) => {
                ui.handle(action);
                glib::Propagation::Stop
            }
            None => glib::Propagation::Proceed,
        });
        let ui = Rc::clone(self);
        keys.connect_key_released(move |_, key, _, _| {
            if let Some(action) = ui.keys.on_release(key) {
                ui.handle(action);
            }
        });
        window.add_controller(keys);

        // Closed some other way (e.g. Alt+F4): forget it.
        let ui = Rc::clone(self);
        window.connect_close_request(move |_| {
            ui.open.borrow_mut().take();
            glib::Propagation::Proceed
        });

        // Once the window is on screen, centre it and give it focus.
        let ui = Rc::clone(self);
        window.connect_map(move |window| {
            ui.place(window);
            eprintln!(
                "wheelie-daemon: wheel shown {} ms after the request",
                requested.elapsed().as_millis()
            );
        });

        // Opened with Alt held (the Alt+Tab shortcut): switch as soon as
        // Alt is released, even if the key release never reaches us.
        if self.alt_held() {
            let ui = Rc::clone(self);
            glib::timeout_add_local(ALT_POLL, move || {
                if ui.open.borrow().is_none() {
                    return glib::ControlFlow::Break;
                }
                if ui.alt_held() {
                    return glib::ControlFlow::Continue;
                }
                ui.handle(KeyAction::Confirm);
                glib::ControlFlow::Break
            });
        }

        // Optional short open animation (`animation.speed_ms = 0` disables it).
        if self.config.animation.speed_ms > 0 {
            let duration = Duration::from_millis(u64::from(self.config.animation.speed_ms));
            view.set_progress(0.0);
            let started = Instant::now();
            let view_for_anim = view.clone();
            let ui_for_anim = Rc::clone(self);
            glib::timeout_add_local(ANIM_FRAME, move || {
                if ui_for_anim.open.borrow().is_none() {
                    return glib::ControlFlow::Break;
                }
                let progress = (started.elapsed().as_secs_f64() / duration.as_secs_f64()).min(1.0);
                view_for_anim.set_progress(progress);
                if progress >= 1.0 {
                    glib::ControlFlow::Break
                } else {
                    glib::ControlFlow::Continue
                }
            });
        }

        let open = OpenWheel {
            wheel,
            views,
            view,
            window,
        };
        refresh(&open);
        open.window.present();
        *self.open.borrow_mut() = Some(open);
    }

    /// Applies one key action to the open wheel.
    fn handle(&self, action: KeyAction) {
        match action {
            KeyAction::Cancel => self.close(),
            KeyAction::Confirm => {
                let target = self
                    .open
                    .borrow()
                    .as_ref()
                    .and_then(|open| open.wheel.selected_window().map(|w| w.id));
                self.close();
                if let Some(id) = target {
                    match self.daemon.lock() {
                        Ok(mut daemon) => {
                            if let Err(err) = daemon.activate(id) {
                                eprintln!("wheelie-daemon: could not switch: {err}");
                            }
                        }
                        Err(_) => eprintln!("wheelie-daemon: daemon state is poisoned"),
                    }
                }
            }
            _ => {
                let mut open = self.open.borrow_mut();
                let Some(open) = open.as_mut() else {
                    return;
                };
                match action {
                    KeyAction::Next => open.wheel.select_next(),
                    KeyAction::Prev => open.wheel.select_prev(),
                    KeyAction::CycleWindow => open.wheel.cycle_window(),
                    KeyAction::Jump(number) => {
                        open.wheel.select_number(number);
                    }
                    KeyAction::Confirm | KeyAction::Cancel => {}
                }
                refresh(open);
            }
        }
    }

    /// `true` while an Alt key is held down.
    fn alt_held(&self) -> bool {
        self.daemon
            .lock()
            .ok()
            .and_then(|daemon| daemon.backend().pointer().ok())
            .is_some_and(|pointer| pointer.alt_held)
    }

    /// Closes the wheel, if it's open.
    fn close(&self) {
        // Take it out first, so no borrow is held while GTK closes it.
        let open = self.open.borrow_mut().take();
        if let Some(open) = open {
            open.window.close();
        }
    }

    /// Centres the wheel on the monitor under the mouse and focuses it.
    fn place(&self, window: &gtk::ApplicationWindow) {
        let Some(surface) = window.surface().and_downcast::<X11Surface>() else {
            return; // Not running on X11.
        };
        let Ok(xid) = u32::try_from(surface.xid()) else {
            return;
        };
        let Ok(daemon) = self.daemon.lock() else {
            return;
        };
        let backend = daemon.backend();
        let pointer = backend.pointer().ok();
        let monitors = monitor_rects();
        let target = pointer
            .and_then(|p| monitors.iter().find(|m| m.contains(p.x, p.y)))
            .or(monitors.first());
        let Some(monitor) = target else {
            return;
        };
        let (x, y) = monitor.centre_for(self.config.wheel.window_size());
        if let Err(err) = backend.place_and_focus(xid, x, y) {
            eprintln!("wheelie-daemon: could not place the wheel: {err}");
        }
    }
}

/// Updates the highlight and the hub text from the wheel state.
fn refresh(open: &OpenWheel) {
    let index = open.wheel.selected_index();
    let label = index
        .and_then(|i| open.views.get(i))
        .map(|v| v.label.as_str())
        .unwrap_or("");
    let text = match (open.wheel.window_position(), open.wheel.selected_window()) {
        (Some((i, n)), Some(win)) if n > 1 => format!("{label}\n{}/{n}  {}", i + 1, win.title),
        _ => label.to_string(),
    };
    open.view.show_selection(index, &text);
}

/// One label + icon per slice, for drawing.
fn slice_views(icons: &IconFinder, wheel: &Wheel) -> Vec<SliceView> {
    wheel
        .slices()
        .iter()
        .map(|slice| match slice {
            Slice::App(group) => SliceView {
                label: icons
                    .name(&group.app_id)
                    .map(str::to_owned)
                    .unwrap_or_else(|| group.app_id.clone()),
                icon: icons.find(&group.app_id),
            },
            Slice::More(groups) => SliceView {
                label: format!("More… ({})", groups.len()),
                icon: None,
            },
        })
        .collect()
}

/// A monitor's area in X11 screen pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Rect {
    x: i32,
    y: i32,
    width: i32,
    height: i32,
}

impl Rect {
    fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.x + self.width && y >= self.y && y < self.y + self.height
    }

    /// Top-left corner that centres a square of `size` (logical pixels)
    /// on this monitor.
    fn centre_for(&self, size: i32) -> (i32, i32) {
        (
            self.x + (self.width - size) / 2,
            self.y + (self.height - size) / 2,
        )
    }
}

/// All monitors, in X11 screen pixels.
fn monitor_rects() -> Vec<Rect> {
    let Some(display) = gdk::Display::default() else {
        return Vec::new();
    };
    display
        .monitors()
        .iter::<gdk::Monitor>()
        .flatten()
        .map(|monitor| {
            let g = monitor.geometry();
            let scale = monitor.scale_factor();
            Rect {
                x: g.x() * scale,
                y: g.y() * scale,
                width: g.width() * scale,
                height: g.height() * scale,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAPTOP: Rect = Rect {
        x: 0,
        y: 0,
        width: 1920,
        height: 1080,
    };
    const EXTERNAL: Rect = Rect {
        x: 1920,
        y: 0,
        width: 2560,
        height: 1440,
    };

    #[test]
    fn centres_on_a_single_monitor() {
        assert_eq!(LAPTOP.centre_for(440), (740, 320));
    }

    #[test]
    fn centres_on_a_second_monitor() {
        assert_eq!(EXTERNAL.centre_for(440), (1920 + 1060, 500));
    }

    #[test]
    fn finds_the_monitor_under_the_pointer() {
        assert!(LAPTOP.contains(100, 100));
        assert!(!LAPTOP.contains(1920, 100));
        assert!(EXTERNAL.contains(1920, 100));
    }

    #[test]
    fn slice_views_use_friendly_name_with_app_id_fallback() -> std::io::Result<()> {
        use wheelie_core::{Window, WindowId, assign_slices, group_by_app};

        let root = std::env::temp_dir().join(format!("wheelie-ui-names-{}", std::process::id()));
        let apps = root.join("applications");
        std::fs::create_dir_all(&apps)?;
        std::fs::write(
            apps.join("firefox_firefox.desktop"),
            "[Desktop Entry]\nName=Firefox Web Browser\nIcon=firefox\n",
        )?;
        std::fs::write(
            apps.join("nameless.desktop"),
            "[Desktop Entry]\nIcon=nameless\n",
        )?;

        let finder = IconFinder::with_dirs(vec![root.clone()]);
        let windows = vec![
            Window {
                id: WindowId(1),
                app_id: "firefox_firefox".into(),
                title: "Home".into(),
                workspace: Some(0),
            },
            Window {
                id: WindowId(2),
                app_id: "nameless".into(),
                title: "Tool".into(),
                workspace: Some(0),
            },
            Window {
                id: WindowId(3),
                app_id: "unknown_app".into(),
                title: "Other".into(),
                workspace: Some(0),
            },
        ];
        let wheel = Wheel::new(assign_slices(group_by_app(windows)));
        let views = slice_views(&finder, &wheel);
        std::fs::remove_dir_all(&root)?;

        let labels: Vec<&str> = views.iter().map(|v| v.label.as_str()).collect();
        assert_eq!(
            labels,
            vec!["Firefox Web Browser", "nameless", "unknown_app"]
        );
        Ok(())
    }
}
