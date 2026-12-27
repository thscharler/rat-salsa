use crate::error::VimError;
use crate::parser::ctrl;
use crate::vim_data::{Direction, Finds, Mark, MarkOpt, Matches, SyncRanges, TxtObj};
use crate::{STYLE_FIND, STYLE_MATCHES, STYLE_VISUAL, VI};
use crate::{TextPosition, upos_type};
use rat_widget::text::core::core_op;
use rat_widget::text::{Cursor, Grapheme, TextRange};
use rat_widget::textarea::TextAreaState;
use regex_cursor::engines::dfa::{Regex, find_iter};
use regex_cursor::{Input, RopeyCursor};
use std::cmp::min;

/// Set the position of the given mark.
#[inline]
pub fn q_set_mark(mark: Mark, pos: TextPosition, vi: &mut VI) {
    match mark {
        Mark::Char(c) => {
            if c >= 'a' && c <= 'z' {
                vi.marks.list[c as usize - 'a' as usize] = Some(pos);
            }
        }
        Mark::Insert => {
            vi.marks.insert = Some(pos);
        }
        Mark::VisualAnchor => {
            vi.marks.visual_anchor = Some(pos);
        }
        Mark::VisualLead => {
            vi.marks.visual_lead = Some(pos);
        }
        Mark::ChangeStart => {
            if vi.marks.change_idx != vi.marks.change.len() {
                while vi.marks.change_idx + 1 < vi.marks.change.len() {
                    vi.marks.change.pop();
                }
            }
            vi.marks.change.push((pos, pos));
            vi.marks.change_idx = vi.marks.change.len();
        }
        Mark::ChangeEnd => {
            if let Some(last) = vi.marks.change.last_mut() {
                last.1 = pos;
            }
        }
        Mark::Jump => {
            if vi.marks.jump_idx != vi.marks.jump.len() {
                while vi.marks.jump_idx + 1 < vi.marks.jump.len() {
                    vi.marks.jump.pop();
                }
            }
            vi.marks.jump.push(pos);
            vi.marks.jump_idx = vi.marks.jump.len();
        }
    };
    vi.marks.sync = SyncRanges::ToTextArea;
}

