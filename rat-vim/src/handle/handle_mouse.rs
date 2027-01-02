use crate::error::VimError;
use crate::event::VimOutcome;
use crate::handle::core_op::*;
use crate::handle::modes_op::*;
use crate::handle::visual_op::*;
use crate::sync_styles::*;
use crate::vim_data::{Mode, VisualSelect};
use crate::{META_VISUAL, VI};
use rat_widget::event::crossterm::event::KeyModifiers;
use rat_widget::event::{HandleEvent, MouseOnly, ScrollOutcome, ct_event};
use rat_widget::focus::HasFocus;
use rat_widget::scrolled::ScrollAreaState;
use rat_widget::text::upos_type;
use rat_widget::textarea::TextAreaState;
use ratatui_crossterm::crossterm::event::Event;
use std::cmp::max;

/// Mouse handling.
/// A bit minimalistic.
pub fn handle_mouse(
    event: &Event,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<VimOutcome, VimError> {
    if state.is_obscured() {
        return Ok(VimOutcome::Continue);
    }

    state.focus.set_dragging(false);
    let mut r = VimOutcome::Continue;
    if matches!(event, Event::Mouse(_)) {
        match vi.mode {
            Mode::Normal => r = handle_normal_mouse(event, state, vi)?,
            Mode::Insert => r = handle_insert_mouse(event, state, vi)?,
            Mode::Visual => r = handle_visual_mouse(event, state, vi)?,
        }
    }
    state.focus.set_dragging(state.mouse.is_drag());

    let mut sas = ScrollAreaState::new()
        .area(state.inner)
        .h_scroll(&mut state.hscroll)
        .v_scroll(&mut state.vscroll)
        .focus(&state.focus);
    let s = match sas.handle(event, MouseOnly) {
        ScrollOutcome::Up(v) => {
            if state.scroll_up(v as upos_type) {
                VimOutcome::Changed
            } else {
                VimOutcome::Continue
            }
        }
        ScrollOutcome::Down(v) => {
            if state.scroll_down(v as upos_type) {
                VimOutcome::Changed
            } else {
                VimOutcome::Continue
            }
        }
        ScrollOutcome::Left(v) => {
            if state.scroll_left(v as upos_type) {
                VimOutcome::Changed
            } else {
                VimOutcome::Continue
            }
        }
        ScrollOutcome::Right(v) => {
            if state.scroll_right(v as upos_type) {
                VimOutcome::Changed
            } else {
                VimOutcome::Continue
            }
        }
        ScrollOutcome::VPos(v) => {
            if state.scroll_to_row(v as upos_type) {
                VimOutcome::Changed
            } else {
                VimOutcome::Continue
            }
        }
        ScrollOutcome::HPos(v) => {
            if state.scroll_to_col(v as upos_type) {
                VimOutcome::Changed
            } else {
                VimOutcome::Continue
            }
        }
        _ => VimOutcome::Continue,
    };

    let t = if sync_styles(state, vi) {
        VimOutcome::Changed
    } else {
        VimOutcome::Unchanged
    };

    Ok(max(r, max(s, t)))
}

fn handle_insert_mouse(
    event: &Event,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<VimOutcome, VimError> {
    match event {
        ct_event!(mouse any for m) if state.mouse.drag(state.inner, m) => {
            if insert_drag(m.column, m.row, state, vi)? {
                return Ok(VimOutcome::Changed);
            }
        }
        ct_event!(mouse down Left for column,row) => {
            if state.inner.contains((*column, *row).into()) {
                if insert_click(*column, *row, state, vi)? {
                    return Ok(VimOutcome::Changed);
                }
            }
        }
        _ => {}
    }

    Ok(VimOutcome::Continue)
}

fn handle_visual_mouse(
    event: &Event,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<VimOutcome, VimError> {
    match event {
        ct_event!(mouse any for m) if state.mouse.drag(state.inner, m) => {
            if visual_drag(m.column, m.row, state, vi) {
                return Ok(VimOutcome::Changed);
            }
        }
        ct_event!(mouse any for m) if state.mouse.drag2(state.inner, m, KeyModifiers::ALT) => {
            if visual_drag(m.column, m.row, state, vi) {
                return Ok(VimOutcome::Changed);
            }
        }
        ct_event!(mouse down Left for column,row) => {
            if state.inner.contains((*column, *row).into()) {
                if visual_click(*column, *row, state, vi) {
                    return Ok(VimOutcome::Changed);
                }
            }
        }
        ct_event!(mouse down CONTROL-Left for column,row)
        | ct_event!(mouse down SHIFT-Left for column,row) => {
            if state.inner.contains((*column, *row).into()) {
                if visual_drag(*column, *row, state, vi) {
                    return Ok(VimOutcome::Changed);
                }
            }
        }
        ct_event!(mouse down ALT-Left for column,row) => {
            if state.inner.contains((*column, *row).into()) {
                if visual_drag(*column, *row, state, vi) {
                    return Ok(VimOutcome::Changed);
                }
            }
        }
        _ => {}
    }

    Ok(VimOutcome::Continue)
}

fn handle_normal_mouse(
    event: &Event,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<VimOutcome, VimError> {
    match event {
        ct_event!(mouse any for m) if state.mouse.drag(state.inner, m) => {
            if normal_drag(VisualSelect::Chars, state, vi) {
                if visual_drag(m.column, m.row, state, vi) {
                    return Ok(VimOutcome::Changed);
                }
            }
        }
        ct_event!(mouse any for m) if state.mouse.drag2(state.inner, m, KeyModifiers::ALT) => {
            if normal_drag(VisualSelect::Block, state, vi) {
                if visual_drag(m.column, m.row, state, vi) {
                    return Ok(VimOutcome::Changed);
                }
            }
        }
        ct_event!(mouse down Left for column,row) => {
            if state.inner.contains((*column, *row).into()) {
                if normal_click(*column, *row, state, vi) {
                    return Ok(VimOutcome::Changed);
                }
            }
        }
        ct_event!(mouse down CONTROL-Left for column,row)
        | ct_event!(mouse down SHIFT-Left for column,row) => {
            if state.inner.contains((*column, *row).into()) {
                if normal_drag(VisualSelect::Chars, state, vi) {
                    if visual_drag(*column, *row, state, vi) {
                        return Ok(VimOutcome::Changed);
                    }
                }
            }
        }
        ct_event!(mouse down ALT-Left for column,row) => {
            if state.inner.contains((*column, *row).into()) {
                if normal_drag(VisualSelect::Block, state, vi) {
                    if visual_drag(*column, *row, state, vi) {
                        return Ok(VimOutcome::Changed);
                    }
                }
            }
        }
        _ => {}
    }
    Ok(VimOutcome::Continue)
}

fn insert_click(
    mx: u16,
    my: u16,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<bool, VimError> {
    let cx = (mx - state.inner.x) as i16;
    let cy = (my - state.inner.y) as i16;

    if let Some(pos) = state.relative_screen_to_pos((cx, cy)) {
        let mut r = false;
        r |= end_insert(state, vi)?;
        r |= q_set_cursor(pos, state);
        r |= begin_insert(state, vi);
        Ok(r)
    } else {
        Ok(false)
    }
}

fn insert_drag(mx: u16, my: u16, state: &mut TextAreaState, vi: &mut VI) -> Result<bool, VimError> {
    let cx = mx as i16 - state.inner.x as i16;
    let cy = my as i16 - state.inner.y as i16;

    if let Some(pos) = state.relative_screen_to_pos((cx, cy)) {
        let mut r = false;
        r |= end_insert(state, vi)?;
        r |= q_set_cursor(pos, state);
        r |= begin_insert(state, vi);
        Ok(r)
    } else {
        Ok(false)
    }
}

fn normal_click(mx: u16, my: u16, state: &mut TextAreaState, vi: &mut VI) -> bool {
    let cx = (mx - state.inner.x) as i16;
    let cy = (my - state.inner.y) as i16;

    if let Some(pos) = state.relative_screen_to_pos((cx, cy)) {
        vi.meta_change |= META_VISUAL;
        vi.visual.drag_start = Some(pos);
        q_set_cursor(pos, state)
    } else {
        false
    }
}

fn normal_drag(block: VisualSelect, state: &mut TextAreaState, vi: &mut VI) -> bool {
    if let Some(drag_start) = vi.visual.drag_start {
        vi.meta_change |= META_VISUAL;
        vi.visual.anchor = drag_start;
        vi.visual.drag_start = None;
        begin_visual(block, state, vi);
        true
    } else {
        false
    }
}

fn visual_click(mx: u16, my: u16, state: &mut TextAreaState, vi: &mut VI) -> bool {
    let cx = (mx - state.inner.x) as i16;
    let cy = (my - state.inner.y) as i16;

    if let Some(pos) = state.relative_screen_to_pos((cx, cy)) {
        let mut r = false;
        r |= end_visual(state, vi);
        r |= begin_normal(state, vi);
        r |= q_set_cursor(pos, state);
        r
    } else {
        false
    }
}

fn visual_drag(mx: u16, my: u16, state: &mut TextAreaState, vi: &mut VI) -> bool {
    let cx = mx as i16 - state.inner.x as i16;
    let cy = my as i16 - state.inner.y as i16;

    if let Some(pos) = state.relative_screen_to_pos((cx, cy)) {
        vi.meta_change |= META_VISUAL;
        vi.visual.lead = pos;
        build_visual_selection(state, vi);
        q_set_cursor(pos, state)
    } else {
        false
    }
}
