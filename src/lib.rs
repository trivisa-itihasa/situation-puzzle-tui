//! Core library for situation-puzzle-tui.

use crate::domain::game::Answer;
use crossterm::event::{Event, EventStream};
use futures::StreamExt;
use std::time::Duration;
use tokio::sync::mpsc;

pub mod app;
pub mod domain;
pub mod logging;
pub mod storage;
pub mod ui;

/// Starts the application.
///
/// # Errors
///
/// Returns an error if the terminal cannot be initialized, or if drawing a
/// frame or reading a terminal event fails.
pub async fn run() -> std::io::Result<()> {
    tracing::info!("starting situation-puzzle-tui");
    let mut terminal = ratatui::try_init()?;
    let result = run_loop(&mut terminal).await;
    ratatui::restore();
    result
}

async fn run_loop(terminal: &mut ratatui::DefaultTerminal) -> std::io::Result<()> {
    let mut state = app::State::new();
    let mut events = EventStream::new();
    let (tx, mut rx) = mpsc::channel::<app::Action>(32);
    loop {
        terminal.draw(|frame| ui::render(frame, &state))?;
        let action = tokio::select! {
            event = events.next() => match event {
                Some(Ok(Event::Key(key))) => app::keymap::to_action(state.screen().kind(), key),
                Some(Err(error)) => return Err(error),
                Some(Ok(_)) | None => None,
            },
            received = rx.recv() => received,
        };
        if let Some(action) = action
            && let Some(effect) = app::update(&mut state, action)
        {
            spawn_effect(effect, tx.clone());
        }
        if state.should_quit() {
            break;
        }
    }
    tracing::info!("quitting");
    Ok(())
}

fn spawn_effect(effect: app::Effect, tx: mpsc::Sender<app::Action>) {
    match effect {
        app::Effect::AskQuestion(question) => {
            tokio::spawn(async move {
                let answer = ask_dummy(question, Duration::from_millis(800)).await;
                let _ = tx.send(app::Action::AnswerReceived(answer)).await;
            });
        }
    }
}

async fn ask_dummy(_question: String, delay: Duration) -> Answer {
    tokio::time::sleep(delay).await;
    Answer::Irrelevant
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn dummy_answer_is_irrelevant() {
        let answer = ask_dummy("a".to_owned(), Duration::ZERO).await;
        assert_eq!(answer, Answer::Irrelevant);
    }
}
