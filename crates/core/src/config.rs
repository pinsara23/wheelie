//! User configuration loaded from `config.toml`.
//!
//! Every section and field has a sensible default, so an empty or partial
//! file is valid. Keys are stored as strings here (so `wheelie-core` stays
//! free of GTK); `wheelie-ui` converts them into GDK key codes.

use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use serde::{Deserialize, Deserializer};
use thiserror::Error;

use crate::theme::{Theme, ThemeError};

/// Everything that can go wrong when reading or validating a config file.
#[derive(Debug, Error)]
pub enum ConfigError {
    /// Reading the config file failed.
    #[error("could not read {}: {source}", path.display())]
    Io {
        /// Path that failed to open or read.
        path: PathBuf,
        /// Underlying filesystem error.
        #[source]
        source: io::Error,
    },
    /// The file wasn't valid TOML or had a field with the wrong type/value.
    #[error("invalid TOML: {0}")]
    Parse(#[from] toml::de::Error),
    /// The requested theme name isn't a built-in theme.
    #[error(transparent)]
    Theme(#[from] ThemeError),
    /// The TOML parsed, but the values don't make sense together.
    #[error("invalid config value: {0}")]
    Invalid(String),
}

/// Error returned when a colour string isn't `#rrggbb` or `#rrggbbaa`.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("invalid colour `{0}` (expected #rrggbb or #rrggbbaa)")]
pub struct ColorError(String);

/// An RGBA colour with channels in `0.0..=1.0`, ready for drawing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    /// Red channel (`0.0..=1.0`).
    pub r: f64,
    /// Green channel (`0.0..=1.0`).
    pub g: f64,
    /// Blue channel (`0.0..=1.0`).
    pub b: f64,
    /// Alpha (opacity) channel (`0.0..=1.0`).
    pub a: f64,
}

impl Color {
    /// Creates a colour from `0..=255` byte channels.
    pub fn from_rgba8(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self {
            r: f64::from(r) / 255.0,
            g: f64::from(g) / 255.0,
            b: f64::from(b) / 255.0,
            a: f64::from(a) / 255.0,
        }
    }

    /// Parses `#rrggbb` (opaque) or `#rrggbbaa` (with alpha), case-insensitively.
    pub fn from_hex(input: &str) -> Result<Self, ColorError> {
        let Some(hex) = input.strip_prefix('#') else {
            return Err(ColorError(input.to_string()));
        };
        if !hex.is_ascii() || (hex.len() != 6 && hex.len() != 8) {
            return Err(ColorError(input.to_string()));
        }
        let byte = |range: std::ops::Range<usize>| {
            u8::from_str_radix(&hex[range], 16).map_err(|_| ColorError(input.to_string()))
        };
        let r = byte(0..2)?;
        let g = byte(2..4)?;
        let b = byte(4..6)?;
        let a = if hex.len() == 8 { byte(6..8)? } else { 255 };
        Ok(Self::from_rgba8(r, g, b, a))
    }

    /// Formats the colour as a CSS `rgba(r, g, b, a)` string.
    pub fn to_css_rgba(&self) -> String {
        let r = (self.r.clamp(0.0, 1.0) * 255.0).round() as u8;
        let g = (self.g.clamp(0.0, 1.0) * 255.0).round() as u8;
        let b = (self.b.clamp(0.0, 1.0) * 255.0).round() as u8;
        format!("rgba({r}, {g}, {b}, {:.3})", self.a.clamp(0.0, 1.0))
    }
}

impl FromStr for Color {
    type Err = ColorError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_hex(s)
    }
}

impl<'de> Deserialize<'de> for Color {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = String::deserialize(deserializer)?;
        Self::from_hex(&raw).map_err(serde::de::Error::custom)
    }
}

/// Top-level Wheelie configuration (`config.toml`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Built-in theme name: `"dark"`, `"light"`, or `"gta"` (default: `"dark"`).
    pub theme: String,
    /// Key bindings for navigating the wheel.
    pub keys: KeysConfig,
    /// Wheel size and geometry.
    pub wheel: WheelConfig,
    /// Optional colour overrides applied on top of the chosen theme.
    pub colors: ColorsConfig,
    /// Open animation settings.
    pub animation: AnimationConfig,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            theme: "dark".into(),
            keys: KeysConfig::default(),
            wheel: WheelConfig::default(),
            colors: ColorsConfig::default(),
            animation: AnimationConfig::default(),
        }
    }
}

/// Key names for wheel actions (GDK keysym names, e.g. `"Tab"`, `"Escape"`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct KeysConfig {
    /// Next slice clockwise (default: `"Tab"`).
    pub next: String,
    /// Previous slice counter-clockwise (default: `"ISO_Left_Tab"`).
    pub prev: String,
    /// Cycle through windows of the selected app (default: `"grave"`).
    pub cycle_window: String,
    /// Confirm and switch to the selected window (default: `"Return"`).
    pub confirm: String,
    /// Cancel and close the wheel (default: `"Escape"`).
    pub cancel: String,
}

