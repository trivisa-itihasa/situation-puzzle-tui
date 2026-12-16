//! Game sessions: recording turns and tracking how the game ended.

use crate::domain::puzzle::Puzzle;

/// The four answers the LLM may give to a question.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// The answer is yes.
    Yes,
    /// The answer is no.
    No,
    /// The question does not affect the solution.
    Irrelevant,
    /// The question is partly correct.
    Partially,
}

/// One question and the answer it received.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Turn {
    question: String,
    answer: Answer,
}

impl Turn {
    /// The question as recorded, with surrounding whitespace removed.
    pub fn question(&self) -> &str {
        &self.question
    }
    /// The answer the LLM gave.
    pub fn answer(&self) -> Answer {
        self.answer
    }
}

/// How far the game has progressed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameStatus {
    /// The player can still ask questions.
    Playing,
    /// The player solved the puzzle.
    Solved,
    /// The player gave up; the solution may be revealed.
    GaveUp,
}

/// The LLM's judgment of the player's final answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// The final answer explains the solution.
    Correct,
    /// The final answer is on the right track but incomplete.
    Close,
    /// The final answer is wrong.
    Incorrect,
}

/// One puzzle and the turns recorded while playing it.
#[derive(Debug)]
pub struct GameSession {
    puzzle: Puzzle,
    turns: Vec<Turn>,
    status: GameStatus,
}

impl GameSession {
    /// Starts a new game with [`Puzzle`]. No turns are recorded yet.
    pub fn new(puzzle: Puzzle) -> Self {
        Self {
            puzzle,
            turns: Vec::new(),
            status: GameStatus::Playing,
        }
    }

    /// Records a question and the answer it received.
    ///
    /// # Errors
    ///
    /// Returns [`GameError::AlreadyFinished`] when the game is already over.
    /// Returns [`GameError::EmptyQuestion`] when the question is blank.
    pub fn record_turn(
        &mut self,
        question: impl Into<String>,
        answer: Answer,
    ) -> Result<(), GameError> {
        if self.status != GameStatus::Playing {
            return Err(GameError::AlreadyFinished);
        }

        let question: String = question.into();
        let trimmed = question.trim();
        if trimmed.is_empty() {
            return Err(GameError::EmptyQuestion);
        }

        self.turns.push(Turn {
            question: trimmed.to_owned(),
            answer,
        });
        Ok(())
    }

    /// Ends the game as given up.
    ///
    /// # Errors
    ///
    /// Returns [`GameError::AlreadyFinished`] if the game is already over.
    pub fn give_up(&mut self) -> Result<(), GameError> {
        if self.status != GameStatus::Playing {
            return Err(GameError::AlreadyFinished);
        }
        self.status = GameStatus::GaveUp;
        Ok(())
    }

    /// A `Correct` verdict ends the game as solved. `Close` and `Incorrect`
    /// leave the game playing so the player can try again.
    ///
    /// # Errors
    ///
    /// Returns [`GameError::AlreadyFinished`] when the game is already over.
    pub fn submit_verdict(&mut self, verdict: Verdict) -> Result<(), GameError> {
        if self.status != GameStatus::Playing {
            return Err(GameError::AlreadyFinished);
        }

        match verdict {
            Verdict::Correct => self.status = GameStatus::Solved,
            Verdict::Close | Verdict::Incorrect => {}
        }
        Ok(())
    }

    /// The puzzle being played.
    pub fn puzzle(&self) -> &Puzzle {
        &self.puzzle
    }

    /// The turns recorded so far, oldest first.
    pub fn turns(&self) -> &[Turn] {
        &self.turns
    }

    /// The current status of the game.
    pub fn status(&self) -> GameStatus {
        self.status
    }
}

