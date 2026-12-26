mod common;
mod core;
mod normal;
mod visual;

pub mod ctrl;
use crate::vim_data::Vim;
pub use normal::parse_normal;
pub use visual::parse_visual;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Completeness {
    Preliminary,
    Completed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[must_use]
pub enum ParseResult<T> {
    Incomplete,
    Continue,
    Break(T, Completeness),
}

impl ParseResult<Vim> {
    #[inline(always)]
    pub(crate) fn or_else(self, other_fn: impl FnOnce() -> ParseResult<Vim>) -> ParseResult<Vim> {
        if self == ParseResult::Continue {
            other_fn()
        } else {
            self
        }
    }
}
