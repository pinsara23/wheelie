//! Built-in visual themes for Wheelie (`dark`, `light`, and `gta`).
//!
//! A [`Theme`] holds every colour, opacity, and font size the UI needs to draw
//! the wheel. User `[colors]` entries in `config.toml` are applied on top via
//! [`Theme::with_overrides`].

use thiserror::Error;

use crate::config::{Color, ColorsConfig};

/// Names of all built-in themes.
pub const BUILTIN_THEMES: [&str; 3] = ["dark", "light", "gta"];

/// Error returned when a config asks for a theme name that doesn't exist.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("unknown theme `{0}` (available: dark, light, gta)")]
pub struct ThemeError(pub String);

/// Resolved visual styling for the wheel overlay.
#[derive(Debug, Clone, PartialEq)]
pub struct Theme {
    /// Fill colour of a slice holding an app.
    pub slice: Color,
    /// Fill colour of an empty slice.
    pub slice_empty: Color,
    /// Fill colour of the highlighted (selected) slice.
    pub selected: Color,
    /// Thin outline colour drawn around each slice and the centre hub.
    pub outline: Color,
    /// Fill colour of the centre hub.
    pub hub: Color,
    /// Text colour for the hub label and slice numbers.
    pub text: Color,
    /// Overall wheel opacity (`0.0..=1.0`).
    pub opacity: f64,
    /// Hub label font size in pixels.
    pub font_size: f64,
}

impl Default for Theme {
    fn default() -> Self {
        Self::dark()
    }
}

impl Theme {
    /// Looks up a built-in theme by name (`"dark"`, `"light"`, or `"gta"`),
    /// ignoring letter case and surrounding whitespace.
    pub fn from_name(name: &str) -> Result<Self, ThemeError> {
        match name.trim().to_ascii_lowercase().as_str() {
            "dark" => Ok(Self::dark()),
            "light" => Ok(Self::light()),
            "gta" => Ok(Self::gta()),
            _ => Err(ThemeError(name.to_string())),
        }
    }

    /// Default dark translucent theme with a subtle crisp edge around slices.
    pub fn dark() -> Self {
        Self {
            slice: Color::from_rgba8(0x1a, 0x1a, 0x1f, 0xd9),
            slice_empty: Color::from_rgba8(0x1a, 0x1a, 0x1f, 0x73),
            selected: Color::from_rgba8(0xd9, 0xd9, 0xd9, 0xeb),
            outline: Color::from_rgba8(0xff, 0xff, 0xff, 0x38),
            hub: Color::from_rgba8(0x0d, 0x0d, 0x0f, 0xe6),
            text: Color::from_rgba8(0xff, 0xff, 0xff, 0xff),
            opacity: 1.0,
            font_size: 15.0,
        }
    }

    /// Clean frosted light theme for bright desktops and wallpapers.
    pub fn light() -> Self {
        Self {
            slice: Color::from_rgba8(0xf2, 0xf3, 0xf7, 0xe0),
            slice_empty: Color::from_rgba8(0xf2, 0xf3, 0xf7, 0x88),
            selected: Color::from_rgba8(0x25, 0x63, 0xeb, 0xee),
            outline: Color::from_rgba8(0x1e, 0x29, 0x3b, 0x40),
            hub: Color::from_rgba8(0xff, 0xff, 0xff, 0xeb),
            text: Color::from_rgba8(0x11, 0x18, 0x27, 0xff),
            opacity: 1.0,
            font_size: 15.0,
        }
    }

    /// Original high-contrast radial HUD theme (midnight slate + sky-cyan
    /// accent, standard system font).
    pub fn gta() -> Self {
        Self {
            slice: Color::from_rgba8(0x0e, 0x15, 0x22, 0xdc),
            slice_empty: Color::from_rgba8(0x0e, 0x15, 0x22, 0x66),
            selected: Color::from_rgba8(0x38, 0xbd, 0xf8, 0xe6),
            outline: Color::from_rgba8(0x93, 0xc5, 0xfd, 0x73),
            hub: Color::from_rgba8(0x09, 0x0e, 0x17, 0xf0),
            text: Color::from_rgba8(0xf8, 0xfa, 0xfc, 0xff),
            opacity: 0.95,
            font_size: 16.0,
        }
    }

    /// Returns a copy of this theme with any set `[colors]` overrides applied.
    pub fn with_overrides(&self, overrides: &ColorsConfig) -> Self {
        Self {
            slice: overrides.slice.unwrap_or(self.slice),
            slice_empty: overrides.slice_empty.unwrap_or(self.slice_empty),
            selected: overrides.slice_selected.unwrap_or(self.selected),
            outline: overrides.outline.unwrap_or(self.outline),
            hub: overrides.hub.unwrap_or(self.hub),
            text: overrides.text.unwrap_or(self.text),
            opacity: self.opacity,
            font_size: self.font_size,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_builtin_theme_loads() {
        for name in BUILTIN_THEMES {
            let theme = Theme::from_name(name).expect("built-in theme should load");
            assert!(theme.opacity > 0.0 && theme.opacity <= 1.0);
            assert!(theme.font_size > 0.0);
        }
        assert_eq!(Theme::from_name("dark"), Ok(Theme::dark()));
        assert_eq!(Theme::from_name("LIGHT"), Ok(Theme::light()));
        assert_eq!(Theme::from_name("  Gta "), Ok(Theme::gta()));
    }

    #[test]
    fn unknown_theme_name_is_an_error() {
        assert_eq!(
            Theme::from_name("neon"),
            Err(ThemeError("neon".to_string()))
        );
        assert!(Theme::from_name("").is_err());
    }

    #[test]
    fn overrides_apply_on_top_of_theme() {
        let base = Theme::light();
        let custom_hub = Color::from_rgba8(0x11, 0x22, 0x33, 0xff);
        let custom_outline = Color::from_rgba8(0xff, 0x00, 0x80, 0x80);
        let overrides = ColorsConfig {
            hub: Some(custom_hub),
            outline: Some(custom_outline),
            ..ColorsConfig::default()
        };

        let merged = base.with_overrides(&overrides);
        assert_eq!(merged.hub, custom_hub);
        assert_eq!(merged.outline, custom_outline);
        assert_eq!(merged.slice, base.slice);
        assert_eq!(merged.slice_empty, base.slice_empty);
        assert_eq!(merged.selected, base.selected);
        assert_eq!(merged.text, base.text);
        assert_eq!(merged.opacity, base.opacity);
        assert_eq!(merged.font_size, base.font_size);
    }
}
