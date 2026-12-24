//! Puzzle storage using one TOML file per puzzle.
//!
//! Each puzzle is stored as `<id>.toml` in the repository directory.
//! Puzzles read back are validated through `Puzzle::new`, so invalid
//! stored data is reported as an error instead of producing a puzzle.

use crate::domain::puzzle::{Language, Puzzle, PuzzleError, PuzzleId, Source};

#[derive(Debug, PartialEq, serde::Serialize, serde::Deserialize)]
struct PuzzleFile {
    id: String,
    title: String,
    scenario: String,
    solution: String,
    hints: Vec<String>,
    language: String,
    source: SourceFile,
}

impl PuzzleFile {
    fn from_puzzle(puzzle: &Puzzle) -> Self {
        Self {
            id: puzzle.id().as_str().to_owned(),
            title: puzzle.title().to_owned(),
            scenario: puzzle.scenario().to_owned(),
            solution: puzzle.solution().to_owned(),
            hints: puzzle.hints().to_vec(),
            language: language_to_string(puzzle.language()).to_owned(),
            source: source_to_file(puzzle.source()),
        }
    }

    fn to_puzzle(&self) -> Result<Puzzle, StorageError> {
        Ok(Puzzle::new(
            PuzzleId::parse(&self.id)?,
            self.title.to_owned(),
            self.scenario.to_owned(),
            self.solution.to_owned(),
            self.hints.to_owned(),
            parse_language(&self.language)?,
            source_from_file(self.source.clone()),
        )?)
    }
}

fn language_to_string(language: Language) -> &'static str {
    match language {
        Language::English => "english",
        Language::Japanese => "japanese",
    }
}

fn source_to_file(source: &Source) -> SourceFile {
    match source {
        Source::Manual => SourceFile::Manual,
        Source::Generated => SourceFile::Generated,
        Source::Web { url } => SourceFile::Web { url: url.clone() },
    }
}

fn parse_language(value: &str) -> Result<Language, StorageError> {
    match value.trim().to_ascii_lowercase().as_str() {
        "english" => Ok(Language::English),
        "japanese" => Ok(Language::Japanese),
        _ => Err(StorageError::UnknownLanguage(value.to_owned())),
    }
}

