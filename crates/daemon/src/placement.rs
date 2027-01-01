//! Desktop-specific window placement and Alt-key probing.
//!
//! Keeps X11-only details (`pointer()`, `place_and_focus()`, `X11Surface`)
//! out of the rest of the daemon so Wayland layer-shell placement can drop in
//! cleanly beside it.

use gdk4_x11::X11Surface;
use gtk::gdk;
use gtk::prelude::*;
use wheelie_backends::X11Backend;

/// How the daemon positions the wheel window and detects Alt release on the
/// active desktop.
pub enum Placement {
    /// X11: centres and focuses the window via EWMH once mapped, and polls
    /// the X11 pointer mask for Alt release.
    X11(Box<X11Backend>),
    /// Wayland: uses `gtk4-layer-shell` (when built with the `layer-shell`
    /// feature) on the Overlay layer with exclusive keyboard and no Alt
    /// polling (GTK delivers the Alt key-release event directly).
    Wayland,
}

impl Placement {
    /// Configures the wheel window before `present()`.
    ///
    /// On Wayland (with `--features layer-shell`), turns the window into a
    /// centred `Overlay` layer surface with `Exclusive` keyboard focus so the
    /// wheel floats above all windows and receives the Alt key-release event.
    pub fn configure(&self, window: &gtk::ApplicationWindow) {
        match self {
            Self::X11(_) => {}
            Self::Wayland => configure_layer_shell(window, true),
        }
    }

    /// Configures the invisible startup pre-warm window before `present()`.
    ///
    /// On Wayland (with `--features layer-shell`), uses the `Overlay` layer
    /// with `KeyboardMode::None` so pre-warming never disturbs tiled windows
    /// or steals keyboard focus.
    pub fn configure_prewarm(&self, window: &gtk::ApplicationWindow) {
        match self {
            Self::X11(_) => {}
            Self::Wayland => configure_layer_shell(window, false),
        }
    }

    /// Runs right after the window is mapped on screen. On X11, centres the
    /// wheel on the monitor under the pointer and focuses it.
    pub fn on_map(&self, window: &gtk::ApplicationWindow, size: i32) {
        let Self::X11(backend) = self else {
            return;
        };
        let Some(surface) = window.surface().and_downcast::<X11Surface>() else {
            return; // Not running on X11.
        };
        let Ok(xid) = u32::try_from(surface.xid()) else {
            return;
        };
        let pointer = backend.pointer().ok();
        let monitors = monitor_rects();
        let target = pointer
            .and_then(|p| monitors.iter().find(|m| m.contains(p.x, p.y)))
            .or(monitors.first());
        let Some(monitor) = target else {
            return;
        };
        let (x, y) = monitor.centre_for(size);
        if let Err(err) = backend.place_and_focus(xid, x, y) {
            eprintln!("wheelie-daemon: could not place the wheel: {err}");
        }
    }

    /// `true` while an Alt key is held down on X11; always `false` on Wayland
    /// (where key-release events are used instead of polling).
    pub fn alt_held(&self) -> bool {
        match self {
            Self::X11(backend) => backend.pointer().ok().is_some_and(|p| p.alt_held),
            Self::Wayland => false,
        }
    }
}

/// Attaches a GTK window to the Wayland `zwlr_layer_shell_v1` Overlay layer
/// with no anchors (centred by the compositor).
#[cfg(feature = "layer-shell")]
fn configure_layer_shell(window: &gtk::ApplicationWindow, interactive: bool) {
    use gtk4_layer_shell::{KeyboardMode, Layer, LayerShell};

    if !gtk4_layer_shell::is_supported() {
        eprintln!(
            "wheelie-daemon: compositor does not support zwlr_layer_shell_v1; showing normal window"
        );
        return;
    }

    window.init_layer_shell();
    window.set_namespace(Some(if interactive {
        "wheelie"
    } else {
        "wheelie-prewarm"
    }));
    window.set_layer(Layer::Overlay);
    // All four anchors stay unset (false), so the compositor centres the surface.
    window.set_keyboard_mode(if interactive {
        KeyboardMode::Exclusive
    } else {
        KeyboardMode::None
    });
}

#[cfg(not(feature = "layer-shell"))]
fn configure_layer_shell(_window: &gtk::ApplicationWindow, _interactive: bool) {}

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
    fn wayland_placement_does_not_poll_alt() {
        assert!(!Placement::Wayland.alt_held());
    }
}
