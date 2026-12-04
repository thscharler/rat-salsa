//!
//! Some utility functions that pop up all the time.
//!

use crate::Outcome;
use ratatui_core::layout::{Position, Rect};
use ratatui_crossterm::crossterm::event::{Event, MouseEvent, MouseEventKind};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

/// Click states for double click.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Clicks {
    #[default]
    None,
    Down1(usize),
    Up1(usize),
    Down2(usize),
}

mod mouse_flags;
mod mouse_flags_n;

pub use mouse_flags::MouseFlags;
pub use mouse_flags_n::MouseFlagsN;

/// Which of the given rects is at the position.
pub fn item_at(areas: &[Rect], x_pos: u16, y_pos: u16) -> Option<usize> {
    for (i, r) in areas.iter().enumerate() {
        if y_pos >= r.top() && y_pos < r.bottom() && x_pos >= r.left() && x_pos < r.right() {
            return Some(i);
        }
    }
    None
}

/// Which row of the given area contains the position.
/// This uses only the vertical components of the given areas.
///
/// You might want to limit calling this functions when the full
/// position is inside your target rect.
pub fn row_at(areas: &[Rect], y_pos: u16) -> Option<usize> {
    for (i, r) in areas.iter().enumerate() {
        if y_pos >= r.top() && y_pos < r.bottom() {
            return Some(i);
        }
    }
    None
}

/// Column at given position.
/// This uses only the horizontal components of the given areas.
///
/// You might want to limit calling this functions when the full
/// position is inside your target rect.
pub fn column_at(areas: &[Rect], x_pos: u16) -> Option<usize> {
    for (i, r) in areas.iter().enumerate() {
        if x_pos >= r.left() && x_pos < r.right() {
            return Some(i);
        }
    }
    None
}

/// Find a row position when dragging with the mouse. This uses positions
/// outside the given areas to estimate an invisible row that could be meant
/// by the mouse position. It uses the heuristic `1 row == 1 item` for simplicity’s
/// sake.
///
/// Rows outside the bounds are returned as Err(isize), rows inside as Ok(usize).
pub fn row_at_drag(encompassing: Rect, areas: &[Rect], y_pos: u16) -> Result<usize, isize> {
    if let Some(row) = row_at(areas, y_pos) {
        return Ok(row);
    }

    // assume row-height=1 for outside the box.
    #[allow(clippy::collapsible_else_if)]
    if y_pos < encompassing.top() {
        Err(y_pos as isize - encompassing.top() as isize)
    } else {
        if let Some(last) = areas.last() {
            Err(y_pos as isize - last.bottom() as isize + 1)
        } else {
            Err(y_pos as isize - encompassing.top() as isize)
        }
    }
}

/// Find a column position when dragging with the mouse. This uses positions
/// outside the given areas to estimate an invisible column that could be meant
/// by the mouse position. It uses the heuristic `1 column == 1 item` for simplicity’s
/// sake.
///
/// Columns outside the bounds are returned as Err(isize), rows inside as Ok(usize).
pub fn column_at_drag(encompassing: Rect, areas: &[Rect], x_pos: u16) -> Result<usize, isize> {
    if let Some(column) = column_at(areas, x_pos) {
        return Ok(column);
    }

    // change by 1 column if outside the box
    #[allow(clippy::collapsible_else_if)]
    if x_pos < encompassing.left() {
        Err(x_pos as isize - encompassing.left() as isize)
    } else {
        if let Some(last) = areas.last() {
            Err(x_pos as isize - last.right() as isize + 1)
        } else {
            Err(x_pos as isize - encompassing.left() as isize)
        }
    }
}

/// This function consumes all mouse-events in the given area,
/// except Drag events.
///
/// This should catch all events when using a popup area.
pub fn mouse_trap(event: &Event, area: Rect) -> Outcome {
    match event {
        Event::Mouse(MouseEvent {
            kind:
                MouseEventKind::ScrollLeft
                | MouseEventKind::ScrollRight
                | MouseEventKind::ScrollUp
                | MouseEventKind::ScrollDown
                | MouseEventKind::Down(_)
                | MouseEventKind::Up(_)
                | MouseEventKind::Moved,
            column,
            row,
            ..
        }) if area.contains(Position::new(*column, *row)) => Outcome::Unchanged,
        _ => Outcome::Continue,
    }
}

static DOUBLE_CLICK: AtomicU32 = AtomicU32::new(250);

/// Sets the global double click time-out between consecutive clicks.
/// In milliseconds.
///
/// Default is 250ms.
pub fn set_double_click_timeout(timeout: u32) {
    DOUBLE_CLICK.store(timeout, Ordering::Release);
}

/// The global double click time-out between consecutive clicks.
/// In milliseconds.
///
/// Default is 250ms.
pub fn double_click_timeout() -> u32 {
    DOUBLE_CLICK.load(Ordering::Acquire)
}

static ENHANCED_KEYS: AtomicBool = AtomicBool::new(false);

/// Are enhanced keys available?
/// Only if true `Release` and `Repeat` keys are available.
///
/// This flag is set during startup of the application when
/// configuring the terminal.
pub fn have_keyboard_enhancement() -> bool {
    ENHANCED_KEYS.load(Ordering::Acquire)
}

/// Set the flag for enhanced keys.
///
/// For windows + crossterm this can always be set to true.
///
/// For unix this needs to activate the enhancements with PushKeyboardEnhancementFlags,
/// and it still needs to query supports_keyboard_enhancement().
/// If you enable REPORT_ALL_KEYS_AS_ESCAPE_CODES you need REPORT_ALTERNATE_KEYS to,
/// otherwise shift+key will not return something useful.
///
pub fn set_have_keyboard_enhancement(have: bool) {
    ENHANCED_KEYS.store(have, Ordering::Release);
}
