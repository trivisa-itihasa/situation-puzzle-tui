//! State for the Play screen.

use crate::domain::{
    game::{Answer, GameError, GameSession, GameStatus},
    puzzle::{Language, Puzzle, PuzzleId, Source},
};

#[derive(Debug)]
enum PendingRequest {
    None,
    Question(String),
}

/// Everything the Play screen needs to render and handle keys.
#[derive(Debug)]
pub struct PlayState {
    session: GameSession,
    input: String,
    pending: PendingRequest,
}

impl PlayState {
    /// Starts a new session for `puzzle` with an empty input line.
    pub fn new(puzzle: Puzzle) -> Self {
        Self {
            session: GameSession::new(puzzle),
            input: String::new(),
            pending: PendingRequest::None,
        }
    }

    /// The running game session.
    pub fn session(&self) -> &GameSession {
        &self.session
    }

    /// The input from the player.
    pub fn input(&self) -> &str {
        &self.input
    }

    /// Appends `c` to the input line.
    pub fn push_char(&mut self, c: char) {
        if self.session.status() != GameStatus::Playing {
            return;
        }
        self.input.push(c);
    }

    /// Removes the last character. Does nothing when the input is empty.
    pub fn backspace(&mut self) {
        if self.session.status() != GameStatus::Playing {
            return;
        }
        self.input.pop();
    }

    /// Records the current input as a turn and clears it on success.
    ///
    /// # Errors
    ///
    /// Returns [`GameError::EmptyQuestion`] when the input is blank.
    /// Returns [`GameError::AlreadyFinished`] when the game is already over.
    pub fn submit_question(&mut self, answer: Answer) -> Result<(), GameError> {
        self.session.record_turn(self.input.clone(), answer)?;
        self.input.clear();
        Ok(())
    }

    /// Ends the game as given up.
    ///
    /// # Errors
    ///
    /// Returns [`GameError::AlreadyFinished`] when the game is already over.
    pub fn give_up(&mut self) -> Result<(), GameError> {
        self.session.give_up()?;
        self.input.clear();
        self.pending = PendingRequest::None;
        Ok(())
    }

    /// Whether the session is waiting for an answer.
    pub fn is_waiting(&self) -> bool {
        matches!(self.pending, PendingRequest::Question(_))
    }

    /// Throws question to the LLM.
    pub fn start_question(&mut self) -> Option<String> {
        if (self.session.status() != GameStatus::Playing)
            || matches!(self.pending, PendingRequest::Question(_))
        {
            return None;
        }
        let question = self.input.trim().to_owned();
        if question.is_empty() {
            return None;
        }
        self.pending = PendingRequest::Question(question.clone());
        self.input.clear();
        Some(question)
    }

    /// Records the pending question with its answer.
    /// Does nothing when no question is pending.
    ///
    /// # Errors
    ///
    /// Returns [`GameError::AlreadyFinished`] when the game is already over.
    pub fn record_answer(&mut self, answer: Answer) -> Result<(), GameError> {
        let pending = std::mem::replace(&mut self.pending, PendingRequest::None);
        match pending {
            PendingRequest::None => Ok(()),
            PendingRequest::Question(question) => self.session.record_turn(question, answer),
        }
    }
}

