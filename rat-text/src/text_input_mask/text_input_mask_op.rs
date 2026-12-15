use crate::text_input_mask::{MaskedInputState, mask_op};
use crate::{TextError, upos_type};
use std::cmp::min;
use std::ops::Range;

/// Insert a char at the current position.
#[inline]
pub fn insert_char(state: &mut MaskedInputState, c: char) -> bool {
    state.begin_undo_seq();
    if state.has_selection() {
        let sel = state.selection();
        mask_op::raw_remove_range(state, sel.clone()).expect("valid_selection");
        state.set_cursor(sel.start, false);
    }
    let c0 = mask_op::raw_advance_cursor(state, c);
    let c1 = mask_op::raw_insert_char(state, c);
    state.end_undo_seq();

    state.scroll_cursor_to_visible();
    c0 || c1
}

/// Remove the selected range. The text will be replaced
/// with the default value as defined by the mask.
///
/// Other than remove_range this sets the cursor to
/// the correct position for the section at the start
/// of the range.
#[inline]
pub fn delete_range(
    state: &mut MaskedInputState,
    range: Range<upos_type>,
) -> Result<bool, TextError> {
    state.value.begin_undo_seq();
    let r = mask_op::raw_remove_range(state, range.clone())?;
    if let Some(pos) = state.section_cursor(range.start) {
        state.set_cursor(pos, false);
    }
    state.value.end_undo_seq();

    state.scroll_cursor_to_visible();
    Ok(r)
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
pub fn overwrite_text(state: &mut MaskedInputState) -> bool {
    if state.overwrite.get() {
        state.set_overwrite(false);
        self::delete_range(state, 0..state.len()).expect("valid_range");
        true
    } else {
        false
    }
}

/// Delete the char after the cursor.
#[inline]
pub fn delete_next_char(state: &mut MaskedInputState) -> bool {
    if state.has_selection() {
        self::delete_range(state, state.selection()).expect("valid_selection")
    } else if state.cursor() == state.len() {
        false
    } else {
        mask_op::remove_next(state);
        state.scroll_cursor_to_visible();
        true
    }
}

/// Delete the char before the cursor.
#[inline]
pub fn delete_prev_char(state: &mut MaskedInputState) -> bool {
    if state.has_selection() {
        self::delete_range(state, state.selection()).expect("valid_selection")
    } else if state.cursor() == 0 {
        false
    } else {
        mask_op::remove_prev(state);
        state.scroll_cursor_to_visible();
        true
    }
}

/// Delete the previous section.
#[inline]
pub fn delete_prev_section(state: &mut MaskedInputState) -> bool {
    if state.has_selection() {
        self::delete_range(state, state.selection()).expect("valid_selection")
    } else {
        if let Some(range) = state.prev_section_range(state.cursor()) {
            self::delete_range(state, range).expect("valid_section")
        } else {
            false
        }
    }
}

/// Delete the next section.
#[inline]
pub fn delete_next_section(state: &mut MaskedInputState) -> bool {
    if state.has_selection() {
        self::delete_range(state, state.selection()).expect("valid_selection")
    } else {
        if let Some(range) = state.next_section_range(state.cursor()) {
            self::delete_range(state, range).expect("valid_section")
        } else {
            false
        }
    }
}

/// Move to the next char.
#[inline]
pub fn move_right(state: &mut MaskedInputState, extend_selection: bool) -> bool {
    let cursor = state.cursor();
    if !extend_selection && state.has_selection() {
        state.set_cursor(cursor, false)
    } else {
        state.set_cursor(min(cursor + 1, state.len()), extend_selection)
    }
}

/// Move to the previous char.
#[inline]
pub fn move_left(state: &mut MaskedInputState, extend_selection: bool) -> bool {
    let cursor = state.cursor();
    if !extend_selection && state.has_selection() {
        state.set_cursor(cursor, false)
    } else {
        state.set_cursor(cursor.saturating_sub(1), extend_selection)
    }
}

/// Start of line
#[inline]
pub fn move_to_line_start(state: &mut MaskedInputState, extend_selection: bool) -> bool {
    if let Some(c) = state.section_cursor(state.cursor()) {
        if c != state.cursor() {
            state.set_cursor(c, extend_selection)
        } else {
            state.set_cursor(0, extend_selection)
        }
    } else {
        state.set_cursor(0, extend_selection)
    }
}

/// End of line
#[inline]
pub fn move_to_line_end(state: &mut MaskedInputState, extend_selection: bool) -> bool {
    state.set_cursor(state.len(), extend_selection)
}

/// Move to start of previous section.
#[inline]
pub fn move_to_prev_section(state: &mut MaskedInputState, extend_selection: bool) -> bool {
    if let Some(curr) = state.section_range(state.cursor()) {
        if state.cursor() != curr.start {
            return state.set_cursor(curr.start, extend_selection);
        }
    }
    if let Some(range) = state.prev_section_range(state.cursor()) {
        state.set_cursor(range.start, extend_selection)
    } else {
        false
    }
}

/// Move to end of previous section.
#[inline]
pub fn move_to_next_section(state: &mut MaskedInputState, extend_selection: bool) -> bool {
    if let Some(curr) = state.section_range(state.cursor()) {
        if state.cursor() != curr.end {
            return state.set_cursor(curr.end, extend_selection);
        }
    }
    if let Some(range) = state.next_section_range(state.cursor()) {
        state.set_cursor(range.end, extend_selection)
    } else {
        false
    }
}

/// Select next section.
#[inline]
pub fn select_current_section(state: &mut MaskedInputState) -> bool {
    let selection = state.selection();

    if let Some(next) = state.section_range(selection.start.saturating_sub(1)) {
        if !next.is_empty() {
            state.set_selection(next.start, next.end)
        } else {
            false
        }
    } else {
        false
    }
}

/// Select next section.
#[inline]
pub fn select_next_section(state: &mut MaskedInputState) -> bool {
    let selection = state.selection();

    if let Some(next) = state.next_section_range(selection.start) {
        if !next.is_empty() {
            state.set_selection(next.start, next.end)
        } else {
            false
        }
    } else {
        false
    }
}

/// Select previous section.
#[inline]
pub fn select_prev_section(state: &mut MaskedInputState) -> bool {
    let selection = state.selection();

    if let Some(next) = state.prev_section_range(selection.start.saturating_sub(1)) {
        if !next.is_empty() {
            state.set_selection(next.start, next.end)
        } else {
            false
        }
    } else {
        false
    }
}

/// Copy to internal buffer
#[inline]
pub fn copy_to_clip(state: &mut MaskedInputState) -> bool {
    let Some(clip) = state.value.clipboard() else {
        return false;
    };

    let selected = state.selected_text();
    if !selected.is_empty() {
        _ = clip.set_string(selected);
    }
    false
}

/// Cut to internal buffer
#[inline]
pub fn cut_to_clip(state: &mut MaskedInputState) -> bool {
    let Some(clip) = state.value.clipboard() else {
        return false;
    };

    let selected = state.selected_text();
    if !selected.is_empty() {
        match clip.set_string(selected) {
            Ok(_) => self::delete_range(state, state.selection()).expect("valid_selection"),
            Err(_) => false,
        }
    } else {
        false
    }
}

/// Paste from internal buffer.
#[inline]
pub fn paste_from_clip(state: &mut MaskedInputState) -> bool {
    let Some(clip) = state.value.clipboard() else {
        return false;
    };

    if let Ok(text) = clip.get_string() {
        self::paste_str(state, &text)
    } else {
        false
    }
}

/// Paste from internal buffer.
#[inline]
pub fn paste_str(state: &mut MaskedInputState, txt: &str) -> bool {
    if !txt.is_empty() {
        state.value.begin_undo_seq();
        if state.has_selection() {
            let sel = state.selection();
            mask_op::raw_remove_range(state, state.selection()).expect("valid_selection");
            state.set_cursor(sel.start, false);
        }
        for c in txt.chars() {
            mask_op::raw_advance_cursor(state, c);
            mask_op::raw_insert_char(state, c);
        }
        state.value.end_undo_seq();
        true
    } else {
        false
    }
}
