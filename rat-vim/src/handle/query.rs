use crate::error::VimError;
use crate::handle::core_op::*;
use crate::vim_data::*;
use crate::{META_FINDS, META_MARKS, META_MATCHES, VI};
use crate::{TextPosition, upos_type};
use rat_widget::text::clipboard::Clipboard;
use rat_widget::text::core::{TextRope, TextStore};
use rat_widget::text::{Cursor, Grapheme, TextRange};
use rat_widget::textarea::{TextAreaState, TextWrap};
use std::borrow::Cow;
use std::cmp::min;

/// Get the position for moving left.
#[inline]
pub fn q_move_left(mul: u32, state: &TextAreaState) -> TextPosition {
    let mut pos = q_cursor(state);
    if pos.x == 0 {
        if pos.y > 0 {
            pos.y = pos.y.saturating_sub(1);
            pos.x = q_line_width(pos.y, state);
        }
    } else {
        pos.x = pos.x.saturating_sub(mul as upos_type);
    }
    pos
}

/// Get the position for moving right.
#[inline]
pub fn q_move_right(mul: u32, state: &TextAreaState) -> TextPosition {
    let mut pos = q_cursor(state);
    let c_line_width = q_line_width(pos.y, state);
    if pos.x == c_line_width {
        if pos.y + 1 < q_len_lines(state) {
            pos.y += 1;
            pos.x = 0;
        }
    } else {
        pos.x = min(pos.x + mul as upos_type, c_line_width)
    }
    pos
}

/// Get the position for moving up.
#[inline]
pub fn q_move_up(mul: u32, state: &TextAreaState) -> TextPosition {
    let pos = q_cursor(state);
    let scr_cursor = state.pos_to_relative_screen(pos);
    if let Some(mut scr_cursor) = scr_cursor {
        scr_cursor.1 -= mul as i16;
        let npos = state.relative_screen_to_pos(scr_cursor);
        if let Some(npos) = npos { npos } else { pos }
    } else {
        pos
    }
}

/// Get the position for moving down.
#[inline]
pub fn q_move_down(mul: u32, state: &TextAreaState) -> TextPosition {
    let pos = q_cursor(state);
    if let Some(mut scr_cursor) = state.pos_to_relative_screen(pos) {
        scr_cursor.1 += mul as i16;

        if let Some(npos) = state.relative_screen_to_pos(scr_cursor) {
            npos
        } else {
            pos
        }
    } else {
        pos
    }
}

/// Get the position of half a page up.
#[inline]
pub fn q_half_page_up(mul: u32, state: &TextAreaState) -> TextPosition {
    let mul = if mul == 0 {
        state.vertical_page() / 2
    } else {
        mul
    };
    q_move_up(mul, state)
}

/// Get the position of half a page down.
#[inline]
pub fn q_half_page_down(mul: u32, state: &TextAreaState) -> TextPosition {
    let mul = if mul == 0 {
        state.vertical_page() / 2
    } else {
        mul
    };
    q_move_down(mul, state)
}

#[inline]
pub fn q_top_of_screen(state: &TextAreaState) -> TextPosition {
    let off = state.clean_offset();
    match state.text_wrap {
        TextWrap::Shift => TextPosition::new(off.shift_left, off.y),
        TextWrap::Hard | TextWrap::Word(_) => TextPosition::new(off.sub_row_offset, off.y),
        _ => TextPosition::new(0, off.y),
    }
}

#[inline]
pub fn q_middle_of_screen(state: &TextAreaState) -> TextPosition {
    let height = state.rendered.height;
    state
        .screen_to_pos((0, height / 2))
        .unwrap_or(state.offset().into())
}

#[inline]
pub fn q_bottom_of_screen(state: &TextAreaState) -> TextPosition {
    let height = state.rendered.height;
    state
        .screen_to_pos((0, height.saturating_sub(1)))
        .unwrap_or(state.offset().into())
}

/// Get the position of the given column.
#[inline]
pub fn q_col(mul: u32, state: &TextAreaState) -> TextPosition {
    let c = q_cursor(state);
    if mul as upos_type <= q_line_width(c.y, state) {
        TextPosition::new(mul as upos_type, c.y)
    } else {
        TextPosition::new(q_line_width(c.y, state), c.y)
    }
}

/// Get the position of the given line.
#[inline]
pub fn q_line(mul: u32, state: &TextAreaState) -> TextPosition {
    let line = min(
        mul.saturating_sub(1) as upos_type,
        q_len_lines(state).saturating_sub(1),
    );
    TextPosition::new(0, line)
}

/// Get the position of the text given as a percentage of lines.
#[inline]
pub fn q_line_percent(mul: u32, state: &TextAreaState) -> TextPosition {
    let len = q_len_lines(state) as u64;
    let pc = min(mul.saturating_sub(1), 100) as u64;
    let line = ((len * pc) / 100) as u32;
    TextPosition::new(0, line)
}

