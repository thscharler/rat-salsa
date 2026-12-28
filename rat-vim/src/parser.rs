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
pub enum ParseResult {
    Incomplete,
    Invalid,
}