/// A sample puzzle used by the Play screen.
///
/// # Panics
///
/// Panics if a hard-coded sample field is blank.
pub fn sample_puzzle() -> Puzzle {
    let hints = vec![
        "The man was not thirsty.".to_owned(),
        "The bartender didn't try to kill him.".to_owned(),
        "The bartender tried to surprise him.".to_owned(),
    ];
    Puzzle::new(
        PuzzleId::new("p1"),
        "The Glass of Water".to_owned(),
        "A man asks for water. The bartender points a gun at him.".to_owned(),
        "He had hiccups.".to_owned(),
        hints,
        Language::English,
        Source::Manual,
    )
    .expect("sample puzzle fields are non-blank")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::game::{Answer, GameError, GameStatus};

    #[test]
    fn new_play_state_starts_a_playing_session() {
        let play = PlayState::new(sample_puzzle());
        assert_eq!(play.session().status(), GameStatus::Playing);
        assert!(play.session().turns().is_empty(), "no turns yet");
    }

    #[test]
    fn new_play_state_starts_with_an_empty_input() {
        let play = PlayState::new(sample_puzzle());
        assert_eq!(play.input(), "");
    }

    #[test]
    fn push_char_appends_to_input() {
        let mut play = PlayState::new(sample_puzzle());
        play.push_char('a');
        assert_eq!(play.input(), "a");
        play.push_char('b');
        assert_eq!(play.input(), "ab");
    }

    #[test]
    fn backspace_removes_the_last_char() {
        let mut play = PlayState::new(sample_puzzle());
        play.push_char('a');
        play.push_char('b');
        play.backspace();
        assert_eq!(play.input(), "a");
    }

    #[test]
    fn backspace_on_empty_input_does_nothing() {
        let mut play = PlayState::new(sample_puzzle());
        play.backspace();
        assert_eq!(play.input(), "");
    }

    #[test]
    fn push_char_accepts_multibyte_chars() {
        let mut play = PlayState::new(sample_puzzle());
        play.push_char('あ');
        assert_eq!(play.input(), "あ");
    }

    #[test]
    fn submit_question_records_turn_and_clears_input() {
        let mut play = PlayState::new(sample_puzzle());
        for c in "Was the man thirsty?".chars() {
            play.push_char(c);
        }
        play.submit_question(Answer::Irrelevant)
            .expect("non-blank question");
        assert_eq!(play.session().turns().len(), 1);
        assert_eq!(play.session().turns()[0].question(), "Was the man thirsty?");
        assert_eq!(play.session().turns()[0].answer(), Answer::Irrelevant);
        assert_eq!(play.input(), "");
    }

    #[test]
    fn submit_question_rejects_blank_only_question() {
        let mut play = PlayState::new(sample_puzzle());
        for c in " \u{3000}  ".chars() {
            play.push_char(c);
        }
        assert_eq!(
            play.submit_question(Answer::Irrelevant),
            Err(GameError::EmptyQuestion)
        );
        assert!(play.session().turns().is_empty());
        assert_eq!(play.input(), " \u{3000}  ");
    }

    #[test]
    fn give_up_ends_the_session() {
        let mut play = PlayState::new(sample_puzzle());
        play.give_up().expect("first give up");
        assert_eq!(play.session().status(), GameStatus::GaveUp);
    }

    #[test]
    fn rejects_second_give_up() {
        let mut play = PlayState::new(sample_puzzle());
        play.give_up().expect("first give up");
        assert_eq!(play.give_up(), Err(GameError::AlreadyFinished));
    }

    #[test]
    fn give_up_clears_the_input() {
        let mut play = PlayState::new(sample_puzzle());
        play.push_char('a');
        play.give_up().expect("first give up");
        assert!(play.input().is_empty());
    }

    #[test]
    fn ignores_input_after_give_up() {
        let mut play = PlayState::new(sample_puzzle());
        play.give_up().expect("first give up");
        play.push_char('a');
        assert!(play.input().is_empty());
    }

    #[test]
    fn start_question_waits_and_clears_the_input() {
        let mut play = PlayState::new(sample_puzzle());
        play.push_char('a');
        assert_eq!(play.start_question(), Some("a".to_owned()));
        assert!(play.is_waiting());
        assert!(play.input().is_empty());
        assert!(play.session().turns().is_empty());
    }

    #[test]
    fn start_question_rejects_blank_only_question() {
        let mut play = PlayState::new(sample_puzzle());
        play.push_char(' ');
        play.push_char('\u{3000}');
        assert_eq!(play.start_question(), None);
        assert_eq!(play.input(), " \u{3000}");
        assert!(!play.is_waiting());
    }

    #[test]
    fn start_question_is_ignored_while_waiting() {
        let mut play = PlayState::new(sample_puzzle());
        play.push_char('a');
        play.start_question().expect("valid input");
        play.push_char('b');
        assert_eq!(play.start_question(), None);

        play.record_answer(Answer::Yes).expect("pending question");
        assert_eq!(play.session().turns()[0].question(), "a");
    }

    #[test]
    fn record_answer_records_turn_and_stops_waiting() {
        let mut play = PlayState::new(sample_puzzle());
        play.push_char('a');
        play.start_question().expect("valid input");
        play.record_answer(Answer::Irrelevant)
            .expect("valid answer");
        assert_eq!(play.session().turns().len(), 1);
        assert_eq!(play.session().turns()[0].question(), "a");
        assert_eq!(play.session().turns()[0].answer(), Answer::Irrelevant);
        assert!(!play.is_waiting());
    }

    #[test]
    fn record_answer_keeps_input_typed_while_waiting() {
        let mut play = PlayState::new(sample_puzzle());
        play.push_char('a');
        play.start_question().expect("first question");
        play.push_char('b');

        play.record_answer(Answer::Yes).expect("pending question");

        assert_eq!(play.session().turns()[0].question(), "a");
        assert_eq!(play.input(), "b");
    }

    #[test]
    fn record_answer_without_a_pending_question_does_nothing() {
        let mut play = PlayState::new(sample_puzzle());
        play.record_answer(Answer::Irrelevant)
            .expect("valid answer");
        assert!(play.session().turns().is_empty());
    }

    #[test]
    fn give_up_clears_the_pending_question() {
        let mut play = PlayState::new(sample_puzzle());
        play.push_char('a');
        play.start_question().expect("valid input");
        play.give_up().expect("first give up");
        assert!(!play.is_waiting());
        play.record_answer(Answer::Yes)
            .expect("no pending question");
        assert!(play.session().turns().is_empty());
    }
}
