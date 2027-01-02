use crate::VI;
use crate::error::VimError;
use crate::handle::common_op::*;
use crate::handle::core_op::*;
use crate::handle::motion_op::*;
use crate::handle::query::*;
use crate::parser::ctrl;
use crate::vim_data::{Mark, Motion, PasteOpt, PastePos, Register, Synchronize};
use crate::{TextPosition, upos_type};
use rat_widget::textarea::TextAreaState;
use std::mem;

/// Begin a text append on the previous line in insert mode.
pub fn prepend_line(state: &mut TextAreaState, vi: &mut VI) -> bool {
    let mut r = false;
    let c = q_cursor(state);
    r |= q_set_cursor(TextPosition::new(0, c.y), state);
    r |= q_insert_newline(state, vi);
    r |= q_set_cursor(TextPosition::new(0, c.y), state);
    r
}

/// Re-prepend the last text-insert.
pub fn repeat_prepend_line(mut mul: u32, state: &mut TextAreaState, vi: &mut VI) -> bool {
    let mut r = false;
    if mul > 0 {
        vi.finds.sync = Synchronize::FromTextArea;
        vi.matches.sync = Synchronize::FromTextArea;
        vi.marks.sync = Synchronize::FromTextArea;
    }
    let insert = mem::take(&mut vi.insert.insert_text);
    while mul > 0 {
        r |= q_prepend_line_str(&insert, state, vi);
        mul -= 1;
    }
    vi.insert.insert_text = insert;
    r
}

/// Begin a text append in insert mode.
pub fn append(state: &mut TextAreaState, _vi: &mut VI) -> bool {
    q_set_cursor(q_move_right(1, state), state)
}

/// Begin a text append on a new line in insert mode.
pub fn append_line(state: &mut TextAreaState, vi: &mut VI) -> bool {
    let mut r = false;
    let cursor = q_cursor(state);
    let width = q_line_width(cursor.y, state);
    r |= q_set_cursor(TextPosition::new(width, cursor.y), state);
    r |= q_insert_newline(state, vi);
    r
}

/// Re-insert the last text-insert.
pub fn repeat_append_line(mut mul: u32, state: &mut TextAreaState, vi: &mut VI) -> bool {
    let mut r = false;
    if mul > 0 {
        vi.finds.sync = Synchronize::FromTextArea;
        vi.matches.sync = Synchronize::FromTextArea;
        vi.marks.sync = Synchronize::FromTextArea;
    }
    let insert = mem::take(&mut vi.insert.insert_text);
    while mul > 0 {
        r |= q_append_line_str(&insert, state, vi);
        mul -= 1;
    }
    vi.insert.insert_text = insert;
    r
}

/// Re-append the last text-insert.
pub fn repeat_append(mut mul: u32, state: &mut TextAreaState, vi: &mut VI) -> bool {
    let mut r = false;
    if mul > 0 {
        vi.finds.sync = Synchronize::FromTextArea;
        vi.matches.sync = Synchronize::FromTextArea;
        vi.marks.sync = Synchronize::FromTextArea;
    }
    let insert = mem::take(&mut vi.insert.insert_text);
    while mul > 0 {
        r |= q_append_str(&insert, state, vi);
        mul -= 1;
    }
    vi.insert.insert_text = insert;
    r
}

/// Re-insert the last text-insert.
pub fn repeat_insert(mut mul: u32, state: &mut TextAreaState, vi: &mut VI) -> bool {
    let mut r = false;
    if mul > 0 {
        vi.finds.sync = Synchronize::FromTextArea;
        vi.matches.sync = Synchronize::FromTextArea;
        vi.marks.sync = Synchronize::FromTextArea;
    }
    let insert = mem::take(&mut vi.insert.insert_text);
    while mul > 0 {
        r |= q_insert_str(&insert, state, vi);
        mul -= 1;
    }
    vi.insert.insert_text = insert;
    r
}

/// Insert a string.
pub fn insert_str(s: &str, state: &mut TextAreaState, vi: &mut VI) -> bool {
    let mut r = false;
    vi.finds.sync = Synchronize::FromTextArea;
    vi.matches.sync = Synchronize::FromTextArea;
    vi.marks.sync = Synchronize::FromTextArea;

    vi.insert.insert_text.push_str(s);
    r |= q_insert_str(s, state, vi);

    r
}