fn source_from_file(source_file: SourceFile) -> Source {
    match source_file {
        SourceFile::Manual => Source::Manual,
        SourceFile::Generated => Source::Generated,
        SourceFile::Web { url } => Source::Web { url },
    }
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum SourceFile {
    Manual,
    Generated,
    Web { url: String },
}

/// Errors that can occur while storing puzzles.
#[derive(Debug, thiserror::Error, PartialEq)]
pub enum StorageError {
    /// Stored data failed the domain validation rules.
    #[error("invalid puzzle: {0}")]
    InvalidPuzzle(#[from] PuzzleError),
    /// The stored language name is not recognized.
    #[error("unknown language: {0}")]
    UnknownLanguage(String),
}

/// A store for puzzles, keyed by their [`PuzzleId`].
pub trait PuzzleRepository {
    /// Saves the puzzle, replacing any stored puzzle with the same id.
    ///
    /// # Errors
    ///
    /// Returns ['StorageError'] if the puzzle is cannot be saved.
    fn save(&self, puzzle: &Puzzle) -> Result<(), StorageError>;

    /// Loads the puzzle with the given id.
    ///
    /// Returns `Ok(None)` when no puzzle with that id has been stored.
    ///
    /// # Errors
    ///
    /// Returns [`StorageError`] if a stored puzzle exists but cannot be
    /// read or fails validation.
    fn load(&self, id: &PuzzleId) -> Result<Option<Puzzle>, StorageError>;

    /// Lists all stored puzzles, sorted by puzzle id.
    ///
    /// Returns a blank list when no puzzle has been stored.
    ///
    /// # Errors
    ///
    /// Returns [`StorageError`] if any stored puzzle cannot be read or
    /// fails validation.
    fn list(&self) -> Result<Vec<Puzzle>, StorageError>;

    /// Deletes the puzzle with the given id.
    ///
    /// Deleting an id that has not been stored succeeds.
    ///
    /// # Errors
    ///
    /// Returns [`StorageError`] if the stored puzzle cannot be removed.
    fn delete(&self, id: &PuzzleId) -> Result<(), StorageError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_a_manual_puzzle() {
        let puzzle = Puzzle::new(
            PuzzleId::parse("550e8400-e29b-41d4-a716-446655440000").expect("valid id"),
            "Title".to_owned(),
            "Scenario".to_owned(),
            "Solution".to_owned(),
            vec!["hint".to_owned()],
            Language::English,
            Source::Manual,
        )
        .expect("valid puzzle");
        let restored = PuzzleFile::from_puzzle(&puzzle)
            .to_puzzle()
            .expect("round trip");
        assert_eq!(restored, puzzle);
    }

    #[test]
    fn round_trips_a_web_puzzle() {
        let puzzle = Puzzle::new(
            PuzzleId::parse("550e8400-e29b-41d4-a716-446655440000").expect("valid id"),
            "Title".to_owned(),
            "Scenario".to_owned(),
            "Solution".to_owned(),
            vec!["hint".to_owned()],
            Language::English,
            Source::Web {
                url: "https://example.com/".to_owned(),
            },
        )
        .expect("valid puzzle");
        let restored = PuzzleFile::from_puzzle(&puzzle)
            .to_puzzle()
            .expect("round trip");
        assert_eq!(restored, puzzle);
    }

    #[test]
    fn round_trips_a_japanese_puzzle() {
        let puzzle = Puzzle::new(
            PuzzleId::parse("550e8400-e29b-41d4-a716-446655440000").expect("valid id"),
            "タイトル".to_owned(),
            "シナリオ".to_owned(),
            "解答".to_owned(),
            vec!["ヒント".to_owned()],
            Language::Japanese,
            Source::Manual,
        )
        .expect("valid puzzle");
        let restored = PuzzleFile::from_puzzle(&puzzle)
            .to_puzzle()
            .expect("round trip");
        assert_eq!(restored, puzzle);
    }

    #[test]
    fn to_puzzle_rejects_an_invalid_id() {
        let puzzle_file = PuzzleFile {
            id: "p1".to_owned(),
            title: "Title".to_owned(),
            scenario: "Scenario".to_owned(),
            solution: "Solution".to_owned(),
            hints: vec![],
            language: "english".to_owned(),
            source: SourceFile::Manual,
        };
        assert_eq!(
            puzzle_file.to_puzzle(),
            Err(StorageError::InvalidPuzzle(PuzzleError::InvalidId))
        );
    }

    #[test]
    fn to_puzzle_rejects_an_unknown_language() {
        let puzzle_file = PuzzleFile {
            id: "550e8400-e29b-41d4-a716-446655440000".to_owned(),
            title: "Title".to_owned(),
            scenario: "Scenario".to_owned(),
            solution: "Solution".to_owned(),
            hints: vec![],
            language: "voynichese".to_owned(),
            source: SourceFile::Manual,
        };
        assert_eq!(
            puzzle_file.to_puzzle(),
            Err(StorageError::UnknownLanguage("voynichese".to_owned()))
        );
    }

    #[test]
    fn to_puzzle_rejects_a_blank_title() {
        let puzzle_file = PuzzleFile {
            id: "550e8400-e29b-41d4-a716-446655440000".to_owned(),
            title: String::new(),
            scenario: "Scenario".to_owned(),
            solution: "Solution".to_owned(),
            hints: vec![],
            language: "english".to_owned(),
            source: SourceFile::Manual,
        };
        assert_eq!(
            puzzle_file.to_puzzle(),
            Err(StorageError::InvalidPuzzle(PuzzleError::EmptyTitle))
        );
    }
}
