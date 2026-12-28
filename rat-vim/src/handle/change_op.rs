use crate::VI;
use crate::error::VimError;
use crate::handle::core_op::*;
use crate::handle::motion_op::*;
use crate::handle::query::*;
use crate::parser::ctrl;
use crate::vim_data::{Mark, Motion, PasteOpt, PastePos, Register, Synchronize};
use crate::{TextPosition, upos_type};
use rat_widget::textarea::TextAreaState;
use std::mem;

/// Begin a text append on the previous line in insert mode.
pub fn prepend_line(state: &mut TextAreaState, _vi: &mut VI) -> bool {
    let mut r = false;
    let c = q_cursor(state);
    r |= q_set_cursor(TextPosition::new(0, c.y), state);
    r |= q_insert_newline(state);
    r |= q_set_cursor(TextPosition::new(0, c.y), state);
    r
}

/// Re-prepend the last text-insert.
pub fn repeat_prepend_line(mut mul: u32, state: &mut TextAreaState, vi: &mut VI) -> bool {
    let mut r = false;
    if mul > 0 {
        vi.finds.sync = Synchronize::FromTextArea;
        vi.matches.sync = Synchronize::FromTextArea;
    }
    while mul > 0 {
        r |= q_prepend_line_str(&vi.repeat_insert_text, state);
        mul -= 1;
    }
    r
}

/// Begin a text append in insert mode.
pub fn append(state: &mut TextAreaState, _vi: &mut VI) -> bool {
    q_set_cursor(q_move_right(1, state), state)
}

/// Begin a text append on a new line in insert mode.
pub fn append_line(state: &mut TextAreaState, _vi: &mut VI) -> bool {
    let mut r = false;
    let cursor = q_cursor(state);
    let width = q_line_width(cursor.y, state);
    r |= q_set_cursor(TextPosition::new(width, cursor.y), state);
    r |= q_insert_newline(state);
    r
}

/// Re-insert the last text-insert.
pub fn repeat_append_line(mut mul: u32, state: &mut TextAreaState, vi: &mut VI) -> bool {
    let mut r = false;
    if mul > 0 {
        vi.finds.sync = Synchronize::FromTextArea;
        vi.matches.sync = Synchronize::FromTextArea;
    }
    while mul > 0 {
        r |= q_append_line_str(&vi.repeat_insert_text, state);
        mul -= 1;
    }
    r
}

/// Re-append the last text-insert.
pub fn repeat_append(mut mul: u32, state: &mut TextAreaState, vi: &mut VI) -> bool {
    let mut r = false;
    if mul > 0 {
        vi.finds.sync = Synchronize::FromTextArea;
        vi.matches.sync = Synchronize::FromTextArea;
    }
    while mul > 0 {
        r |= q_append_str(&vi.repeat_insert_text, state);
        mul -= 1;
    }
    r
}

/// Re-insert the last text-insert.
pub fn repeat_insert(mut mul: u32, state: &mut TextAreaState, vi: &mut VI) -> bool {
    let mut r = false;
    if mul > 0 {
        vi.finds.sync = Synchronize::FromTextArea;
        vi.matches.sync = Synchronize::FromTextArea;
    }
    while mul > 0 {
        r |= q_insert_str(&vi.repeat_insert_text, state);
        mul -= 1;
    }
    r
}

/// Insert a string.
pub fn insert_str(s: &str, state: &mut TextAreaState, vi: &mut VI) -> bool {
    let mut r = false;
    vi.finds.sync = Synchronize::FromTextArea;
    vi.matches.sync = Synchronize::FromTextArea;

    let s = sanitize_str(s, state, vi);

    vi.repeat_insert_text.push_str(&s);
    r |= q_insert_str(&s, state);

    vi.free_tmp(s);

    r
}

/// Insert a char.
pub fn insert_char(cc: char, state: &mut TextAreaState, vi: &mut VI) -> bool {
    vi.finds.sync = Synchronize::FromTextArea;
    vi.matches.sync = Synchronize::FromTextArea;

    add_to_repeat_text(cc, state, vi);
    q_insert_char(cc, state)
}

fn sanitize_str(s: &str, state: &mut TextAreaState, vi: &mut VI) -> String {
    let mut buf = vi.alloc_tmp();
    for cc in s.chars() {
        match cc {
            '\n' => buf.push_str(&state.newline),
            '\t' => buf.push(cc),
            ctrl::BS => _ = buf.pop(),
            ctrl::DEL => { /* ignore */ }
            _ => buf.push(cc),
        }
    }
    buf
}