/// Query the position of the matching brace, bracket, square bracket and
/// angled bracket starting at the current position.
#[inline]
pub fn q_matching_brace(state: &TextAreaState) -> Option<TextPosition> {
    let mut it = q_text_graphemes(q_cursor(state), state);

    let peek_prev = it.peek_prev().map(|v| v.into_parts().0);
    let peek_prev = peek_prev.as_ref().map(|v| v.as_ref());
    let peek_next = it.peek_next().map(|v| v.into_parts().0);
    let peek_next = peek_next.as_ref().map(|v| v.as_ref());

    let (cc, co) = match (peek_prev, peek_next) {
        (Some(")"), _) => ('(', ')'),
        (Some("}"), _) => ('{', '}'),
        (Some("]"), _) => ('[', ']'),
        (Some(">"), _) => ('<', '>'),
        (Some("("), _) => {
            it.prev();
            (')', '(')
        }
        (Some("{"), _) => {
            it.prev();
            ('}', '{')
        }
        (Some("["), _) => {
            it.prev();
            (']', '[')
        }
        (Some("<"), _) => {
            it.prev();
            ('>', '<')
        }
        (_, Some("(")) => (')', '('),
        (_, Some("{")) => ('}', '{'),
        (_, Some("[")) => (']', '['),
        (_, Some("<")) => ('>', '<'),
        (_, Some(")")) => {
            it.next();
            ('(', ')')
        }
        (_, Some("}")) => {
            it.next();
            ('{', '}')
        }
        (_, Some("]")) => {
            it.next();
            ('[', ']')
        }
        (_, Some(">")) => {
            it.next();
            ('<', '>')
        }
        (_, _) => return None,
    };

    if cc == '(' || cc == '{' || cc == '[' || cc == '<' {
        let mut n = 0;
        loop {
            let Some(c) = it.prev() else {
                break;
            };
            let Some(c) = c.grapheme().chars().next() else {
                break;
            };
            if c == cc {
                n -= 1;
            } else if c == co {
                n += 1;
            }
            if n == 0 {
                break;
            }
        }
    } else {
        let mut n = 0;
        loop {
            let Some(c) = it.next() else {
                break;
            };
            let Some(c) = c.grapheme().chars().next() else {
                break;
            };
            if c == cc {
                n -= 1;
            } else if c == co {
                n += 1;
            }
            if n == 0 {
                break;
            }
        }
    }
    Some(q_byte_pos(it.text_offset(), state))
}

/// Query the position of the given text-mark.
#[inline]
pub fn q_mark(
    mark: Mark,
    mut opt: MarkOpt,
    state: &TextAreaState,
    vi: &mut VI,
) -> Option<TextPosition> {
    let mark_pos = match mark {
        Mark::Char(c) => {
            if c >= 'a' && c <= 'z' {
                if let Some(bytes) = &vi.marks.list[c as usize - 'a' as usize] {
                    Some(state.byte_pos(bytes.start))
                } else {
                    None
                }
            } else {
                None
            }
        }
        Mark::Insert => {
            opt = MarkOpt::Position;
            vi.marks.insert
        }
        Mark::VisualAnchor => {
            opt = MarkOpt::Position;
            Some(vi.visual.last_anchor)
        }
        Mark::VisualLead => {
            opt = MarkOpt::Position;
            Some(vi.visual.last_lead)
        }
        Mark::Change => {
            opt = MarkOpt::Position;
            if !vi.marks.change.is_empty() {
                vi.meta_change |= META_MARKS;
                vi.marks.change_idx = Some(vi.marks.change.len());
                vi.marks.change.last().cloned().map(|v| v.start)
            } else {
                None
            }
        }
        Mark::Jump => {
            opt = MarkOpt::Position;
            if !vi.marks.jump.is_empty() {
                vi.meta_change |= META_MARKS;
                vi.marks.jump_idx = Some(vi.marks.jump.len());
                vi.marks.jump.last().cloned()
            } else {
                None
            }
        }
    };

    let Some(mark_pos) = mark_pos else {
        return None;
    };
    if opt == MarkOpt::Line {
        let mut it = q_line_graphemes(mark_pos.y, state);
        loop {
            let Some(c) = it.next() else {
                break;
            };
            if !is_whitespace(&c) {
                it.prev();
                break;
            }
        }
        Some(q_byte_pos(it.text_offset(), state))
    } else {
        Some(mark_pos)
    }
}

/// Start of file position.
#[inline]
pub fn q_start_of_file() -> TextPosition {
    TextPosition::new(0, 0)
}

/// End of file position.
#[inline]
pub fn q_end_of_file(state: &TextAreaState) -> TextPosition {
    let y = q_len_lines(state).saturating_sub(1);
    TextPosition::new(q_line_width(y, state), y)
}

