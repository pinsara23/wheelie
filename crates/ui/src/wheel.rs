//! Builds the wheel widget: slices drawn with cairo, icons on top.

use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;

use gtk::prelude::*;
use gtk::{cairo, gdk};
use wheelie_core::config::WheelConfig;
use wheelie_core::{SLICE_COUNT, Theme};

use crate::geometry::{point_on_circle, slice_angles, slice_middle};

/// Gap between slices, in radians.
const GAP: f64 = 0.03;
/// Width of the thin outline drawn around each slice and the hub, in pixels.
const SLICE_OUTLINE_WIDTH: f64 = 1.5;
/// Starting scale factor at the beginning of the open animation.
const ANIM_START_SCALE: f64 = 0.85;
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

/// Smooth cubic ease-out curve mapping `0.0..=1.0` to `0.0..=1.0`.
pub fn ease_out_cubic(t: f64) -> f64 {
    let inv = 1.0 - t.clamp(0.0, 1.0);
    1.0 - inv * inv * inv
}

/// Makes window backgrounds transparent and styles the hub label text from
/// `theme`. Call once after GTK has started.
pub fn load_css(theme: &Theme) {
    let provider = gtk::CssProvider::new();
    let text = theme.text.to_css_rgba();
    let font_size = theme.font_size;
    provider.load_from_data(&format!(
        "window {{ background: transparent; }}
         .wheel-label {{ color: {text}; font-weight: bold; font-size: {font_size}px; }}"
    ));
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
    progress: Rc<Cell<f64>>,
    opacity: f64,
}

impl WheelWidget {
    /// Builds the wheel for up to [`SLICE_COUNT`] slices using `wheel`
    /// dimensions and `theme` styling.
    pub fn new(slices: &[SliceView], wheel: &WheelConfig, theme: &Theme) -> Self {
        let filled = slices.len().min(SLICE_COUNT);
        let selected = Rc::new(Cell::new(None));
        let progress = Rc::new(Cell::new(1.0));
        let opacity = theme.opacity.clamp(0.0, 1.0);
        let size = wheel.window_size();

        // Layer 1: the slices, drawn with cairo. The draw function reads
        // the current selection and animation progress every time GTK repaints.
        let area = gtk::DrawingArea::builder()
            .content_width(size)
            .content_height(size)
            .build();
        let selected_for_draw = Rc::clone(&selected);
        let progress_for_draw = Rc::clone(&progress);
        let wheel_cfg = wheel.clone();
        let theme_cfg = theme.clone();
        area.set_draw_func(move |_, cr, width, height| {
            if let Err(err) = draw_slices(
                cr,
                width,
                height,
                filled,
                selected_for_draw.get(),
                progress_for_draw.get(),
                &wheel_cfg,
                &theme_cfg,
            ) {
                eprintln!("wheelie: drawing failed: {err}");
            }
        });

        // Layer 2: icons, placed at exact positions.
        let layer = gtk::Fixed::new();
        let centre = f64::from(size) / 2.0;
        let icon_radius = (wheel.outer_radius + wheel.inner_radius) / 2.0;
        let half_icon = f64::from(wheel.icon_size) / 2.0;

        for (index, slice) in slices.iter().take(SLICE_COUNT).enumerate() {
            let image = match &slice.icon {
                Some(path) => gtk::Image::from_file(path),
                None => gtk::Image::from_icon_name(FALLBACK_ICON),
            };
            image.set_pixel_size(wheel.icon_size);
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
        root.set_opacity(opacity);

        Self {
            root,
            area,
            label,
            selected,
            progress,
            opacity,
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

    /// Sets the open animation progress (`0.0` = start, `1.0` = fully open)
    /// and triggers a redraw.
    pub fn set_progress(&self, progress: f64) {
        let p = progress.clamp(0.0, 1.0);
        self.progress.set(p);
        self.root.set_opacity(ease_out_cubic(p) * self.opacity);
        self.area.queue_draw();
    }
}

/// Draws the hub and the 8 slices; `filled` of them hold apps.
#[allow(clippy::too_many_arguments)]
fn draw_slices(
    cr: &cairo::Context,
    width: i32,
    height: i32,
    filled: usize,
    selected: Option<usize>,
    progress: f64,
    wheel: &WheelConfig,
    theme: &Theme,
) -> Result<(), cairo::Error> {
    let cx = f64::from(width) / 2.0;
    let cy = f64::from(height) / 2.0;
    let eased = ease_out_cubic(progress);
    let scale = ANIM_START_SCALE + (1.0 - ANIM_START_SCALE) * eased;
    let outer = wheel.outer_radius * scale;
    let inner = wheel.inner_radius * scale;
    let number_font_size = (theme.font_size * 0.8).max(8.0);

    for index in 0..SLICE_COUNT {
        let (start, end) = slice_angles(index);
        let (start, end) = (start + GAP, end - GAP);

        // A ring segment: outer arc clockwise, inner arc back.
        cr.new_path();
        cr.arc(cx, cy, outer, start, end);
        cr.arc_negative(cx, cy, inner, end, start);
        cr.close_path();

        let color = if selected == Some(index) {
            theme.selected
        } else if index < filled {
            theme.slice
        } else {
            theme.slice_empty
        };
        cr.set_source_rgba(color.r, color.g, color.b, color.a);
        cr.fill_preserve()?;

        // Thin outline so slices remain visible on matching backgrounds.
        cr.set_source_rgba(
            theme.outline.r,
            theme.outline.g,
            theme.outline.b,
            theme.outline.a,
        );
        cr.set_line_width(SLICE_OUTLINE_WIDTH);
        cr.stroke()?;

        // Slice number near the outer edge, for the 1-8 keys.
        let (tx, ty) = point_on_circle(cx, cy, (outer - 16.0).max(inner), slice_middle(index));
        cr.set_source_rgba(theme.text.r, theme.text.g, theme.text.b, theme.text.a * 0.6);
        cr.set_font_size(number_font_size);
        cr.move_to(tx - 3.5, ty + 4.0);
        cr.show_text(&(index + 1).to_string())?;
    }

    // Centre hub with matching thin outline.
    cr.new_path();
    cr.arc(cx, cy, (inner - 6.0).max(1.0), 0.0, std::f64::consts::TAU);
    cr.set_source_rgba(theme.hub.r, theme.hub.g, theme.hub.b, theme.hub.a);
    cr.fill_preserve()?;
    cr.set_source_rgba(
        theme.outline.r,
        theme.outline.g,
        theme.outline.b,
        theme.outline.a,
    );
    cr.set_line_width(SLICE_OUTLINE_WIDTH);
    cr.stroke()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ease_out_cubic_bounds_and_shape() {
        assert!((ease_out_cubic(0.0) - 0.0).abs() < 1e-9);
        assert!((ease_out_cubic(1.0) - 1.0).abs() < 1e-9);
        assert!((ease_out_cubic(-1.0) - 0.0).abs() < 1e-9);
        assert!((ease_out_cubic(2.0) - 1.0).abs() < 1e-9);
        // Ease-out moves faster at the start than linear.
        assert!(ease_out_cubic(0.5) > 0.5);
    }
}
