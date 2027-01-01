//! Core logic for Wheelie: window data types, grouping, MRU order and
//! wheel navigation. Contains no desktop or GUI code.

#![warn(missing_docs)]
pub mod config;
pub mod group;
pub mod ipc;
pub mod mru;
pub mod slices;
pub mod theme;
pub mod wheel;

pub use config::Config;
pub use group::group_by_app;
pub use mru::MruList;
pub use slices::assign_slices;
pub use theme::{Theme, ThemeError};
pub use wheel::Wheel;

/// Number of slices on the wheel. When more apps are open than this,
/// the last slice becomes "More…".
pub const SLICE_COUNT: usize = 8;

/// Opaque identifier for a window, assigned by the window backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WindowId(pub u64);

/// A single open window, as reported by a window backend.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Window {
    /// Backend-assigned window identifier.
    pub id: WindowId,
    /// Application identifier (Wayland app ID or X11 `WM_CLASS`),
    /// used to group windows of the same app.
    pub app_id: String,
    /// Current window title.
    pub title: String,
    /// Workspace the window is on, or `None` if it is shown on all workspaces.
    pub workspace: Option<u32>,
}

/// All open windows belonging to one application. Shown as one slice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppGroup {
    /// Application identifier shared by every window in the group.
    pub app_id: String,
    /// The app's windows, most recently used first.
    pub windows: Vec<Window>,
}

/// One slice of the wheel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Slice {
    /// A slice showing a single application.
    App(AppGroup),
    /// The overflow slice, which opens a second ring with the remaining apps.
    More(Vec<AppGroup>),
}