fn add_to_repeat_text(cc: char, state: &mut TextAreaState, vi: &mut VI) {
    match cc {
        '\n' => vi.repeat_insert_text.push_str(&state.newline),
        '\t' => {
            if state.expand_tabs {
                if state.tab_width > 0 {
                    let cursor = q_cursor(state);
                    let n = state.tab_width - (cursor.x % state.tab_width);
                    for _ in 0..n {
                        vi.repeat_insert_text.push(' ');
                    }
                } else {
                    // noop
                }
            } else {
                vi.repeat_insert_text.push('\t');
            }
        }
        ctrl::BS => _ = vi.repeat_insert_text.pop(),
        ctrl::DEL => { /* ignore */ }
        _ => vi.repeat_insert_text.push(cc),
    };
}

/// Replace text with single char.
pub fn replace_text(
    mut mul: u32,
    cc: char,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<bool, VimError> {
    if let Some(range) = motion_as_change(mul, &Motion::Right, state, vi)? {
        q_set_mark(Mark::ChangeStart, range.start, vi);
        q_set_mark(Mark::ChangeEnd, range.end, vi);

        vi.finds.sync = Synchronize::FromTextArea;
        vi.matches.sync = Synchronize::FromTextArea;
        q_begin_undo(state);
        q_delete_range(range, state);
        while mul > 0 {
            q_insert_char(cc, state);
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

        let deleted = q_range_str(range.clone(), state);
        yank_deleted(deleted, register, state, vi)?;
        q_delete_range(range, state);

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
        q_set_mark(Mark::ChangeStart, range.start, vi);
        q_set_mark(Mark::ChangeEnd, range.end, vi);

        vi.finds.sync = Synchronize::FromTextArea;
        vi.matches.sync = Synchronize::FromTextArea;

        let deleted = q_range_str(range.clone(), state);
        yank_deleted(deleted, register, state, vi)?;
        q_delete_range(range, state);

        Ok(true)
    } else {
        Ok(false)
    }
}

fn yank_deleted(
    deleted: String,
    register: Register,
    state: &TextAreaState,
    vi: &mut VI,
) -> Result<(), VimError> {
    match register {
        Register::Default => {
            vi.yank.numbered[1..=9].rotate_right(1);
            copy_to_register(&mut vi.yank.numbered[1], deleted.clone(), false);
            copy_to_register(&mut vi.yank.numbered[0], deleted, false);
        }
        Register::Named(r) => {
            let register = (u8::try_from(r).expect("u8") - b'a') as usize;
            copy_to_register(&mut vi.yank.named[register], deleted.clone(), false);
            vi.yank.numbered[1..=9].rotate_right(1);
            copy_to_register(&mut vi.yank.numbered[1], deleted.clone(), false);
            copy_to_register(&mut vi.yank.numbered[0], deleted, false);
        }
        Register::Append(r) => {
            let register = (u8::try_from(r).expect("u8") - b'a') as usize;
            copy_to_register(&mut vi.yank.named[register], deleted.clone(), false);
            vi.yank.numbered[1..=9].rotate_right(1);
            copy_to_register(&mut vi.yank.numbered[1], deleted.clone(), false);
            copy_to_register(&mut vi.yank.numbered[0], deleted, false);
        }
        Register::Numbered(r) => {
            let register = r as usize;
            copy_to_register(&mut vi.yank.numbered[register], deleted.clone(), false);
            vi.yank.numbered[1..=9].rotate_right(1);
            copy_to_register(&mut vi.yank.numbered[1], deleted.clone(), false);
            copy_to_register(&mut vi.yank.numbered[0], deleted, false);
        }
        Register::Clipboard => {
            if let Some(clip) = q_clipboard(state) {
                _ = clip.set_string(deleted.as_ref());
            }
            vi.yank.numbered[1..=9].rotate_right(1);
            copy_to_register(&mut vi.yank.numbered[1], deleted.clone(), false);
            copy_to_register(&mut vi.yank.numbered[0], deleted, false);
        }
        Register::Sink => {}
        Register::Match | Register::Insert | Register::File | Register::Cmd => {
            Err(VimError::InvalidCommand)?
        }
    }

    Ok(())
}

fn copy_to_register(register: &mut Vec<String>, str: String, append: bool) {
    if append {
        if register.len() == 0 {
            register.push(str);
        } else if register.len() == 1 {
            register[0].push_str(&str);
        } else {
            register.clear();
            register.push(str);
        }
    } else {
        register.clear();
        register.push(str);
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
    match register {
        Register::Default => {
            if let Some(range) = motion_as_yank(mul, motion, state, vi)? {
                let text = q_range_str(range, state);
                copy_to_register(&mut vi.yank.numbered[0], text, false);
                Ok(true)
            } else {
                Ok(false)
            }
        }
        Register::Named(r) => {
            let register = (u8::try_from(r).expect("u8") - b'a') as usize;
            if let Some(range) = motion_as_yank(mul, motion, state, vi)? {
                let text = q_range_str(range, state);
                copy_to_register(&mut vi.yank.named[register], text.clone(), false);
                copy_to_register(&mut vi.yank.numbered[0], text, false);
                Ok(true)
            } else {
                Ok(false)
            }
        }
        Register::Append(r) => {
            let register = (u8::try_from(r).expect("u8") - b'a') as usize;
            if let Some(range) = motion_as_yank(mul, motion, state, vi)? {
                let text = q_range_str(range, state);
                copy_to_register(&mut vi.yank.named[register], text.clone(), true);
                copy_to_register(&mut vi.yank.numbered[0], text, true);
                Ok(true)
            } else {
                Ok(false)
            }
        }
        Register::Numbered(r) => {
            if let Some(range) = motion_as_yank(mul, motion, state, vi)? {
                let register = r as usize;
                let text = q_range_str(range, state);
                copy_to_register(&mut vi.yank.numbered[register], text.clone(), false);
                if r != 0 {
                    copy_to_register(&mut vi.yank.numbered[0], text, false);
                }
                Ok(true)
            } else {
                Ok(false)
            }
        }
        Register::Clipboard => {
            if let Some(range) = motion_as_yank(mul, motion, state, vi)? {
                let text = q_range_str(range, state);
                if let Some(clip) = q_clipboard(state) {
                    _ = clip.set_string(text.as_ref());
                }
                copy_to_register(&mut vi.yank.numbered[0], text, false);
                Ok(true)
            } else {
                Ok(false)
            }
        }
        Register::Sink => Ok(false),
        Register::Match | Register::Insert | Register::File | Register::Cmd => {
            Err(VimError::InvalidCommand)
        }
    }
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

        q_set_mark(Mark::ChangeStart, start, vi);

        q_begin_undo(state);
        q_set_cursor(start, state);
        for _ in 0..mul {
            for i in 0..text.len() {
                let y = start.y + i as upos_type;
                if y < len_lines {
                    q_set_cursor(TextPosition::new(start.x, y), state);
                    q_insert_str(&text[i], state);
                }
            }
        }
        if opt != PasteOpt::CursorAtEnd {
            q_set_cursor(start, state);
        }
        q_end_undo(state);

        q_set_mark(Mark::ChangeEnd, q_cursor(state), vi);

        true
    } else if text[0].contains('\n') {
        let nl = text[0].ends_with('\n');

        let start = match pos {
            PastePos::BeforeChar => q_start_of_line(state),
            PastePos::AfterChar => q_start_of_next_line(1, state),
        };

        q_set_mark(Mark::ChangeStart, start, vi);

        q_begin_undo(state);
        q_set_cursor(start, state);
        for _ in 0..mul {
            q_insert_str(&text[0], state);
            if nl {
                q_insert_newline(state);
            }
        }
        if opt != PasteOpt::CursorAtEnd {
            q_set_cursor(start, state);
        }
        q_end_undo(state);

        q_set_mark(Mark::ChangeEnd, q_cursor(state), vi);

        true
    } else if !text[0].is_empty() {
        q_set_mark(Mark::ChangeStart, q_cursor(state), vi);

        let cursor = q_cursor(state);
        for _ in 0..mul {
            q_insert_str(&text[0], state);
        }
        if opt != PasteOpt::CursorAtEnd {
            q_set_cursor(cursor, state);
        }

        q_set_mark(Mark::ChangeEnd, q_cursor(state), vi);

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

    q_set_mark(Mark::ChangeStart, q_cursor(state), vi);

    while mul > 0 {
        let range = q_line_break_and_leading_space(state);
        if !range.is_empty() {
            q_delete_range(range, state);
            r |= q_insert_char(' ', state);
        }

        mul -= 1;
    }

    q_set_mark(Mark::ChangeEnd, q_cursor(state), vi);

    r
}

/// Undo change
pub fn undo(mut mul: u32, state: &mut TextAreaState, vi: &mut VI) -> bool {
    let mut r = false;

    vi.finds.sync = Synchronize::FromTextArea;
    vi.matches.sync = Synchronize::FromTextArea;

    while mul > 0 {
        if !state.value.undo() {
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

    vi.finds.sync = Synchronize::FromTextArea;
    vi.matches.sync = Synchronize::FromTextArea;

    while mul > 0 {
        if !state.value.redo() {
            break;
        }

        r = true;
        mul -= 1;
    }

    r
}
