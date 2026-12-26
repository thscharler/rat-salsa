use crate::error::VimError;
use crate::parser::ctrl;
use crate::vim_data::{Direction, Finds, Mark, MarkOpt, Matches, SyncRanges, TxtObj};
use crate::{STYLE_FIND, STYLE_MATCHES, STYLE_VISUAL, VI};
use crate::{TextPosition, upos_type};
use rat_widget::text::{Cursor, Grapheme, TextRange};
use rat_widget::textarea::TextAreaState;
use regex_cursor::engines::dfa::{Regex, find_iter};
use regex_cursor::{Input, RopeyCursor};
use std::cmp::min;

/// Get the position for moving left.
#[inline]
pub fn q_move_left(mul: u32, state: &mut TextAreaState) -> TextPosition {
    let mut pos = state.cursor();
    if pos.x == 0 {
        if pos.y > 0 {
            pos.y = pos.y.saturating_sub(1);
            pos.x = state.line_width(pos.y);
        }
    } else {
        pos.x = pos.x.saturating_sub(mul as upos_type);
    }
    pos
}

/// Get the position for moving right.
#[inline]
pub fn q_move_right(mul: u32, state: &mut TextAreaState) -> TextPosition {
    let mut pos = state.cursor();
    let c_line_width = state.line_width(pos.y);
    if pos.x == c_line_width {
        if pos.y + 1 < state.len_lines() {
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
pub fn q_move_up(mul: u32, state: &mut TextAreaState) -> TextPosition {
    let pos = state.cursor();
    if let Some(mut scr_cursor) = state.pos_to_relative_screen(pos) {
        scr_cursor.1 -= mul as i16;
        if let Some(npos) = state.relative_screen_to_pos(scr_cursor) {
            npos
        } else {
            pos
        }
    } else {
        pos
    }
}

/// Get the position for moving down.
#[inline]
pub fn q_move_down(mul: u32, state: &mut TextAreaState) -> TextPosition {
    let pos = state.cursor();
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
pub fn q_half_page_up(mul: u32, state: &mut TextAreaState, vi: &mut VI) -> TextPosition {
    if vi.page.0 != state.vertical_page() {
        vi.page = (state.vertical_page(), state.vertical_page() / 2);
    }
    if mul != 0 {
        vi.page.1 = mul;
    }

    q_move_up(vi.page.1, state)
}

/// Get the position of half a page down.
#[inline]
pub fn q_half_page_down(mul: u32, state: &mut TextAreaState, vi: &mut VI) -> TextPosition {
    if vi.page.0 != state.vertical_page() {
        vi.page = (state.vertical_page(), state.vertical_page() / 2);
    }
    if mul != 0 {
        vi.page.1 = mul;
    }

    q_move_down(vi.page.1, state)
}

/// Get the position of the given column.
#[inline]
pub fn q_col(mul: u32, state: &TextAreaState) -> TextPosition {
    let c = state.cursor();
    if mul as upos_type <= state.line_width(c.y) {
        TextPosition::new(mul as upos_type, c.y)
    } else {
        TextPosition::new(state.line_width(c.y), c.y)
    }
}

/// Get the position of the given line.
#[inline]
pub fn q_line(mul: u32, state: &TextAreaState) -> TextPosition {
    let line = min(
        mul.saturating_sub(1) as upos_type,
        state.len_lines().saturating_sub(1),
    );
    TextPosition::new(0, line)
}

/// Get the position of the text given as a percentage of lines.
#[inline]
pub fn q_line_percent(mul: u32, state: &TextAreaState) -> TextPosition {
    let len = state.len_lines() as u64;
    let pc = min(mul.saturating_sub(1), 100) as u64;
    let line = ((len * pc) / 100) as u32;
    TextPosition::new(0, line)
}

/// Query the position of the matching brace, bracket, square bracket and
/// angled bracket starting at the current position.
#[inline]
pub fn q_matching_brace(state: &mut TextAreaState) -> Option<TextPosition> {
    let mut it = state.text_graphemes(state.cursor());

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
    Some(state.byte_pos(it.text_offset()))
}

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
                vi.marks.list[c as usize - 'a' as usize]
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
            vi.marks.visual_anchor
        }
        Mark::VisualLead => {
            opt = MarkOpt::Position;
            vi.marks.visual_lead
        }
        Mark::ChangeStart => {
            opt = MarkOpt::Position;
            vi.marks.change_idx = vi.marks.change.len();
            vi.marks.change.last().cloned().map(|(v, _)| v)
        }
        Mark::ChangeEnd => {
            opt = MarkOpt::Position;
            vi.marks.change_idx = vi.marks.change.len();
            vi.marks.change.last().cloned().map(|(_, v)| v)
        }
        Mark::Jump => {
            opt = MarkOpt::Position;
            vi.marks.jump_idx = vi.marks.jump.len();
            vi.marks.jump.last().cloned()
        }
    };

    let Some(mark_pos) = mark_pos else {
        return None;
    };
    if opt == MarkOpt::Line {
        let mut it = state.line_graphemes(mark_pos.y);
        loop {
            let Some(c) = it.next() else {
                break;
            };
            if !is_whitespace(&c) {
                it.prev();
                break;
            }
        }
        Some(state.byte_pos(it.text_offset()))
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
pub fn q_end_of_file(state: &mut TextAreaState) -> TextPosition {
    let y = state.len_lines().saturating_sub(1);
    TextPosition::new(state.line_width(y), y)
}

/// Start position of the current word.
#[inline]
pub fn q_start_of_word(to: TxtObj, state: &TextAreaState) -> TextPosition {
    let mut it = state.text_graphemes(state.cursor());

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

    let mut it = state.text_graphemes(state.cursor());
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

    state.byte_pos(it.text_offset())
}

/// End position of the current word.
#[inline]
pub fn q_end_of_word(mut mul: u32, to: TxtObj, state: &TextAreaState) -> TextPosition {
    let mut it = state.text_graphemes(state.cursor());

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

    state.byte_pos(it.text_offset())
}

/// Start position of the next word.
#[inline]
pub fn q_next_word_start(mut mul: u32, state: &TextAreaState) -> TextPosition {
    let mut it = state.text_graphemes(state.cursor());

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

    state.byte_pos(it.text_offset())
}

/// Start position of the previous word.
#[inline]
pub fn q_prev_word_start(mut mul: u32, state: &TextAreaState) -> TextPosition {
    let mut it = state.text_graphemes(state.cursor());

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

    state.byte_pos(it.text_offset())
}

/// End position of the next word.
#[inline]
pub fn q_next_word_end(mut mul: u32, state: &TextAreaState) -> TextPosition {
    let mut it = state.text_graphemes(state.cursor());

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

    state.byte_pos(it.text_offset())
}

/// End position of the previous word.
#[inline]
pub fn q_prev_word_end(mut mul: u32, state: &TextAreaState) -> TextPosition {
    let mut it = state.text_graphemes(state.cursor());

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

    state.byte_pos(it.text_offset())
}

/// Start position of the current WORD.
#[inline]
pub fn q_start_of_bigword(to: TxtObj, state: &TextAreaState) -> TextPosition {
    let mut it = state.text_graphemes(state.cursor());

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

    let mut it = state.text_graphemes(state.cursor());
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

    state.byte_pos(it.text_offset())
}

/// End position of the current WORD:
#[inline]
pub fn q_end_of_bigword(mut mul: u32, to: TxtObj, state: &TextAreaState) -> TextPosition {
    let mut it = state.text_graphemes(state.cursor());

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

    state.byte_pos(it.text_offset())
}

/// Start position of the next WORD:
#[inline]
pub fn q_next_bigword_start(mut mul: u32, state: &TextAreaState) -> TextPosition {
    let mut it = state.text_graphemes(state.cursor());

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

    state.byte_pos(it.text_offset())
}

/// Start position of the previous WORD.
#[inline]
pub fn q_prev_bigword_start(mut mul: u32, state: &TextAreaState) -> TextPosition {
    let mut it = state.text_graphemes(state.cursor());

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

    state.byte_pos(it.text_offset())
}

/// End position of the next WORD.
#[inline]
pub fn q_next_bigword_end(mut mul: u32, state: &TextAreaState) -> TextPosition {
    let mut it = state.text_graphemes(state.cursor());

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

    state.byte_pos(it.text_offset())
}

/// End position of the previous WORD.
#[inline]
pub fn q_prev_bigword_end(mut mul: u32, state: &TextAreaState) -> TextPosition {
    let mut it = state.text_graphemes(state.cursor());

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

    state.byte_pos(it.text_offset())
}

/// Start of the current line.
#[inline]
pub fn q_start_of_line(state: &mut TextAreaState) -> TextPosition {
    TextPosition::new(0, state.cursor().y)
}

/// Start of the next line.
#[inline]
pub fn q_start_of_next_line(mul: u32, state: &mut TextAreaState) -> TextPosition {
    let y = min(state.cursor().y + mul as upos_type, state.len_lines());
    TextPosition::new(0, y)
}

/// End of line position.
#[inline]
pub fn q_end_of_line(mul: u32, state: &mut TextAreaState) -> TextPosition {
    let y = min(
        state.cursor().y + mul.saturating_sub(1) as upos_type,
        state.len_lines().saturating_sub(1),
    );
    TextPosition::new(state.line_width(y), y)
}

/// Start of text position of the current line.
#[inline]
pub fn q_start_of_text(state: &mut TextAreaState) -> TextPosition {
    let mut it = state.line_graphemes(state.cursor().y);
    loop {
        let Some(c) = it.next() else {
            break;
        };
        if !is_whitespace(&c) {
            break;
        }
    }
    state.byte_pos(it.text_offset())
}

/// End of text position of the current line.
#[inline]
pub fn q_end_of_text(mul: u32, state: &mut TextAreaState) -> TextPosition {
    let y = min(
        state.cursor().y + mul.saturating_sub(1) as upos_type,
        state.len_lines().saturating_sub(1),
    );

    let width = state.line_width(y);
    let mut it = state.graphemes(
        TextPosition::new(0, y)..TextPosition::new(width, y),
        TextPosition::new(width, y),
    );
    loop {
        let Some(c) = it.prev() else {
            break;
        };
        if !is_whitespace(&c) {
            break;
        }
    }

    state.byte_pos(it.text_offset())
}

/// TextPosition of the previous sentence.
#[inline]
pub fn q_prev_sentence(mut mul: u32, to: TxtObj, state: &mut TextAreaState) -> TextPosition {
    let mut it = state.text_graphemes(state.cursor());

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

    state.byte_pos(it.text_offset())
}

/// TextPosition of the start of the next sentence.
#[inline]
pub fn q_next_sentence(mut mul: u32, to: TxtObj, state: &mut TextAreaState) -> TextPosition {
    let mut it = state.text_graphemes(state.cursor());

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

    state.byte_pos(it.text_offset())
}

/// Position of the previous paragraph start.
#[inline]
pub fn q_prev_paragraph(mut mul: u32, state: &mut TextAreaState) -> TextPosition {
    let mut it = state.text_graphemes(state.cursor());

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

    state.byte_pos(it.text_offset())
}

/// Position of the next paragraph.
#[inline]
pub fn q_next_paragraph(mut mul: u32, to: TxtObj, state: &mut TextAreaState) -> TextPosition {
    let mut it = state.text_graphemes(state.cursor());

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

    state.byte_pos(it.text_offset())
}

/// Single char find.
#[inline]
pub fn q_find_fwd(
    mul: u32,
    term: char,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Option<TextPosition> {
    q_find(&mut vi.finds, term, Direction::Forward, false, state);
    q_find_idx(&mut vi.finds, mul, Direction::Forward, state);

    if let Some(i) = vi.finds.idx {
        let pos = state.byte_pos(vi.finds.list[i].0.end);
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
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Option<TextPosition> {
    q_find(&mut vi.finds, term, Direction::Backward, false, state);
    q_find_idx(&mut vi.finds, mul, Direction::Forward, state);

    if let Some(i) = vi.finds.idx {
        let pos = state.byte_pos(vi.finds.list[i].0.end);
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
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Option<TextPosition> {
    q_find(&mut vi.finds, term, Direction::Forward, true, state);
    q_find_idx(&mut vi.finds, mul, Direction::Forward, state);

    if let Some(i) = vi.finds.idx {
        let pos = state.byte_pos(vi.finds.list[i].0.start);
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
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Option<TextPosition> {
    q_find(&mut vi.finds, term, Direction::Backward, true, state);
    q_find_idx(&mut vi.finds, mul, Direction::Forward, state);

    if let Some(i) = vi.finds.idx {
        let pos = state.byte_pos(vi.finds.list[i].0.start);
        Some(pos)
    } else {
        None
    }
}

/// Changes the find index backwards.
#[inline]
pub fn q_find_repeat_fwd(mul: u32, state: &mut TextAreaState, vi: &mut VI) -> Option<TextPosition> {
    let Some(last_term) = vi.finds.term else {
        return None;
    };

    let last_dir = vi.finds.dir;
    let last_till = vi.finds.till;

    q_find(&mut vi.finds, last_term, last_dir, last_till, state);
    q_find_idx(&mut vi.finds, mul, Direction::Forward, state);

    let dir = vi.finds.dir.mul(Direction::Forward);

    if let Some(idx) = vi.finds.idx {
        let pos = if vi.finds.till {
            if dir == Direction::Backward {
                state.byte_pos(vi.finds.list[idx].0.start)
            } else {
                state.byte_pos(vi.finds.list[idx].0.start)
            }
        } else {
            if dir == Direction::Backward {
                state.byte_pos(vi.finds.list[idx].0.end)
            } else {
                state.byte_pos(vi.finds.list[idx].0.end)
            }
        };
        Some(pos)
    } else {
        None
    }
}

/// Changes the find index backwards.
#[inline]
pub fn q_find_repeat_back(
    mul: u32,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Option<TextPosition> {
    let Some(last_term) = vi.finds.term else {
        return None;
    };

    let last_dir = vi.finds.dir;
    let last_till = vi.finds.till;

    q_find(&mut vi.finds, last_term, last_dir, last_till, state);
    q_find_idx(&mut vi.finds, mul, Direction::Backward, state);

    let dir = vi.finds.dir.mul(Direction::Backward);

    if let Some(idx) = vi.finds.idx {
        let pos = if vi.finds.till {
            if dir == Direction::Backward {
                state.byte_pos(vi.finds.list[idx].0.start)
            } else {
                state.byte_pos(vi.finds.list[idx].0.start)
            }
        } else {
            if dir == Direction::Backward {
                state.byte_pos(vi.finds.list[idx].0.end)
            } else {
                state.byte_pos(vi.finds.list[idx].0.end)
            }
        };
        Some(pos)
    } else {
        None
    }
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

/// Search forward for the current word as search term.
#[inline]
pub fn q_search_word_fwd(
    mul: u32,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<Option<TextPosition>, VimError> {
    let start = qq_word_start(state);
    let end = qq_word_end(state);
    let term = state.str_slice(TextRange::from(start..end)).to_string();

    q_search(&mut vi.matches, &term, Direction::Forward, false, state)?;
    q_search_idx(&mut vi.matches, mul, Direction::Forward, state);
    Ok(q_current_search_idx(state, vi))
}

/// Search backward for the current word as search term.
#[inline]
pub fn q_search_word_back(
    mul: u32,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<Option<TextPosition>, VimError> {
    let start = qq_word_start(state);
    let end = qq_word_end(state);
    let term = state.str_slice(TextRange::from(start..end)).to_string();

    q_search(&mut vi.matches, &term, Direction::Backward, false, state)?;
    q_search_idx(&mut vi.matches, mul, Direction::Forward, state);
    Ok(q_current_search_idx(state, vi))
}

/// Get the TextPosition of the current word start.
#[inline]
fn qq_word_start(state: &TextAreaState) -> TextPosition {
    let mut it = state.text_graphemes(state.cursor());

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

    state.byte_pos(it.text_offset())
}

/// Get the TextPosition of the current word end.
#[inline]
fn qq_word_end(state: &TextAreaState) -> TextPosition {
    let mut it = state.text_graphemes(state.cursor());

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

    state.byte_pos(it.text_offset())
}

/// Search backward and get the matching TextPosition.
#[inline]
pub fn q_search_back(
    mul: u32,
    term: &str,
    tmp: bool,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<Option<TextPosition>, VimError> {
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
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<Option<TextPosition>, VimError> {
    q_search(&mut vi.matches, term, Direction::Forward, tmp, state)?;
    q_search_idx(&mut vi.matches, mul, Direction::Forward, state);
    Ok(q_current_search_idx(state, vi))
}

/// Get the previous match TextPosition.
#[inline]
pub fn q_search_repeat_back(
    mul: u32,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Option<TextPosition> {
    if vi.matches.term.is_none() {
        return None;
    }
    q_search_idx(&mut vi.matches, mul, Direction::Backward, state);
    q_current_search_idx(state, vi)
}

/// Get the next match TextPosition.
#[inline]
pub fn q_search_repeat_fwd(
    mul: u32,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Option<TextPosition> {
    if vi.matches.term.is_none() {
        return None;
    }
    q_search_idx(&mut vi.matches, mul, Direction::Forward, state);
    q_current_search_idx(state, vi)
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

/// TextPosition of the current match.
#[inline]
pub fn q_current_search_idx(state: &mut TextAreaState, vi: &mut VI) -> Option<TextPosition> {
    if let Some(idx) = vi.matches.idx {
        let pos = state.byte_pos(vi.matches.list[idx].0.start);
        Some(pos)
    } else {
        None
    }
}

/// ??? todo
#[inline]
pub fn q_line_break_and_leading_space(state: &mut TextAreaState) -> TextRange {
    let c = state.cursor();
    let width = state.line_width(c.y);

    let start = TextPosition::new(width, c.y);

    let mut it = state.text_graphemes(start);
    skip_white(&mut it);
    let end = state.byte_pos(it.text_offset());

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

/// ??? todo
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

/// ??? todo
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

/// Insert a string at the beginning of the current line.
#[inline]
pub fn q_prepend_line_str(v: &str, state: &mut TextAreaState) -> bool {
    let mut r = false;
    let c = state.cursor();
    state.begin_undo_seq();
    state.set_cursor(TextPosition::new(0, c.y), false);
    r |= state.insert_newline();
    state.set_cursor(TextPosition::new(0, c.y), false);
    for c in v.chars() {
        r |= q_insert(c, state);
    }
    state.end_undo_seq();
    r
}

/// Insert a string at the next line start.
#[inline]
pub fn q_append_line_str(v: &str, state: &mut TextAreaState) -> bool {
    let mut r = false;
    let c = state.cursor();
    let width = state.line_width(c.y);
    state.begin_undo_seq();
    state.set_cursor(TextPosition::new(width, c.y), false);
    r |= state.insert_newline();
    for c in v.chars() {
        // todo: maybe use insert_str()
        r |= q_insert(c, state);
    }
    state.end_undo_seq();
    r
}

/// Insert one char after the cursor.
#[inline]
pub fn q_append_str(v: &str, state: &mut TextAreaState) -> bool {
    let mut r = false;
    state.begin_undo_seq();
    state.move_right(1, false);
    for c in v.chars() {
        // todo: maybe use insert_str()
        r |= q_insert(c, state);
    }
    state.end_undo_seq();
    r
}

/// Insert at the cursor.
#[inline]
pub fn q_insert_str(v: &str, state: &mut TextAreaState) -> bool {
    let mut r = false;
    state.begin_undo_seq();
    for c in v.chars() {
        // todo: maybe use insert_str()
        r |= q_insert(c, state);
    }
    state.end_undo_seq();
    r
}

/// Insert one char.
///
/// \n, \t, BS, DEL are treated as control characters.
#[inline]
pub fn q_insert(cc: char, state: &mut TextAreaState) -> bool {
    match cc {
        '\n' => state.insert_newline(),
        '\t' => state.insert_tab(),
        ctrl::BS => state.delete_prev_char(),
        ctrl::DEL => state.delete_next_char(),
        _ => state.insert_char(cc),
    }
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
