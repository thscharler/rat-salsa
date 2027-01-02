use crate::TextPosition;
use crate::error::VimError;
use crate::handle::query::*;
use crate::parser::ctrl;
use crate::vim_data::*;
use crate::{STYLE_FIND, STYLE_MATCHES, VI};
use rat_widget::text::TextRange;
use rat_widget::text::core::core_op;
use rat_widget::textarea::TextAreaState;
use regex_cursor::engines::dfa::{Regex, find_iter};
use regex_cursor::{Input, RopeyCursor};

/// Set the position of the given mark.
#[inline]
pub fn q_set_mark(mark: Mark, range: impl Into<TextRange>, state: &TextAreaState, vi: &mut VI) {
    q_set_mark_impl(mark, range.into(), state, vi)
}

/// Set the position of the given mark.
#[inline]
fn q_set_mark_impl(mark: Mark, range: TextRange, state: &TextAreaState, vi: &mut VI) {
    match mark {
        Mark::Char(c) => {
            if c >= 'a' && c <= 'z' {
                let bytes = state.bytes_at_range(range);
                vi.marks.list[c as usize - 'a' as usize] = Some(bytes);
            }
        }
        Mark::Insert => {
            vi.marks.insert = Some(range.start);
        }
        Mark::Change => {
            if let Some(idx) = vi.marks.change_idx {
                if idx <= vi.marks.change.len() {
                    _ = vi.marks.change.drain(idx..);
                }
            }
            vi.marks.change.push(range);
            vi.marks.change_idx = Some(vi.marks.change.len());
        }
        Mark::Jump => {
            if let Some(idx) = vi.marks.jump_idx {
                if idx <= vi.marks.jump.len() {
                    _ = vi.marks.jump.drain(idx..);
                }
            }
            vi.marks.jump.push(range.start);
            vi.marks.jump_idx = Some(vi.marks.jump.len());
        }
        Mark::VisualAnchor | Mark::VisualLead => {}
    };
    vi.marks.sync = Synchronize::ToTextArea;
}

/// Changes the current find index forward.
#[inline]
pub fn q_find_idx(finds: &mut Finds, mul: u32, dir: Direction, state: &TextAreaState) {
    let cursor = q_cursor(state);
    let cursor_start = state.value.byte_at(cursor).expect("valid_pos").start;

    let dir = finds.dir.mul(dir);
    let mul = (mul as usize).saturating_sub(1);

    if dir == Direction::Forward {
        finds.idx = finds.list.iter().position(|(v, _)| v.start > cursor_start);

        finds.idx = if let Some(idx) = finds.idx {
            if idx + mul < finds.list.len() {
                Some(idx + mul)
            } else {
                Some(finds.list.len() - 1)
            }
        } else {
            if !finds.list.is_empty() {
                Some(finds.list.len() - 1)
            } else {
                None
            }
        }
    } else {
        finds.idx = finds
            .list
            .iter()
            .enumerate()
            .filter_map(|(i, (v, _))| if v.end < cursor_start { Some(i) } else { None })
            .last();

        finds.idx = if let Some(idx) = finds.idx {
            Some(idx.saturating_sub(mul))
        } else if !finds.list.is_empty() {
            Some(0)
        } else {
            None
        }
    }
}

/// Single char find. Builds [VI::finds][VI::finds].
/// Updates when the term or the current row changes.
#[inline]
pub fn q_find(finds: &mut Finds, term: char, dir: Direction, find: Find, state: &TextAreaState) {
    if finds.term != Some(term) || finds.row != q_cursor(state).y {
        finds.find = find;
        finds.term = Some(term);
        finds.row = q_cursor(state).y;
        finds.dir = dir;
        finds.idx = None;
        finds.list.clear();
        finds.sync = Synchronize::ToTextArea;

        let cursor = q_cursor(state);
        let start = TextPosition::new(0, cursor.y);
        let end = TextPosition::new(q_line_width(cursor.y, state), cursor.y);
        let mut it = state
            .value
            .graphemes(TextRange::new(start, end), start)
            .expect("valid_args");
        loop {
            let Some(c) = it.next() else {
                break;
            };
            let Some(cc) = c.grapheme().chars().next() else {
                break;
            };
            if cc == term {
                finds.list.push((c.text_bytes(), STYLE_FIND));
            }
        }
    } else {
        finds.find = find;
        finds.row = q_cursor(state).y;
        finds.dir = dir;
        finds.idx = None;
    }
}

/// Run a regex search and build [VI::matches][VI::matches]
#[inline]
pub fn q_search(
    matches: &mut Matches,
    term: &str,
    dir: Direction,
    tmp: bool,
    state: &TextAreaState,
) -> Result<(), VimError> {
    if term.is_empty() {
        matches.term = Some(term.to_string());
        matches.dir = dir;
        matches.preview = tmp;
        matches.idx = None;
        matches.list.clear();
        matches.sync = Synchronize::ToTextArea;
    } else if let Some(v) = &matches.term
        && v.as_str() != term
    {
        matches.term = Some(term.to_string());
        matches.dir = dir;
        matches.preview = tmp;
        matches.idx = None;
        matches.list.clear();
        matches.sync = Synchronize::ToTextArea;

        if let Ok(re) = Regex::new(matches.term.as_ref().expect("term")) {
            let cursor = RopeyCursor::new(state.value.text().rope().byte_slice(..));
            let input = Input::new(cursor);

            for m in find_iter(&re, input) {
                matches.list.push((m.start()..m.end(), STYLE_MATCHES));
            }
        }
    } else {
        matches.dir = dir;
        matches.preview = tmp;
        matches.idx = None;
    }
    Ok(())
}

