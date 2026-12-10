//! Most-recently-used (MRU) window order.

use crate::{Window, WindowId};

/// Tracks the order in which windows were focused, most recent first.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MruList {
    order: Vec<WindowId>,
}

impl MruList {
    /// Creates an empty list.
    pub fn new() -> Self {
        Self::default()
    }

    /// Records that window `id` was focused, moving it to the front.
    pub fn focus(&mut self, id: WindowId) {
        self.remove(id);
        self.order.insert(0, id);
    }

    /// Forgets a window, e.g. after it was closed.
    pub fn remove(&mut self, id: WindowId) {
        self.order.retain(|&w| w != id);
    }

    /// The tracked window IDs, most recent first.
    pub fn ids(&self) -> &[WindowId] {
        &self.order
    }

    /// Sorts `windows` into MRU order.
    ///
    /// Windows that were never focused go to the end and keep their
    /// original order.
    pub fn sort(&self, windows: &mut [Window]) {
        windows.sort_by_key(|w| self.position(w.id));
    }

    /// Position of `id` in the list, or `usize::MAX` if it isn't tracked.
    fn position(&self, id: WindowId) -> usize {
        self.order
            .iter()
            .position(|&w| w == id)
            .unwrap_or(usize::MAX)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn win(id: u64) -> Window {
        Window {
            id: WindowId(id),
            app_id: "app".to_string(),
            title: format!("window {id}"),
            workspace: Some(0),
        }
    }

    fn raw(ids: &[WindowId]) -> Vec<u64> {
        ids.iter().map(|w| w.0).collect()
    }

    #[test]
    fn new_list_is_empty() {
        assert!(MruList::new().ids().is_empty());
    }

    #[test]
    fn focus_moves_window_to_front() {
        let mut mru = MruList::new();
        mru.focus(WindowId(1));
        mru.focus(WindowId(2));
        mru.focus(WindowId(3));
        assert_eq!(raw(mru.ids()), vec![3, 2, 1]);

        mru.focus(WindowId(1));
        assert_eq!(raw(mru.ids()), vec![1, 3, 2]);
    }

    #[test]
    fn focusing_twice_does_not_duplicate() {
        let mut mru = MruList::new();
        mru.focus(WindowId(7));
        mru.focus(WindowId(7));
        assert_eq!(raw(mru.ids()), vec![7]);
    }

    #[test]
    fn remove_forgets_window() {
        let mut mru = MruList::new();
        mru.focus(WindowId(1));
        mru.focus(WindowId(2));
        mru.remove(WindowId(1));
        assert_eq!(raw(mru.ids()), vec![2]);
    }

    #[test]
    fn sort_puts_unfocused_windows_last() {
        let mut mru = MruList::new();
        mru.focus(WindowId(2));
        mru.focus(WindowId(4));

        let mut windows = vec![win(1), win(2), win(3), win(4)];
        mru.sort(&mut windows);

        let ids: Vec<u64> = windows.iter().map(|w| w.id.0).collect();
        assert_eq!(ids, vec![4, 2, 1, 3]);
    }
}
