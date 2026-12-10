//! Grouping windows by application.

use std::collections::HashMap;

use crate::{AppGroup, Window};

/// Groups windows by app ID.
///
/// `windows` must be in most-recently-used order (most recent first).
/// Apps are returned in order of their most recent window, and each
/// group's windows keep their MRU order.
/// Groups windows by app ID.
///
/// `windows` must be in most-recently-used order (most recent first).
/// Apps are returned in order of their most recent window, and each
/// group's windows keep their MRU order.
pub fn group_by_app(windows: Vec<Window>) -> Vec<AppGroup> {
    // The result: one AppGroup per app, in MRU order.
    let mut groups: Vec<AppGroup> = Vec::new();
    // Lookup table: app ID -> position of that app's group in `groups`.
    let mut index: HashMap<String, usize> = HashMap::new();

    for window in windows {
        match index.get(&window.app_id) {
            // We've seen this app before: add the window to its group.
            Some(&i) => groups[i].windows.push(window),
            // First window of a new app: create a group for it.
            None => {
                index.insert(window.app_id.clone(), groups.len());
                groups.push(AppGroup {
                    app_id: window.app_id.clone(),
                    windows: vec![window],
                });
            }
        }
    }

    groups
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::WindowId;

    /// Test helper: a window with the given ID and app ID.
    fn win(id: u64, app_id: &str) -> Window {
        Window {
            id: WindowId(id),
            app_id: app_id.to_string(),
            title: format!("{app_id} {id}"),
            workspace: Some(0),
        }
    }

    /// Test helper: the raw window IDs in a group, in order.
    fn ids(group: &AppGroup) -> Vec<u64> {
        group.windows.iter().map(|w| w.id.0).collect()
    }

    #[test]
    fn empty_input_gives_no_groups() {
        assert!(group_by_app(Vec::new()).is_empty());
    }

    #[test]
    fn single_window_gives_one_group() {
        let groups = group_by_app(vec![win(1, "firefox")]);
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].app_id, "firefox");
        assert_eq!(ids(&groups[0]), vec![1]);
    }

    #[test]
    fn same_app_windows_share_one_group() {
        let groups = group_by_app(vec![win(1, "code"), win(2, "code"), win(3, "code")]);
        assert_eq!(groups.len(), 1);
        assert_eq!(ids(&groups[0]), vec![1, 2, 3]);
    }

    #[test]
    fn groups_follow_mru_order() {
        let groups = group_by_app(vec![
            win(1, "firefox"),
            win(2, "code"),
            win(3, "firefox"),
            win(4, "term"),
        ]);
        let apps: Vec<&str> = groups.iter().map(|g| g.app_id.as_str()).collect();
        assert_eq!(apps, vec!["firefox", "code", "term"]);
        assert_eq!(ids(&groups[0]), vec![1, 3]);
        assert_eq!(ids(&groups[1]), vec![2]);
        assert_eq!(ids(&groups[2]), vec![4]);
    }
}
