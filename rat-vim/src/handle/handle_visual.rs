use crate::VI;
use crate::error::VimError;
use crate::handle::search_op::*;
use crate::handle::styles::*;
use crate::handle::visual_op::*;
use crate::parser::Completeness::Completed;
use crate::parser::{Completeness, Completeness::*, ParseResult, ctrl, parse_visual};
use crate::vim_data::{CommandState, Mode, Motion, Register, Vim};
use rat_widget::event::{TextOutcome, ct_event, event_flow};
use rat_widget::textarea::TextAreaState;
use ratatui_crossterm::crossterm::event::Event;
use std::cmp::max;

/// Handle events for visual mode.
pub fn handle_visual(
    event: &Event,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<TextOutcome, VimError> {
    match event {
        ct_event!(keycode press Esc) | ct_event!(key press CONTROL-'c') => event_flow!({
            vi.mode = Mode::Normal;
            vi.cmd_str.clear();
            vi.cmd_state = CommandState::Execute;
            vi.exec_cmd = Vim::NoOp;
            vi.visual.clear();

            sync_styles(state, vi);

            state.scroll_cursor_to_visible();

            TextOutcome::Changed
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
                TextOutcome::Unchanged
            }
        }),

        _ => {}
    }

    event_flow!(handle_visual_navigation(event, state, vi)?);

    Ok(TextOutcome::Continue)
}

