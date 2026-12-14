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
use crate::domain::game::{Answer, GameStatus};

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
    let finished = play.session().status() != GameStatus::Playing;
    let block = Block::bordered().title(" Play ");
    let inner = block.inner(frame.area());

    frame.render_widget(block, frame.area());

    let puzzle = play.session().puzzle();
    let text = Text::from(vec![
        Line::from(puzzle.title()),
        Line::from(""),
        Line::from(puzzle.scenario()),
    ]);

    let [story_area, history_area, input_area, footer] = Layout::vertical([
        Constraint::Length(5),
        Constraint::Fill(1),
        Constraint::Length(3),
        Constraint::Length(1),
    ])
    .areas(inner);

    frame.render_widget(Paragraph::new(text).wrap(Wrap { trim: true }), story_area);

    let history_block = Block::bordered().title(" History ");
    let history_inner = history_block.inner(history_area);
    let mut lines = Vec::new();
    for turn in play.session().turns() {
        lines.push(Line::from(Span::raw(turn.question())).alignment(Alignment::Right));
        lines.push(Line::from(answer_label(turn.answer())));
    }
    if finished {
        lines.push(Line::from(""));
        lines.push(Line::from("Solution:"));
        lines.push(Line::from(puzzle.solution()));
    } else if play.is_waiting() {
        lines.push(Line::from("Thinking..."));
    }
    let visible_lines = (history_inner.height as usize / 2) * 2;
    let scroll = lines.len().saturating_sub(visible_lines);
    let scroll = u16::try_from(scroll).unwrap_or(u16::MAX);
    frame.render_widget(history_block, history_area);
    frame.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: true })
            .scroll((scroll, 0)),
        history_inner,
    );

    let input_block = Block::bordered().title(" Ask ");
    let input_inner = input_block.inner(input_area);
    frame.render_widget(input_block, input_area);
    frame.render_widget(
        Paragraph::new(Line::from(vec![Span::raw("> "), Span::raw(play.input())])),
        input_inner,
    );

    let footer_text = if finished {
        "Esc back · Ctrl+C quit"
    } else {
        "Enter ask · Ctrl+G give up · Esc back · Ctrl+C quit"
    };
    frame.render_widget(
        Paragraph::new(footer_text).alignment(Alignment::Center),
        footer,
    );

    if !finished {
        let input_width = u16::try_from(UnicodeWidthStr::width(play.input())).unwrap_or(u16::MAX);
        let cursor_x = input_inner.x.saturating_add(2).saturating_add(input_width);
        frame.set_cursor_position((cursor_x, input_inner.y));
    }
}

fn answer_label(answer: Answer) -> &'static str {
    match answer {
        Answer::Yes => "YES",
        Answer::No => "NO",
        Answer::Irrelevant => "IRRELEVANT",
        Answer::Partially => "PARTIALLY",
    }
}

#[cfg(test)]
mod tests {
    use super::render;
    use crate::app::{Action, State, update};
    use crate::ui::Answer;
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
        let _ = update(&mut state, Action::Select);

        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        terminal.draw(|frame| render(frame, &state)).unwrap();
        insta::assert_snapshot!(terminal.backend());
    }

    #[test]
    fn renders_play_with_japanese_input() {
        let mut state = State::new();
        let _ = update(&mut state, Action::Select);
        let _ = update(&mut state, Action::Input('あ'));
        let _ = update(&mut state, Action::Input('い'));

        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        terminal.draw(|frame| render(frame, &state)).unwrap();
        insta::assert_snapshot!(terminal.backend());
        assert!(terminal.backend().cursor_visible());
        assert_eq!(
            terminal.backend().cursor_position(),
            Position { x: 8, y: 20 }
        );
    }

    #[test]
    fn renders_play_with_history() {
        let mut state = State::new();
        let _ = update(&mut state, Action::Select);

        for question in ["Question 1?", "Question 2?"] {
            for c in question.chars() {
                let _ = update(&mut state, Action::Input(c));
            }
            let _ = update(&mut state, Action::SubmitQuestion);
            let _ = update(&mut state, Action::AnswerReceived(Answer::Irrelevant));
        }

        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        terminal.draw(|frame| render(frame, &state)).unwrap();
        insta::assert_snapshot!(terminal.backend());
    }

    #[test]
    fn renders_play_history_scrolls() {
        let mut state = State::new();
        let _ = update(&mut state, Action::Select);

        for i in 1..=8 {
            let question = format!("Question {i}?");
            for c in question.chars() {
                let _ = update(&mut state, Action::Input(c));
            }
            let _ = update(&mut state, Action::SubmitQuestion);
            let _ = update(&mut state, Action::AnswerReceived(Answer::Irrelevant));
        }

        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        terminal.draw(|frame| render(frame, &state)).unwrap();
        insta::assert_snapshot!(terminal.backend());
    }

    #[test]
    fn renders_play_after_give_up() {
        let mut state = State::new();
        let _ = update(&mut state, Action::Select);
        let _ = update(&mut state, Action::Input('a'));
        let _ = update(&mut state, Action::GiveUp);

        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        terminal.draw(|frame| render(frame, &state)).unwrap();
        insta::assert_snapshot!(terminal.backend());
        assert!(!terminal.backend().cursor_visible());
    }

    #[test]
    fn renders_play_while_waiting() {
        let mut state = State::new();
        let _ = update(&mut state, Action::Select);
        let _ = update(&mut state, Action::Input('a'));
        let _ = update(&mut state, Action::SubmitQuestion);

        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        terminal.draw(|frame| render(frame, &state)).unwrap();
        insta::assert_snapshot!(terminal.backend());
    }
}
