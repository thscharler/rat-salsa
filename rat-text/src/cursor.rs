use std::sync::atomic::{AtomicU64, Ordering};

/// Should text widgets render a cursor or use the terminal cursor.
///
/// Default is TerminalCursor. That means you have to query
/// the text-widget for a [ScreenCursor][rat_cursor::HasScreenCursor] and
/// set it to ratutui's [Frame][ratatui_core::terminal::Frame].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorType {
    TerminalCursor,
    RenderedCursor,
}

impl TryFrom<u64> for CursorType {
    type Error = ();

    fn try_from(value: u64) -> Result<Self, Self::Error> {
        Ok(match value {
            0 => CursorType::TerminalCursor,
            1 => CursorType::RenderedCursor,
            _ => return Err(()),
        })
    }
}

#[cfg(feature = "rendered_cursor")]
static CURSOR_TYPE: AtomicU64 = AtomicU64::new(CursorType::RenderedCursor as u64);
#[cfg(not(feature = "rendered_cursor"))]
static CURSOR_TYPE: AtomicU64 = AtomicU64::new(CursorType::TerminalCursor as u64);

/// Should text widgets render a cursor or use the terminal cursor.
///
/// __Note__
///
/// Global setting.
pub fn set_cursor_type(c: CursorType) {
    CURSOR_TYPE.store(c as u64, Ordering::Release);
}

/// Should text widgets render a cursor or use the terminal cursor.
///
/// __Note__
///
/// Global setting.
pub fn cursor_type() -> CursorType {
    let cursor_type = CURSOR_TYPE.load(Ordering::Acquire);
    cursor_type.try_into().expect("cursor-type")
}
