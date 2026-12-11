//! The daemon's state (the backend and the MRU order) and how it answers
//! requests. Kept separate from the socket and GTK code so it can be
//! unit-tested with the mock backend.

use wheelie_backends::{BackendError, WindowBackend, WindowEvent};
use wheelie_core::ipc::{Request, Response};
use wheelie_core::{MruList, Wheel, Window, WindowId, assign_slices, group_by_app};

/// Everything the daemon keeps warm between requests.
pub struct Daemon<B> {
    backend: B,
    mru: MruList,
}

impl<B: WindowBackend> Daemon<B> {
    /// Starts from the backend's current windows, top of the stack first.
    pub fn new(backend: B) -> Result<Self, BackendError> {
        let mut mru = MruList::new();
        for window in backend.list_windows()?.iter().rev() {
            mru.focus(window.id);
        }
        Ok(Self { backend, mru })
    }

    /// The window backend.
    pub fn backend(&self) -> &B {
        &self.backend
    }

    /// Updates the MRU order from a live window event.
    pub fn apply(&mut self, event: WindowEvent) {
        match event {
            WindowEvent::Focused(id) => self.mru.focus(id),
            WindowEvent::Closed(id) => self.mru.remove(id),
            WindowEvent::Opened(_) => {}
        }
    }

    /// The open windows, most recently used first.
    fn windows(&self) -> Result<Vec<Window>, BackendError> {
        let mut windows = self.backend.list_windows()?;
        self.mru.sort(&mut windows);
        Ok(windows)
    }

    /// A fresh wheel built from the open windows.
    pub fn wheel(&self) -> Result<Wheel, BackendError> {
        Ok(Wheel::new(assign_slices(group_by_app(self.windows()?))))
    }

    /// Switches to a window.
    pub fn activate(&mut self, id: WindowId) -> Result<(), BackendError> {
        self.backend.activate(id)
    }

    /// Answers `Status` and `Quit`. (`Show` is handled by the socket
    /// server, which hands a [`Wheel`] to the GTK side.)
    pub fn handle(&mut self, request: &Request) -> Response {
        match request {
            Request::Status => match self.windows() {
                Ok(windows) => Response::Status {
                    backend: self.backend.name().to_string(),
                    apps: group_by_app(windows)
                        .into_iter()
                        .map(|group| group.app_id)
                        .collect(),
                },
                Err(err) => Response::Error(err.to_string()),
            },
            Request::Show | Request::Quit => Response::Ok,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wheelie_backends::MockBackend;

    fn win(id: u64, app_id: &str) -> Window {
        Window {
            id: WindowId(id),
            app_id: app_id.to_string(),
            title: format!("{app_id} {id}"),
            workspace: Some(0),
        }
    }

    fn daemon() -> Result<Daemon<MockBackend>, BackendError> {
        let backend = MockBackend::new(vec![win(1, "firefox"), win(2, "code"), win(3, "term")]);
        Daemon::new(backend)
    }

    fn apps(response: Response) -> Vec<String> {
        match response {
            Response::Status { apps, .. } => apps,
            other => panic!("expected a status, got {other:?}"),
        }
    }

    #[test]
    fn status_starts_in_stacking_order() -> Result<(), BackendError> {
        let mut d = daemon()?;
        assert_eq!(
            apps(d.handle(&Request::Status)),
            ["firefox", "code", "term"]
        );
        Ok(())
    }

    #[test]
    fn focus_events_reorder_the_apps() -> Result<(), BackendError> {
        let mut d = daemon()?;
        d.apply(WindowEvent::Focused(WindowId(3)));
        assert_eq!(
            apps(d.handle(&Request::Status)),
            ["term", "firefox", "code"]
        );
        Ok(())
    }

    #[test]
    fn status_names_the_backend() -> Result<(), BackendError> {
        let mut d = daemon()?;
        match d.handle(&Request::Status) {
            Response::Status { backend, .. } => assert_eq!(backend, "mock"),
            other => panic!("expected a status, got {other:?}"),
        }
        Ok(())
    }

    #[test]
    fn show_and_quit_answer_ok() -> Result<(), BackendError> {
        let mut d = daemon()?;
        assert_eq!(d.handle(&Request::Show), Response::Ok);
        assert_eq!(d.handle(&Request::Quit), Response::Ok);
        Ok(())
    }

    #[test]
    fn wheel_selects_the_previous_app() -> Result<(), BackendError> {
        let mut d = daemon()?;
        d.apply(WindowEvent::Focused(WindowId(2)));
        let wheel = d.wheel()?;
        // "code" is now the current app, so slice 2 ("firefox") is selected.
        assert_eq!(wheel.selected_window().map(|w| w.id), Some(WindowId(1)));
        Ok(())
    }
}
