//! Builds the wheel widget: slices drawn with cairo, icons on top.

use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;

use gtk::prelude::*;
use gtk::{cairo, gdk};
use wheelie_core::SLICE_COUNT;

use crate::geometry::{point_on_circle, slice_angles, slice_middle};

/// Width and height of the wheel in pixels.
pub const WHEEL_SIZE: i32 = 440;

const OUTER_RADIUS: f64 = 210.0;
const INNER_RADIUS: f64 = 80.0;
const ICON_SIZE: i32 = 64;
/// Gap between slices, in radians.
const GAP: f64 = 0.03;
/// Icon shown when an app has no icon file.
const FALLBACK_ICON: &str = "application-x-executable";

/// What the wheel shows in one slice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SliceView {
    /// Text for the centre hub when this slice is selected.
    pub label: String,
    /// Icon file, or `None` to use a generic icon.
    pub icon: Option<PathBuf>,
}

/// Makes window backgrounds transparent so only the wheel is visible.
/// Call once after GTK has started.
pub fn load_css() {
    let provider = gtk::CssProvider::new();
    provider.load_from_data(
        "window { background: transparent; }
         .wheel-label { color: white; font-weight: bold; font-size: 15px; }",
    );
    if let Some(display) = gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
}

/// The wheel on screen. Cheap to clone: clones share the same widgets.
#[derive(Debug, Clone)]
pub struct WheelWidget {
    root: gtk::Overlay,
    area: gtk::DrawingArea,
    label: gtk::Label,
    selected: Rc<Cell<Option<usize>>>,
}

impl WheelWidget {
    /// Builds the wheel for up to [`SLICE_COUNT`] slices.
    pub fn new(slices: &[SliceView]) -> Self {
        let filled = slices.len().min(SLICE_COUNT);
        let selected = Rc::new(Cell::new(None));

        // Layer 1: the slices, drawn with cairo. The draw function reads
        // the current selection every time GTK repaints.
        let area = gtk::DrawingArea::builder()
            .content_width(WHEEL_SIZE)
            .content_height(WHEEL_SIZE)
            .build();
        let selected_for_draw = Rc::clone(&selected);
        area.set_draw_func(move |_, cr, width, height| {
            if let Err(err) = draw_slices(cr, width, height, filled, selected_for_draw.get()) {
                eprintln!("wheelie: drawing failed: {err}");
            }
        });

        // Layer 2: icons, placed at exact positions.
        let layer = gtk::Fixed::new();
        let centre = f64::from(WHEEL_SIZE) / 2.0;
        let icon_radius = (OUTER_RADIUS + INNER_RADIUS) / 2.0;
        let half_icon = f64::from(ICON_SIZE) / 2.0;

        for (index, slice) in slices.iter().take(SLICE_COUNT).enumerate() {
            let image = match &slice.icon {
                Some(path) => gtk::Image::from_file(path),
                None => gtk::Image::from_icon_name(FALLBACK_ICON),
            };
            image.set_pixel_size(ICON_SIZE);
            let (x, y) = point_on_circle(centre, centre, icon_radius, slice_middle(index));
            layer.put(&image, x - half_icon, y - half_icon);
        }

        // Layer 3: the text in the centre hub.
        let label = gtk::Label::new(None);
        label.add_css_class("wheel-label");
        label.set_halign(gtk::Align::Center);
        label.set_valign(gtk::Align::Center);
        label.set_justify(gtk::Justification::Center);
        label.set_max_width_chars(16);
        label.set_ellipsize(gtk::pango::EllipsizeMode::End);

        let root = gtk::Overlay::new();
        root.set_child(Some(&area));
        root.add_overlay(&layer);
        root.add_overlay(&label);

        Self {
            root,
            area,
            label,
            selected,
        }
    }

    /// The widget to put in a window.
    pub fn widget(&self) -> &gtk::Overlay {
        &self.root
    }

    /// Highlights slice `index` (or none) and shows `text` in the hub.
    pub fn show_selection(&self, index: Option<usize>, text: &str) {
        self.selected.set(index);
        self.label.set_text(text);
        self.area.queue_draw();
    }
}

/// Draws the hub and the 8 slices; `filled` of them hold apps.
fn draw_slices(
    cr: &cairo::Context,
    width: i32,
    height: i32,
    filled: usize,
    selected: Option<usize>,
) -> Result<(), cairo::Error> {
    let cx = f64::from(width) / 2.0;
    let cy = f64::from(height) / 2.0;

    for index in 0..SLICE_COUNT {
        let (start, end) = slice_angles(index);
        let (start, end) = (start + GAP, end - GAP);

        // A ring segment: outer arc clockwise, inner arc back.
        cr.new_path();
        cr.arc(cx, cy, OUTER_RADIUS, start, end);
        cr.arc_negative(cx, cy, INNER_RADIUS, end, start);
        cr.close_path();

        let (r, g, b, a) = if selected == Some(index) {
            (0.85, 0.85, 0.85, 0.92)
        } else if index < filled {
            (0.10, 0.10, 0.12, 0.85)
        } else {
            (0.10, 0.10, 0.12, 0.45)
        };
        cr.set_source_rgba(r, g, b, a);
        cr.fill()?;

        // Slice number near the outer edge, for the 1-8 keys.
        let (tx, ty) = point_on_circle(cx, cy, OUTER_RADIUS - 16.0, slice_middle(index));
        cr.set_source_rgba(1.0, 1.0, 1.0, 0.6);
        cr.set_font_size(12.0);
        cr.move_to(tx - 3.5, ty + 4.0);
        cr.show_text(&(index + 1).to_string())?;
    }

    // Centre hub.
    cr.new_path();
    cr.arc(cx, cy, INNER_RADIUS - 6.0, 0.0, std::f64::consts::TAU);
    cr.set_source_rgba(0.05, 0.05, 0.06, 0.9);
    cr.fill()?;
    Ok(())
}