/// Start position of the current word.
#[inline]
pub fn q_start_of_word(to: TxtObj, state: &TextAreaState) -> TextPosition {
    let mut it = q_text_graphemes(q_cursor(state), state);

    let leading_whitespace;
    if to == TxtObj::A {
        // leading instead of trailing whitespace
        // if this is at the end of the line.
        loop {
            let Some(c) = it.next() else {
                leading_whitespace = true;
                break;
            };
            if is_whitespace(&c) {
                leading_whitespace = false;
                break;
            }
            if is_linebreak(&c) {
                leading_whitespace = true;
                break;
            }
        }
    } else {
        leading_whitespace = false;
    }

    let mut it = q_text_graphemes(q_cursor(state), state);
    if let Some(c) = it.next() {
        if is_alphanumeric(&c) {
            pskip_alpha(&mut it);
            if leading_whitespace {
                pskip_white(&mut it);
            }
        } else if is_whitespace(&c) {
            pskip_white(&mut it);
        } else {
            pskip_char(&mut it, c);
            if leading_whitespace {
                pskip_white(&mut it);
            }
        }
    }

    q_byte_pos(it.text_offset(), state)
}

/// End position of the current word.
#[inline]
pub fn q_end_of_word(mut mul: u32, to: TxtObj, state: &TextAreaState) -> TextPosition {
    let mut it = q_text_graphemes(q_cursor(state), state);

    loop {
        if mul == 0 {
            break;
        }
        let Some(c) = it.next() else {
            break;
        };
        if is_alphanumeric(&c) {
            skip_alpha(&mut it);
            if to == TxtObj::A {
                skip_white(&mut it);
            }
        } else if is_whitespace(&c) {
            skip_white(&mut it);
        } else {
            skip_char(&mut it, c);
            if to == TxtObj::A {
                skip_white(&mut it);
            }
        }
        mul -= 1;
    }

    q_byte_pos(it.text_offset(), state)
}

/// Start position of the next word.
#[inline]
pub fn q_next_word_start(mut mul: u32, state: &TextAreaState) -> TextPosition {
    let mut it = q_text_graphemes(q_cursor(state), state);

    while mul > 0 {
        let Some(c) = it.next() else {
            break;
        };
        if is_alphanumeric(&c) {
            skip_alpha(&mut it);
        } else if is_whitespace(&c) {
            // noop
        } else {
            skip_char(&mut it, c);
        }

        skip_white(&mut it);

        mul -= 1;
    }

    q_byte_pos(it.text_offset(), state)
}

/// Start position of the previous word.
#[inline]
pub fn q_prev_word_start(mut mul: u32, state: &TextAreaState) -> TextPosition {
    let mut it = q_text_graphemes(q_cursor(state), state);

    'l: while mul > 0 {
        let Some(c) = it.prev() else {
            break;
        };
        if is_alphanumeric(&c) {
            pskip_alpha(&mut it);
        } else if is_whitespace(&c) {
            pskip_white(&mut it);
            let Some(d) = it.prev() else {
                break 'l;
            };
            if is_alphanumeric(&d) {
                pskip_alpha(&mut it);
            } else {
                pskip_char(&mut it, d);
            }
        } else {
            pskip_char(&mut it, c);
        }

        mul -= 1;
    }

    q_byte_pos(it.text_offset(), state)
}

/// End position of the next word.
#[inline]
pub fn q_next_word_end(mut mul: u32, state: &TextAreaState) -> TextPosition {
    let mut it = q_text_graphemes(q_cursor(state), state);

    while mul > 0 {
        skip_white(&mut it);

        let Some(c) = it.next() else {
            break;
        };
        if is_alphanumeric(&c) {
            skip_alpha(&mut it);
        } else {
            skip_char(&mut it, c);
        }

        mul -= 1;
    }

    q_byte_pos(it.text_offset(), state)
}

/// End position of the previous word.
#[inline]
pub fn q_prev_word_end(mut mul: u32, state: &TextAreaState) -> TextPosition {
    let mut it = q_text_graphemes(q_cursor(state), state);

    while mul > 0 {
        let Some(c) = it.prev() else {
            break;
        };
        if is_alphanumeric(&c) {
            pskip_alpha(&mut it);
        } else if is_whitespace(&c) {
            // noop
        } else {
            pskip_char(&mut it, c);
        }

        pskip_white(&mut it);

        mul -= 1;
    }

    q_byte_pos(it.text_offset(), state)
}

/// Start position of the current WORD.
#[inline]
pub fn q_start_of_bigword(to: TxtObj, state: &TextAreaState) -> TextPosition {
    let mut it = q_text_graphemes(q_cursor(state), state);

    let leading_whitespace;
    if to == TxtObj::A {
        loop {
            let Some(c) = it.next() else {
                leading_whitespace = true;
                break;
            };
            if is_whitespace(&c) {
                leading_whitespace = false;
                break;
            }
            if is_linebreak(&c) {
                leading_whitespace = true;
                break;
            }
        }
    } else {
        leading_whitespace = false;
    }

    let mut it = q_text_graphemes(q_cursor(state), state);
    if let Some(c) = it.peek_next() {
        if !is_whitespace(&c) {
            pskip_nonwhite(&mut it);
            if leading_whitespace {
                pskip_white(&mut it);
            }
        } else {
            pskip_white(&mut it);
        }
    }

    q_byte_pos(it.text_offset(), state)
}

