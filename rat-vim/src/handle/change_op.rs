use crate::VI;
use crate::error::VimError;
use crate::handle::motion_op::*;
use crate::handle::query::*;
use crate::vim_data::{BlockCursor, Mark, Motion, PasteOpt, Register, SyncRanges};
use crate::{TextPosition, upos_type};
use rat_widget::textarea::TextAreaState;
use std::cmp::min;
use std::mem;
use std::ops::Range;

/// Re-prepend the last text-insert.
pub fn prepend_line_str(mut mul: u32, state: &mut TextAreaState, vi: &mut VI) -> bool {
    let mut r = false;
    if mul > 0 {
        vi.finds.sync = SyncRanges::FromTextArea;
        vi.matches.sync = SyncRanges::FromTextArea;
    }
    while mul > 0 {
        r |= q_prepend_line_str(&vi.repeat_insert_text, state);
        mul -= 1;
    }
    r
}

/// Re-insert the last text-insert.
pub fn append_line_str(mut mul: u32, state: &mut TextAreaState, vi: &mut VI) -> bool {
    let mut r = false;
    if mul > 0 {
        vi.finds.sync = SyncRanges::FromTextArea;
        vi.matches.sync = SyncRanges::FromTextArea;
    }
    while mul > 0 {
        r |= q_append_line_str(&vi.repeat_insert_text, state);
        mul -= 1;
    }
    r
}

/// Re-append the last text-insert.
pub fn append_str(mut mul: u32, state: &mut TextAreaState, vi: &mut VI) -> bool {
    let mut r = false;
    if mul > 0 {
        vi.finds.sync = SyncRanges::FromTextArea;
        vi.matches.sync = SyncRanges::FromTextArea;
    }
    while mul > 0 {
        r |= q_append_str(&vi.repeat_insert_text, state);
        mul -= 1;
    }
    r
}

/// Re-insert the last text-insert.
pub fn insert_str(mut mul: u32, state: &mut TextAreaState, vi: &mut VI) -> bool {
    let mut r = false;
    if mul > 0 {
        vi.finds.sync = SyncRanges::FromTextArea;
        vi.matches.sync = SyncRanges::FromTextArea;
    }
    while mul > 0 {
        r |= q_insert_str(&vi.repeat_insert_text, state);
        mul -= 1;
    }
    r
}

/// Insert a char.
pub fn insert_char(cc: char, state: &mut TextAreaState, vi: &mut VI) -> bool {
    vi.finds.sync = SyncRanges::FromTextArea;
    vi.matches.sync = SyncRanges::FromTextArea;
    vi.repeat_insert_text.push(cc);
    q_insert(cc, state)
}

