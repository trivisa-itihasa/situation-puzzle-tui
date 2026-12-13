//! Core library for situation-puzzle-tui.

use crossterm::event::{self, Event};

pub mod app;
pub mod domain;
pub mod logging;
pub mod ui;

/// Starts the application.
///
/// # Errors
///
/// Returns an error if the terminal cannot be initialized, or if drawing a
/// frame or reading a terminal event fails.
pub fn run() -> std::io::Result<()> {
    tracing::info!("starting situation-puzzle-tui");
    let mut terminal = ratatui::try_init()?;
    let result = run_loop(&mut terminal);
    ratatui::restore();
    result
}

fn run_loop(terminal: &mut ratatui::DefaultTerminal) -> std::io::Result<()> {
    let mut state = app::State::new();
    loop {
        terminal.draw(|frame| ui::render(frame, &state))?;
        if let Event::Key(key) = event::read()?
            && let Some(action) = app::keymap::to_action(state.screen().kind(), key)
        {
            let _ = app::update(&mut state, action);
        }
        if state.should_quit() {
            break;
        }
    }
    tracing::info!("quitting");
    Ok(())
}