/// End position of the current WORD:
#[inline]
pub fn q_end_of_bigword(mut mul: u32, to: TxtObj, state: &TextAreaState) -> TextPosition {
    let mut it = q_text_graphemes(q_cursor(state), state);

    loop {
        if mul == 0 {
            break;
        }
        let Some(c) = it.next() else {
            break;
        };
        if !is_whitespace(&c) {
            skip_nonwhite(&mut it);
            if to == TxtObj::A {
                skip_white(&mut it);
            }
        } else {
            skip_white(&mut it);
        }
        mul -= 1;
    }

    q_byte_pos(it.text_offset(), state)
}

/// Start position of the next WORD:
#[inline]
pub fn q_next_bigword_start(mut mul: u32, state: &TextAreaState) -> TextPosition {
    let mut it = q_text_graphemes(q_cursor(state), state);

    while mul > 0 {
        let Some(c) = it.next() else {
            break;
        };
        if !is_whitespace(&c) {
            skip_nonwhite(&mut it);
        }
        skip_white(&mut it);

        mul -= 1;
    }

    q_byte_pos(it.text_offset(), state)
}

/// Start position of the previous WORD.
#[inline]
pub fn q_prev_bigword_start(mut mul: u32, state: &TextAreaState) -> TextPosition {
    let mut it = q_text_graphemes(q_cursor(state), state);

    while mul > 0 {
        let Some(c) = it.prev() else {
            break;
        };
        if !is_whitespace(&c) {
            pskip_nonwhite(&mut it);
        } else {
            pskip_white(&mut it);
            pskip_nonwhite(&mut it);
        }

        mul -= 1;
    }

    q_byte_pos(it.text_offset(), state)
}

/// End position of the next WORD.
#[inline]
pub fn q_next_bigword_end(mut mul: u32, state: &TextAreaState) -> TextPosition {
    let mut it = q_text_graphemes(q_cursor(state), state);

    while mul > 0 {
        skip_white(&mut it);

        let Some(c) = it.next() else {
            break;
        };
        if !is_whitespace(&c) {
            skip_nonwhite(&mut it);
        } else {
            it.prev();
        }

        mul -= 1;
    }

    q_byte_pos(it.text_offset(), state)
}

/// End position of the previous WORD.
#[inline]
pub fn q_prev_bigword_end(mut mul: u32, state: &TextAreaState) -> TextPosition {
    let mut it = q_text_graphemes(q_cursor(state), state);

    while mul > 0 {
        let Some(c) = it.prev() else {
            break;
        };
        if !is_whitespace(&c) {
            pskip_nonwhite(&mut it);
        } else {
            // skip anyway
        }
        pskip_white(&mut it);

        mul -= 1;
    }

    q_byte_pos(it.text_offset(), state)
}

/// Start of the current line.
#[inline]
pub fn q_start_of_line(state: &TextAreaState) -> TextPosition {
    TextPosition::new(0, q_cursor(state).y)
}

/// Start of the next line.
#[inline]
pub fn q_start_of_next_line(mul: u32, state: &TextAreaState) -> TextPosition {
    let y = min(q_cursor(state).y + mul as upos_type, q_len_lines(state));
    TextPosition::new(0, y)
}

/// End of line position.
#[inline]
pub fn q_end_of_line(mul: u32, state: &TextAreaState) -> TextPosition {
    let y = min(
        q_cursor(state).y + mul.saturating_sub(1) as upos_type,
        q_len_lines(state).saturating_sub(1),
    );
    TextPosition::new(q_line_width(y, state), y)
}

/// Start of text position of the current line.
#[inline]
pub fn q_start_of_text(state: &TextAreaState) -> TextPosition {
    let mut it = q_line_graphemes(q_cursor(state).y, state);
    let mut bytes;
    loop {
        bytes = it.text_offset();
        let Some(c) = it.next() else {
            break;
        };
        if !is_whitespace(&c) {
            break;
        }
    }
    q_byte_pos(bytes, state)
}

/// End of text position of the current line.
#[inline]
pub fn q_end_of_text(mul: u32, state: &TextAreaState) -> TextPosition {
    let y = min(
        q_cursor(state).y + mul.saturating_sub(1) as upos_type,
        q_len_lines(state).saturating_sub(1),
    );

    let width = q_line_width(y, state);
    let mut it = q_graphemes(
        TextPosition::new(0, y)..TextPosition::new(width, y),
        TextPosition::new(width, y),
        state,
    );
    loop {
        let Some(c) = it.prev() else {
            break;
        };
        if !is_whitespace(&c) {
            break;
        }
    }

    q_byte_pos(it.text_offset(), state)
}

/// TextPosition of the previous sentence.
#[inline]
pub fn q_prev_sentence(mut mul: u32, to: TxtObj, state: &TextAreaState) -> TextPosition {
    let mut it = q_text_graphemes(q_cursor(state), state);

    loop {
        if mul == 0 {
            break;
        }

        pskip_sentence_extra(&mut it);
        if let Some(peek) = it.peek_prev()
            && peek.grapheme() == "."
        {
            it.prev();
        }

        let skipped = pskip_paragraph_whitespace(&mut it);

        if !skipped {
            let rewind;
            let mut paragraph = false;
            loop {
                let Some(c) = it.prev() else {
                    rewind = false;
                    break;
                };

                if matches!(c.grapheme(), "." | "!" | "?") {
                    it.next();
                    rewind = true;
                    break;
                }
                if track_paragraph_back(&c, &mut paragraph, &mut it) {
                    rewind = false;
                    break;
                }
            }
            if rewind {
                skip_sentence_extra(&mut it);
                if to == TxtObj::A {
                    skip_white(&mut it);
                }
            }
        }

        mul -= 1;
    }

    q_byte_pos(it.text_offset(), state)
}