impl Default for KeysConfig {
    fn default() -> Self {
        Self {
            next: "Tab".into(),
            prev: "ISO_Left_Tab".into(),
            cycle_window: "grave".into(),
            confirm: "Return".into(),
            cancel: "Escape".into(),
        }
    }
}

/// Wheel dimensions in pixels.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default)]
pub struct WheelConfig {
    /// Outer radius of the wheel ring in pixels (default: `210.0`).
    pub outer_radius: f64,
    /// Inner radius (edge of the centre hub) in pixels (default: `80.0`).
    pub inner_radius: f64,
    /// App icon size in pixels (default: `64`).
    pub icon_size: i32,
}

impl Default for WheelConfig {
    fn default() -> Self {
        Self {
            outer_radius: 210.0,
            inner_radius: 80.0,
            icon_size: 64,
        }
    }
}

impl WheelConfig {
    /// Width and height of the overlay window in pixels, leaving a small
    /// margin around the outer ring.
    pub fn window_size(&self) -> i32 {
        (self.outer_radius * 2.0).ceil() as i32 + 20
    }
}

/// Optional colour overrides applied on top of the selected [`Theme`],
/// written as `#rrggbb` or `#rrggbbaa` in TOML.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct ColorsConfig {
    /// Fill colour of a slice holding an app.
    pub slice: Option<Color>,
    /// Fill colour of an empty slice.
    pub slice_empty: Option<Color>,
    /// Fill colour of the highlighted slice (also accepted as `selected`).
    #[serde(alias = "selected")]
    pub slice_selected: Option<Color>,
    /// Thin outline colour around slices and the hub.
    pub outline: Option<Color>,
    /// Fill colour of the centre hub.
    pub hub: Option<Color>,
    /// Text colour for the hub label and slice numbers.
    pub text: Option<Color>,
}

/// Open animation settings.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct AnimationConfig {
    /// Duration of the open animation in milliseconds (`0` disables it;
    /// default: `100`).
    pub speed_ms: u32,
}

impl Default for AnimationConfig {
    fn default() -> Self {
        Self { speed_ms: 100 }
    }
}

impl Config {
    /// Parses a TOML string and validates the values.
    pub fn parse(input: &str) -> Result<Self, ConfigError> {
        let config: Self = toml::from_str(input)?;
        config.validate()?;
        Ok(config)
    }

    /// Loads configuration from `path`. Returns [`Config::default`] if the
    /// file does not exist.
    pub fn load_from(path: &Path) -> Result<Self, ConfigError> {
        match fs::read_to_string(path) {
            Ok(contents) => Self::parse(&contents),
            Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(source) => Err(ConfigError::Io {
                path: path.to_path_buf(),
                source,
            }),
        }
    }

    /// Loads configuration from [`config_path`], returning defaults when no
    /// config file exists yet.
    pub fn load() -> Result<Self, ConfigError> {
        Self::load_from(&config_path())
    }

    /// Resolves the chosen built-in theme and applies any `[colors]`
    /// overrides on top of it.
    pub fn resolved_theme(&self) -> Result<Theme, ThemeError> {
        let base = Theme::from_name(&self.theme)?;
        Ok(base.with_overrides(&self.colors))
    }

    fn validate(&self) -> Result<(), ConfigError> {
        Theme::from_name(&self.theme)?;
        if !self.wheel.inner_radius.is_finite() || self.wheel.inner_radius <= 0.0 {
            return Err(ConfigError::Invalid(
                "wheel.inner_radius must be greater than 0".into(),
            ));
        }
        if !self.wheel.outer_radius.is_finite()
            || self.wheel.outer_radius <= self.wheel.inner_radius
        {
            return Err(ConfigError::Invalid(
                "wheel.outer_radius must be greater than wheel.inner_radius".into(),
            ));
        }
        if self.wheel.icon_size <= 0 {
            return Err(ConfigError::Invalid(
                "wheel.icon_size must be greater than 0".into(),
            ));
        }
        Ok(())
    }
}

