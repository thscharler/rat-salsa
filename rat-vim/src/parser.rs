use crate::vim_data::Vim;

mod common;
mod core;
mod normal;
mod visual;

pub(crate) mod ctrl;
pub(crate) use normal::parse_normal;
pub(crate) use visual::parse_visual;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Completeness {
    Preliminary,
    Completed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[must_use]
pub enum ParseResult<T> {
    Incomplete,
    Invalid,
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
