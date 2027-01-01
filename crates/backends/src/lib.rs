//! Window backends for Wheelie: the [`WindowBackend`] trait that every
//! desktop backend implements, plus a [`MockBackend`] for tests.

#![warn(missing_docs)]

pub mod icons;
pub mod mock;
pub mod wlroots;
pub mod x11;

pub use icons::IconFinder;
pub use mock::MockBackend;
pub use wlroots::WlrootsBackend;
pub use x11::{Pointer, X11Backend};

use std::sync::mpsc::Receiver;

use wheelie_core::{Window, WindowId};

/// Errors a window backend can return.
#[derive(Debug, thiserror::Error)]
pub enum BackendError {
    /// No window with this ID exists (it may have just been closed).
    #[error("window {0:?} not found")]
    WindowNotFound(WindowId),
    /// Could not talk to the display server.
    #[error("display server connection failed: {0}")]
    Connection(String),
}

/// Something that happened to a window, reported live by a backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowEvent {
    /// A new window appeared.
    Opened(WindowId),
    /// A window went away.
    Closed(WindowId),
    /// A window received keyboard focus.
    Focused(WindowId),
}

/// What Wheelie needs from a desktop: list, focus and close windows.
pub trait WindowBackend {
    /// Short name of the backend, e.g. `"x11"`.
    fn name(&self) -> &'static str;

    /// Returns all normal (switchable) windows.
    fn list_windows(&self) -> Result<Vec<Window>, BackendError>;

    /// Raises and focuses a window.
    fn activate(&mut self, id: WindowId) -> Result<(), BackendError>;

    /// Asks a window to close.
    fn close(&mut self, id: WindowId) -> Result<(), BackendError>;

    /// Starts watching for window events. Events arrive on the returned
    /// channel until the backend's connection ends.
    fn subscribe(&self) -> Result<Receiver<WindowEvent>, BackendError>;
}

impl<B: WindowBackend + ?Sized> WindowBackend for Box<B> {
    fn name(&self) -> &'static str {
        (**self).name()
    }

    fn list_windows(&self) -> Result<Vec<Window>, BackendError> {
        (**self).list_windows()
    }

    fn activate(&mut self, id: WindowId) -> Result<(), BackendError> {
        (**self).activate(id)
    }

    fn close(&mut self, id: WindowId) -> Result<(), BackendError> {
        (**self).close(id)
    }

    fn subscribe(&self) -> Result<Receiver<WindowEvent>, BackendError> {
        (**self).subscribe()
    }
}
