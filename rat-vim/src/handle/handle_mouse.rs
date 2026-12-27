use crate::VI;
use crate::error::VimError;
use crate::handle::modes_op::{begin_insert, begin_visual, end_insert};
use crate::handle::query::q_visual_select;
use crate::handle::styles::sync_styles;
use crate::vim_data::{CommandState, Mode, VSelect, Vim};
use rat_widget::event::crossterm::event::KeyModifiers;
use rat_widget::event::{HandleEvent, MouseOnly, ScrollOutcome, TextOutcome, ct_event};
use rat_widget::focus::HasFocus;
use rat_widget::scrolled::ScrollAreaState;
use rat_widget::text::upos_type;
use rat_widget::textarea::TextAreaState;
use ratatui_crossterm::crossterm::event::Event;
use std::cmp::max;

/// Mouse handling.
/// A bit minimalistic. todo.
pub fn handle_mouse(
    event: &Event,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<TextOutcome, VimError> {
    if state.is_obscured() {
        return Ok(TextOutcome::Continue);
    }

    state.focus.set_dragging(false);
    let mut r = TextOutcome::Continue;
    if matches!(event, Event::Mouse(_)) {
        match vi.mode {
            Mode::Normal => r = normal_mouse(event, state, vi)?,
            Mode::Insert => r = insert_mouse(event, state, vi)?,
            Mode::Visual => r = visual_mouse(event, state, vi)?,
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
                TextOutcome::Changed
            } else {
                TextOutcome::Continue
            }
        }
        ScrollOutcome::Down(v) => {
            if state.scroll_down(v as upos_type) {
                TextOutcome::Changed
            } else {
                TextOutcome::Continue
            }
        }
        ScrollOutcome::Left(v) => {
            if state.scroll_left(v as upos_type) {
                TextOutcome::Changed
            } else {
                TextOutcome::Continue
            }
        }
        ScrollOutcome::Right(v) => {
            if state.scroll_right(v as upos_type) {
                TextOutcome::Changed
            } else {
                TextOutcome::Continue
            }
        }
        ScrollOutcome::VPos(v) => {
            if state.scroll_to_row(v as upos_type) {
                TextOutcome::Changed
            } else {
                TextOutcome::Continue
            }
        }
        ScrollOutcome::HPos(v) => {
            if state.scroll_to_col(v as upos_type) {
                TextOutcome::Changed
            } else {
                TextOutcome::Continue
            }
        }
        _ => TextOutcome::Continue,
    };

    let t = if sync_styles(state, vi) {
        TextOutcome::Changed
    } else {
        TextOutcome::Unchanged
    };

    Ok(max(r, max(s, t)))
}

