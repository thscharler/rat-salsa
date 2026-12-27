use crate::VI;
use crate::error::VimError;
use crate::handle::motion_op::*;
use crate::handle::query::*;
use crate::vim_data::{Mark, Mode, Motion, Register};
use crate::{STYLE_VISUAL, TextPosition};
use rat_widget::textarea::TextAreaState;

/// Change the visual selection with a motion.
pub fn visual_move(
    mul: u32,
    motion: &Motion,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<(), VimError> {
    if let Some(npos) = motion_as_move(mul, motion, state, vi)? {
        vi.visual.lead = npos.start;
        q_visual_select(state, vi);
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
    q_visual_select(state, vi);
    state.set_cursor(vi.visual.lead, false);
}

/// Switch lead and anchor of the visual selection.
pub fn visual_swap_lead(state: &mut TextAreaState, vi: &mut VI) {
    let anchor = vi.visual.anchor;
    let lead = vi.visual.lead;

    vi.visual.anchor = lead;
    vi.visual.lead = anchor;
    q_visual_select(state, vi);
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

    vi.mode = Mode::Normal;
    vi.visual.clear();
}

/// Begin visual change.
///
/// [end_insert](crate::vi::modes_op::end_insert) does the rest.
/// Most importantly calling [end_visual_change].
pub fn visual_change(state: &mut TextAreaState, vi: &mut VI) {
    let Some((r, _)) = vi.visual.list.first() else {
        vi.mode = Mode::Normal;
        vi.visual.clear();
        return;
    };
    state.remove_style(r.clone(), STYLE_VISUAL);
    let r = state.byte_range(r.clone());
    state.begin_undo_seq(); // ends with visual_multi_change()
    state.delete_range(r);
    state.set_cursor(r.start, false);

    q_set_mark(Mark::ChangeStart, state.cursor(), vi);

    vi.mode = Mode::Insert;
    vi.repeat_insert_text.clear();
}

/// Ends a visual change and applies it to the multi selection.
pub fn end_visual_change(state: &mut TextAreaState, vi: &mut VI) -> Result<bool, VimError> {
    let Some((r, _)) = vi.visual.list.first() else {
        return Err(VimError::InvalidMode);
    };
    let new_cursor = state.byte_pos(r.start);

    // sync back visual selection
    vi.visual.list.clear();
    state.styles_in_match(0..state.len_bytes(), STYLE_VISUAL, &mut vi.visual.list);

    // undo would restore these.
    state.remove_style_fully(STYLE_VISUAL);

    loop {
        let Some((r, _)) = vi.visual.list.pop() else {
            break;
        };
        let r = state.byte_range(r);
        state.delete_range(r);
        state.set_cursor(r.start, false);
        q_insert_str(&vi.repeat_insert_text, state);
    }
    state.end_undo_seq(); // starts with visual_change()

    state.set_cursor(new_cursor, false);

    vi.mode = Mode::Normal;
    vi.visual.clear();

    Ok(true)
}

/// Yank the visual selection to some register.
pub fn visual_yank(register: Register, state: &mut TextAreaState, vi: &mut VI) -> bool {
    // undo would restore these.
    state.remove_style_fully(STYLE_VISUAL);

    if matches!(
        register,
        Register::Sink | Register::Match | Register::Insert | Register::File | Register::Cmd
    ) {
        vi.mode = Mode::Normal;
        vi.visual.clear();
        return true;
    }

    match register {
        Register::Named(r) => {
            let register = (u8::try_from(r).expect("u8") - b'a') as usize;
            vi.yank.named[register].clear();
            for (r, _) in &vi.visual.list {
                let r = state.byte_range(r.clone());
                let text = state.str_slice(r).into_owned();
                vi.yank.named[register].push(text);
            }
        }
        Register::Append(r) => {
            let register = (u8::try_from(r).expect("u8") - b'a') as usize;
            for (r, _) in &vi.visual.list {
                let r = state.byte_range(r.clone());
                let text = state.str_slice(r).into_owned();
                vi.yank.named[register].push(text);
            }
        }
        Register::Numbered(r) => {
            let register = r as usize;
            vi.yank.named[register].clear();
            for (r, _) in &vi.visual.list {
                let r = state.byte_range(r.clone());
                let text = state.str_slice(r).into_owned();
                vi.yank.named[register].push(text);
            }
        }
        Register::Clipboard => {
            let mut text = vi.alloc_tmp();
            for (r, _) in &vi.visual.list {
                let r = state.byte_range(r.clone());
                text.push_str(state.str_slice(r).as_ref());
                text.push('\n');
            }
            if let Some(clip) = state.clipboard() {
                _ = clip.set_string(text.as_ref());
            }
        }
        _ => unreachable!(),
    }

    vi.mode = Mode::Normal;
    vi.visual.clear();

    true
}
