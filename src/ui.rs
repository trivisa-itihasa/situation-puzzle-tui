//! Rendering of the terminal UI.

use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout},
    style::Style,
    widgets::{Block, List, ListState, Paragraph},
};

use crate::app::{MenuItem, Screen, State};

/// Draws the current screen from [`State`].
pub fn render(frame: &mut Frame, state: &State) {
    match state.screen() {
        Screen::Home => render_home(frame, state),
        Screen::Play => render_play(frame),
    }
}

fn render_home(frame: &mut Frame, state: &State) {
    let block = Block::bordered().title(" situation-puzzle-tui ");
    let inner = block.inner(frame.area());
    frame.render_widget(block, frame.area());

    let [body, footer] =
        Layout::vertical([Constraint::Fill(1), Constraint::Length(1)]).areas(inner);
    let [_, menu, _] = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(2),
        Constraint::Fill(1),
    ])
    .areas(body);
    let [_, menu, _] = Layout::horizontal([
        Constraint::Fill(1),
        Constraint::Length(20),
        Constraint::Fill(1),
    ])
    .areas(menu);

    let selected = match state.selected() {
        MenuItem::Play => 0,
        MenuItem::Quit => 1,
    };

    let list = List::new(["Play", "Quit"])
        .highlight_style(Style::new().reversed())
        .highlight_symbol("> ");
    let mut list_state = ListState::default().with_selected(Some(selected));
    frame.render_stateful_widget(list, menu, &mut list_state);

    frame.render_widget(
        Paragraph::new("j/k or ↑/↓ move · Enter select · q/Esc quit").alignment(Alignment::Center),
        footer,
    );
}

fn render_play(frame: &mut Frame) {
    let block = Block::bordered().title(" Play ");
    let inner = block.inner(frame.area());
    frame.render_widget(block, frame.area());

    let [_, footer] = Layout::vertical([Constraint::Fill(1), Constraint::Length(1)]).areas(inner);

    frame.render_widget(
        Paragraph::new("Esc back · Ctrl+C quit").alignment(Alignment::Center),
        footer,
    );
}

#[cfg(test)]
mod tests {
    use super::render;
    use crate::app::State;
    use ratatui::{Terminal, backend::TestBackend};

    #[test]
    fn renders_home_screen() {
        let state = State::new();
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        terminal.draw(|frame| render(frame, &state)).unwrap();
        insta::assert_snapshot!(terminal.backend());
    }
}
