//! Application state, actions, and the state transition function.

pub mod keymap;
pub mod play;

use self::play::{PlayState, sample_puzzle};
use crate::domain::game::Answer;

/// A screen the app can show.
#[derive(Debug)]
pub enum Screen {
    /// The Home menu.
    Home,
    /// The puzzle play screen.
    Play(Box<PlayState>),
}

/// The kind of a screen, without the data it holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenKind {
    /// The Home menu.
    Home,
    /// The puzzle play screen.
    Play,
}

impl Screen {
    /// The kind of this screen, ignoring any data it holds.
    #[must_use]
    pub fn kind(&self) -> ScreenKind {
        match self {
            Self::Home => ScreenKind::Home,
            Self::Play(_) => ScreenKind::Play,
        }
    }
}

/// An entry in the Home menu.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MenuItem {
    /// Start a game.
    Play,
    /// Quit the app.
    Quit,
}

impl MenuItem {
    /// The next menu item, wrapping around.
    #[must_use]
    pub fn next(self) -> Self {
        match self {
            Self::Play => Self::Quit,
            Self::Quit => Self::Play,
        }
    }

    /// The previous menu item, wrapping around.
    #[must_use]
    pub fn previous(self) -> Self {
        match self {
            Self::Play => Self::Quit,
            Self::Quit => Self::Play,
        }
    }
}

/// A user intent that [`update`] handles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Exit the app.
    Quit,
    /// Go back one screen.
    Back,
    /// Move the selection to the next menu item.
    Next,
    /// Move the selection to the previous menu item.
    Previous,
    /// Activate the selected menu item.
    Select,
    /// Type a character on the Play screen.
    Input(char),
    /// Delete the last char on the Play screen.
    Backspace,
    /// Submit the current input as a question on the Play screen.
    SubmitQuestion,
    /// An answer arrived for the pending question on the Play screen.
    AnswerReceived(Answer),
    /// Give up on the Play screen.
    GiveUp,
}

/// A side effect `update` asks the event loop to perform.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
    /// Ask the questioner and bring the answer back as an action.
    AskQuestion(String),
}

/// The state the UI renders and `update` mutates.
#[derive(Debug)]
pub struct State {
    screen: Screen,
    selected: MenuItem,
    quit: bool,
}

impl State {
    /// Creates the initial state on the Home screen.
    pub fn new() -> Self {
        Self {
            screen: Screen::Home,
            selected: MenuItem::Play,
            quit: false,
        }
    }

    /// The screen currently shown.
    pub fn screen(&self) -> &Screen {
        &self.screen
    }

    /// The [`MenuItem`] currently selected.
    pub fn selected(&self) -> MenuItem {
        self.selected
    }

    /// Whether the app should quit.
    pub fn should_quit(&self) -> bool {
        self.quit
    }
}

impl Default for State {
    fn default() -> Self {
        Self::new()
    }
}

