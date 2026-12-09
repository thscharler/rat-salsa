//!
//! Small helpers.
//!
use chrono::{Datelike, Days, Months, NaiveDate};
use ratatui_core::layout::{Rect, Size};
use ratatui_core::style::Style;
use ratatui_widgets::block::{Block, BlockExt};
use std::mem;

/// Get the padding the block imposes as a Size.
pub(crate) fn block_size(block: &Option<Block<'_>>) -> Size {
    let area = Rect::new(0, 0, 20, 20);
    let inner = block.inner_if_some(area);
    Size {
        width: (inner.left() - area.left()) + (area.right() - inner.right()),
        height: (inner.top() - area.top()) + (area.bottom() - inner.bottom()),
    }
}

/// Returns a new style with fg and bg swapped.
///
/// This is not the same as setting Style::reversed().
/// The latter sends special controls to the terminal,
/// the former just swaps.
pub(crate) fn revert_style(mut style: Style) -> Style {
    if style.fg.is_some() || style.bg.is_some() {
        mem::swap(&mut style.fg, &mut style.bg);
        style
    } else {
        style.black().on_white()
    }
}

pub(crate) fn is_first_day_of_month(date: NaiveDate) -> bool {
    date.day() == 1
}

pub(crate) fn is_last_day_of_month(date: NaiveDate) -> bool {
    date.month() != (date + Days::new(1)).month()
}

pub(crate) fn first_day_of_month(date: NaiveDate) -> NaiveDate {
    date.with_day(1).expect("date")
}

pub(crate) fn last_day_of_month(date: NaiveDate) -> NaiveDate {
    date.with_day(1).expect("date") + Months::new(1) - Days::new(1)
}

pub(crate) fn is_same_month(start: NaiveDate, end: NaiveDate) -> bool {
    start.year() == end.year() && start.month() == end.month()
}

pub(crate) fn is_same_week(start: NaiveDate, end: NaiveDate) -> bool {
    start.iso_week() == end.iso_week()
}
