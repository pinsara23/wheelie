//! Wheel geometry: where each slice sits on the circle.

use std::f64::consts::{FRAC_PI_2, TAU};

use wheelie_core::SLICE_COUNT;

/// Start and end angle (radians) of slice `index`. Slice 0 is centred at
/// the top and slices go clockwise, like a clock.
pub fn slice_angles(index: usize) -> (f64, f64) {
    let step = TAU / SLICE_COUNT as f64;
    let middle = -FRAC_PI_2 + step * index as f64;
    (middle - step / 2.0, middle + step / 2.0)
}

/// The middle angle of slice `index`.
pub fn slice_middle(index: usize) -> f64 {
    let (start, end) = slice_angles(index);
    (start + end) / 2.0
}

/// The point at `angle` on a circle around (`cx`, `cy`).
pub fn point_on_circle(cx: f64, cy: f64, radius: f64, angle: f64) -> (f64, f64) {
    (cx + radius * angle.cos(), cy + radius * angle.sin())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn first_slice_is_centred_at_the_top() {
        assert!(close(slice_middle(0), -FRAC_PI_2));
        let (x, y) = point_on_circle(0.0, 0.0, 10.0, slice_middle(0));
        assert!(close(x, 0.0) && close(y, -10.0));
    }

    #[test]
    fn third_slice_points_right() {
        // 8 slices: each is 45°, so slice 2 is 90° clockwise from the top.
        let (x, y) = point_on_circle(0.0, 0.0, 10.0, slice_middle(2));
        assert!(close(x, 10.0) && close(y, 0.0));
    }

    #[test]
    fn slices_touch_without_gaps() {
        for i in 0..SLICE_COUNT - 1 {
            assert!(close(slice_angles(i).1, slice_angles(i + 1).0));
        }
        let total = slice_angles(SLICE_COUNT - 1).1 - slice_angles(0).0;
        assert!(close(total, TAU));
    }
}