/// Insert a char.
pub fn insert_char(cc: char, state: &mut TextAreaState, vi: &mut VI) -> bool {
    vi.finds.sync = Synchronize::FromTextArea;
    vi.matches.sync = Synchronize::FromTextArea;
    vi.marks.sync = Synchronize::FromTextArea;

    match cc {
        ctrl::BS => _ = vi.insert.insert_text.pop(),
        cc => vi.insert.insert_text.push(cc),
    };

    q_insert_char(cc, state, vi)
}

/// Replace text with single char.
pub fn replace_text(
    mut mul: u32,
    cc: char,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<bool, VimError> {
    if let Some(range) = motion_as_change(mul, &Motion::Right, state, vi)? {
        q_set_mark(Mark::Change, range, state, vi);

        vi.finds.sync = Synchronize::FromTextArea;
        vi.matches.sync = Synchronize::FromTextArea;
        vi.marks.sync = Synchronize::FromTextArea;

        q_begin_undo(state);
        q_delete_range(range, state, vi);
        while mul > 0 {
            q_insert_char(cc, state, vi);
            mul -= 1;
        }
        q_end_undo(state);

        Ok(true)
    } else {
        Ok(false)
    }
}

/// Change text.
pub fn change_text(
    mul: u32,
    register: Register,
    motion: &Motion,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<bool, VimError> {
    if let Some(range) = motion_as_change(mul, motion, state, vi)? {
        vi.finds.sync = Synchronize::FromTextArea;
        vi.matches.sync = Synchronize::FromTextArea;
        vi.marks.sync = Synchronize::FromTextArea;

        let deleted = q_range_str(range.clone(), state);
        yank_str(&deleted, register, true, state, vi)?;
        q_delete_range(range, state, vi);

        Ok(true)
    } else {
        Ok(false)
    }
}

/// Delete some text.
pub fn delete_text(
    mul: u32,
    register: Register,
    motion: &Motion,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<bool, VimError> {
    if let Some(range) = motion_as_deletion(mul, motion, state, vi)? {
        q_set_mark(Mark::Change, range, state, vi);

        vi.finds.sync = Synchronize::FromTextArea;
        vi.matches.sync = Synchronize::FromTextArea;
        vi.marks.sync = Synchronize::FromTextArea;

        let deleted = q_range_str(range.clone(), state);
        yank_str(&deleted, register, true, state, vi)?;
        q_delete_range(range, state, vi);

        Ok(true)
    } else {
        Ok(false)
    }
}

/// Yank text to some register.
pub fn yank_text(
    mul: u32,
    register: Register,
    motion: &Motion,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<bool, VimError> {
    if let Some(range) = motion_as_yank(mul, motion, state, vi)? {
        let yanked = q_range_str(range, state);
        yank_str(&yanked, register, false, state, vi)?;
    }
    Ok(false)
}

/// Paste from some register.
pub fn paste_text(
    mul: u32,
    register: Register,
    cur: PastePos,
    opt: PasteOpt,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<bool, VimError> {
    match register {
        Register::Default => {
            let text = mem::take(&mut vi.yank.numbered[0]);
            let r = paste(&text, mul, cur, opt, state, vi);
            vi.yank.numbered[0] = text;
            Ok(r)
        }
        Register::Named(r) | Register::Append(r) => {
            let register = (u8::try_from(r).expect("u8") - b'a') as usize;
            let text = mem::take(&mut vi.yank.named[register]);
            let r = paste(&text, mul, cur, opt, state, vi);
            vi.yank.named[register] = text;
            Ok(r)
        }
        Register::Numbered(r) => {
            let register = r as usize;
            let text = mem::take(&mut vi.yank.numbered[register]);
            let r = paste(&text, mul, cur, opt, state, vi);
            vi.yank.numbered[register] = text;
            Ok(r)
        }
        Register::Clipboard => {
            let Some(clip) = q_clipboard(state) else {
                return Ok(false);
            };
            let clip_str = clip.get_string().unwrap_or(String::default());
            let text = [clip_str];
            let r = paste(&text, mul, cur, opt, state, vi);
            Ok(r)
        }
        Register::Match => {
            if let Some(match_str) = &vi.matches.term {
                let text = [match_str.clone()];
                let r = paste(&text, mul, cur, opt, state, vi);
                Ok(r)
            } else {
                Ok(false)
            }
        }
        Register::Insert => {
            if !vi.insert.insert_text.is_empty() {
                let text = [vi.insert.insert_text.clone()];
                let r = paste(&text, mul, cur, opt, state, vi);
                Ok(r)
            } else {
                Ok(false)
            }
        }
        Register::File => {
            if !vi.yank.file.is_empty() {
                let text = [vi.yank.file.clone()];
                let r = paste(&text, mul, cur, opt, state, vi);
                Ok(r)
            } else {
                Ok(false)
            }
        }
        Register::Sink => Ok(false),
        Register::Cmd => Err(VimError::Unimplemented),
    }
}

/// Paste impl.
fn paste(
    text: &[String],
    mul: u32,
    pos: PastePos,
    opt: PasteOpt,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> bool {
    if text.is_empty() {
        false
    } else if text.len() > 1 {
        let cursor = q_cursor(state);
        let len_lines = q_len_lines(state);

        let start = match pos {
            PastePos::BeforeChar => cursor,
            PastePos::AfterChar => q_move_right(1, state),
        };

        q_begin_undo(state);
        q_set_cursor(start, state);
        for _ in 0..mul {
            for i in 0..text.len() {
                let y = start.y + i as upos_type;
                if y < len_lines {
                    q_set_cursor(TextPosition::new(start.x, y), state);
                    q_insert_str(&text[i], state, vi);
                }
            }
        }
        if opt != PasteOpt::CursorAtEnd {
            q_set_cursor(start, state);
        }
        q_end_undo(state);

        q_set_mark(Mark::Change, start..q_cursor(state), state, vi);

        true
    } else if text[0].contains('\n') {
        let nl = text[0].ends_with('\n');

        let start = match pos {
            PastePos::BeforeChar => q_start_of_line(state),
            PastePos::AfterChar => q_start_of_next_line(1, state),
        };

        q_begin_undo(state);
        q_set_cursor(start, state);
        for _ in 0..mul {
            q_insert_str(&text[0], state, vi);
            if nl {
                q_insert_newline(state, vi);
            }
        }
        if opt != PasteOpt::CursorAtEnd {
            q_set_cursor(start, state);
        }
        q_end_undo(state);

        q_set_mark(Mark::Change, start..q_cursor(state), state, vi);

        true
    } else if !text[0].is_empty() {
        let start = q_cursor(state);

        let cursor = q_cursor(state);
        for _ in 0..mul {
            q_insert_str(&text[0], state, vi);
        }
        if opt != PasteOpt::CursorAtEnd {
            q_set_cursor(cursor, state);
        }

        q_set_mark(Mark::Change, start..q_cursor(state), state, vi);

        true
    } else {
        false
    }
}

/// Join two lines.
pub fn join_line(mut mul: u32, state: &mut TextAreaState, vi: &mut VI) -> bool {
    let mut r = false;

    vi.finds.sync = Synchronize::FromTextArea;
    vi.matches.sync = Synchronize::FromTextArea;
    vi.marks.sync = Synchronize::FromTextArea;

    let start = q_cursor(state);

    while mul > 0 {
        let range = q_line_break_and_leading_space(state);
        if !range.is_empty() {
            q_delete_range(range, state, vi);
            r |= q_insert_char(' ', state, vi);
        }

        mul -= 1;
    }

    q_set_mark(Mark::Change, start..q_cursor(state), state, vi);

    r
}

/// Undo change
pub fn undo(mut mul: u32, state: &mut TextAreaState, vi: &mut VI) -> bool {
    let mut r = false;

    vi.finds.sync = Synchronize::FromTextArea;
    vi.matches.sync = Synchronize::FromTextArea;
    vi.marks.sync = Synchronize::FromTextArea;

    while mul > 0 {
        if !state.value.undo() {
            break;
        }

        r = true;
        mul -= 1;
    }

    vi.cmd_text_change = r;
    r
}

/// Redo change.
pub fn redo(mut mul: u32, state: &mut TextAreaState, vi: &mut VI) -> bool {
    let mut r = false;

    vi.finds.sync = Synchronize::FromTextArea;
    vi.matches.sync = Synchronize::FromTextArea;
    vi.marks.sync = Synchronize::FromTextArea;

    while mul > 0 {
        if !state.value.redo() {
            break;
        }
        r = true;
        mul -= 1;
    }

    vi.cmd_text_change = r;
    r
}
