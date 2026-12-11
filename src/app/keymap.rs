//! Application keymaps.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::{Action, ScreenKind};

/// Maps a key press to an [`Action`] for the current screen.
///
/// Returns `None` for unbound keys and for non-press events. `Ctrl+C` quits
/// and `Esc` goes back on any screen. Menu keys (`q`, `j`/`k`, arrows,
/// `Enter`) only work on [`ScreenKind::Home`].
/// On [`ScreenKind::Play`], char keys without Ctrl or Alt map to
/// [`Action::Input`], `Backspace` maps to [`Action::Backspace`],
/// `Enter` maps to [`Action::SubmitQuestion`], and `Ctrl + G` maps to
/// [`Action::GiveUp`].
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
        (ScreenKind::Play, KeyCode::Char('g')) if key.modifiers.contains(KeyModifiers::CONTROL) => {
            Some(Action::GiveUp)
        }
        (ScreenKind::Play, KeyCode::Char(c))
            if !key
                .modifiers
                .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
        {
            Some(Action::Input(c))
        }
        (ScreenKind::Play, KeyCode::Backspace) => Some(Action::Backspace),
        (ScreenKind::Play, KeyCode::Enter) => Some(Action::SubmitQuestion),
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
        assert_eq!(
            to_action(ScreenKind::Play, press(KeyCode::Char('q'))),
            Some(Action::Input('q'))
        );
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
        assert_eq!(
            to_action(ScreenKind::Play, press(KeyCode::Char('j'))),
            Some(Action::Input('j'))
        );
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
        assert_eq!(
            to_action(ScreenKind::Play, press(KeyCode::Char('k'))),
            Some(Action::Input('k'))
        );
    }

    #[test]
    fn enter_maps_to_select_on_home_and_submit_on_play() {
        assert_eq!(
            to_action(ScreenKind::Home, press(KeyCode::Enter)),
            Some(Action::Select)
        );
        assert_eq!(
            to_action(ScreenKind::Play, press(KeyCode::Enter)),
            Some(Action::SubmitQuestion)
        );
    }

    #[test]
    fn char_maps_to_input_on_play() {
        assert_eq!(
            to_action(ScreenKind::Play, press(KeyCode::Char('a'))),
            Some(Action::Input('a'))
        );
        assert_eq!(
            to_action(ScreenKind::Play, press(KeyCode::Char(' '))),
            Some(Action::Input(' '))
        );
    }

    #[test]
    fn shift_char_maps_to_input_on_play() {
        let key = KeyEvent::new(KeyCode::Char('A'), KeyModifiers::SHIFT);
        assert_eq!(to_action(ScreenKind::Play, key), Some(Action::Input('A')));
    }

    #[test]
    fn backspace_maps_to_backspace_on_play() {
        assert_eq!(
            to_action(ScreenKind::Play, press(KeyCode::Backspace)),
            Some(Action::Backspace)
        );
        assert_eq!(to_action(ScreenKind::Home, press(KeyCode::Backspace)), None);
    }

    #[test]
    fn ctrl_and_alt_chars_do_not_map_to_input_on_play() {
        let key_ctrl = KeyEvent::new(KeyCode::Char('a'), KeyModifiers::CONTROL);
        let key_alt = KeyEvent::new(KeyCode::Char('a'), KeyModifiers::ALT);
        assert_eq!(to_action(ScreenKind::Play, key_ctrl), None);
        assert_eq!(to_action(ScreenKind::Play, key_alt), None);
    }

    #[test]
    fn key_release_is_ignored() {
        let key = release(KeyCode::Esc);
        assert_eq!(to_action(ScreenKind::Home, key), None);
        assert_eq!(to_action(ScreenKind::Play, key), None);
    }

    #[test]
    fn ctrl_g_maps_to_give_up_only_on_play() {
        let key = KeyEvent::new(KeyCode::Char('g'), KeyModifiers::CONTROL);
        assert_eq!(to_action(ScreenKind::Play, key), Some(Action::GiveUp));
        assert_eq!(to_action(ScreenKind::Home, key), None);
        assert_eq!(
            to_action(ScreenKind::Play, press(KeyCode::Char('g'))),
            Some(Action::Input('g'))
        );
    }
}
