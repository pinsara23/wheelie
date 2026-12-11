//! Assigning app groups to wheel slices.

use crate::{AppGroup, SLICE_COUNT, Slice};

/// Turns app groups (in MRU order) into wheel slices.
///
/// Up to [`SLICE_COUNT`] apps get one slice each. With more apps than that,
/// the first `SLICE_COUNT - 1` apps get their own slice and the rest go
/// into a final [`Slice::More`].
pub fn assign_slices(mut groups: Vec<AppGroup>) -> Vec<Slice> {
    if groups.len() <= SLICE_COUNT {
        return groups.into_iter().map(Slice::App).collect();
    }

    let overflow = groups.split_off(SLICE_COUNT - 1);
    let mut slices: Vec<Slice> = groups.into_iter().map(Slice::App).collect();
    slices.push(Slice::More(overflow));
    slices
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Test helper: an app group with no windows.
    fn group(app_id: &str) -> AppGroup {
        AppGroup {
            app_id: app_id.to_string(),
            windows: Vec::new(),
        }
    }

    /// Test helper: `n` groups named app1, app2, ...
    fn groups(n: usize) -> Vec<AppGroup> {
        (1..=n).map(|i| group(&format!("app{i}"))).collect()
    }

    #[test]
    fn no_apps_gives_no_slices() {
        assert!(assign_slices(Vec::new()).is_empty());
    }

    #[test]
    fn one_app_gives_one_slice() {
        assert_eq!(assign_slices(groups(1)), vec![Slice::App(group("app1"))]);
    }

    #[test]
    fn eight_apps_fill_the_wheel_without_more() {
        let slices = assign_slices(groups(8));
        assert_eq!(slices.len(), SLICE_COUNT);
        assert!(slices.iter().all(|s| matches!(s, Slice::App(_))));
    }

    #[test]
    fn nine_apps_put_last_two_in_more() {
        let slices = assign_slices(groups(9));
        assert_eq!(slices.len(), SLICE_COUNT);
        assert_eq!(slices[6], Slice::App(group("app7")));
        assert_eq!(slices[7], Slice::More(vec![group("app8"), group("app9")]));
    }

    #[test]
    fn many_apps_keep_mru_order_in_more() {
        let slices = assign_slices(groups(12));
        let expected: Vec<AppGroup> = (8..=12).map(|i| group(&format!("app{i}"))).collect();
        assert_eq!(slices[7], Slice::More(expected));
    }
}
