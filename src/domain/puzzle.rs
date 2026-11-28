//! Puzzle data and its validation rules.

/// Identifies a puzzle.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PuzzleId(String);

impl PuzzleId {
    /// Creates the identifier of the puzzle.
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    /// The identifier as a string slice, for storage and logging.
    ///
    /// # Examples
    ///
    /// ```
    /// use situation_puzzle_tui::domain::puzzle::PuzzleId;
    ///
    /// let id = PuzzleId::new("glass-of-water");
    /// assert_eq!(id.as_str(), "glass-of-water");
    /// ```
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The language a puzzle is written in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    /// The puzzle is written in English.
    English,
    /// The puzzle is written in Japanese.
    Japanese,
}

impl Language {
    /// The English name of the language, used in LLM prompts.
    ///
    /// Returns `"English"` or `"Japanese"`.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::English => "English",
            Self::Japanese => "Japanese",
        }
    }
}

/// Where a puzzle came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    /// Written by hand in the editor.
    Manual,
    /// Produced by an LLM.
    Generated,
    /// Found on the web. The URL is kept for attribution.
    Web {
        /// The page where the puzzle was found.
        url: String,
    },
}

/// A situation puzzle: the question shown to the player, the hidden truth,
/// and optional hints.
///
/// Construct one with [`Puzzle::new`]; blank text is rejected there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Puzzle {
    id: PuzzleId,
    title: String,
    scenario: String,
    solution: String,
    hints: Vec<String>,
    language: Language,
    source: Source,
}

impl Puzzle {
    fn non_empty(value: impl Into<String>, on_empty: PuzzleError) -> Result<String, PuzzleError> {
        let value = value.into();
        let value = value.trim();
        if value.is_empty() {
            return Err(on_empty);
        }
        Ok(value.to_owned())
    }

    /// Creates a puzzle.
    ///
    /// # Errors
    ///
    /// Returns [`PuzzleError`] when the title, scenario, or solution is blank.
    pub fn new(
        id: PuzzleId,
        title: String,
        scenario: String,
        solution: String,
        hints: Vec<String>,
        language: Language,
        source: Source,
    ) -> Result<Self, PuzzleError> {
        let hints = hints
            .into_iter()
            .filter_map(|hint| {
                let hint = hint.trim();
                (!hint.is_empty()).then(|| hint.to_owned())
            })
            .collect();

        Ok(Self {
            id,
            title: Self::non_empty(title, PuzzleError::EmptyTitle)?,
            scenario: Self::non_empty(scenario, PuzzleError::EmptyScenario)?,
            solution: Self::non_empty(solution, PuzzleError::EmptySolution)?,
            hints,
            language,
            source,
        })
    }

    /// The puzzle's identifier.
    pub fn id(&self) -> &PuzzleId {
        &self.id
    }

    /// The puzzle's title.
    pub fn title(&self) -> &str {
        &self.title
    }

    /// The question shown to the player.
    pub fn scenario(&self) -> &str {
        &self.scenario
    }

    /// The hidden truth the player is trying to explain.
    pub fn solution(&self) -> &str {
        &self.solution
    }

    /// Hints in display order. Blank hints are dropped by [`Puzzle::new`].
    pub fn hints(&self) -> &[String] {
        &self.hints
    }

    /// The language the puzzle is written in.
    pub fn language(&self) -> Language {
        self.language
    }

    /// Where the puzzle came from.
    pub fn source(&self) -> &Source {
        &self.source
    }
}

/// Reasons [`Puzzle::new`] rejects its input.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum PuzzleError {
    /// The title is empty or only whitespace.
    #[error("title must not be blank")]
    EmptyTitle,
    /// The scenario is empty or only whitespace.
    #[error("scenario must not be blank")]
    EmptyScenario,
    /// The solution is empty or only whitespace.
    #[error("solution must not be blank")]
    EmptySolution,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn puzzle_with(title: &str, scenario: &str, solution: &str) -> Result<Puzzle, PuzzleError> {
        Puzzle::new(
            PuzzleId::new("p1"),
            title.to_owned(),
            scenario.to_owned(),
            solution.to_owned(),
            vec![],
            Language::English,
            Source::Manual,
        )
    }

    fn puzzle_with_hints(hints: Vec<String>) -> Result<Puzzle, PuzzleError> {
        Puzzle::new(
            PuzzleId::new("p1"),
            "Title".to_owned(),
            "Scenario".to_owned(),
            "Solution".to_owned(),
            hints,
            Language::English,
            Source::Manual,
        )
    }

    fn valid_puzzle() -> Puzzle {
        puzzle_with(
            "The Glass of Water",
            "A man asks for water. The bartender points a gun at him.",
            "He had hiccups",
        )
        .expect("valid puzzle")
    }

    #[test]
    fn trims_text_fields() {
        let puzzle = puzzle_with("  Title  ", " Scenario ", "  Solution").expect("valid input");
        assert_eq!(puzzle.title(), "Title");
        assert_eq!(puzzle.scenario(), "Scenario");
        assert_eq!(puzzle.solution(), "Solution");
    }

    #[test]
    fn rejects_blank_title() {
        let result = puzzle_with("    ", "Scenario", "Solution");
        assert_eq!(result, Err(PuzzleError::EmptyTitle));
    }

    #[test]
    fn drops_blank_hints_and_keeps_order() {
        let hints = vec![
            " a ".to_owned(),
            String::new(),
            "  ".to_owned(),
            "b".to_owned(),
        ];
        let puzzle = puzzle_with_hints(hints).expect("valid input");

        let hints: Vec<&str> = puzzle.hints().iter().map(String::as_str).collect();
        assert_eq!(hints, ["a", "b"]);
    }

    #[test]
    fn ids_with_same_value_are_equal() {
        assert_eq!(PuzzleId::new("a"), PuzzleId::new("a"));
        assert_ne!(PuzzleId::new("a"), PuzzleId::new("b"));
    }

    #[test]
    fn rejects_blank_scenario() {
        assert_eq!(puzzle_with("T", " ", "S"), Err(PuzzleError::EmptyScenario));
    }

    #[test]
    fn rejects_blank_solution() {
        assert_eq!(puzzle_with("T", "S", " "), Err(PuzzleError::EmptySolution));
    }

    #[test]
    fn accessors_return_metadata() {
        let puzzle = valid_puzzle();
        assert_eq!(puzzle.id(), &PuzzleId::new("p1"));
        assert_eq!(puzzle.language(), Language::English);
        assert_eq!(puzzle.source(), &Source::Manual);
    }

    #[test]
    fn language_names_match_their_variants() {
        assert_eq!(Language::English.as_str(), "English");
        assert_eq!(Language::Japanese.as_str(), "Japanese");
    }

    #[test]
    fn keeps_web_source_url() {
        let source = Source::Web {
            url: "https://example.com/puzzle".to_owned(),
        };
        let puzzle = Puzzle::new(
            PuzzleId::new("p1"),
            "T".to_owned(),
            "S".to_owned(),
            "A".to_owned(),
            vec![],
            Language::Japanese,
            source.clone(),
        )
        .expect("valid input");
        assert_eq!(puzzle.source(), &source);
    }

    #[test]
    fn rejects_full_width_space_title() {
        assert_eq!(
            puzzle_with("\u{3000}", "S", "A"),
            Err(PuzzleError::EmptyTitle)
        );
    }

    #[test]
    fn hints_are_empty_when_none_are_given() {
        assert!(valid_puzzle().hints().is_empty(), "no hints were given");
    }
}