/// Arrow keys&company
fn handle_visual_navigation(
    event: &Event,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<TextOutcome, VimError> {
    match event {
        ct_event!(key press CONTROL-'c') => event_flow!({
            execute_visual(
                &Vim::Yank(1, Register::Clipboard, Motion::Visual),
                Completed,
                state,
                vi,
            )?
        }),
        ct_event!(key press CONTROL-'x') => event_flow!({
            execute_visual(
                &Vim::Delete(1, Register::Clipboard, Motion::Visual),
                Completed,
                state,
                vi,
            )?
        }),

        ct_event!(keycode press Down) => event_flow!({
            execute_visual(&Vim::Move(1, Motion::Down), Completed, state, vi)? //
        }),
        ct_event!(keycode press Up) => event_flow!({
            execute_visual(&Vim::Move(1, Motion::Up), Completed, state, vi)? //
        }),
        ct_event!(keycode press Left) => event_flow!({
            execute_visual(&Vim::Move(1, Motion::Left), Completed, state, vi)? //
        }),
        ct_event!(keycode press Right) => event_flow!({
            execute_visual(&Vim::Move(1, Motion::Right), Completed, state, vi)? //
        }),

        ct_event!(keycode press PageUp) => event_flow!({
            execute_visual(&Vim::Move(0, Motion::HalfPageUp), Completed, state, vi)? //
        }),
        ct_event!(keycode press PageDown) => event_flow!({
            execute_visual(&Vim::Move(0, Motion::HalfPageDown), Completed, state, vi)? //
        }),
        ct_event!(keycode press Home) => event_flow!({
            execute_visual(&Vim::Move(1, Motion::StartOfLineText), Completed, state, vi)? //
        }),
        ct_event!(keycode press End) => event_flow!({
            execute_visual(&Vim::Move(1, Motion::EndOfLineText), Completed, state, vi)? //
        }),

        ct_event!(keycode press SHIFT-Left) => {
            event_flow!({ execute_visual(&Vim::Move(1, Motion::Left), Completed, state, vi)? })
        }
        ct_event!(keycode press SHIFT-Right) => {
            event_flow!({ execute_visual(&Vim::Move(1, Motion::Right), Completed, state, vi)? })
        }
        ct_event!(keycode press SHIFT-Up) => event_flow!({
            execute_visual(&Vim::Move(1, Motion::Up), Completed, state, vi)? //
        }),
        ct_event!(keycode press SHIFT-Down) => event_flow!({
            execute_visual(&Vim::Move(1, Motion::Down), Completed, state, vi)? //
        }),
        ct_event!(keycode press SHIFT-PageUp) => event_flow!({
            execute_visual(&Vim::Move(0, Motion::HalfPageUp), Completed, state, vi)? //
        }),
        ct_event!(keycode press SHIFT-PageDown) => event_flow!({
            execute_visual(&Vim::Move(0, Motion::HalfPageDown), Completed, state, vi)? //
        }),
        ct_event!(keycode press SHIFT-Home) => event_flow!({
            execute_visual(&Vim::Move(1, Motion::StartOfLineText), Completed, state, vi)? //
        }),
        ct_event!(keycode press SHIFT-End) => event_flow!({
            execute_visual(&Vim::Move(1, Motion::EndOfLineText), Completed, state, vi)? //
        }),

        _ => {}
    }

    Ok(TextOutcome::Continue)
}

/// Parse a visual command and execute when done.
fn parse_and_execute_visual(
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<TextOutcome, VimError> {
    let cmd_str = vi.take_cmd_str();
    let cmd_displayed = cmd_str.len() > 1;

    let r = match parse_visual(&cmd_str, vi) {
        ParseResult::Continue => {
            vi.cmd_state = CommandState::Unknown;
            vi.free_cmd_str(cmd_str);
            TextOutcome::Changed
        }
        ParseResult::Incomplete => {
            vi.cmd_state = CommandState::Incomplete;
            vi.set_cmd_str(cmd_str);
            TextOutcome::Changed
        }
        ParseResult::Break(cmd, Completed) => {
            vi.cmd_state = CommandState::Execute;
            vi.free_cmd_str(cmd_str);
            let r = execute_visual(&cmd, Completed, state, vi)?;
            vi.set_last_exec(cmd);
            r
        }
        ParseResult::Break(cmd, Preliminary) => {
            vi.cmd_state = CommandState::Execute;
            vi.set_cmd_str(cmd_str);
            let r = execute_visual(&cmd, Preliminary, state, vi)?;
            vi.set_last_exec(cmd);
            r
        }
    };

    let s = if cmd_displayed {
        TextOutcome::Changed
    } else {
        TextOutcome::Continue
    };

    Ok(max(r, s))
}

/// Execute visual command.
pub fn execute_visual(
    cmd: &Vim,
    complete: Completeness,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<TextOutcome, VimError> {
    if is_visual_memo(cmd) {
        vi.repeat_cmd = cmd.clone();
    }

    if complete == Completed {
        execute_plain_visual(cmd, state, vi)
    } else {
        execute_preliminary_visual(cmd, state, vi)
    }
}

/// Execute visual commands.
fn execute_plain_visual(
    vim: &Vim,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<TextOutcome, VimError> {
    let r = match vim {
        Vim::NoOp => TextOutcome::Unchanged,
        Vim::Change(..) => {
            visual_change(state, vi);
            TextOutcome::Changed
        }
        Vim::Delete(..) => {
            visual_delete(state, vi);
            TextOutcome::TextChanged
        }
        Vim::Move(mul, m) => {
            visual_move(*mul, m, state, vi)?;
            TextOutcome::Changed
        }
        Vim::VisualSwapDiagonal => {
            visual_swap_diagonal(state, vi);
            TextOutcome::Changed
        }
        Vim::VisualSwapLead => {
            visual_swap_lead(state, vi);
            TextOutcome::Changed
        }
        Vim::Yank(_, register, _) => {
            visual_yank(*register, state, vi);
            TextOutcome::Changed
        }
        _ => return Err(VimError::InvalidCommand),
    };

    let s = if sync_styles(state, vi) {
        TextOutcome::Changed
    } else {
        TextOutcome::Unchanged
    };

    Ok(max(r, s))
}

/// Some things can be executed before input of the command is finished.
fn execute_preliminary_visual(
    vim: &Vim,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<TextOutcome, VimError> {
    let r = match vim {
        Vim::NoOp => TextOutcome::Unchanged,
        Vim::Change(mul, Motion::SearchForward(s))
        | Vim::Delete(mul, _, Motion::SearchForward(s))
        | Vim::Move(mul, Motion::SearchForward(s))
        | Vim::Yank(mul, _, Motion::SearchForward(s)) => {
            if search_fwd_preview(*mul, s, true, state, vi)? {
                TextOutcome::Changed
            } else {
                TextOutcome::Unchanged
            }
        }
        Vim::Change(mul, Motion::SearchBack(s))
        | Vim::Delete(mul, _, Motion::SearchBack(s))
        | Vim::Move(mul, Motion::SearchBack(s))
        | Vim::Yank(mul, _, Motion::SearchBack(s)) => {
            if search_back_preview(*mul, s, true, state, vi)? {
                TextOutcome::Changed
            } else {
                TextOutcome::Unchanged
            }
        }
        _ => return Err(VimError::InvalidCommand),
    };

    let s = if sync_styles(state, vi) {
        TextOutcome::Changed
    } else {
        TextOutcome::Unchanged
    };

    Ok(max(r, s))
}

/// Remember the visual command for repeat?
fn is_visual_memo(vim: &Vim) -> bool {
    match vim {
        Vim::Change(_, Motion::Visual) => true,
        _ => false,
    }
}
