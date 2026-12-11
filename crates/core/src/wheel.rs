//! Wheel state: the slices and which one is selected.

use crate::Slice;

/// The wheel shown to the user, with one slice selected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wheel {
    slices: Vec<Slice>,
    selected: usize,
}

impl Wheel {
    /// Creates a wheel. Like Alt+Tab, the second slice (the previous app)
    /// is selected when there is one; otherwise the first.
    pub fn new(slices: Vec<Slice>) -> Self {
        let selected = if slices.len() > 1 { 1 } else { 0 };
        Self { slices, selected }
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

    /// Moves the selection one slice clockwise (Tab), wrapping around.
    pub fn select_next(&mut self) {
        let len = self.slices.len();
        if len > 0 {
            self.selected = (self.selected + 1) % len;
        }
    }

    /// Moves the selection one slice back (Shift+Tab), wrapping around.
    pub fn select_prev(&mut self) {
        let len = self.slices.len();
        if len > 0 {
            self.selected = (self.selected + len - 1) % len;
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
                true
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AppGroup, assign_slices};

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

    #[test]
    fn empty_wheel_has_no_selection() {
        let mut w = wheel(0);
        assert_eq!(w.selected_index(), None);
        assert_eq!(w.selected(), None);
        w.select_next();
        w.select_prev();
        assert!(!w.select_number(1));
        assert_eq!(w.selected_index(), None);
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
    }
}
