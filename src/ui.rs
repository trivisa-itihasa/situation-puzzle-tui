//! Rendering of the terminal UI.

use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout},
    style::Style,
    text::{Line, Span, Text},
    widgets::{Block, List, ListState, Paragraph, Wrap},
};
use unicode_width::UnicodeWidthStr;

use crate::app::play::PlayState;
use crate::app::{MenuItem, Screen, State};

/// Draws the current screen from [`State`].
pub fn render(frame: &mut Frame, state: &State) {
    match state.screen() {
        Screen::Home => render_home(frame, state),
        Screen::Play(play) => render_play(frame, play),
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

fn render_play(frame: &mut Frame, play: &PlayState) {
    let block = Block::bordered().title(" Play ");
    let inner = block.inner(frame.area());

    frame.render_widget(block, frame.area());

    let puzzle = play.session().puzzle();
    let text = Text::from(vec![
        Line::from(puzzle.title()),
        Line::from(""),
        Line::from(puzzle.scenario()),
    ]);

    let [body, input_area, footer] = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(3),
        Constraint::Length(1),
    ])
    .areas(inner);

    frame.render_widget(Paragraph::new(text).wrap(Wrap { trim: true }), body);

    let input_block = Block::bordered().title(" Ask ");
    let input_inner = input_block.inner(input_area);
    frame.render_widget(input_block, input_area);
    frame.render_widget(
        Paragraph::new(Line::from(vec![Span::raw("> "), Span::raw(play.input())])),
        input_inner,
    );

    frame.render_widget(
        Paragraph::new("Esc back · Ctrl+C quit").alignment(Alignment::Center),
        footer,
    );

    let input_width = u16::try_from(UnicodeWidthStr::width(play.input())).unwrap_or(u16::MAX);
    let cursor_x = input_inner.x.saturating_add(2).saturating_add(input_width);
    frame.set_cursor_position((cursor_x, input_inner.y));
}

#[cfg(test)]
mod tests {
    use super::render;
    use crate::app::{Action, State, update};
    use ratatui::layout::Position;
    use ratatui::{Terminal, backend::TestBackend};

    #[test]
    fn renders_home_screen() {
        let state = State::new();
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        terminal.draw(|frame| render(frame, &state)).unwrap();
        insta::assert_snapshot!(terminal.backend());
    }

    #[test]
    fn renders_play_screen() {
        let mut state = State::new();
        update(&mut state, Action::Select);

        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        terminal.draw(|frame| render(frame, &state)).unwrap();
        insta::assert_snapshot!(terminal.backend());
    }

    #[test]
    fn renders_play_with_japanese_input() {
        let mut state = State::new();
        update(&mut state, Action::Select);
        update(&mut state, Action::Input('あ'));
        update(&mut state, Action::Input('い'));

        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        terminal.draw(|frame| render(frame, &state)).unwrap();
        insta::assert_snapshot!(terminal.backend());
        assert!(terminal.backend().cursor_visible());
        assert_eq!(
            terminal.backend().cursor_position(),
            Position { x: 8, y: 20 }
        );
    }
}
