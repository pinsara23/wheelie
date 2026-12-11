//! A fake backend that keeps windows in memory, for tests.

use wheelie_core::{Window, WindowId};

use crate::{BackendError, WindowBackend};

/// In-memory backend for tests: no real desktop needed.
#[derive(Debug, Clone, Default)]
pub struct MockBackend {
    windows: Vec<Window>,
    active: Option<WindowId>,
}

impl MockBackend {
    /// Creates a mock backend with these windows open.
    pub fn new(windows: Vec<Window>) -> Self {
        Self {
            windows,
            active: None,
        }
    }

    /// The window most recently activated, if any.
    pub fn active(&self) -> Option<WindowId> {
        self.active
    }
}

impl WindowBackend for MockBackend {
    fn name(&self) -> &'static str {
        "mock"
    }

    fn list_windows(&self) -> Result<Vec<Window>, BackendError> {
        Ok(self.windows.clone())
    }

    fn activate(&mut self, id: WindowId) -> Result<(), BackendError> {
        if self.windows.iter().any(|w| w.id == id) {
            self.active = Some(id);
            Ok(())
        } else {
            Err(BackendError::WindowNotFound(id))
        }
    }

    fn close(&mut self, id: WindowId) -> Result<(), BackendError> {
        let before = self.windows.len();
        self.windows.retain(|w| w.id != id);
        if self.windows.len() == before {
            return Err(BackendError::WindowNotFound(id));
        }
        if self.active == Some(id) {
            self.active = None;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wheelie_core::{Slice, Wheel, assign_slices, group_by_app};

    fn win(id: u64, app_id: &str) -> Window {
        Window {
            id: WindowId(id),
            app_id: app_id.to_string(),
            title: format!("{app_id} {id}"),
            workspace: Some(0),
        }
    }

    fn sample() -> MockBackend {
        MockBackend::new(vec![win(1, "firefox"), win(2, "code"), win(3, "firefox")])
    }

    /// A generic function: works with any type that implements the trait.
    fn window_count<B: WindowBackend>(backend: &B) -> usize {
        backend.list_windows().map(|w| w.len()).unwrap_or(0)
    }

    #[test]
    fn lists_its_windows() {
        let backend = sample();
        assert_eq!(backend.name(), "mock");
        assert_eq!(window_count(&backend), 3);
    }

    #[test]
    fn activate_known_window() -> Result<(), BackendError> {
        let mut backend = sample();
        backend.activate(WindowId(2))?;
        assert_eq!(backend.active(), Some(WindowId(2)));
        Ok(())
    }

    #[test]
    fn activate_unknown_window_fails() {
        let mut backend = sample();
        let err = backend.activate(WindowId(9)).unwrap_err();
        assert!(matches!(err, BackendError::WindowNotFound(WindowId(9))));
        assert_eq!(err.to_string(), "window WindowId(9) not found");
        assert_eq!(backend.active(), None);
    }

    #[test]
    fn close_removes_window_and_clears_active() -> Result<(), BackendError> {
        let mut backend = sample();
        backend.activate(WindowId(1))?;
        backend.close(WindowId(1))?;
        assert_eq!(window_count(&backend), 2);
        assert_eq!(backend.active(), None);
        assert!(backend.close(WindowId(1)).is_err());
        Ok(())
    }

    #[test]
    fn works_as_a_trait_object() -> Result<(), BackendError> {
        let mut backend: Box<dyn WindowBackend> = Box::new(sample());
        assert_eq!(backend.list_windows()?.len(), 3);
        backend.activate(WindowId(3))?;
        Ok(())
    }

    #[test]
    fn full_pipeline_switches_to_previous_app() -> Result<(), BackendError> {
        let mut backend = sample();

        let groups = group_by_app(backend.list_windows()?);
        let wheel = Wheel::new(assign_slices(groups));

        // Opens on slice 2 = the previous app ("code").
        let target = match wheel.selected() {
            Some(Slice::App(group)) => group.windows[0].id,
            other => panic!("expected an app slice, got {other:?}"),
        };
        backend.activate(target)?;

        assert_eq!(backend.active(), Some(WindowId(2)));
        Ok(())
    }
}
