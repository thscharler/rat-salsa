use crate::VI;
use crate::error::VimError;
use crate::handle::change_op::*;
use crate::handle::handle_visual::execute_visual;
use crate::handle::modes_op::*;
use crate::handle::move_op::*;
use crate::parser::Completeness::Completed;
use crate::parser::ctrl;
use crate::sync_styles::sync_styles;
use crate::vim_data::*;
use rat_widget::event::TextOutcome;
use rat_widget::event::{ct_event, event_flow};
use rat_widget::textarea::TextAreaState;
use ratatui_crossterm::crossterm::event::Event;
use std::cmp::max;

/// Handle events for insert mode.
pub fn handle_insert(
    event: &Event,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<TextOutcome, VimError> {
    match event {
        ct_event!(keycode press Esc) | ct_event!(key press CONTROL-'c') => event_flow!({
            end_insert(state, vi)?;
            begin_normal(state, vi);
            sync_styles(state, vi);
            TextOutcome::TextChanged
        }),

        ct_event!(key press c)
        | ct_event!(key press SHIFT-c)
        | ct_event!(key press CONTROL_ALT-c) => event_flow!({
            to_change(execute_insert(Vim::Char(*c), state, vi)?) //
        }),
        ct_event!(keycode press Tab) => event_flow!({
            to_change(execute_insert(Vim::Char('\t'), state, vi)?) //
        }),
        ct_event!(keycode press Enter) => event_flow!({
            to_change(execute_insert(Vim::Char('\n'), state, vi)?) //
        }),
        ct_event!(keycode press Backspace) => event_flow!({
            to_change(execute_insert(Vim::Char(ctrl::BS), state, vi)?) //
        }),
        ct_event!(keycode press Delete) => event_flow!({
            to_change(execute_insert(
                Vim::Delete(1, Register::Default, Motion::Right),
                state,
                vi,
            )?) //
        }),
        _ => {}
    }

    event_flow!(handle_insert_navigation(event, state, vi)?);

    Ok(TextOutcome::Continue)
}

/// Arrow keys&company
fn handle_insert_navigation(
    event: &Event,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<TextOutcome, VimError> {
    match event {
        ct_event!(key press CONTROL-'v') => event_flow!({
            to_change(execute_insert(
                Vim::Paste(1, Register::Clipboard, PastePos::BeforeChar, PasteOpt::None),
                state,
                vi,
            )?)
        }),
        ct_event!(paste v) => event_flow!({
            if !v.is_empty() {
                let mut buf = vi.tmp.alloc_str();
                buf.push_str(v);
                let cmd = Vim::String(buf);
                to_change(execute_insert(cmd, state, vi)?)
            } else {
                TextOutcome::Unchanged
            }
        }),

        ct_event!(keycode press Down) => event_flow!({
            to_change(execute_insert(Vim::Move(1, Motion::Down), state, vi)?) //
        }),
        ct_event!(keycode press Up) => event_flow!({
            to_change(execute_insert(Vim::Move(1, Motion::Up), state, vi)?) //
        }),
        ct_event!(keycode press Left) => event_flow!({
            to_change(execute_insert(Vim::Move(1, Motion::Left), state, vi)?) //
        }),
        ct_event!(keycode press Right) => event_flow!({
            to_change(execute_insert(Vim::Move(1, Motion::Right), state, vi)?) //
        }),
        ct_event!(keycode press PageUp) => event_flow!({
            to_change(execute_insert(Vim::Move(0, Motion::HalfPageUp), state, vi)?) //
        }),
        ct_event!(keycode press PageDown) => event_flow!({
            to_change(execute_insert(
                Vim::Move(0, Motion::HalfPageDown),
                state,
                vi,
            )?) //
        }),
        ct_event!(keycode press Home) => event_flow!({
            to_change(execute_insert(
                Vim::Move(1, Motion::StartOfLineText),
                state,
                vi,
            )?) //
        }),
        ct_event!(keycode press End) => event_flow!({
            to_change(execute_insert(
                Vim::Move(1, Motion::EndOfLineText),
                state,
                vi,
            )?) //
        }),

        ct_event!(keycode press SHIFT-Left) => event_flow!({
            let mut r = false;
            r |= end_insert(state, vi)?;
            r |= begin_visual(VisualSelect::Chars, state, vi);
            r |= execute_visual(Vim::Move(1, Motion::Left), Completed, state, vi)?;
            to_change(r)
        }),
        ct_event!(keycode press SHIFT-Right) => event_flow!({
            let mut r = false;
            r |= end_insert(state, vi)?;
            r |= begin_visual(VisualSelect::Chars, state, vi);
            r |= execute_visual(Vim::Move(1, Motion::Right), Completed, state, vi)?;
            to_change(r)
        }),
        ct_event!(keycode press SHIFT-Up) => event_flow!({
            let mut r = false;
            r |= end_insert(state, vi)?;
            r |= begin_visual(VisualSelect::Chars, state, vi);
            r |= execute_visual(Vim::Move(1, Motion::Up), Completed, state, vi)?;
            to_change(r)
        }),
        ct_event!(keycode press SHIFT-Down) => event_flow!({
            let mut r = false;
            r |= end_insert(state, vi)?;
            r |= begin_visual(VisualSelect::Chars, state, vi);
            r |= execute_visual(Vim::Move(1, Motion::Down), Completed, state, vi)?;
            to_change(r)
        }),
        ct_event!(keycode press SHIFT-PageUp) => event_flow!({
            let mut r = false;
            r |= end_insert(state, vi)?;
            r |= begin_visual(VisualSelect::Chars, state, vi);
            r |= execute_visual(Vim::Move(0, Motion::HalfPageUp), Completed, state, vi)?;
            to_change(r)
        }),
        ct_event!(keycode press SHIFT-PageDown) => event_flow!({
            let mut r = false;
            r |= end_insert(state, vi)?;
            r |= begin_visual(VisualSelect::Chars, state, vi);
            r |= execute_visual(Vim::Move(0, Motion::HalfPageDown), Completed, state, vi)?;
            to_change(r)
        }),
        ct_event!(keycode press SHIFT-Home) => event_flow!({
            let mut r = false;
            r |= end_insert(state, vi)?;
            r |= begin_visual(VisualSelect::Chars, state, vi);
            r |= execute_visual(Vim::Move(1, Motion::StartOfLineText), Completed, state, vi)?;
            to_change(r)
        }),
        ct_event!(keycode press SHIFT-End) => event_flow!({
            let mut r = false;
            r |= end_insert(state, vi)?;
            r |= begin_visual(VisualSelect::Chars, state, vi);
            r |= execute_visual(Vim::Move(1, Motion::EndOfLineText), Completed, state, vi)?;
            to_change(r)
        }),
        _ => {}
    }
    Ok(TextOutcome::Continue)
}

#[inline]
fn to_change(v: bool) -> TextOutcome {
    if v {
        TextOutcome::Changed
    } else {
        TextOutcome::Unchanged
    }
}

/// Execute a text insert.
///
/// Move commands can be executed during insert too.
/// This is for mapping cursor keys etc.
/// Each move like this stops and restarts the insert.
pub fn execute_insert(cmd: Vim, state: &mut TextAreaState, vi: &mut VI) -> Result<bool, VimError> {
    let r = execute_plain_insert(&cmd, state, vi);
    vi.set_last_exec(cmd);
    let s = sync_styles(state, vi);
    Ok(max(r?, s))
}

fn execute_plain_insert(
    cmd: &Vim,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<bool, VimError> {
    Ok(match &cmd {
        Vim::Char(ch) => insert_char(*ch, state, vi),
        Vim::String(s) => insert_str(s, state, vi),
        Vim::Delete(mul, register, m) => {
            let mut r = false;
            r |= end_insert(state, vi)?;
            r |= delete_text(*mul, *register, m, state, vi)?;
            r |= begin_insert(state, vi);
            r
        }
        Vim::Move(mul, m) => {
            let mut r = false;
            r |= end_insert(state, vi)?;
            r |= move_cursor(*mul, m, state, vi)?;
            r |= begin_insert(state, vi);
            r
        }
        Vim::Paste(mul, register, cursor, opt) => {
            let mut r = false;
            r |= end_insert(state, vi)?;
            r |= paste_text(*mul, *register, *cursor, *opt, state, vi)?;
            r |= begin_insert(state, vi);
            r
        }
        Vim::None => false,
        _ => Err(VimError::InvalidCommand)?,
    })
}
