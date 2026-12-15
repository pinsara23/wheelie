//! Turns key presses into wheel actions, using the configured key names.

use gtk::gdk::Key;
use thiserror::Error;
use wheelie_core::config::KeysConfig;

/// Error returned when a key name in the config isn't a valid GDK key name.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("unknown key name for `{field}`: `{name}`")]
pub struct KeyError {
    /// Which config field had the bad key name (e.g. `"keys.next"`).
    pub field: &'static str,
    /// The unrecognized key name.
    pub name: String,
}

/// What a key does to the wheel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyAction {
    /// Move to the next slice, clockwise.
    Next,
    /// Move to the previous slice.
    Prev,
    /// Next window of the selected app.
    CycleWindow,
    /// 1-8: jump to that slice.
    Jump(usize),
    /// Alt released (or Enter): switch to the selection.
    Confirm,
    /// Esc: close without switching.
    Cancel,
}

/// Resolved GDK key bindings for navigating the wheel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyMap {
    next: Key,
    prev: Key,
    cycle_window: Key,
    confirm: Key,
    cancel: Key,
}

impl Default for KeyMap {
    fn default() -> Self {
        Self {
            next: Key::Tab,
            prev: Key::ISO_Left_Tab,
            cycle_window: Key::grave,
            confirm: Key::Return,
            cancel: Key::Escape,
        }
    }
}

impl KeyMap {
    /// Converts the string key names in `config` into GDK keys.
    pub fn from_config(config: &KeysConfig) -> Result<Self, KeyError> {
        Ok(Self {
            next: parse_key("keys.next", &config.next)?,
            prev: parse_key("keys.prev", &config.prev)?,
            cycle_window: parse_key("keys.cycle_window", &config.cycle_window)?,
            confirm: parse_key("keys.confirm", &config.confirm)?,
            cancel: parse_key("keys.cancel", &config.cancel)?,
        })
    }

    /// The action for a key that was just pressed, if any.
    pub fn on_press(&self, key: Key) -> Option<KeyAction> {
        if key == self.next {
            Some(KeyAction::Next)
        } else if key == self.prev {
            Some(KeyAction::Prev)
        } else if key == self.cycle_window {
            Some(KeyAction::CycleWindow)
        } else if key == self.cancel {
            Some(KeyAction::Cancel)
        } else if key == self.confirm || (self.confirm == Key::Return && key == Key::KP_Enter) {
            Some(KeyAction::Confirm)
        } else {
            digit(key).map(KeyAction::Jump)
        }
    }

    /// The action for a key that was just released, if any.
    pub fn on_release(&self, key: Key) -> Option<KeyAction> {
        match key {
            Key::Alt_L | Key::Alt_R => Some(KeyAction::Confirm),
            _ => None,
        }
    }
}

/// The action for a key press using the default bindings.
pub fn on_press(key: Key) -> Option<KeyAction> {
    KeyMap::default().on_press(key)
}

/// The action for a key release using the default bindings.
pub fn on_release(key: Key) -> Option<KeyAction> {
    KeyMap::default().on_release(key)
}

/// Turns a GDK keysym name (like `"Tab"` or `"grave"`) into a [`Key`].
fn parse_key(field: &'static str, name: &str) -> Result<Key, KeyError> {
    if name.is_empty() {
        return Err(KeyError {
            field,
            name: name.to_string(),
        });
    }
    Key::from_name(name)
        .filter(|&key| key != Key::VoidSymbol)
        .ok_or_else(|| KeyError {
            field,
            name: name.to_string(),
        })
}

/// The number on keys 1-8, if `key` is one of them.
fn digit(key: Key) -> Option<usize> {
    let number = key.to_unicode()?.to_digit(10)?;
    (1..=8).contains(&number).then_some(number as usize)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn navigation_keys() {
        assert_eq!(on_press(Key::Tab), Some(KeyAction::Next));
        assert_eq!(on_press(Key::ISO_Left_Tab), Some(KeyAction::Prev));
        assert_eq!(on_press(Key::grave), Some(KeyAction::CycleWindow));
        assert_eq!(on_press(Key::Escape), Some(KeyAction::Cancel));
        assert_eq!(on_press(Key::Return), Some(KeyAction::Confirm));
        assert_eq!(on_press(Key::KP_Enter), Some(KeyAction::Confirm));
    }

    #[test]
    fn number_keys_one_to_eight() {
        assert_eq!(on_press(Key::_1), Some(KeyAction::Jump(1)));
        assert_eq!(on_press(Key::_8), Some(KeyAction::Jump(8)));
        assert_eq!(on_press(Key::_0), None);
        assert_eq!(on_press(Key::_9), None);
    }

    #[test]
    fn releasing_alt_confirms() {
        assert_eq!(on_release(Key::Alt_L), Some(KeyAction::Confirm));
        assert_eq!(on_release(Key::Alt_R), Some(KeyAction::Confirm));
        assert_eq!(on_release(Key::Tab), None);
        assert_eq!(on_press(Key::a), None);
    }

    #[test]
    fn default_config_converts_to_keymap() {
        let map = KeyMap::from_config(&KeysConfig::default()).expect("defaults should be valid");
        assert_eq!(map, KeyMap::default());
    }

    #[test]
    fn custom_keys_from_config_work() {
        let cfg = KeysConfig {
            next: "j".into(),
            prev: "k".into(),
            cycle_window: "space".into(),
            confirm: "Return".into(),
            cancel: "q".into(),
        };
        let map = KeyMap::from_config(&cfg).expect("custom keys should parse");
        assert_eq!(map.on_press(Key::j), Some(KeyAction::Next));
        assert_eq!(map.on_press(Key::k), Some(KeyAction::Prev));
        assert_eq!(map.on_press(Key::space), Some(KeyAction::CycleWindow));
        assert_eq!(map.on_press(Key::q), Some(KeyAction::Cancel));
        assert_eq!(map.on_press(Key::Tab), None);
    }

    #[test]
    fn invalid_key_name_returns_error() {
        let cfg = KeysConfig {
            next: "NotARealKey".into(),
            ..KeysConfig::default()
        };
        let err = KeyMap::from_config(&cfg).unwrap_err();
        assert_eq!(err.field, "keys.next");
        assert_eq!(err.name, "NotARealKey");
    }
}