/// TextPosition of the start of the next sentence.
#[inline]
pub fn q_next_sentence(mut mul: u32, to: TxtObj, state: &TextAreaState) -> TextPosition {
    let mut it = q_text_graphemes(q_cursor(state), state);

    loop {
        if mul == 0 {
            break;
        }

        let skipped = skip_paragraph_whitespace(&mut it);

        if !skipped {
            let forward;
            let mut paragraph = false;
            loop {
                let Some(c) = it.next() else {
                    forward = false;
                    break;
                };
                if matches!(c.grapheme(), "." | "!" | "?") {
                    forward = true;
                    break;
                }
                if track_paragraph_fwd(&c, &mut paragraph, &mut it) {
                    forward = false;
                    break;
                }
            }
            if forward {
                skip_sentence_extra(&mut it);
                if to == TxtObj::A {
                    skip_white(&mut it);
                }
            }
        }

        mul -= 1;
    }

    q_byte_pos(it.text_offset(), state)
}

/// Position of the previous paragraph start.
#[inline]
pub fn q_prev_paragraph(mut mul: u32, state: &TextAreaState) -> TextPosition {
    let mut it = q_text_graphemes(q_cursor(state), state);

    'l: loop {
        if mul == 0 {
            break;
        }

        pskip_paragraph_whitespace(&mut it);

        let mut paragraph = false;
        loop {
            let Some(c) = it.prev() else {
                break 'l;
            };
            if track_paragraph_back(&c, &mut paragraph, &mut it) {
                break;
            }
        }

        mul -= 1;
    }

    q_byte_pos(it.text_offset(), state)
}

/// Position of the next paragraph.
#[inline]
pub fn q_next_paragraph(mut mul: u32, to: TxtObj, state: &TextAreaState) -> TextPosition {
    let mut it = q_text_graphemes(q_cursor(state), state);

    'l: loop {
        if mul == 0 {
            break;
        }

        skip_paragraph_whitespace(&mut it);

        let mut paragraph = false;
        loop {
            let Some(c) = it.next() else {
                break 'l;
            };
            if track_paragraph_fwd(&c, &mut paragraph, &mut it) {
                if to == TxtObj::A {
                    skip_paragraph_whitespace(&mut it);
                }
                break;
            }
        }

        mul -= 1;
    }

    q_byte_pos(it.text_offset(), state)
}

/// Single char find.
#[inline]
pub fn q_find_fwd(
    mul: u32,
    term: char,
    state: &TextAreaState,
    vi: &mut VI,
) -> Option<TextPosition> {
    vi.meta_change |= META_FINDS;
    q_find(&mut vi.finds, term, Direction::Forward, Find::Find, state);
    q_find_idx(&mut vi.finds, mul, Direction::Forward, state);

    if let Some(i) = vi.finds.idx {
        let pos = q_byte_pos(vi.finds.list[i].0.end, state);
        Some(pos)
    } else {
        None
    }
}

/// Single char find.
#[inline]
pub fn q_find_back(
    mul: u32,
    term: char,
    state: &TextAreaState,
    vi: &mut VI,
) -> Option<TextPosition> {
    vi.meta_change |= META_FINDS;
    q_find(&mut vi.finds, term, Direction::Backward, Find::Find, state);
    q_find_idx(&mut vi.finds, mul, Direction::Forward, state);

    if let Some(i) = vi.finds.idx {
        let pos = q_byte_pos(vi.finds.list[i].0.end, state);
        Some(pos)
    } else {
        None
    }
}

/// Single char find.
#[inline]
pub fn q_till_fwd(
    mul: u32,
    term: char,
    state: &TextAreaState,
    vi: &mut VI,
) -> Option<TextPosition> {
    vi.meta_change |= META_FINDS;
    q_find(&mut vi.finds, term, Direction::Forward, Find::Till, state);
    q_find_idx(&mut vi.finds, mul, Direction::Forward, state);

    if let Some(i) = vi.finds.idx {
        let pos = q_byte_pos(vi.finds.list[i].0.start, state);
        Some(pos)
    } else {
        None
    }
}

/// Single char find.
#[inline]
pub fn q_till_back(
    mul: u32,
    term: char,
    state: &TextAreaState,
    vi: &mut VI,
) -> Option<TextPosition> {
    vi.meta_change |= META_FINDS;
    q_find(&mut vi.finds, term, Direction::Backward, Find::Till, state);
    q_find_idx(&mut vi.finds, mul, Direction::Forward, state);

    if let Some(i) = vi.finds.idx {
        let pos = q_byte_pos(vi.finds.list[i].0.start, state);
        Some(pos)
    } else {
        None
    }
}

