#![doc = include_str!("../readme.md")]
//!
//! A collection of specialized layout functions,
//! and a generic layout store.
//!

mod generic_layout;
mod util;

pub mod layout_dialog;
pub mod layout_edit;
pub mod layout_form;
pub mod layout_grid;
pub mod layout_middle;
pub mod layout_outer;

pub use generic_layout::GenericLayout;
