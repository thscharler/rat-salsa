use crate::core::core_op;
use crate::text_input::TextInputState;
use crate::{TextError, TextPosition, TextRange, upos_type};
use std::cmp::min;
use std::ops::Range;

/// Insert a char at the current position.
#[inline]
pub fn insert_char(state: &mut TextInputState, c: char) -> bool {
    if state.has_selection() {
        state
            .value
            .remove_str_range(state.value.selection())
            .expect("valid_selection");
    }
    state
        .value
        .insert_char(state.value.cursor(), c)
        .expect("valid_cursor");
    state.scroll_cursor_to_visible();
    true
}

/// Insert a str at the current position.
#[inline]
pub fn insert_str(state: &mut TextInputState, t: &str) -> bool {
    let mut r = false;
    if state.has_selection() {
        r = state
            .value
            .remove_str_range(state.value.selection())
            .expect("valid_selection");
    }
    r = r | state
        .value
        .insert_str(state.value.cursor(), t)
        .expect("valid_cursor");
    state.scroll_cursor_to_visible();
    r
}

/// Deletes the given range.
#[inline]
pub fn delete_range(
    state: &mut TextInputState,
    range: Range<upos_type>,
) -> Result<bool, TextError> {
    let r = state
        .value
        .remove_str_range(TextRange::new((range.start, 0), (range.end, 0)))?;
    state.scroll_cursor_to_visible();
    Ok(r)
}

/// Delete the char after the cursor.
#[inline]
pub fn delete_next_char(state: &mut TextInputState) -> bool {
    if state.has_selection() {
        self::delete_range(state, state.selection()).expect("valid_range")
    } else {
        let pos = state.value.cursor();
        let r = core_op::remove_next_char(&mut state.value, pos).expect("valid_cursor");
        state.scroll_cursor_to_visible();
        r
    }
}

/// Delete the char before the cursor.
#[inline]
pub fn delete_prev_char(state: &mut TextInputState) -> bool {
    if state.value.has_selection() {
        self::delete_range(state, state.selection()).expect("valid_range")
    } else {
        let pos = state.value.cursor();
        let r = core_op::remove_prev_char(&mut state.value, pos).expect("valid_cursor");
        state.scroll_cursor_to_visible();
        r
    }
}

/// Deletes the next word.
#[inline]
pub fn delete_next_word(state: &mut TextInputState) -> bool {
    if state.has_selection() {
        self::delete_range(state, state.selection()).expect("valid_selection")
    } else {
        let cursor = state.cursor();

        let start = core_op::next_word_start(&state.value, TextPosition::new(cursor, 0))
            .expect("valid_cursor");
        if start.x != cursor {
            self::delete_range(state, cursor..start.x).expect("valid_range")
        } else {
            let end = core_op::next_word_end(&state.value, TextPosition::new(cursor, 0))
                .expect("valid_cursor");
            self::delete_range(state, cursor..end.x).expect("valid_range")
        }
    }
}

/// Deletes the given range.
#[inline]
pub fn delete_prev_word(state: &mut TextInputState) -> bool {
    if state.has_selection() {
        self::delete_range(state, state.selection()).expect("valid_selection")
    } else {
        let cursor = state.cursor();

        let end = core_op::prev_word_end(&state.value, TextPosition::new(cursor, 0))
            .expect("valid_cursor");
        if end.x != cursor {
            self::delete_range(state, end.x..cursor).expect("valid_range")
        } else {
            let start = core_op::prev_word_start(&state.value, TextPosition::new(cursor, 0))
                .expect("valid_cursor");
            self::delete_range(state, start.x..cursor).expect("valid_range")
        }
    }
}

/// Move to the next char.
#[inline]
pub fn move_right(state: &mut TextInputState, extend_selection: bool) -> bool {
    let cursor = state.cursor();
    if !extend_selection && state.has_selection() {
        state.set_cursor(cursor, false)
    } else {
        state.set_cursor(min(cursor + 1, state.len()), extend_selection)
    }
}

/// Move to the previous char.
#[inline]
pub fn move_left(state: &mut TextInputState, extend_selection: bool) -> bool {
    let cursor = state.cursor();
    if !extend_selection && state.has_selection() {
        state.set_cursor(cursor, false)
    } else {
        state.set_cursor(cursor.saturating_sub(1), extend_selection)
    }
}

/// Start of line
#[inline]
pub fn move_to_line_start(state: &mut TextInputState, extend_selection: bool) -> bool {
    state.set_cursor(0, extend_selection)
}

/// End of line
#[inline]
pub fn move_to_line_end(state: &mut TextInputState, extend_selection: bool) -> bool {
    state.set_cursor(state.len(), extend_selection)
}

#[inline]
pub fn move_to_next_word(state: &mut TextInputState, extend_selection: bool) -> bool {
    let cursor = state.cursor();
    let end =
        core_op::next_word_end(&state.value, TextPosition::new(cursor, 0)).expect("valid_cursor");
    state.set_cursor(end.x, extend_selection)
}

#[inline]
pub fn move_to_prev_word(state: &mut TextInputState, extend_selection: bool) -> bool {
    let cursor = state.cursor();
    let start =
        core_op::prev_word_start(&state.value, TextPosition::new(cursor, 0)).expect("valid_cursor");
    state.set_cursor(start.x, extend_selection)
}

/// Clears the content if the overwrite flag is set.
///
/// The overwrite flag is set when the widget gains focus
/// if the `on_focus_gained` mode is set to `Overwrite`.
///
/// __Note__
///
/// This works if you are using [Focus][rat-focus::Focus].
///
#[inline]
pub fn overwrite_text(state: &mut TextInputState) -> bool {
    if state.overwrite.get() {
        state.set_overwrite(false);
        self::delete_range(state, 0..state.len()).expect("valid_range");
        true
    } else {
        false
    }
}

/// Copy to internal buffer
#[inline]
pub fn copy_to_clip(state: &mut TextInputState) -> bool {
    let Some(clip) = state.value.clipboard() else {
        return false;
    };
    if state.passwd {
        return false;
    }

    let selected = state.selected_text();
    if !selected.is_empty() {
        _ = clip.set_string(selected);
    }
    false
}

/// Cut to internal buffer
#[inline]
pub fn cut_to_clip(state: &mut TextInputState) -> bool {
    let Some(clip) = state.value.clipboard() else {
        return false;
    };
    if state.passwd {
        return false;
    }

    let selected = state.selected_text();
    if !selected.is_empty() {
        match clip.set_string(selected) {
            Ok(_) => self::delete_range(state, state.selection()).expect("valid_range"),
            Err(_) => false,
        }
    } else {
        false
    }
}

/// Paste from internal buffer.
#[inline]
pub fn paste_from_clip(state: &mut TextInputState) -> bool {
    let Some(clip) = state.value.clipboard() else {
        return false;
    };

    if let Ok(text) = clip.get_string() {
        if !text.is_empty() {
            self::insert_str(state, &text)
        } else {
            false
        }
    } else {
        false
    }
}