/// Changes the find index backwards.
#[inline]
pub fn q_find_repeat_fwd(mul: u32, state: &TextAreaState, vi: &mut VI) -> Option<TextPosition> {
    let Some(last_term) = vi.finds.term else {
        return None;
    };

    let last_dir = vi.finds.dir;
    let last_find = vi.finds.find;

    vi.meta_change |= META_FINDS;
    q_find(&mut vi.finds, last_term, last_dir, last_find, state);
    q_find_idx(&mut vi.finds, mul, Direction::Forward, state);

    let dir = vi.finds.dir.mul(Direction::Forward);

    if let Some(idx) = vi.finds.idx {
        let pos = if vi.finds.find == Find::Till {
            if dir == Direction::Backward {
                q_byte_pos(vi.finds.list[idx].0.start, state)
            } else {
                q_byte_pos(vi.finds.list[idx].0.start, state)
            }
        } else {
            if dir == Direction::Backward {
                q_byte_pos(vi.finds.list[idx].0.end, state)
            } else {
                q_byte_pos(vi.finds.list[idx].0.end, state)
            }
        };
        Some(pos)
    } else {
        None
    }
}

/// Changes the find index backwards.
#[inline]
pub fn q_find_repeat_back(mul: u32, state: &TextAreaState, vi: &mut VI) -> Option<TextPosition> {
    let Some(last_term) = vi.finds.term else {
        return None;
    };

    let last_dir = vi.finds.dir;
    let last_find = vi.finds.find;

    q_find(&mut vi.finds, last_term, last_dir, last_find, state);
    q_find_idx(&mut vi.finds, mul, Direction::Backward, state);

    let dir = vi.finds.dir.mul(Direction::Backward);

    if let Some(idx) = vi.finds.idx {
        let pos = if vi.finds.find == Find::Till {
            if dir == Direction::Backward {
                q_byte_pos(vi.finds.list[idx].0.start, state)
            } else {
                q_byte_pos(vi.finds.list[idx].0.start, state)
            }
        } else {
            if dir == Direction::Backward {
                q_byte_pos(vi.finds.list[idx].0.end, state)
            } else {
                q_byte_pos(vi.finds.list[idx].0.end, state)
            }
        };
        Some(pos)
    } else {
        None
    }
}

/// Search forward for the current word as search term.
#[inline]
pub fn q_search_word_fwd(
    mul: u32,
    state: &TextAreaState,
    vi: &mut VI,
) -> Result<Option<TextRange>, VimError> {
    let start = qq_word_start(state);
    let end = qq_word_end(state);
    let term = q_range_str(TextRange::from(start..end), state);

    vi.meta_change |= META_MATCHES;
    q_search(&mut vi.matches, &term, Direction::Forward, false, state)?;
    q_search_idx(&mut vi.matches, mul, Direction::Forward, state);
    Ok(q_current_search_idx(state, vi))
}

/// Search backward for the current word as search term.
#[inline]
pub fn q_search_word_back(
    mul: u32,
    state: &TextAreaState,
    vi: &mut VI,
) -> Result<Option<TextRange>, VimError> {
    let start = qq_word_start(state);
    let end = qq_word_end(state);
    let term = q_range_str(TextRange::from(start..end), state);

    vi.meta_change |= META_MATCHES;
    q_search(&mut vi.matches, &term, Direction::Backward, false, state)?;
    q_search_idx(&mut vi.matches, mul, Direction::Forward, state);
    Ok(q_current_search_idx(state, vi))
}

/// Get the TextPosition of the current word start.
#[inline]
fn qq_word_start(state: &TextAreaState) -> TextPosition {
    let mut it = q_text_graphemes(q_cursor(state), state);

    if let Some(c) = it.prev() {
        if is_alphanumeric(&c) {
            pskip_alpha(&mut it);
        } else if is_whitespace(&c) {
            it.next();
            // noop
        } else {
            pskip_char(&mut it, c);
        }
    }

    q_byte_pos(it.text_offset(), state)
}

/// Get the TextPosition of the current word end.
#[inline]
fn qq_word_end(state: &TextAreaState) -> TextPosition {
    let mut it = q_text_graphemes(q_cursor(state), state);

    if let Some(c) = it.next() {
        if is_alphanumeric(&c) {
            skip_alpha(&mut it);
        } else if is_whitespace(&c) {
            it.prev();
            // noop
        } else {
            skip_char(&mut it, c);
        }
    }

    q_byte_pos(it.text_offset(), state)
}

/// Search backward and get the matching TextPosition.
#[inline]
pub fn q_search_back(
    mul: u32,
    term: &str,
    tmp: bool,
    state: &TextAreaState,
    vi: &mut VI,
) -> Result<Option<TextRange>, VimError> {
    vi.meta_change |= META_MATCHES;
    q_search(&mut vi.matches, term, Direction::Backward, tmp, state)?;
    q_search_idx(&mut vi.matches, mul, Direction::Forward, state);
    Ok(q_current_search_idx(state, vi))
}