/// Replace text with single char.
pub fn replace_text(
    mut mul: u32,
    cc: char,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<bool, VimError> {
    if let Some(range) = change_range(mul, &Motion::Right, state, vi)? {
        q_set_mark(Mark::ChangeStart, state.cursor(), vi);
        q_set_mark(Mark::ChangeEnd, state.cursor(), vi);

        vi.finds.sync = SyncRanges::FromTextArea;
        vi.matches.sync = SyncRanges::FromTextArea;
        state.begin_undo_seq();
        state.delete_range(range);
        while mul > 0 {
            state.insert_char(cc);
            mul -= 1;
        }
        state.end_undo_seq();

        Ok(true)
    } else {
        Ok(false)
    }
}

/// Change text.
pub fn change_text_str(
    mul: u32,
    motion: &Motion,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<bool, VimError> {
    if let Some(range) = change_range(mul, motion, state, vi)? {
        vi.finds.sync = SyncRanges::FromTextArea;
        vi.matches.sync = SyncRanges::FromTextArea;
        state.delete_range(range);
        Ok(true)
    } else {
        Ok(false)
    }
}

/// Range for a change.
fn change_range(
    mul: u32,
    motion: &Motion,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<Option<Range<TextPosition>>, VimError> {
    let start = motion_start_position(motion, state)?;
    let end = match motion {
        Motion::NextWordStart => Some(q_next_word_end(mul, state)),
        Motion::FullLine => Some(q_end_of_line(mul, state)),
        _ => motion_end_position(mul, motion, state, vi)?,
    };
    Ok(start_end_to_range(start, end))
}

/// Delete some text.
pub fn delete_text(
    mul: u32,
    motion: &Motion,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<bool, VimError> {
    if let Some(range) = delete_range(mul, motion, state, vi)? {
        q_set_mark(Mark::ChangeStart, state.cursor(), vi);
        q_set_mark(Mark::ChangeEnd, state.cursor(), vi);

        vi.finds.sync = SyncRanges::FromTextArea;
        vi.matches.sync = SyncRanges::FromTextArea;

        let deleted = state.str_slice(range.clone()).into_owned();

        vi.yank.numbered[0].clear();
        vi.yank.numbered[0].push(deleted.clone());
        vi.yank.numbered[1..=9].rotate_right(1);
        vi.yank.numbered[1].clear();
        vi.yank.numbered[1].push(deleted);

        state.delete_range(range);
        Ok(true)
    } else {
        Ok(false)
    }
}

/// Range for a delete operation.
fn delete_range(
    mul: u32,
    motion: &Motion,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<Option<Range<TextPosition>>, VimError> {
    let start = motion_start_position(motion, state)?;
    let end = match motion {
        Motion::NextWordStart => Some(q_next_word_end(mul, state)),
        _ => motion_end_position(mul, motion, state, vi)?,
    };
    Ok(start_end_to_range(start, end))
}

/// Yank text to some register.
pub fn yank_text(
    mul: u32,
    register: Register,
    motion: &Motion,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<bool, VimError> {
    if matches!(
        register,
        Register::Sink | Register::Match | Register::Insert | Register::File | Register::Cmd
    ) {
        return Ok(false);
    }

    match register {
        Register::Named(r) => {
            let register = (u8::try_from(r).expect("u8") - b'a') as usize;
            if let Some(range) = yank_range(mul, motion, state, vi)? {
                let text = state.str_slice(range).into_owned();
                vi.yank.named[register].clear();
                vi.yank.named[register].push(text);
                Ok(true)
            } else {
                Ok(false)
            }
        }
        Register::Append(r) => {
            let register = (u8::try_from(r).expect("u8") - b'a') as usize;
            if let Some(range) = yank_range(mul, motion, state, vi)? {
                let text = state.str_slice(range).into_owned();
                if vi.yank.named[register].len() > 1 {
                    vi.yank.named[register].clear();
                }
                if vi.yank.named[register].len() == 1 {
                    vi.yank.named[register][0].push_str(&text);
                } else {
                    vi.yank.named[register].push(text);
                }
                Ok(true)
            } else {
                Ok(false)
            }
        }
        Register::Numbered(r) => {
            let register = r as usize;
            if let Some(range) = yank_range(mul, motion, state, vi)? {
                let text = state.str_slice(range).into_owned();
                vi.yank.named[register].clear();
                vi.yank.named[register].push(text);
                Ok(true)
            } else {
                Ok(false)
            }
        }
        Register::Clipboard => {
            if let Some(range) = yank_range(mul, motion, state, vi)? {
                if let Some(clip) = state.clipboard() {
                    let text = state.str_slice(range);
                    _ = clip.set_string(text.as_ref());
                    Ok(true)
                } else {
                    Ok(false)
                }
            } else {
                Ok(false)
            }
        }
        _ => unreachable!(),
    }
}

/// Get the text-range for the motion.
fn yank_range(
    mul: u32,
    motion: &Motion,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<Option<Range<TextPosition>>, VimError> {
    let start = motion_start_position(motion, state)?;
    let end = motion_end_position(mul, motion, state, vi)?;
    Ok(start_end_to_range(start, end))
}

/// Paste from some register.
pub fn paste_text(
    mul: u32,
    register: Register,
    cur: BlockCursor,
    opt: PasteOpt,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<bool, VimError> {
    match register {
        Register::Sink => Ok(false),
        Register::Named(r) | Register::Append(r) => {
            let register = (u8::try_from(r).expect("u8") - b'a') as usize;
            let text = mem::take(&mut vi.yank.named[register]);
            let r = paste(&text, mul, cur, opt, state, vi);
            vi.yank.named[register] = text;
            Ok(r)
        }
        Register::Numbered(r) => {
            let register = r as usize;
            let text = mem::take(&mut vi.yank.named[register]);
            let r = paste(&text, mul, cur, opt, state, vi);
            vi.yank.named[register] = text;
            Ok(r)
        }
        Register::Clipboard => {
            let Some(clip) = state.clipboard() else {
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
            if !vi.repeat_insert_text.is_empty() {
                let text = [vi.repeat_insert_text.clone()];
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
        Register::Cmd => Err(VimError::Unimplemented),
    }
}

/// Paste impl.
fn paste(
    text: &[String],
    mul: u32,
    cur: BlockCursor,
    opt: PasteOpt,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> bool {
    if text.len() > 1 {
        let cursor = state.cursor();
        let len_lines = state.len_lines();

        // TODO: modality switch between caret-cursor and char-cursor.
        let start = if cur == BlockCursor::BeforeChar {
            cursor
        } else {
            let x = min(cursor.x + 1, state.line_width(cursor.y));
            TextPosition::new(x, cursor.y)
        };

        q_set_mark(Mark::ChangeStart, state.cursor(), vi);

        state.begin_undo_seq();
        state.set_cursor(start, false);
        for _ in 0..mul {
            for i in 0..text.len() {
                let y = start.y + i as upos_type;
                if y < len_lines {
                    state.set_cursor((start.x, y), false);
                    state.insert_str(&text[i]);
                }
            }
        }
        if opt != PasteOpt::CursorAtEnd {
            state.set_cursor(start, false);
        }
        state.end_undo_seq();

        q_set_mark(Mark::ChangeEnd, state.cursor(), vi);

        true
    } else if text[0].contains('\n') {
        let nl = text[0].ends_with('\n');

        let start = if cur == BlockCursor::BeforeChar {
            q_start_of_line(state)
        } else {
            q_start_of_next_line(1, state)
        };

        q_set_mark(Mark::ChangeStart, state.cursor(), vi);

        state.begin_undo_seq();
        state.set_cursor(start, false);
        for _ in 0..mul {
            state.insert_str(&text[0]);
            if nl {
                state.insert_newline();
            }
        }
        if opt != PasteOpt::CursorAtEnd {
            state.set_cursor(start, false);
        }
        state.end_undo_seq();

        q_set_mark(Mark::ChangeEnd, state.cursor(), vi);

        true
    } else if !text[0].is_empty() {
        q_set_mark(Mark::ChangeStart, state.cursor(), vi);

        let cursor = state.cursor();
        for _ in 0..mul {
            state.insert_str(&text[0]);
        }
        if opt != PasteOpt::CursorAtEnd {
            state.set_cursor(cursor, false);
        }

        q_set_mark(Mark::ChangeEnd, state.cursor(), vi);

        true
    } else {
        false
    }
}

/// Join two lines.
pub fn join_line(mut mul: u32, state: &mut TextAreaState, vi: &mut VI) -> bool {
    let mut r = false;

    vi.finds.sync = SyncRanges::FromTextArea;
    vi.matches.sync = SyncRanges::FromTextArea;

    q_set_mark(Mark::ChangeStart, state.cursor(), vi);
    q_set_mark(Mark::ChangeEnd, state.cursor(), vi);

    while mul > 0 {
        let range = q_line_break_and_leading_space(state);
        if !range.is_empty() {
            state.set_selection(range.start, range.end);
            r |= state.insert_char(' ');
        }

        mul -= 1;
    }

    r
}

/// Undo change
pub fn undo(mut mul: u32, state: &mut TextAreaState, vi: &mut VI) -> bool {
    let mut r = false;

    vi.finds.sync = SyncRanges::FromTextArea;
    vi.matches.sync = SyncRanges::FromTextArea;

    while mul > 0 {
        if !state.undo() {
            break;
        }

        r = true;
        mul -= 1;
    }

    r
}

/// Redo change.
pub fn redo(mut mul: u32, state: &mut TextAreaState, vi: &mut VI) -> bool {
    let mut r = false;

    vi.finds.sync = SyncRanges::FromTextArea;
    vi.matches.sync = SyncRanges::FromTextArea;

    while mul > 0 {
        if !state.redo() {
            break;
        }

        r = true;
        mul -= 1;
    }

    r
}
