//! Turns key presses into wheel actions.

use gtk::gdk::Key;

/// What a key does to the wheel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyAction {
    /// Tab: next slice, clockwise.
    Next,
    /// Shift+Tab: previous slice.
    Prev,
    /// `` ` ``: next window of the selected app.
    CycleWindow,
    /// 1-8: jump to that slice.
    Jump(usize),
    /// Alt released (or Enter): switch to the selection.
    Confirm,
    /// Esc: close without switching.
    Cancel,
}

/// The action for a key that was just pressed, if any.
pub fn on_press(key: Key) -> Option<KeyAction> {
    match key {
        Key::Tab => Some(KeyAction::Next),
        // Shift+Tab arrives as its own key, "ISO_Left_Tab".
        Key::ISO_Left_Tab => Some(KeyAction::Prev),
        Key::grave => Some(KeyAction::CycleWindow),
        Key::Escape => Some(KeyAction::Cancel),
        Key::Return | Key::KP_Enter => Some(KeyAction::Confirm),
        _ => digit(key).map(KeyAction::Jump),
    }
}

/// The action for a key that was just released, if any.
pub fn on_release(key: Key) -> Option<KeyAction> {
    match key {
        Key::Alt_L | Key::Alt_R => Some(KeyAction::Confirm),
        _ => None,
    }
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
}
