//! Puzzle data and its validation rules.

use url::Url;
use uuid::Uuid;

/// Identifies a puzzle.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PuzzleId(String);

impl PuzzleId {
    /// Creates a new identifier with a random UUID.
    pub fn generate() -> Self {
        Self(Uuid::new_v4().to_string())
    }

    /// Parses an identifier from its UUID string form.
    ///
    /// # Errors
    ///
    /// Returns [`PuzzleError::InvalidId`] when value is not a valid UUID string.
    pub fn parse(value: &str) -> Result<Self, PuzzleError> {
        Uuid::parse_str(value)
            .map(|uuid| Self(uuid.to_string()))
            .map_err(|_| PuzzleError::InvalidId)
    }

    /// The identifier as a string slice, for storage and logging.
    ///
    /// # Examples
    ///
    /// ```
    /// use situation_puzzle_tui::domain::puzzle::PuzzleId;
    ///
    /// let id = PuzzleId::parse("550e8400-e29b-41d4-a716-446655440000").expect("valid UUID");
    /// assert_eq!(id.as_str(), "550e8400-e29b-41d4-a716-446655440000");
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

    fn normalize_source(source: Source) -> Result<Source, PuzzleError> {
        match source {
            Source::Web { url } => {
                let parsed = Url::parse(url.trim()).map_err(|_| PuzzleError::InvalidUrl)?;
                match parsed.scheme() {
                    "http" | "https" => Ok(Source::Web {
                        url: parsed.to_string(),
                    }),
                    _ => Err(PuzzleError::InvalidUrl),
                }
            }
            other => Ok(other),
        }
    }

    /// Creates a puzzle.
    ///
    /// # Errors
    ///
    /// Returns [`PuzzleError`] when the title, scenario, or solution is blank,
    /// or [`PuzzleError::InvalidUrl`] when the source URL is not a valid http or https URL.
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
            source: Self::normalize_source(source)?,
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

/// Reasons a new [`PuzzleId`] or [`Puzzle`] is rejected.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum PuzzleError {
    /// The puzzle id is not a valid UUID.
    #[error("id must be a UUID string")]
    InvalidId,
    /// The title is empty or only whitespace.
    #[error("title must not be blank")]
    EmptyTitle,
    /// The scenario is empty or only whitespace.
    #[error("scenario must not be blank")]
    EmptyScenario,
    /// The solution is empty or only whitespace.
    #[error("solution must not be blank")]
    EmptySolution,
    /// The puzzle source is unparsable or not http or https.
    #[error("source URL must be http or https")]
    InvalidUrl,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_id() -> PuzzleId {
        PuzzleId::parse("550e8400-e29b-41d4-a716-446655440000").expect("fixed test id")
    }

    fn puzzle_with(title: &str, scenario: &str, solution: &str) -> Result<Puzzle, PuzzleError> {
        Puzzle::new(
            test_id(),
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
            test_id(),
            "Title".to_owned(),
            "Scenario".to_owned(),
            "Solution".to_owned(),
            hints,
            Language::English,
            Source::Manual,
        )
    }

    fn puzzle_with_source(source: Source) -> Result<Puzzle, PuzzleError> {
        Puzzle::new(
            test_id(),
            "T".to_owned(),
            "S".to_owned(),
            "A".to_owned(),
            vec![],
            Language::English,
            source,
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
        assert_eq!(puzzle.id(), &test_id());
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
            test_id(),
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

    #[test]
    fn generated_ids_are_unique_and_round_trip_through_parse() {
        let id1 = PuzzleId::generate();
        let id2 = PuzzleId::generate();
        assert_ne!(id1, id2);

        let parsed = PuzzleId::parse(id1.as_str()).expect("generated id parses");
        assert_eq!(parsed, id1);
    }

    #[test]
    fn parse_normalizes_uppercase_uuid_to_lowercase() {
        let parsed =
            PuzzleId::parse("550E8400-E29B-41D4-A716-446655440000").expect("uppercase UUID");
        assert_eq!(parsed, test_id());
    }

    #[test]
    fn parse_rejects_non_uuid_text() {
        assert_eq!(PuzzleId::parse(""), Err(PuzzleError::InvalidId));
        assert_eq!(PuzzleId::parse("p1"), Err(PuzzleError::InvalidId));
        assert_eq!(PuzzleId::parse("not-a-uuid"), Err(PuzzleError::InvalidId));
    }

    #[test]
    fn accepts_http_and_https_source_urls() {
        let https = puzzle_with_source(Source::Web {
            url: "https://example.com".to_owned(),
        })
        .expect("valid https url");
        assert_eq!(
            https.source(),
            &Source::Web {
                url: "https://example.com/".to_owned(),
            }
        );

        let http = puzzle_with_source(Source::Web {
            url: "http://example.com".to_owned(),
        })
        .expect("valid http url");
        assert_eq!(
            http.source(),
            &Source::Web {
                url: "http://example.com/".to_owned(),
            }
        );
    }

    #[test]
    fn rejects_ftp_source_urls() {
        assert_eq!(
            puzzle_with_source(Source::Web {
                url: "ftp://example.com/file".to_owned()
            }),
            Err(PuzzleError::InvalidUrl)
        );
    }

    #[test]
    fn rejects_malformed_source_urls() {
        assert_eq!(
            puzzle_with_source(Source::Web { url: String::new() }),
            Err(PuzzleError::InvalidUrl)
        );

        assert_eq!(
            puzzle_with_source(Source::Web {
                url: " ".to_owned()
            }),
            Err(PuzzleError::InvalidUrl)
        );

        assert_eq!(
            puzzle_with_source(Source::Web {
                url: "example.com/path".to_owned()
            }),
            Err(PuzzleError::InvalidUrl)
        );
    }

    #[test]
    fn blank_title_is_reported_before_invalid_url() {
        assert_eq!(
            Puzzle::new(
                test_id(),
                " ".to_owned(),
                "S".to_owned(),
                "A".to_owned(),
                vec![],
                Language::English,
                Source::Web {
                    url: "example.com".to_owned()
                }
            ),
            Err(PuzzleError::EmptyTitle)
        );
    }

    #[test]
    fn generated_source_is_accepted() {
        let puzzle = Puzzle::new(
            test_id(),
            "T".to_owned(),
            "S".to_owned(),
            "A".to_owned(),
            vec![],
            Language::English,
            Source::Generated,
        )
        .expect("generated source is accepted");
        assert_eq!(puzzle.source(), &Source::Generated);
    }
}