/// Reasons a game session rejects an action.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum GameError {
    /// The question is empty or only whitespace.
    #[error("question must not be blank")]
    EmptyQuestion,
    /// The game is already solved or given up.
    #[error("the game is already finished")]
    AlreadyFinished,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::puzzle::{Language, PuzzleId, Source};

    fn valid_puzzle() -> Puzzle {
        Puzzle::new(
            PuzzleId::parse("550e8400-e29b-41d4-a716-446655440000").expect("fixed test id"),
            "The Glass of Water".to_owned(),
            "A man asks for water. The bartender points a gun at him.".to_owned(),
            "He had hiccups".to_owned(),
            vec![],
            Language::English,
            Source::Manual,
        )
        .expect("valid puzzle")
    }

    fn new_session() -> GameSession {
        GameSession::new(valid_puzzle())
    }

    #[test]
    fn new_session_starts_playing_without_turns() {
        let session = new_session();
        assert_eq!(session.status(), GameStatus::Playing);
        assert!(session.turns().is_empty(), "no turns yet");
        assert_eq!(session.puzzle(), &valid_puzzle());
    }

    #[test]
    fn records_question_and_answer() {
        let mut session = new_session();
        session
            .record_turn("Was the man thirsty?", Answer::No)
            .expect("valid turn");
        assert_eq!(session.turns().len(), 1);
        assert_eq!(session.turns()[0].question(), "Was the man thirsty?");
        assert_eq!(session.turns()[0].answer(), Answer::No);
    }

    #[test]
    fn trims_question_before_recording() {
        let mut session = new_session();
        session
            .record_turn("   Was the man thirsty?  ", Answer::No)
            .expect("valid turn");
        assert_eq!(session.turns()[0].question(), "Was the man thirsty?");
    }

    #[test]
    fn keeps_turns_in_order() {
        let mut session = new_session();
        session
            .record_turn("Was the man thirsty?", Answer::No)
            .expect("valid turn");
        session
            .record_turn("Did the bartender want to help him?", Answer::Yes)
            .expect("valid turn");
        session
            .record_turn("Is the bar's location relevant?", Answer::Irrelevant)
            .expect("valid turn");
        let questions: Vec<&str> = session.turns().iter().map(Turn::question).collect();
        assert_eq!(
            questions,
            [
                "Was the man thirsty?",
                "Did the bartender want to help him?",
                "Is the bar's location relevant?"
            ]
        );
    }

    #[test]
    fn rejects_blank_question() {
        let mut session = new_session();
        assert_eq!(
            session.record_turn("", Answer::Irrelevant),
            Err(GameError::EmptyQuestion)
        );
        assert!(session.turns().is_empty(), "no turns yet");
    }

    #[test]
    fn rejects_whitespace_only_question() {
        let mut session = new_session();

        // trim() treats both ASCII and full-width spaces as whitespace.
        for question in ["   ", "\u{3000}"] {
            assert_eq!(
                session.record_turn(question, Answer::Yes),
                Err(GameError::EmptyQuestion),
                "{question:?} should be rejected"
            );
        }

        assert!(session.turns().is_empty(), "no turns yet");
    }

    #[test]
    fn give_up_ends_the_session() {
        let mut session = new_session();
        session.give_up().expect("first give up");
        assert_eq!(session.status(), GameStatus::GaveUp);
    }

    #[test]
    fn rejects_question_after_give_up() {
        let mut session = new_session();
        session.give_up().expect("first give up");
        assert_eq!(
            session.record_turn("Was the man thirsty?", Answer::Yes),
            Err(GameError::AlreadyFinished)
        );
        assert!(session.turns().is_empty(), "no turns yet");
    }

    #[test]
    fn rejects_second_give_up() {
        let mut session = new_session();
        session.give_up().expect("first give up");
        assert_eq!(session.give_up(), Err(GameError::AlreadyFinished));
        assert_eq!(session.status(), GameStatus::GaveUp);
    }

    #[test]
    fn give_up_keeps_recorded_turns() {
        let mut session = new_session();
        session
            .record_turn("Was the man thirsty?", Answer::No)
            .expect("valid turn");

        session.give_up().expect("first give up");

        assert_eq!(session.status(), GameStatus::GaveUp);
        assert_eq!(session.turns().len(), 1, "give_up must not clear turns");
    }

    #[test]
    fn correct_verdict_solves_the_session() {
        let mut session = new_session();
        session
            .submit_verdict(Verdict::Correct)
            .expect("valid verdict");
        assert_eq!(session.status(), GameStatus::Solved);
    }

    #[test]
    fn close_verdict_keeps_playing() {
        let mut session = new_session();
        session
            .submit_verdict(Verdict::Close)
            .expect("valid verdict");
        assert_eq!(session.status(), GameStatus::Playing);
        assert_eq!(
            session.record_turn("Was the man thirsty?", Answer::No),
            Ok(())
        );
    }

    #[test]
    fn incorrect_verdict_keeps_playing() {
        let mut session = new_session();
        session
            .submit_verdict(Verdict::Incorrect)
            .expect("valid verdict");
        assert_eq!(session.status(), GameStatus::Playing);
    }

    #[test]
    fn incorrect_then_correct_solves() {
        let mut session = new_session();
        session
            .submit_verdict(Verdict::Incorrect)
            .expect("valid verdict");
        session
            .submit_verdict(Verdict::Correct)
            .expect("valid verdict");
        assert_eq!(session.status(), GameStatus::Solved);
    }

    #[test]
    fn rejects_question_after_solved() {
        let mut session = new_session();
        session
            .submit_verdict(Verdict::Correct)
            .expect("valid verdict");
        assert_eq!(
            session.record_turn("Was the man thirsty?", Answer::Yes),
            Err(GameError::AlreadyFinished)
        );
    }

    #[test]
    fn rejects_give_up_after_solved() {
        let mut session = new_session();
        session
            .submit_verdict(Verdict::Correct)
            .expect("valid verdict");
        assert_eq!(session.give_up(), Err(GameError::AlreadyFinished));
    }

    #[test]
    fn rejects_verdict_after_give_up() {
        let mut session = new_session();
        session.give_up().expect("first give up");
        assert_eq!(
            session.submit_verdict(Verdict::Correct),
            Err(GameError::AlreadyFinished)
        );
    }

    #[test]
    fn rejects_second_verdict_after_solved() {
        let mut session = new_session();
        session
            .submit_verdict(Verdict::Correct)
            .expect("first verdict");
        assert_eq!(
            session.submit_verdict(Verdict::Correct),
            Err(GameError::AlreadyFinished)
        );
        assert_eq!(session.status(), GameStatus::Solved);
    }

    #[test]
    fn solving_keeps_recorded_turns() {
        let mut session = new_session();
        session
            .record_turn("Was the man thirsty?", Answer::No)
            .expect("valid turn");
        session
            .submit_verdict(Verdict::Correct)
            .expect("valid verdict");
        assert_eq!(session.turns().len(), 1);
        assert_eq!(session.turns()[0].question(), "Was the man thirsty?");
        assert_eq!(session.status(), GameStatus::Solved);
    }
}
