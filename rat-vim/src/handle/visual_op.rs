use crate::error::VimError;
use crate::handle::core_op::*;
use crate::handle::motion_op::*;
use crate::vim_data::{Mark, Motion, Register, SyncRanges, VSelect};
use crate::{STYLE_INSERT, VI};
use crate::{STYLE_VISUAL, TextPosition};
use rat_widget::textarea::TextAreaState;
use std::cmp::min;

/// Change the visual selection with a motion.
pub fn visual_move(
    mul: u32,
    motion: &Motion,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<(), VimError> {
    if let Some(npos) = motion_as_move(mul, motion, state, vi)? {
        vi.visual.lead = npos.start;
        build_visual_selection(state, vi);
        state.scroll_to_pos(npos.end);
        state.set_cursor(npos.start, false);
    }
    Ok(())
}

/// Swap the diagonal of the visual selection.
pub fn visual_swap_diagonal(state: &mut TextAreaState, vi: &mut VI) {
    let anchor = vi.visual.anchor;
    let lead = vi.visual.lead;

    vi.visual.anchor = TextPosition::new(lead.x, anchor.y);
    vi.visual.lead = TextPosition::new(anchor.x, lead.y);
    build_visual_selection(state, vi);
    state.set_cursor(vi.visual.lead, false);
}

/// Switch lead and anchor of the visual selection.
pub fn visual_swap_lead(state: &mut TextAreaState, vi: &mut VI) {
    let anchor = vi.visual.anchor;
    let lead = vi.visual.lead;

    vi.visual.anchor = lead;
    vi.visual.lead = anchor;
    build_visual_selection(state, vi);
    state.set_cursor(vi.visual.lead, false);
}

/// Delete the visual selection.
pub fn visual_delete(state: &mut TextAreaState, vi: &mut VI) {
    // undo would restore these.
    state.remove_style_fully(STYLE_VISUAL);

    if let Some((vpos, _)) = vi.visual.list.first() {
        let vpos = state.byte_pos(vpos.start);
        q_set_mark(Mark::VisualAnchor, vpos, vi);
        q_set_mark(Mark::ChangeStart, state.cursor(), vi);
        q_set_mark(Mark::ChangeEnd, state.cursor(), vi);
    }
    if let Some((vpos, _)) = vi.visual.list.last() {
        let vpos = state.byte_pos(vpos.start);
        q_set_mark(Mark::VisualAnchor, vpos, vi);
    }

    let mut deleted = Vec::new(); // todo: maybe opt

    state.begin_undo_seq();
    loop {
        let Some((r, _)) = vi.visual.list.pop() else {
            break;
        };
        let r = state.byte_range(r);
        deleted.push(state.str_slice(r).into_owned());
        state.delete_range(r);
    }
    state.end_undo_seq();

    deleted.reverse();
    vi.yank.numbered[0] = deleted.clone();
    vi.yank.numbered[1..=9].rotate_right(1);
    vi.yank.numbered[1] = deleted;
}

/// Begin visual change.
///
/// [end_insert](crate::vi::modes_op::end_insert) does the rest.
/// Most importantly calling [end_visual_change].
pub fn visual_change(state: &mut TextAreaState, vi: &mut VI) {
    let cursor = vi.visual.anchor;

    // need to remove the styles before removal,
    // otherwise they can reappear with an undo
    // along with the deletion.
    state.remove_style_fully(STYLE_VISUAL);

    state.begin_undo_seq();
    for (idx, (bytes, _)) in vi.visual.list.drain(..).enumerate().rev() {
        let range = state.byte_range(bytes.clone());
        state.value.remove_str_range(range).expect("valid-range");
        // enpty ranges are discarded. 1 byte ranges should be ok
        // for what we do here. The range is never checked for valid
        // utf8 sequences or if it's in bounds.
        if idx > 0 {
            state.add_style(bytes.start..bytes.start + 1, STYLE_INSERT);
        }
    }
    state.end_undo_seq();
    state.set_cursor(cursor, false);
}

/// Ends a visual change and applies it to the multi selection.
pub fn end_visual_change(state: &mut TextAreaState, vi: &mut VI) -> bool {
    let cursor = state.cursor();

    state.styles_in_match(0..state.len_bytes(), STYLE_INSERT, &mut vi.insert.inserts);

    state.begin_undo_seq();
    for (r, _) in vi.insert.inserts.drain(..).rev() {
        let pos = state.byte_pos(r.start);
        state.set_cursor(pos, false);
        q_insert_str(&vi.repeat_insert_text, state);
    }
    state.end_undo_seq();

    state.remove_style_fully(STYLE_INSERT);
    state.set_cursor(cursor, false);

    true
}

/// Yank the visual selection to some register.
pub fn visual_yank(register: Register, state: &mut TextAreaState, vi: &mut VI) -> bool {
    match register {
        Register::Named(r) => {
            let register = (u8::try_from(r).expect("u8") - b'a') as usize;
            vi.yank.named[register].clear();
            for (r, _) in vi.visual.list.drain(..) {
                let r = state.byte_range(r.clone());
                let text = state.str_slice(r).into_owned();
                vi.yank.named[register].push(text);
            }
        }
        Register::Append(r) => {
            let register = (u8::try_from(r).expect("u8") - b'a') as usize;
            for (r, _) in vi.visual.list.drain(..) {
                let r = state.byte_range(r.clone());
                let text = state.str_slice(r).into_owned();
                vi.yank.named[register].push(text);
            }
        }
        Register::Numbered(r) => {
            let register = r as usize;
            vi.yank.named[register].clear();
            for (r, _) in vi.visual.list.drain(..) {
                let r = state.byte_range(r.clone());
                let text = state.str_slice(r).into_owned();
                vi.yank.named[register].push(text);
            }
        }
        Register::Clipboard => {
            let mut text = vi.alloc_tmp();
            for (r, _) in vi.visual.list.drain(..) {
                let r = state.byte_range(r.clone());
                text.push_str(state.str_slice(r).as_ref());
                text.push('\n');
            }
            if let Some(clip) = state.clipboard() {
                _ = clip.set_string(text.as_ref());
            }
        }
        Register::Sink
        | Register::Delete
        | Register::Match
        | Register::Insert
        | Register::File
        | Register::Cmd => {
            // noop
        }
    }
    true
}

/// Update the `visual.list` based on `lead` and `anchor`.
#[inline]
pub fn build_visual_selection(state: &mut TextAreaState, vi: &mut VI) {
    vi.visual.sync = SyncRanges::ToTextArea;
    vi.visual.list.clear();
    if vi.visual.mode == VSelect::Block {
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