/// Where Wheelie looks for `config.toml`:
/// `$XDG_CONFIG_HOME/wheelie/config.toml`, falling back to
/// `~/.config/wheelie/config.toml`.
pub fn config_path() -> PathBuf {
    let base = env::var_os("XDG_CONFIG_HOME")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .unwrap_or_else(|| PathBuf::from(".config"));
    base.join("wheelie").join("config.toml")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-6
    }

    #[test]
    fn empty_file_uses_defaults() {
        let cfg = Config::parse("").expect("empty TOML should parse");
        assert_eq!(cfg, Config::default());
        assert_eq!(cfg.wheel.window_size(), 440);
    }

    #[test]
    fn partial_file_overrides_only_listed_fields() {
        let toml = r##"
            [keys]
            next = "j"

            [wheel]
            outer_radius = 240.0

            [colors]
            hub = "#112233"

            [animation]
            speed_ms = 0
        "##;
        let cfg = Config::parse(toml).expect("partial TOML should parse");
        let defaults = Config::default();

        assert_eq!(cfg.keys.next, "j");
        assert_eq!(cfg.keys.prev, defaults.keys.prev);
        assert_eq!(cfg.keys.cancel, defaults.keys.cancel);

        assert_eq!(cfg.wheel.outer_radius, 240.0);
        assert_eq!(cfg.wheel.inner_radius, defaults.wheel.inner_radius);
        assert_eq!(cfg.wheel.window_size(), 500);

        assert_eq!(
            cfg.colors.hub,
            Some(Color::from_rgba8(0x11, 0x22, 0x33, 0xff))
        );
        assert_eq!(cfg.colors.slice, None);

        let theme = cfg.resolved_theme().expect("default theme should resolve");
        assert_eq!(theme.hub, Color::from_rgba8(0x11, 0x22, 0x33, 0xff));
        assert_eq!(theme.slice, Theme::dark().slice);

        assert_eq!(cfg.animation.speed_ms, 0);
    }

    #[test]
    fn theme_setting_selects_builtin_theme() {
        for (name, expected) in [
            ("dark", Theme::dark()),
            ("light", Theme::light()),
            ("gta", Theme::gta()),
        ] {
            let cfg = Config::parse(&format!("theme = \"{name}\"\n"))
                .expect("built-in theme should parse");
            assert_eq!(cfg.resolved_theme(), Ok(expected));
        }
    }

    #[test]
    fn unknown_theme_in_toml_returns_error() {
        let err = Config::parse("theme = \"neon\"\n").unwrap_err();
        assert!(matches!(err, ConfigError::Theme(ThemeError(ref name)) if name == "neon"));
    }

    #[test]
    fn colors_override_chosen_theme() {
        let toml = r##"
            theme = "gta"

            [colors]
            selected = "#ff9900ee"
            outline = "#ffffffaa"
        "##;
        let cfg = Config::parse(toml).expect("config with theme and overrides should parse");
        let theme = cfg.resolved_theme().expect("gta theme should resolve");
        let gta = Theme::gta();

        assert_eq!(theme.selected, Color::from_rgba8(0xff, 0x99, 0x00, 0xee));
        assert_eq!(theme.outline, Color::from_rgba8(0xff, 0xff, 0xff, 0xaa));
        assert_eq!(theme.slice, gta.slice);
        assert_eq!(theme.slice_empty, gta.slice_empty);
        assert_eq!(theme.hub, gta.hub);
        assert_eq!(theme.text, gta.text);
        assert_eq!(theme.opacity, gta.opacity);
        assert_eq!(theme.font_size, gta.font_size);
    }

    #[test]
    fn invalid_toml_returns_parse_error() {
        let err = Config::parse("[wheel\nouter_radius = ???").unwrap_err();
        assert!(matches!(err, ConfigError::Parse(_)));
    }

    #[test]
    fn invalid_wheel_dimensions_return_error() {
        let err = Config::parse("[wheel]\nouter_radius = 50.0\ninner_radius = 80.0\n").unwrap_err();
        assert!(matches!(err, ConfigError::Invalid(_)));
    }

    #[test]
    fn parses_rrggbb_and_rrggbbaa_colours() {
        let rgb = Color::from_hex("#ff8000").expect("6-digit hex should parse");
        assert!(approx(rgb.r, 1.0));
        assert!(approx(rgb.g, 128.0 / 255.0));
        assert!(approx(rgb.b, 0.0));
        assert!(approx(rgb.a, 1.0));

        let rgba = Color::from_hex("#00FF8080").expect("8-digit hex should parse");
        assert!(approx(rgba.r, 0.0));
        assert!(approx(rgba.g, 1.0));
        assert!(approx(rgba.b, 128.0 / 255.0));
        assert!(approx(rgba.a, 128.0 / 255.0));
    }

    #[test]
    fn rejects_bad_colour_strings() {
        assert!(Color::from_hex("ff0000").is_err());
        assert!(Color::from_hex("#fff").is_err());
        assert!(Color::from_hex("#gggggg").is_err());
        assert!(Color::from_hex("#1234567").is_err());

        let err = Config::parse("[colors]\nhub = \"not-a-color\"\n").unwrap_err();
        assert!(matches!(err, ConfigError::Parse(_)));
    }

    #[test]
    fn missing_file_returns_defaults() {
        let path = env::temp_dir().join("wheelie-does-not-exist-config.toml");
        let cfg = Config::load_from(&path).expect("missing file should fall back to defaults");
        assert_eq!(cfg, Config::default());
    }
}
