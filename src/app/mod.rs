//! Application state, actions, and the state transition function.

pub mod keymap;

/// A screen the app can show.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Screen {
    /// The Home menu.
    Home,
    /// The puzzle play screen.
    Play,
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
}

/// The state the UI renders and `update` mutates.
#[derive(Debug, PartialEq)]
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
    pub fn screen(&self) -> Screen {
        self.screen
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
/// update(&mut state, Action::Select);
/// assert_eq!(state.screen(), Screen::Play);
/// ```
pub fn update(state: &mut State, action: Action) {
    match action {
        Action::Quit => state.quit = true,
        Action::Back => match state.screen {
            Screen::Home => state.quit = true,
            Screen::Play => state.screen = Screen::Home,
        },
        Action::Next => state.selected = state.selected.next(),
        Action::Previous => state.selected = state.selected.previous(),
        Action::Select => match state.selected {
            MenuItem::Play => state.screen = Screen::Play,
            MenuItem::Quit => state.quit = true,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_state_starts_on_home() {
        let state = State::new();
        assert_eq!(state.screen(), Screen::Home);
    }

    #[test]
    fn selecting_play_opens_play_screen() {
        let mut state = State::new();
        update(&mut state, Action::Select);
        assert_eq!(state.screen(), Screen::Play);
        assert!(!state.should_quit());
    }

    #[test]
    fn selecting_quit_quits() {
        let mut state = State::new();
        update(&mut state, Action::Next);
        update(&mut state, Action::Select);
        assert!(state.should_quit());
    }

    #[test]
    fn back_on_play_returns_home() {
        let mut state = State::new();
        update(&mut state, Action::Select);
        update(&mut state, Action::Back);
        assert_eq!(state.screen(), Screen::Home);
        assert!(!state.should_quit());
    }

    #[test]
    fn back_on_home_quits() {
        let mut state = State::new();
        update(&mut state, Action::Back);
        assert!(state.should_quit());
    }

    #[test]
    fn next_cycles_through_menu_items() {
        let mut state = State::new();
        update(&mut state, Action::Next);
        assert_eq!(state.selected(), MenuItem::Quit);
        update(&mut state, Action::Next);
        assert_eq!(state.selected(), MenuItem::Play);
    }

    #[test]
    fn previous_cycles_through_menu_items() {
        let mut state = State::new();
        update(&mut state, Action::Previous);
        assert_eq!(state.selected(), MenuItem::Quit);
        update(&mut state, Action::Previous);
        assert_eq!(state.selected(), MenuItem::Play);
    }
}
