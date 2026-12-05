//! Different selection models for Table.

pub mod cellselection;
pub mod noselection;
pub mod rowselection;
pub mod rowsetselection;

pub use rat_ftable::selection::CellSelection;
pub use rat_ftable::selection::NoSelection;
pub use rat_ftable::selection::RowSelection;
pub use rat_ftable::selection::RowSetSelection;
