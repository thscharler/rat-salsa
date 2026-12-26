//!
//! Error
//!

use std::error::Error;
use std::fmt::{Display, Formatter};

/// Errors.
#[derive(Debug)]
pub enum VimError {
    SearchPattern,
    InvalidCommand,
    InvalidMode,
    Unimplemented,
}

impl Error for VimError {}

impl Display for VimError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl From<regex_cursor::regex_automata::dfa::dense::BuildError> for VimError {
    fn from(_value: regex_cursor::regex_automata::dfa::dense::BuildError) -> Self {
        Self::SearchPattern
    }
}

impl From<regex_cursor::regex_automata::MatchError> for VimError {
    fn from(_value: regex_cursor::regex_automata::MatchError) -> Self {
        Self::SearchPattern
    }
}

impl From<regex_cursor::regex_automata::hybrid::BuildError> for VimError {
    fn from(_value: regex_cursor::regex_automata::hybrid::BuildError) -> Self {
        Self::SearchPattern
    }
}
