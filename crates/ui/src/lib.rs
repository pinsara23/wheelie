//! Wheelie's user interface: the GTK4 wheel overlay.

#![warn(missing_docs)]

pub mod geometry;
pub mod wheel;

pub use wheel::{SliceView, WHEEL_SIZE, load_css, wheel_widget};