/// Search forward and get the matching TextPosition.
#[inline]
pub fn q_search_fwd(
    mul: u32,
    term: &str,
    tmp: bool,
    state: &TextAreaState,
    vi: &mut VI,
) -> Result<Option<TextRange>, VimError> {
    vi.meta_change |= META_MATCHES;
    q_search(&mut vi.matches, term, Direction::Forward, tmp, state)?;
    q_search_idx(&mut vi.matches, mul, Direction::Forward, state);
    Ok(q_current_search_idx(state, vi))
}

/// Get the previous match TextPosition.
#[inline]
pub fn q_search_repeat_back(mul: u32, state: &TextAreaState, vi: &mut VI) -> Option<TextRange> {
    if vi.matches.term.is_none() {
        return None;
    }
    vi.meta_change |= META_MATCHES;
    q_search_idx(&mut vi.matches, mul, Direction::Backward, state);
    q_current_search_idx(state, vi)
}

/// Get the next match TextPosition.
#[inline]
pub fn q_search_repeat_fwd(mul: u32, state: &TextAreaState, vi: &mut VI) -> Option<TextRange> {
    if vi.matches.term.is_none() {
        return None;
    }
    vi.meta_change |= META_MATCHES;
    q_search_idx(&mut vi.matches, mul, Direction::Forward, state);
    q_current_search_idx(state, vi)
}

/// TextPosition of the current match.
#[inline]
pub fn q_current_search_idx(state: &TextAreaState, vi: &mut VI) -> Option<TextRange> {
    if let Some(idx) = vi.matches.idx {
        Some(
            state
                .value
                .byte_range(vi.matches.list[idx].0.clone())
                .expect("valid-range"),
        )
    } else {
        None
    }
}

///
#[inline]
pub fn q_line_break_and_leading_space(state: &TextAreaState) -> TextRange {
    let c = q_cursor(state);
    let width = q_line_width(c.y, state);

    let start = TextPosition::new(width, c.y);

    let mut it = q_text_graphemes(start, state);
    skip_white(&mut it);
    let end = q_byte_pos(it.text_offset(), state);

    TextRange::new(start, end)
}

/// Skip backwards over whitespace between paragraphs.
#[inline]
fn pskip_paragraph_whitespace<'a, C: Cursor<Item = Grapheme<'a>>>(it: &mut C) -> bool {
    let mut skipped = false;
    loop {
        let Some(c) = it.prev() else {
            break;
        };
        if !is_whitespace(&c) && !is_linebreak(&c) {
            it.next();
            break;
        }
        skipped = true;
    }
    skipped
}

/// Skip forwards over whitespace between paragraphs.
#[inline]
fn skip_paragraph_whitespace<'a, C: Cursor<Item = Grapheme<'a>>>(it: &mut C) -> bool {
    let mut skipped = false;
    loop {
        let Some(c) = it.next() else {
            break;
        };
        if !is_whitespace(&c) && !is_linebreak(&c) {
            it.prev();
            break;
        }
        skipped = true;
    }

    skipped
}

///
#[inline]
fn track_paragraph_fwd<'a, C: Cursor<Item = Grapheme<'a>>>(
    c: &Grapheme,
    track: &mut bool,
    it: &mut C,
) -> bool {
    if is_linebreak(c) {
        if !*track {
            *track = true;
            false
        } else {
            it.prev();
            loop {
                let Some(d) = it.prev() else {
                    break;
                };
                if is_linebreak(&d) {
                    break;
                }
            }
            true
        }
    } else if !is_whitespace(c) {
        *track = false;
        false
    } else {
        // keep state
        false
    }
}

///
#[inline]
fn track_paragraph_back<'a, C: Cursor<Item = Grapheme<'a>>>(
    c: &Grapheme,
    track: &mut bool,
    it: &mut C,
) -> bool {
    if is_linebreak(c) {
        if !*track {
            *track = true;
            false
        } else {
            it.next();
            loop {
                let Some(d) = it.next() else {
                    break;
                };
                if is_linebreak(&d) {
                    // it.prev(); don't include linebreak.
                    break;
                }
            }
            true
        }
    } else if !is_whitespace(c) {
        *track = false;
        false
    } else {
        // keep state
        false
    }
}

/// Skip backwards until something alphanumeric.
#[inline]
fn pskip_alpha<'a, C: Cursor<Item = Grapheme<'a>>>(it: &mut C) {
    loop {
        let Some(c) = it.prev() else {
            break;
        };
        if !is_alphanumeric(&c) {
            it.next();
            break;
        }
    }
}

/// Skip forwards until something alphanumeric.
#[inline]
fn skip_alpha<'a, C: Cursor<Item = Grapheme<'a>>>(it: &mut C) {
    loop {
        let Some(c) = it.next() else {
            break;
        };
        if !is_alphanumeric(&c) {
            it.prev();
            break;
        }
    }
}

/// Skip backwards until some char.
#[inline]
fn pskip_char<'a, C: Cursor<Item = Grapheme<'a>>>(it: &mut C, cc: Grapheme) {
    loop {
        let Some(c) = it.prev() else {
            break;
        };
        if c != cc {
            it.next();
            break;
        }
    }
}

