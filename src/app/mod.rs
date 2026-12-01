#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Screen {
    Home,
    Play,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MenuItem {
    Play,
    Quit,
}

impl MenuItem {
    pub fn next(self) -> Self {
        match self {
            Self::Play => Self::Quit,
            Self::Quit => Self::Play,
        }
    }
    pub fn previous(self) -> Self {
        match self {
            Self::Play => Self::Quit,
            Self::Quit => Self::Play,
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum Action {
    Quit,
    Back,
    Next,
    Previous,
    Select,
}

#[derive(Debug, PartialEq)]
pub struct State {
    screen: Screen,
    selected: MenuItem,
    quit: bool,
}

impl State {
    pub fn new() -> Self {
        Self {
            screen: Screen::Home,
            selected: MenuItem::Play,
            quit: false,
        }
    }

    pub fn screen(&self) -> Screen {
        self.screen
    }

    pub fn selected(&self) -> MenuItem {
        self.selected
    }

    pub fn quit(&self) -> bool {
        self.quit
    }
}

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
    }

    #[test]
    fn selecting_quit_quits() {
        let mut state = State::new();
        update(&mut state, Action::Next);
        update(&mut state, Action::Select);
        assert!(state.quit());
    }

    #[test]
    fn back_on_play_returns_home() {
        let mut state = State::new();
        update(&mut state, Action::Select);
        update(&mut state, Action::Back);
        assert_eq!(state.screen(), Screen::Home);
    }

    #[test]
    fn back_on_home_quits() {
        let mut state = State::new();
        update(&mut state, Action::Back);
        assert!(state.quit());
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
