//! Application keymaps.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::{Action, ScreenKind};

/// Maps a key press to an [`Action`] for the current screen.
///
/// Returns `None` for unbound keys and for non-press events. `Ctrl+C` quits
/// and `Esc` goes back on any screen. Menu keys (`q`, `j`/`k`, arrows,
/// `Enter`) only work on [`ScreenKind::Home`].
#[must_use]
pub fn to_action(screen: ScreenKind, key: KeyEvent) -> Option<Action> {
    if !key.is_press() {
        return None;
    }

    if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
        return Some(Action::Quit);
    }

    match (screen, key.code) {
        (_, KeyCode::Esc) | (ScreenKind::Home, KeyCode::Char('q')) => Some(Action::Back),
        (ScreenKind::Home, KeyCode::Down | KeyCode::Char('j')) => Some(Action::Next),
        (ScreenKind::Home, KeyCode::Up | KeyCode::Char('k')) => Some(Action::Previous),
        (ScreenKind::Home, KeyCode::Enter) => Some(Action::Select),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::KeyEventKind;

    fn press(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn release(code: KeyCode) -> KeyEvent {
        KeyEvent::new_with_kind(code, KeyModifiers::NONE, KeyEventKind::Release)
    }

    #[test]
    fn ctrl_c_maps_to_quit_on_any_screen() {
        let key = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
        assert_eq!(to_action(ScreenKind::Home, key), Some(Action::Quit));
        assert_eq!(to_action(ScreenKind::Play, key), Some(Action::Quit));
    }

    #[test]
    fn esc_maps_to_back() {
        assert_eq!(
            to_action(ScreenKind::Home, press(KeyCode::Esc)),
            Some(Action::Back)
        );
        assert_eq!(
            to_action(ScreenKind::Play, press(KeyCode::Esc)),
            Some(Action::Back)
        );
    }

    #[test]
    fn q_maps_to_back_only_on_home() {
        assert_eq!(
            to_action(ScreenKind::Home, press(KeyCode::Char('q'))),
            Some(Action::Back)
        );
        assert_eq!(to_action(ScreenKind::Play, press(KeyCode::Char('q'))), None);
    }

    #[test]
    fn down_and_j_map_to_next_on_home() {
        assert_eq!(
            to_action(ScreenKind::Home, press(KeyCode::Down)),
            Some(Action::Next)
        );
        assert_eq!(to_action(ScreenKind::Play, press(KeyCode::Down)), None);
        assert_eq!(
            to_action(ScreenKind::Home, press(KeyCode::Char('j'))),
            Some(Action::Next)
        );
        assert_eq!(to_action(ScreenKind::Play, press(KeyCode::Char('j'))), None);
    }

    #[test]
    fn up_and_k_map_to_previous_on_home() {
        assert_eq!(
            to_action(ScreenKind::Home, press(KeyCode::Up)),
            Some(Action::Previous)
        );
        assert_eq!(to_action(ScreenKind::Play, press(KeyCode::Up)), None);
        assert_eq!(
            to_action(ScreenKind::Home, press(KeyCode::Char('k'))),
            Some(Action::Previous)
        );
        assert_eq!(to_action(ScreenKind::Play, press(KeyCode::Char('k'))), None);
    }

    #[test]
    fn enter_maps_to_select_on_home() {
        assert_eq!(
            to_action(ScreenKind::Home, press(KeyCode::Enter)),
            Some(Action::Select)
        );
        assert_eq!(to_action(ScreenKind::Play, press(KeyCode::Enter)), None);
    }

    #[test]
    fn key_release_is_ignored() {
        let key = release(KeyCode::Esc);
        assert_eq!(to_action(ScreenKind::Home, key), None);
        assert_eq!(to_action(ScreenKind::Play, key), None);
    }
}