/// Applies an action to the app state.
///
/// This is the single place where state transitions happen. It does no I/O
/// and only mutates [`State`].
///
/// [`Action::Back`] leaves [`Screen::Play`] for [`Screen::Home`], but quits
/// when already on [`Screen::Home`].
///
/// # Examples
///
/// ```
/// use situation_puzzle_tui::app::{Action, Screen, State, update};
///
/// let mut state = State::new();
/// assert_eq!(update(&mut state, Action::Select), None);
/// assert!(matches!(state.screen(), Screen::Play(_)));
/// ```
pub fn update(state: &mut State, action: Action) -> Option<Effect> {
    let mut effect = None;
    match action {
        Action::Quit => state.quit = true,
        Action::Back => match &state.screen {
            Screen::Home => state.quit = true,
            Screen::Play(_) => state.screen = Screen::Home,
        },
        Action::Next => {
            if matches!(state.screen, Screen::Home) {
                state.selected = state.selected.next();
            }
        }
        Action::Previous => {
            if matches!(state.screen, Screen::Home) {
                state.selected = state.selected.previous();
            }
        }
        Action::Select => {
            if matches!(state.screen, Screen::Home) {
                match state.selected {
                    MenuItem::Play => {
                        state.screen = Screen::Play(Box::new(PlayState::new(sample_puzzle())));
                    }
                    MenuItem::Quit => state.quit = true,
                }
            }
        }
        Action::Input(c) => {
            if let Screen::Play(play) = &mut state.screen {
                play.push_char(c);
            }
        }
        Action::Backspace => {
            if let Screen::Play(play) = &mut state.screen {
                play.backspace();
            }
        }
        Action::SubmitQuestion => {
            if let Screen::Play(play) = &mut state.screen {
                effect = play.start_question().map(Effect::AskQuestion);
            }
        }
        Action::AnswerReceived(answer) => {
            if let Screen::Play(play) = &mut state.screen {
                let _ = play.record_answer(answer);
            }
        }
        Action::GiveUp => {
            if let Screen::Play(play) = &mut state.screen {
                let _ = play.give_up();
            }
        }
    }
    effect
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::game::GameStatus;

    fn play(state: &State) -> &PlayState {
        match state.screen() {
            Screen::Play(play) => play,
            Screen::Home => panic!("expected the Play screen"),
        }
    }

    #[test]
    fn new_state_starts_on_home() {
        let state = State::new();
        assert!(matches!(state.screen(), Screen::Home));
    }

    #[test]
    fn selecting_play_starts_a_session() {
        let mut state = State::new();
        let _ = update(&mut state, Action::Select);

        let play = play(&state);
        assert_eq!(play.session().status(), GameStatus::Playing);
        assert!(play.session().turns().is_empty(), "no turns yet");
        assert!(!state.should_quit());
    }

    #[test]
    fn selecting_quit_quits() {
        let mut state = State::new();
        let _ = update(&mut state, Action::Next);
        let _ = update(&mut state, Action::Select);
        assert!(state.should_quit());
    }

    #[test]
    fn back_on_play_returns_home() {
        let mut state = State::new();
        let _ = update(&mut state, Action::Select);
        let _ = update(&mut state, Action::Back);
        assert!(matches!(state.screen(), Screen::Home));
        assert!(!state.should_quit());
    }

    #[test]
    fn back_on_home_quits() {
        let mut state = State::new();
        let _ = update(&mut state, Action::Back);
        assert!(state.should_quit());
    }

    #[test]
    fn next_cycles_through_menu_items() {
        let mut state = State::new();
        let _ = update(&mut state, Action::Next);
        assert_eq!(state.selected(), MenuItem::Quit);
        let _ = update(&mut state, Action::Next);
        assert_eq!(state.selected(), MenuItem::Play);
    }

    #[test]
    fn previous_cycles_through_menu_items() {
        let mut state = State::new();
        let _ = update(&mut state, Action::Previous);
        assert_eq!(state.selected(), MenuItem::Quit);
        let _ = update(&mut state, Action::Previous);
        assert_eq!(state.selected(), MenuItem::Play);
    }

    #[test]
    fn reopening_play_after_back_starts_a_fresh_session() {
        let mut state = State::new();
        let _ = update(&mut state, Action::Select);
        let _ = update(&mut state, Action::Back);
        let _ = update(&mut state, Action::Select);

        assert!(play(&state).session().turns().is_empty(), "no turns yet");
    }

    #[test]
    fn quit_action_quits_from_play_screen() {
        let mut state = State::new();
        let _ = update(&mut state, Action::Select);
        let _ = update(&mut state, Action::Quit);
        assert!(state.should_quit());
    }

    #[test]
    fn menu_actions_are_ignored_on_play_screen() {
        let mut state = State::new();
        let _ = update(&mut state, Action::Select);
        let _ = update(&mut state, Action::Next);
        assert!(matches!(state.screen(), Screen::Play(_)));
        assert_eq!(state.selected(), MenuItem::Play);
    }

    #[test]
    fn screen_kind_reports_the_screen() {
        let mut state = State::new();
        assert_eq!(state.screen().kind(), ScreenKind::Home);
        let _ = update(&mut state, Action::Select);
        assert_eq!(state.screen().kind(), ScreenKind::Play);
    }

    #[test]
    fn input_and_backspace_edit_the_input_on_play() {
        let mut state = State::new();
        let _ = update(&mut state, Action::Select);

        let _ = update(&mut state, Action::Input('a'));
        let _ = update(&mut state, Action::Input('b'));
        assert_eq!(play(&state).input(), "ab");

        let _ = update(&mut state, Action::Backspace);
        assert_eq!(play(&state).input(), "a");
    }

    #[test]
    fn input_and_backspace_are_ignored_on_home() {
        let mut state = State::new();

        let _ = update(&mut state, Action::Input('a'));
        let _ = update(&mut state, Action::Backspace);

        assert!(matches!(state.screen(), Screen::Home));
        assert!(!state.should_quit());
    }

    #[test]
    fn submit_question_records_turn_and_clears_input() {
        let mut state = State::new();
        let _ = update(&mut state, Action::Select);

        let _ = update(&mut state, Action::Input('a'));
        assert_eq!(
            update(&mut state, Action::SubmitQuestion),
            Some(Effect::AskQuestion("a".to_owned()))
        );
        let _ = update(&mut state, Action::AnswerReceived(Answer::Irrelevant));
        assert_eq!(play(&state).session().turns().len(), 1);
        assert_eq!(play(&state).session().turns()[0].question(), "a");
        assert_eq!(
            play(&state).session().turns()[0].answer(),
            Answer::Irrelevant
        );
        assert_eq!(play(&state).input(), "");
    }

    #[test]
    fn submit_question_ignores_blank_question() {
        let mut state = State::new();
        let _ = update(&mut state, Action::Select);

        let _ = update(&mut state, Action::SubmitQuestion);
        assert_eq!(play(&state).session().turns(), []);

        let _ = update(&mut state, Action::Input(' '));
        let _ = update(&mut state, Action::Input('\u{3000}'));
        let _ = update(&mut state, Action::SubmitQuestion);
        assert_eq!(play(&state).session().turns(), []);
    }

    #[test]
    fn submit_question_is_ignored_on_home() {
        let mut state = State::new();
        let _ = update(&mut state, Action::SubmitQuestion);
        assert!(matches!(state.screen(), Screen::Home));
        assert!(!state.should_quit());
    }

    #[test]
    fn give_up_action_ends_the_session_on_play() {
        let mut state = State::new();
        let _ = update(&mut state, Action::Select);
        let _ = update(&mut state, Action::GiveUp);
        assert_eq!(play(&state).session().status(), GameStatus::GaveUp);
        assert!(!state.should_quit());
    }

    #[test]
    fn give_up_is_ignored_on_home() {
        let mut state = State::new();
        let _ = update(&mut state, Action::GiveUp);
        assert!(matches!(state.screen(), Screen::Home));
        assert!(!state.should_quit());
    }
}