/// Skip forward until some char.
#[inline]
fn skip_char<'a, C: Cursor<Item = Grapheme<'a>>>(it: &mut C, cc: Grapheme) {
    loop {
        let Some(c) = it.next() else {
            break;
        };
        if c != cc {
            it.prev();
            break;
        }
    }
}

/// Skip backwards over whitespace.
#[inline]
fn pskip_white<'a, C: Cursor<Item = Grapheme<'a>>>(it: &mut C) {
    loop {
        let Some(c) = it.prev() else {
            break;
        };
        if !is_whitespace(&c) {
            it.next();
            break;
        }
    }
}

/// Skip forwards over whitespace.
#[inline]
fn skip_white<'a, C: Cursor<Item = Grapheme<'a>>>(it: &mut C) {
    loop {
        let Some(c) = it.next() else {
            break;
        };
        if !is_whitespace(&c) {
            it.prev();
            break;
        }
    }
}

/// Skip the cursor backwards until it sees whitespace.
#[inline]
fn pskip_nonwhite<'a, C: Cursor<Item = Grapheme<'a>>>(it: &mut C) {
    loop {
        let Some(c) = it.prev() else {
            break;
        };
        if is_whitespace(&c) || is_linebreak(&c) {
            it.next();
            break;
        }
    }
}

/// Skip the cursor forwards until it sees whitespace.
#[inline]
fn skip_nonwhite<'a, C: Cursor<Item = Grapheme<'a>>>(it: &mut C) {
    loop {
        let Some(c) = it.next() else {
            break;
        };
        if is_whitespace(&c) || is_linebreak(&c) {
            it.prev();
            break;
        }
    }
}

/// Skip the cursor backwards to some special chars.
#[inline]
fn pskip_sentence_extra<'a, C: Cursor<Item = Grapheme<'a>>>(it: &mut C) {
    loop {
        let Some(c) = it.prev() else {
            break;
        };
        if c.grapheme() != ")" && c.grapheme() != "]" && c.grapheme() != "\"" && c.grapheme() != "'"
        {
            it.next();
            break;
        }
    }
}

/// Skip the cursor forwards to some special chars.
#[inline]
fn skip_sentence_extra<'a, C: Cursor<Item = Grapheme<'a>>>(it: &mut C) {
    loop {
        let Some(c) = it.next() else {
            break;
        };
        if c.grapheme() != ")" && c.grapheme() != "]" && c.grapheme() != "\"" && c.grapheme() != "'"
        {
            it.prev();
            break;
        }
    }
}

/// Is this alphanumeric.
#[inline]
pub fn is_alphanumeric(g: &Grapheme<'_>) -> bool {
    g.grapheme()
        .chars()
        .next()
        .map(|v| v.is_alphanumeric() || v == '_')
        .unwrap_or(false)
}

/// Is this some whitespace.
#[inline]
pub fn is_whitespace(g: &Grapheme<'_>) -> bool {
    g.grapheme()
        .chars()
        .next()
        .map(|v| match v {
            '\x0a' | '\x0b' | '\x0c' | '\x0d' => false,
            c => c.is_whitespace(),
        })
        .unwrap_or(false)
}

/// Is this a linebreak
#[inline]
pub fn is_linebreak(g: &Grapheme<'_>) -> bool {
    // todo: do actually correct things
    g.grapheme()
        .chars()
        .next()
        .map(|v| match v {
            '\x0a' | '\x0d' => true,
            _ => false,
        })
        .unwrap_or(false)
}

#[inline]
pub fn q_line_width(row: upos_type, state: &TextAreaState) -> upos_type {
    state.value.line_width(row).expect("valid_row")
}

#[inline]
pub fn q_range_str<'a>(range: impl Into<TextRange>, state: &'a TextAreaState) -> Cow<'a, str> {
    state.value.str_slice(range.into()).expect("valid_range")
}

#[inline]
pub fn q_cursor(state: &TextAreaState) -> TextPosition {
    state.value.cursor()
}

#[inline]
pub fn q_len_lines(state: &TextAreaState) -> upos_type {
    state.value.len_lines()
}

#[inline]
pub fn q_clipboard(state: &TextAreaState) -> Option<&dyn Clipboard> {
    state.value.clipboard()
}

#[inline]
pub fn q_graphemes(
    range: impl Into<TextRange>,
    pos: impl Into<TextPosition>,
    state: &TextAreaState,
) -> <TextRope as TextStore>::GraphemeIter<'_> {
    state
        .value
        .graphemes(range.into(), pos.into())
        .expect("valid_args")
}

#[inline]
pub fn q_text_graphemes(
    pos: impl Into<TextPosition>,
    state: &TextAreaState,
) -> <TextRope as TextStore>::GraphemeIter<'_> {
    state.value.text_graphemes(pos.into()).expect("valid-pos")
}

#[inline]
pub fn q_line_graphemes(
    row: upos_type,
    state: &TextAreaState,
) -> <TextRope as TextStore>::GraphemeIter<'_> {
    state.value.line_graphemes(row).expect("valid-pos")
}

#[inline]
pub fn q_byte_pos(byte: usize, state: &TextAreaState) -> TextPosition {
    state.value.byte_pos(byte).expect("valid_pos")
}
