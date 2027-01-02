use crate::error::VimError;
use crate::handle::common_op::yank_vec;
use crate::handle::core_op::*;
use crate::handle::motion_op::*;
use crate::handle::query::*;
use crate::vim_data::{Mark, Motion, Register, Synchronize, VisualSelect};
use crate::{META_VISUAL, STYLE_INSERT, VI};
use crate::{STYLE_VISUAL, TextPosition};
use rat_widget::textarea::TextAreaState;
use std::cmp::min;
use std::mem;

/// Change the visual selection with a motion.
pub fn visual_move(
    mul: u32,
    motion: &Motion,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<bool, VimError> {
    if let Some(npos) = motion_as_move(mul, motion, state, vi)? {
        let mut r = false;
        vi.meta_change |= META_VISUAL;
        vi.visual.lead = npos.start;
        build_visual_selection(state, vi);
        r |= state.scroll_to_pos(npos.end);
        r |= q_set_cursor(npos.start, state);
        Ok(r)
    } else {
        Ok(false)
    }
}

/// Swap the diagonal of the visual selection.
pub fn visual_swap_diagonal(state: &mut TextAreaState, vi: &mut VI) -> bool {
    let anchor = vi.visual.anchor;
    let lead = vi.visual.lead;

    vi.meta_change |= META_VISUAL;
    vi.visual.anchor = TextPosition::new(lead.x, anchor.y);
    vi.visual.lead = TextPosition::new(anchor.x, lead.y);
    build_visual_selection(state, vi);
    q_set_cursor(vi.visual.lead, state)
}

/// Switch lead and anchor of the visual selection.
pub fn visual_swap_lead(state: &mut TextAreaState, vi: &mut VI) -> bool {
    let anchor = vi.visual.anchor;
    let lead = vi.visual.lead;

    vi.meta_change |= META_VISUAL;
    vi.visual.anchor = lead;
    vi.visual.lead = anchor;
    build_visual_selection(state, vi);
    q_set_cursor(vi.visual.lead, state)
}

/// Delete the visual selection.
pub fn visual_delete(
    register: Register,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<bool, VimError> {
    let mut r = false;
    // undo of deleted text would restore these.
    vi.meta_change |= META_VISUAL;
    state.remove_style_fully(STYLE_VISUAL);

    q_set_mark(Mark::Change, vi.visual.anchor..vi.visual.lead, state, vi);

    let mut deleted = Vec::with_capacity(vi.visual.list.len());

    q_begin_undo(state);
    loop {
        let Some((range, _)) = vi.visual.list.pop() else {
            break;
        };
        let range = state.byte_range(range);
        deleted.push(q_range_str(range, state).to_string());
        r |= state.delete_range(range);
    }
    q_end_undo(state);

    deleted.reverse();
    yank_vec(deleted, register, true, state, vi)?;

    Ok(r)
}

/// Begin visual change.
///
/// [end_insert](crate::vi::modes_op::end_insert) does the rest.
/// Most importantly calling [end_visual_change].
pub fn visual_change(
    register: Register,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<bool, VimError> {
    let mut r = false;
    let cursor = vi.visual.anchor;

    // need to remove the styles before removal,
    // otherwise they can reappear with an undo
    // along with the deletion.
    state.remove_style_fully(STYLE_VISUAL);

    let mut deleted = Vec::with_capacity(vi.visual.list.len());

    q_begin_undo(state);
    for (idx, (bytes, _)) in vi.visual.list.iter().enumerate().rev() {
        let range = state.byte_range(bytes.clone());

        deleted.push(q_range_str(range.clone(), state).to_string());
        r |= state.value.remove_str_range(range).expect("valid-range");
        // enpty ranges are discarded. 1 byte ranges should be ok
        // for what we do here. The range is never checked for valid
        // utf8 sequences or if it's in bounds.
        if idx > 0 {
            state.add_style(bytes.start..bytes.start + 1, STYLE_INSERT);
        }
    }
    q_end_undo(state);
    r |= q_set_cursor(cursor, state);

    deleted.reverse();
    yank_vec(deleted, register, true, state, vi)?;

    Ok(r)
}

/// Ends a visual change and applies it to the multi selection.
pub fn end_visual_change(state: &mut TextAreaState, vi: &mut VI) -> bool {
    let mut r = false;
    let cursor = q_cursor(state);

    let insert = mem::take(&mut vi.insert.insert_text);
    let mut tmp_style = mem::take(&mut vi.tmp.tmp_style);
    state.styles_in_match(0..state.len_bytes(), STYLE_INSERT, &mut tmp_style);

    q_begin_undo(state);
    for (range, _) in tmp_style.drain(..).rev() {
        let pos = state.byte_pos(range.start);
        r |= q_set_cursor(pos, state);
        r |= q_insert_str(&insert, state, vi);
    }
    q_end_undo(state);

    state.remove_style_fully(STYLE_INSERT);
    vi.tmp.tmp_style = tmp_style;
    vi.insert.insert_text = insert;

    r |= q_set_cursor(cursor, state);

    r
}

/// Yank the visual selection to some register.
pub fn visual_yank(
    register: Register,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<bool, VimError> {
    let mut yanked = Vec::with_capacity(vi.visual.list.len());
    for (r, _) in &vi.visual.list {
        let r = state.byte_range(r.clone());
        yanked.push(q_range_str(r, state).to_string());
    }

    yank_vec(yanked, register, false, state, vi)?;

    Ok(false)
}

/// Update the `visual.list` based on `lead` and `anchor`.
#[inline]
pub fn build_visual_selection(state: &TextAreaState, vi: &mut VI) {
    vi.visual.sync = Synchronize::ToTextArea;
    vi.visual.list.clear();
    if vi.visual.mode == VisualSelect::Block {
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
            // skip lines that end before the visual range start.
            if x0 <= width {
                let xx0 = x0;
                let xx1 = min(x1, width);
                let r = state.bytes_at_range((xx0, y)..(xx1, y));
                vi.visual.list.push((r, STYLE_VISUAL));
            }
        }
    } else if vi.visual.mode == VisualSelect::Lines {
        let (begin, end) = if vi.visual.anchor > vi.visual.lead {
            (vi.visual.lead, vi.visual.anchor)
        } else {
            (vi.visual.anchor, vi.visual.lead)
        };

        let begin = TextPosition::new(0, begin.y);
        let end = TextPosition::new(0, end.y + 1);

        let begin = state.byte_at(begin);
        let end = state.byte_at(end);

        vi.visual.list.push((begin.start..end.start, STYLE_VISUAL));
    } else if vi.visual.mode == VisualSelect::Chars {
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
