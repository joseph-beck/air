use std::{
  error::Error,
  fmt::{Display, Formatter},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParserError {
  EndOfInput,
  FailedToMatchChar(String, String),
  FailedToMatchChoice,
  FailedToMatchSequence,
  FailedToMatchNot,
  RuleNotFound(String),
}

impl Display for ParserError {
  fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
    match self {
      ParserError::EndOfInput => write!(f, "Unexpected end of input"),
      ParserError::FailedToMatchChar(expected, found) => write!(
        f,
        "Failed to match character, expected '{}', found '{}'",
        expected, found
      ),
      ParserError::FailedToMatchChoice => write!(f, "Failed to match any choice"),
      ParserError::FailedToMatchSequence => write!(f, "Failed to match sequence"),
      ParserError::FailedToMatchNot => write!(f, "Failed to match not"),
      ParserError::RuleNotFound(rule_name) => write!(f, "Rule not found: {}", rule_name),
    }
  }
}

impl Error for ParserError {}