/// Change the search index.
#[inline]
pub fn q_search_idx(matches: &mut Matches, mul: u32, dir: Direction, state: &TextAreaState) {
    let c = state
        .value
        .byte_at(q_cursor(state))
        .expect("valid_pos")
        .start;
    let dir = matches.dir.mul(dir);
    let mul = (mul as usize).saturating_sub(1);

    if dir == Direction::Forward {
        matches.idx = matches.list.iter().position(|(v, _)| v.start > c);

        matches.idx = if let Some(idx) = matches.idx {
            if idx + mul < matches.list.len() {
                Some(idx + mul)
            } else {
                Some(matches.list.len() - 1)
            }
        } else {
            None
        }
    } else {
        matches.idx = matches
            .list
            .iter()
            .enumerate()
            .filter_map(|(i, (v, _))| if v.end < c { Some(i) } else { None })
            .last();

        matches.idx = if let Some(idx) = matches.idx {
            Some(idx.saturating_sub(mul))
        } else {
            None
        }
    }
}

/// Insert a string at the beginning of the current line.
#[inline]
pub fn q_prepend_line_str(v: &str, state: &mut TextAreaState, vi: &mut VI) -> bool {
    let mut r = false;
    let cursor = q_cursor(state);
    q_begin_undo(state);
    r |= q_set_cursor(TextPosition::new(0, cursor.y), state);
    r |= q_insert_newline(state, vi);
    r |= q_set_cursor(TextPosition::new(0, cursor.y), state);
    r |= q_insert_str(v, state, vi);
    q_end_undo(state);
    r
}

/// Insert a string at the next line start.
#[inline]
pub fn q_append_line_str(v: &str, state: &mut TextAreaState, vi: &mut VI) -> bool {
    let mut r = false;
    let cursor = q_cursor(state);
    let width = q_line_width(cursor.y, state);

    q_begin_undo(state);
    r |= q_set_cursor(TextPosition::new(width, cursor.y), state);
    r |= q_insert_newline(state, vi);
    r |= q_insert_str(v, state, vi);
    q_end_undo(state);
    r
}

/// Remove a text-range.
#[inline]
pub fn q_delete_range(range: TextRange, state: &mut TextAreaState, vi: &mut VI) -> bool {
    if !range.is_empty() {
        state.value.remove_str_range(range).expect("valid-range");
        vi.cmd_text_change = true;
        state.scroll_cursor_to_visible();
        true
    } else {
        false
    }
}

/// Insert one char after the cursor.
#[inline]
pub fn q_append_str(v: &str, state: &mut TextAreaState, vi: &mut VI) -> bool {
    let mut r = false;
    q_begin_undo(state);
    r |= q_set_cursor(q_move_right(1, state), state);
    r |= q_insert_str(v, state, vi);
    q_end_undo(state);
    r
}

/// Insert at the cursor.
#[inline]
pub fn q_insert_str(v: &str, state: &mut TextAreaState, vi: &mut VI) -> bool {
    let mut r = false;

    let mut first = true;
    for s in v.split('\t') {
        if !first {
            let cursor = q_cursor(state);
            r |= core_op::insert_tab(
                &mut state.value, //
                cursor,
                state.expand_tabs,
                state.tab_width,
            )
            .expect("valid-pos");
        }

        r |= state
            .value
            .insert_str(q_cursor(state), s)
            .expect("valid-pos");

        first = false;
    }
    state.scroll_cursor_to_visible();
    vi.cmd_text_change = r;
    r
}

/// Insert newline
#[inline]
pub fn q_insert_newline(state: &mut TextAreaState, vi: &mut VI) -> bool {
    let cursor = q_cursor(state);
    let r = state.value.insert_char(cursor, '\n').expect("valid_cursor");
    vi.cmd_text_change = r;
    state.scroll_cursor_to_visible();
    r
}

/// Insert one char.
///
/// BS is treated as control character.
/// \t might be expanded to spaces.
#[inline]
pub fn q_insert_char(cc: char, state: &mut TextAreaState, vi: &mut VI) -> bool {
    let cursor = q_cursor(state);

    let r = match cc {
        '\t' => core_op::insert_tab(
            &mut state.value, //
            cursor,
            state.expand_tabs,
            state.tab_width,
        )
        .expect("valid_cursor"),
        ctrl::BS => core_op::remove_prev_char(
            &mut state.value, //
            cursor,
        )
        .expect("valid_cursor"),
        cc => state
            .value //
            .insert_char(cursor, cc)
            .expect("valid_cursor"),
    };
    vi.cmd_text_change = r;
    state.scroll_cursor_to_visible();

    r
}

#[inline]
pub fn q_begin_undo(state: &mut TextAreaState) {
    state.value.begin_undo_seq();
}

#[inline]
pub fn q_end_undo(state: &mut TextAreaState) {
    state.value.end_undo_seq();
}

#[inline]
pub fn q_set_cursor(cursor: TextPosition, state: &mut TextAreaState) -> bool {
    let r = state.value.set_cursor(cursor.into(), false);
    state.scroll_cursor_to_visible();
    r
}