fn insert_mouse(
    event: &Event,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<TextOutcome, VimError> {
    match event {
        ct_event!(mouse any for m) if state.mouse.drag(state.inner, m) => {
            if insert_drag(m.column, m.row, state, vi)? {
                return Ok(TextOutcome::Changed);
            }
        }
        ct_event!(mouse down Left for column,row) => {
            if state.inner.contains((*column, *row).into()) {
                if insert_click(*column, *row, state, vi)? {
                    return Ok(TextOutcome::Changed);
                }
            }
        }
        _ => {}
    }

    Ok(TextOutcome::Continue)
}

fn visual_mouse(
    event: &Event,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<TextOutcome, VimError> {
    match event {
        ct_event!(mouse any for m) if state.mouse.drag(state.inner, m) => {
            if visual_drag(m.column, m.row, state, vi) {
                return Ok(TextOutcome::Changed);
            }
        }
        ct_event!(mouse any for m) if state.mouse.drag2(state.inner, m, KeyModifiers::ALT) => {
            if visual_drag(m.column, m.row, state, vi) {
                return Ok(TextOutcome::Changed);
            }
        }
        ct_event!(mouse down Left for column,row) => {
            if state.inner.contains((*column, *row).into()) {
                if visual_click(*column, *row, state, vi) {
                    return Ok(TextOutcome::Changed);
                }
            }
        }
        ct_event!(mouse down CONTROL-Left for column,row)
        | ct_event!(mouse down SHIFT-Left for column,row) => {
            if state.inner.contains((*column, *row).into()) {
                if visual_drag(*column, *row, state, vi) {
                    return Ok(TextOutcome::Changed);
                }
            }
        }
        ct_event!(mouse down ALT-Left for column,row) => {
            if state.inner.contains((*column, *row).into()) {
                if visual_drag(*column, *row, state, vi) {
                    return Ok(TextOutcome::Changed);
                }
            }
        }
        _ => {}
    }

    Ok(TextOutcome::Continue)
}

fn normal_mouse(
    event: &Event,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<TextOutcome, VimError> {
    match event {
        ct_event!(mouse any for m) if state.mouse.drag(state.inner, m) => {
            if normal_drag(VSelect::Range, state, vi) {
                if visual_drag(m.column, m.row, state, vi) {
                    return Ok(TextOutcome::Changed);
                }
            }
        }
        ct_event!(mouse any for m) if state.mouse.drag2(state.inner, m, KeyModifiers::ALT) => {
            if normal_drag(VSelect::Block, state, vi) {
                if visual_drag(m.column, m.row, state, vi) {
                    return Ok(TextOutcome::Changed);
                }
            }
        }
        ct_event!(mouse down Left for column,row) => {
            if state.inner.contains((*column, *row).into()) {
                if normal_click(*column, *row, state, vi) {
                    return Ok(TextOutcome::Changed);
                }
            }
        }
        ct_event!(mouse down CONTROL-Left for column,row)
        | ct_event!(mouse down SHIFT-Left for column,row) => {
            if state.inner.contains((*column, *row).into()) {
                if normal_drag(VSelect::Range, state, vi) {
                    if visual_drag(*column, *row, state, vi) {
                        return Ok(TextOutcome::Changed);
                    }
                }
            }
        }
        ct_event!(mouse down ALT-Left for column,row) => {
            if state.inner.contains((*column, *row).into()) {
                if normal_drag(VSelect::Block, state, vi) {
                    if visual_drag(*column, *row, state, vi) {
                        return Ok(TextOutcome::Changed);
                    }
                }
            }
        }
        _ => {}
    }
    Ok(TextOutcome::Continue)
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
        end_insert(state, vi)?;
        state.set_cursor(pos, false);
        begin_insert(state, vi);
        Ok(true)
    } else {
        Ok(false)
    }
}

fn insert_drag(mx: u16, my: u16, state: &mut TextAreaState, vi: &mut VI) -> Result<bool, VimError> {
    let cx = mx as i16 - state.inner.x as i16;
    let cy = my as i16 - state.inner.y as i16;

    if let Some(pos) = state.relative_screen_to_pos((cx, cy)) {
        end_insert(state, vi)?;
        state.set_cursor(pos, false);
        begin_insert(state, vi);
        Ok(true)
    } else {
        Ok(false)
    }
}

fn normal_click(mx: u16, my: u16, state: &mut TextAreaState, vi: &mut VI) -> bool {
    let cx = (mx - state.inner.x) as i16;
    let cy = (my - state.inner.y) as i16;

    if let Some(pos) = state.relative_screen_to_pos((cx, cy)) {
        vi.visual.drag_start = Some(pos);
        state.set_cursor(pos, false);
        true
    } else {
        false
    }
}

fn normal_drag(block: VSelect, state: &mut TextAreaState, vi: &mut VI) -> bool {
    if let Some(drag_start) = vi.visual.drag_start {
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
        vi.mode = Mode::Normal;
        vi.cmd_str.clear();
        vi.cmd_state = CommandState::Execute;
        vi.exec_cmd = Vim::NoOp;
        vi.visual.clear();

        state.set_cursor(pos, false);
        true
    } else {
        false
    }
}

fn visual_drag(mx: u16, my: u16, state: &mut TextAreaState, vi: &mut VI) -> bool {
    let cx = mx as i16 - state.inner.x as i16;
    let cy = my as i16 - state.inner.y as i16;

    if let Some(pos) = state.relative_screen_to_pos((cx, cy)) {
        vi.visual.lead = pos;
        q_visual_select(state, vi);
        state.set_cursor(pos, false);
        true
    } else {
        false
    }
}
