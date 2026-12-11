//! The daemon's state (the backend and the MRU order) and how it answers
//! requests. Kept separate from the socket code so it can be unit-tested
//! with the mock backend.

use wheelie_backends::{BackendError, WindowBackend, WindowEvent};
use wheelie_core::ipc::{Request, Response};
use wheelie_core::{MruList, Slice, Window, assign_slices, group_by_app};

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

    /// Answers one request from the `wheelie` command.
    pub fn handle(&mut self, request: &Request) -> Response {
        let windows = match self.windows() {
            Ok(windows) => windows,
            Err(err) => return Response::Error(err.to_string()),
        };
        match request {
            Request::Show => {
                // Step 1.11 opens the GTK wheel here.
                println!("show: {}", wheel_summary(windows));
                Response::Ok
            }
            Request::Status => Response::Status {
                backend: self.backend.name().to_string(),
                apps: group_by_app(windows)
                    .into_iter()
                    .map(|group| group.app_id)
                    .collect(),
            },
            Request::Quit => Response::Ok,
        }
    }
}

/// One line describing the wheel, e.g. `1:code 2:firefox`.
fn wheel_summary(windows: Vec<Window>) -> String {
    assign_slices(group_by_app(windows))
        .iter()
        .enumerate()
        .map(|(i, slice)| match slice {
            Slice::App(group) => format!("{}:{}", i + 1, group.app_id),
            Slice::More(groups) => format!("{}:More({})", i + 1, groups.len()),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use wheelie_backends::MockBackend;
    use wheelie_core::WindowId;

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
    fn summary_numbers_the_slices() {
        let summary = wheel_summary(vec![win(1, "code"), win(2, "firefox"), win(3, "code")]);
        assert_eq!(summary, "1:code 2:firefox");
    }
}