/// Changes the current find index forward.
#[inline]
pub fn q_find_idx(finds: &mut Finds, mul: u32, dir: Direction, state: &mut TextAreaState) {
    let cursor_start = state.byte_at(state.cursor()).start;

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
pub fn q_find(finds: &mut Finds, term: char, dir: Direction, till: bool, state: &TextAreaState) {
    if finds.term != Some(term) || finds.row != state.cursor().y {
        finds.term = Some(term);
        finds.row = state.cursor().y;
        finds.dir = dir;
        finds.till = till;
        finds.idx = None;
        finds.list.clear();
        finds.sync = SyncRanges::ToTextArea;

        let cursor = state.cursor();
        let start = TextPosition::new(0, cursor.y);
        let end = TextPosition::new(state.line_width(cursor.y), cursor.y);
        let mut it = state.graphemes(TextRange::new(start, end), start);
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
        finds.row = state.cursor().y;
        finds.dir = dir;
        finds.till = till;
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
    state: &mut TextAreaState,
) -> Result<(), VimError> {
    if term.is_empty() {
        matches.term = Some(term.to_string());
        matches.dir = dir;
        matches.tmp = tmp;
        matches.idx = None;
        matches.list.clear();
        matches.sync = SyncRanges::ToTextArea;
    } else if let Some(v) = &matches.term
        && v.as_str() != term
    {
        matches.term = Some(term.to_string());
        matches.dir = dir;
        matches.tmp = tmp;
        matches.idx = None;
        matches.list.clear();
        matches.sync = SyncRanges::ToTextArea;

        if let Ok(re) = Regex::new(matches.term.as_ref().expect("term")) {
            let cursor = RopeyCursor::new(state.rope().byte_slice(..));
            let input = Input::new(cursor);

            for m in find_iter(&re, input) {
                matches.list.push((m.start()..m.end(), STYLE_MATCHES));
            }
        }
    } else {
        matches.dir = dir;
        matches.tmp = tmp;
        matches.idx = None;
    }
    Ok(())
}

/// Change the search index.
#[inline]
pub fn q_search_idx(matches: &mut Matches, mul: u32, dir: Direction, state: &mut TextAreaState) {
    let c = state.byte_at(state.cursor()).start;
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
pub fn q_prepend_line_str(v: &str, state: &mut TextAreaState) -> bool {
    let mut r = false;

    let cursor = state.cursor();

    state.begin_undo_seq();
    state.set_cursor(TextPosition::new(0, cursor.y), false);
    r |= q_insert_newline(state);
    state.set_cursor(TextPosition::new(0, cursor.y), false);
    r |= q_insert_str(v, state);
    state.end_undo_seq();
    r
}

/// Insert a string at the next line start.
#[inline]
pub fn q_append_line_str(v: &str, state: &mut TextAreaState) -> bool {
    let mut r = false;
    let cursor = state.cursor();
    let width = state.line_width(cursor.y);

    state.begin_undo_seq();
    state.set_cursor(TextPosition::new(width, cursor.y), false);
    r |= q_insert_newline(state);
    r |= q_insert_str(v, state);
    state.end_undo_seq();
    r
}

/// Remove a text-range.
#[inline]
pub fn q_delete_range(range: TextRange, state: &mut TextAreaState) -> bool {
    if !range.is_empty() {
        state.value.remove_str_range(range).expect("valid-range");
        state.scroll_cursor_to_visible();
        true
    } else {
        false
    }
}

/// Insert one char after the cursor.
#[inline]
pub fn q_append_str(v: &str, state: &mut TextAreaState) -> bool {
    let mut r = false;
    state.begin_undo_seq();
    r |= state.move_right(1, false);
    r |= q_insert_str(v, state);
    state.end_undo_seq();
    r
}

/// Insert at the cursor.
#[inline]
pub fn q_insert_str(v: &str, state: &mut TextAreaState) -> bool {
    let r = state.value.insert_str(state.cursor(), v);
    state.scroll_cursor_to_visible();
    r.expect("valid_cursor")
}

/// Insert one char.
///
/// \n, \t, BS, DEL are treated as control characters.
#[inline]
pub fn q_insert_newline(state: &mut TextAreaState) -> bool {
    let cursor = state.cursor();
    let r = state.value.insert_str(cursor, &state.newline);
    state.scroll_cursor_to_visible();
    r.expect("valid_cursor")
}

/// Insert one char.
///
/// \n, \t, BS, DEL are treated as control characters.
#[inline]
pub fn q_insert(cc: char, state: &mut TextAreaState) -> bool {
    let cursor = state.cursor();
    let r = match cc {
        '\n' => state.value.insert_str(cursor, &state.newline),
        '\t' => core_op::insert_tab(&mut state.value, cursor, state.expand_tabs, state.tab_width),
        ctrl::BS => core_op::remove_prev_char(&mut state.value, cursor),
        ctrl::DEL => core_op::remove_next_char(&mut state.value, cursor),
        _ => state.value.insert_char(cursor, cc),
    };
    state.scroll_cursor_to_visible();
    r.expect("valid_cursor")
}

/// Update the `visual.list` based on `lead` and `anchor`.
#[inline]
pub fn q_visual_select(state: &mut TextAreaState, vi: &mut VI) {
    vi.visual.sync = SyncRanges::ToTextArea;
    vi.visual.list.clear();
    if vi.visual.block {
        let (x0, x1) = if vi.visual.anchor.x > vi.visual.lead.x {
            (vi.visual.lead.x, vi.visual.anchor.x)
        } else {
            (vi.visual.anchor.x, vi.visual.lead.x)
        };
        let (y0, y1) = if vi.visual.anchor.y > vi.visual.lead.y {
            (vi.visual.lead.y, vi.visual.anchor.y)
        } else {
            (vi.visual.anchor.y, vi.visual.lead.y)
        };

        for y in y0..=y1 {
            let width = state.line_width(y);
            let xx0 = min(x0, width);
            let xx1 = min(x1, width);
            let r = state.bytes_at_range((xx0, y)..(xx1, y));
            vi.visual.list.push((r, STYLE_VISUAL));
        }
    } else {
        let (begin, end) = if vi.visual.anchor > vi.visual.lead {
            (vi.visual.lead, vi.visual.anchor)
        } else {
            (vi.visual.anchor, vi.visual.lead)
        };

        let begin = state.byte_at(begin);
        let end = state.byte_at(end);
        vi.visual.list.push((begin.start..end.start, STYLE_VISUAL));
    }
}
