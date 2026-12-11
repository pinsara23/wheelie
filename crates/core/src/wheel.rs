//! Wheel state: the slices, which one is selected, and which window of
//! that app.

use crate::{Slice, Window};

/// The wheel shown to the user, with one slice (and one of its windows)
/// selected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wheel {
    slices: Vec<Slice>,
    selected: usize,
    window: usize,
}

impl Wheel {
    /// Creates a wheel. Like Alt+Tab, the second slice (the previous app)
    /// is selected when there is one; otherwise the first.
    pub fn new(slices: Vec<Slice>) -> Self {
        let selected = if slices.len() > 1 { 1 } else { 0 };
        Self {
            slices,
            selected,
            window: 0,
        }
    }

    /// All slices, in wheel order.
    pub fn slices(&self) -> &[Slice] {
        &self.slices
    }

    /// Index of the selected slice, or `None` if the wheel is empty.
    pub fn selected_index(&self) -> Option<usize> {
        if self.slices.is_empty() {
            None
        } else {
            Some(self.selected)
        }
    }

    /// The selected slice, or `None` if the wheel is empty.
    pub fn selected(&self) -> Option<&Slice> {
        self.slices.get(self.selected)
    }

    /// The selected window: the chosen window of the selected app. `None`
    /// if the wheel is empty or the "More…" slice is selected.
    pub fn selected_window(&self) -> Option<&Window> {
        match self.selected()? {
            Slice::App(group) => group.windows.get(self.window),
            Slice::More(_) => None,
        }
    }

    /// Position of the selected window within its app, as
    /// `(index, count)`, e.g. `(0, 3)` for the first of three windows.
    pub fn window_position(&self) -> Option<(usize, usize)> {
        match self.selected()? {
            Slice::App(group) if !group.windows.is_empty() => {
                Some((self.window, group.windows.len()))
            }
            _ => None,
        }
    }

    /// Moves the selection one slice clockwise (Tab), wrapping around.
    pub fn select_next(&mut self) {
        let len = self.slices.len();
        if len > 0 {
            self.selected = (self.selected + 1) % len;
            self.window = 0;
        }
    }

    /// Moves the selection one slice back (Shift+Tab), wrapping around.
    pub fn select_prev(&mut self) {
        let len = self.slices.len();
        if len > 0 {
            self.selected = (self.selected + len - 1) % len;
            self.window = 0;
        }
    }

    /// Selects slice `number`, counting from 1 (keys 1-8).
    ///
    /// Returns `false` and leaves the selection unchanged if there is no
    /// such slice.
    pub fn select_number(&mut self, number: usize) -> bool {
        match number.checked_sub(1) {
            Some(index) if index < self.slices.len() => {
                self.selected = index;
                self.window = 0;
                true
            }
            _ => false,
        }
    }

    /// Moves to the next window of the selected app (the `` ` `` key),
    /// wrapping around.
    pub fn cycle_window(&mut self) {
        if let Some((index, count)) = self.window_position() {
            self.window = (index + 1) % count;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AppGroup, WindowId, assign_slices};

    /// Test helper: a wheel with `n` apps named app1, app2, ...
    fn wheel(n: usize) -> Wheel {
        let groups = (1..=n)
            .map(|i| AppGroup {
                app_id: format!("app{i}"),
                windows: Vec::new(),
            })
            .collect();
        Wheel::new(assign_slices(groups))
    }

    /// Test helper: an app with windows numbered `first..first + count`.
    fn app(name: &str, first: u64, count: u64) -> AppGroup {
        AppGroup {
            app_id: name.to_string(),
            windows: (first..first + count)
                .map(|id| Window {
                    id: WindowId(id),
                    app_id: name.to_string(),
                    title: format!("{name} {id}"),
                    workspace: Some(0),
                })
                .collect(),
        }
    }

    #[test]
    fn empty_wheel_has_no_selection() {
        let mut w = wheel(0);
        assert_eq!(w.selected_index(), None);
        assert_eq!(w.selected(), None);
        w.select_next();
        w.select_prev();
        w.cycle_window();
        assert!(!w.select_number(1));
        assert_eq!(w.selected_index(), None);
        assert_eq!(w.selected_window(), None);
    }

    #[test]
    fn one_app_stays_selected() {
        let mut w = wheel(1);
        assert_eq!(w.selected_index(), Some(0));
        w.select_next();
        assert_eq!(w.selected_index(), Some(0));
        w.select_prev();
        assert_eq!(w.selected_index(), Some(0));
    }

    #[test]
    fn opens_on_previous_app() {
        assert_eq!(wheel(3).selected_index(), Some(1));
    }

    #[test]
    fn next_and_prev_wrap_around() {
        let mut w = wheel(3);
        w.select_next();
        assert_eq!(w.selected_index(), Some(2));
        w.select_next();
        assert_eq!(w.selected_index(), Some(0));
        w.select_prev();
        assert_eq!(w.selected_index(), Some(2));
    }

    #[test]
    fn full_wheel_wraps_backwards_from_first_to_eighth() {
        let mut w = wheel(8);
        assert!(w.select_number(1));
        w.select_prev();
        assert_eq!(w.selected_index(), Some(7));
    }

    #[test]
    fn number_keys_jump_and_ignore_missing_slices() {
        let mut w = wheel(3);
        assert!(w.select_number(3));
        assert_eq!(w.selected_index(), Some(2));
        assert!(!w.select_number(0));
        assert!(!w.select_number(4));
        assert_eq!(w.selected_index(), Some(2));
    }

    #[test]
    fn slice_eight_is_more_with_nine_apps() {
        let mut w = wheel(9);
        assert!(w.select_number(8));
        assert!(matches!(w.selected(), Some(Slice::More(_))));
        assert_eq!(w.selected_window(), None);
    }

    #[test]
    fn selected_window_is_the_apps_most_recent_one() {
        let w = Wheel::new(assign_slices(vec![app("a", 1, 1), app("b", 10, 3)]));
        assert_eq!(w.selected_window().map(|win| win.id), Some(WindowId(10)));
        assert_eq!(w.window_position(), Some((0, 3)));
    }

    #[test]
    fn cycle_window_wraps_through_the_apps_windows() {
        let mut w = Wheel::new(assign_slices(vec![app("a", 1, 1), app("b", 10, 3)]));
        w.cycle_window();
        assert_eq!(w.selected_window().map(|win| win.id), Some(WindowId(11)));
        w.cycle_window();
        w.cycle_window();
        assert_eq!(w.selected_window().map(|win| win.id), Some(WindowId(10)));
    }

    #[test]
    fn changing_slice_resets_the_window() {
        let mut w = Wheel::new(assign_slices(vec![app("a", 1, 1), app("b", 10, 3)]));
        w.cycle_window();
        w.select_next();
        w.select_prev();
        assert_eq!(w.window_position(), Some((0, 3)));
    }
}
