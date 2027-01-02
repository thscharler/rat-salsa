use crate::VI;
use crate::error::VimError;
use crate::event::VimOutcome;
use crate::handle::fix_text_outcome;
use crate::handle::modes_op::{begin_insert, begin_normal, end_visual};
use crate::handle::search_op::*;
use crate::handle::visual_op::*;
use crate::parser::Completeness::Completed;
use crate::parser::{Completeness, Completeness::*, ParseResult, ctrl, parse_visual};
use crate::sync_styles::*;
use crate::vim_data::{CommandState, Motion, Register, Vim};
use rat_widget::event::{ct_event, event_flow};
use rat_widget::textarea::TextAreaState;
use ratatui_crossterm::crossterm::event::Event;
use std::cmp::max;

/// Handle events for visual mode.
pub fn handle_visual(
    event: &Event,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<VimOutcome, VimError> {
    if event.is_key_press() || event.is_key_repeat() {
        vi.meta_change = 0;
    }

    match event {
        ct_event!(keycode press Esc) | ct_event!(key press CONTROL-'c') => event_flow!({
            vi.cmd_text_change = false;
            end_visual(state, vi);
            begin_normal(state, vi);
            sync_styles(state, vi);
            VimOutcome::Changed
        }),

        ct_event!(key press c)
        | ct_event!(key press SHIFT-c)
        | ct_event!(key press CONTROL_ALT-c) => event_flow!({
            vi.cmd_str.push(*c);
            parse_and_execute_visual(state, vi)?
        }),
        ct_event!(keycode press Enter) => event_flow!({
            vi.cmd_str.push('\n');
            parse_and_execute_visual(state, vi)?
        }),
        ct_event!(keycode press Backspace) => event_flow!({
            vi.cmd_str.pop();
            parse_and_execute_visual(state, vi)?
        }),
        ct_event!(key press CONTROL-cc) => event_flow!({
            if let Some(cc) = ctrl::ctrl(*cc) {
                vi.cmd_str.push(cc);
                parse_and_execute_visual(state, vi)?
            } else {
                VimOutcome::Unchanged
            }
        }),

        _ => {}
    }

    event_flow!(handle_visual_navigation(event, state, vi)?);

    Ok(VimOutcome::Continue)
}

/// Arrow keys&company
#[inline(always)]
fn handle_visual_navigation(
    event: &Event,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<VimOutcome, VimError> {
    let r = match event {
        ct_event!(key press CONTROL-'c') => to_change(execute_visual(
            Vim::Yank(1, Register::Clipboard, Motion::Visual),
            Completed,
            state,
            vi,
        )?),
        ct_event!(key press CONTROL-'x') => to_change(execute_visual(
            Vim::Delete(1, Register::Clipboard, Motion::Visual),
            Completed,
            state,
            vi,
        )?),

        ct_event!(keycode press Down) => {
            to_change(execute_visual(
                Vim::Move(1, Motion::Down),
                Completed,
                state,
                vi,
            )?) //
        }
        ct_event!(keycode press Up) => {
            to_change(execute_visual(
                Vim::Move(1, Motion::Up),
                Completed,
                state,
                vi,
            )?) //
        }
        ct_event!(keycode press Left) => {
            to_change(execute_visual(
                Vim::Move(1, Motion::Left),
                Completed,
                state,
                vi,
            )?) //
        }
        ct_event!(keycode press Right) => {
            to_change(execute_visual(
                Vim::Move(1, Motion::Right),
                Completed,
                state,
                vi,
            )?) //
        }

        ct_event!(keycode press PageUp) => {
            to_change(execute_visual(
                Vim::Move(0, Motion::HalfPageUp),
                Completed,
                state,
                vi,
            )?) //
        }
        ct_event!(keycode press PageDown) => {
            to_change(execute_visual(
                Vim::Move(0, Motion::HalfPageDown),
                Completed,
                state,
                vi,
            )?) //
        }
        ct_event!(keycode press Home) => {
            to_change(execute_visual(
                Vim::Move(1, Motion::StartOfLineText),
                Completed,
                state,
                vi,
            )?) //
        }
        ct_event!(keycode press End) => {
            to_change(execute_visual(
                Vim::Move(1, Motion::EndOfLineText),
                Completed,
                state,
                vi,
            )?) //
        }

        ct_event!(keycode press SHIFT-Left) => {
            to_change(execute_visual(
                Vim::Move(1, Motion::Left),
                Completed,
                state,
                vi,
            )?) //
        }
        ct_event!(keycode press SHIFT-Right) => {
            to_change(execute_visual(
                Vim::Move(1, Motion::Right),
                Completed,
                state,
                vi,
            )?) //
        }
        ct_event!(keycode press SHIFT-Up) => {
            to_change(execute_visual(
                Vim::Move(1, Motion::Up),
                Completed,
                state,
                vi,
            )?) //
        }
        ct_event!(keycode press SHIFT-Down) => {
            to_change(execute_visual(
                Vim::Move(1, Motion::Down),
                Completed,
                state,
                vi,
            )?) //
        }
        ct_event!(keycode press SHIFT-PageUp) => {
            to_change(execute_visual(
                Vim::Move(0, Motion::HalfPageUp),
                Completed,
                state,
                vi,
            )?) //
        }
        ct_event!(keycode press SHIFT-PageDown) => {
            to_change(execute_visual(
                Vim::Move(0, Motion::HalfPageDown),
                Completed,
                state,
                vi,
            )?) //
        }
        ct_event!(keycode press SHIFT-Home) => {
            to_change(execute_visual(
                Vim::Move(1, Motion::StartOfLineText),
                Completed,
                state,
                vi,
            )?) //
        }
        ct_event!(keycode press SHIFT-End) => {
            to_change(execute_visual(
                Vim::Move(1, Motion::EndOfLineText),
                Completed,
                state,
                vi,
            )?) //
        }
        _ => VimOutcome::Continue,
    };

    Ok(fix_text_outcome(r, vi))
}

/// Parse a visual command and execute when done.
fn parse_and_execute_visual(
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<VimOutcome, VimError> {
    let cmd_str = vi.take_cmd_str();

    vi.set_timer();
    let cmd = parse_visual(&cmd_str, vi);
    vi.timing("p_visual");

    let r = match cmd {
        Ok(Some((cmd, Preliminary))) => {
            vi.set_cmd_str(cmd_str);
            vi.set_cmd_unknown(String::default());
            vi.cmd_parsed = CommandState::Preliminary;
            to_change(execute_visual(cmd, Preliminary, state, vi)?)
        }
        Ok(Some((cmd, Completed))) => {
            vi.free_cmd_str(cmd_str);
            vi.set_cmd_unknown(String::default());
            vi.cmd_parsed = CommandState::Execute;
            to_change(execute_visual(cmd, Completed, state, vi)?)
        }
        Ok(None) => {
            VimOutcome::Unchanged //
        }
        Err(ParseResult::Invalid) => {
            vi.set_cmd_unknown(cmd_str);
            vi.cmd_parsed = CommandState::Unknown;
            vi.set_last_exec(Vim::None);
            VimOutcome::Invalid
        }
        Err(ParseResult::Incomplete) => {
            vi.set_cmd_str(cmd_str);
            vi.cmd_parsed = CommandState::Incomplete;
            vi.set_last_exec(Vim::None);
            VimOutcome::Incomplete
        }
    };

    Ok(fix_text_outcome(r, vi))
}

/// Execute visual command.
pub fn execute_visual(
    cmd: Vim,
    complete: Completeness,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<bool, VimError> {
    vi.set_timer();

    vi.cmd_text_change = false;
    if is_visual_memo(&cmd) {
        vi.repeat_cmd = cmd.clone();
    }

    let r = if complete == Completed {
        execute_plain_visual(&cmd, state, vi)
    } else {
        execute_preliminary_visual(&cmd, state, vi)
    };

    vi.timing("x_visual");

    vi.set_last_exec(cmd);

    vi.set_timer();
    let s = sync_styles(state, vi);
    vi.timing("sync_styles");

    Ok(max(r?, s))
}

/// Execute visual commands.
fn execute_plain_visual(
    vim: &Vim,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<bool, VimError> {
    Ok(match vim {
        Vim::None => false,
        Vim::Change(_, register, Motion::Visual) => {
            let mut r = false;
            r |= visual_change(*register, state, vi)?;
            r |= end_visual(state, vi);
            r |= begin_insert(state, vi);
            r
        }
        Vim::Delete(_, register, Motion::Visual) => {
            let mut r = false;
            r |= visual_delete(*register, state, vi)?;
            r |= end_visual(state, vi);
            r |= begin_normal(state, vi);
            r
        }
        Vim::Move(mul, m) => visual_move(*mul, m, state, vi)?,
        Vim::VisualSwapDiagonal => visual_swap_diagonal(state, vi),
        Vim::VisualSwapLead => visual_swap_lead(state, vi),
        Vim::Yank(_, register, Motion::Visual) => {
            let mut r = false;
            r |= visual_yank(*register, state, vi)?;
            r |= end_visual(state, vi);
            r |= begin_normal(state, vi);
            r
        }
        _ => return Err(VimError::InvalidCommand),
    })
}

/// Some things can be executed before input of the command is finished.
fn execute_preliminary_visual(
    vim: &Vim,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<bool, VimError> {
    Ok(match vim {
        Vim::None => false,
        Vim::Change(mul, _, Motion::SearchForward(s))
        | Vim::Delete(mul, _, Motion::SearchForward(s))
        | Vim::Move(mul, Motion::SearchForward(s))
        | Vim::Yank(mul, _, Motion::SearchForward(s)) => {
            search_fwd_preview(*mul, s, true, state, vi)?
        }
        Vim::Change(mul, _, Motion::SearchBack(s))
        | Vim::Delete(mul, _, Motion::SearchBack(s))
        | Vim::Move(mul, Motion::SearchBack(s))
        | Vim::Yank(mul, _, Motion::SearchBack(s)) => {
            search_back_preview(*mul, s, true, state, vi)?
        }
        _ => return Err(VimError::InvalidCommand),
    })
}

/// Remember the visual command for repeat?
fn is_visual_memo(vim: &Vim) -> bool {
    match vim {
        Vim::Change(_, _, Motion::Visual) => true,
        _ => false,
    }
}

#[inline]
fn to_change(v: bool) -> VimOutcome {
    if v {
        VimOutcome::Changed
    } else {
        VimOutcome::Unchanged
    }
}
