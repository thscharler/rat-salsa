use crate::VI;
use crate::error::VimError;
use crate::handle::change_op::*;
use crate::handle::handle_visual::execute_visual;
use crate::handle::mark_op::*;
use crate::handle::modes_op::*;
use crate::handle::move_op::*;
use crate::handle::scroll_op::*;
use crate::handle::search_op::*;
use crate::parser::{Completeness, Completeness::*, ParseResult, ctrl, parse_normal};
use crate::sync_styles::*;
use crate::vim_data::{
    BlockCursor, CommandState, History, Motion, PasteOpt, Register, Scrolling, VSelect, Vim,
};
use rat_widget::event::{TextOutcome, ct_event, event_flow};
use rat_widget::textarea::TextAreaState;
use ratatui_crossterm::crossterm::event::Event;
use std::cmp::max;
use std::mem;

/// Handle events for normal mode.
pub fn handle_normal(
    event: &Event,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<TextOutcome, VimError> {
    match event {
        ct_event!(keycode press Esc) | ct_event!(key press CONTROL-'c') => event_flow!({
            end_normal(state, vi);
            begin_normal(state, vi);
            sync_styles(state, vi);
            TextOutcome::Changed
        }),

        ct_event!(key press c)
        | ct_event!(key press SHIFT-c)
        | ct_event!(key press CONTROL_ALT-c) => event_flow!({
            vi.cmd_str.push(*c);
            parse_and_execute_normal(state, vi)?
        }),
        ct_event!(keycode press Enter) => event_flow!({
            vi.cmd_str.push('\n');
            parse_and_execute_normal(state, vi)?
        }),
        ct_event!(keycode press Backspace) => event_flow!({
            vi.cmd_str.pop();
            parse_and_execute_normal(state, vi)?
        }),
        ct_event!(key press CONTROL-cc) => event_flow!({
            if let Some(cc) = ctrl::ctrl(*cc) {
                vi.cmd_str.push(cc);
                parse_and_execute_normal(state, vi)?
            } else {
                TextOutcome::Unchanged
            }
        }),
        _ => {}
    }

    event_flow!(handle_normal_navigation(event, state, vi)?);

    Ok(TextOutcome::Continue)
}

/// Arrow keys&company
fn handle_normal_navigation(
    event: &Event,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<TextOutcome, VimError> {
    match event {
        ct_event!(key press CONTROL-'v') => event_flow!({
            execute_normal(
                Vim::Paste(
                    1,
                    Register::Clipboard,
                    BlockCursor::BeforeChar,
                    PasteOpt::None,
                ),
                Completed,
                state,
                vi,
            )?
        }),

        ct_event!(keycode press Down) => event_flow!({
            execute_normal(Vim::Move(1, Motion::Down), Completed, state, vi)? //
        }),
        ct_event!(keycode press Up) => event_flow!({
            execute_normal(Vim::Move(1, Motion::Up), Completed, state, vi)? //
        }),
        ct_event!(keycode press Left) => event_flow!({
            execute_normal(Vim::Move(1, Motion::Left), Completed, state, vi)? //
        }),
        ct_event!(keycode press Right) => event_flow!({
            execute_normal(Vim::Move(1, Motion::Right), Completed, state, vi)? //
        }),
        ct_event!(keycode press PageUp) => event_flow!({
            execute_normal(Vim::Move(0, Motion::HalfPageUp), Completed, state, vi)? //
        }),
        ct_event!(keycode press PageDown) => event_flow!({
            execute_normal(Vim::Move(0, Motion::HalfPageDown), Completed, state, vi)? //
        }),
        ct_event!(keycode press Home) => event_flow!({
            execute_normal(Vim::Move(1, Motion::StartOfLineText), Completed, state, vi)? //
        }),
        ct_event!(keycode press End) => event_flow!({
            execute_normal(Vim::Move(1, Motion::EndOfLineText), Completed, state, vi)? //
        }),
        ct_event!(keycode press CONTROL-Left) => event_flow!({
            execute_normal(Vim::Move(1, Motion::PrevWordStart), Completed, state, vi)? //
        }),
        ct_event!(keycode press CONTROL-Right) => event_flow!({
            execute_normal(Vim::Move(1, Motion::NextWordStart), Completed, state, vi)? //
        }),
        ct_event!(keycode press CONTROL-Home) => event_flow!({
            execute_normal(Vim::Move(1, Motion::StartOfFile), Completed, state, vi)? //
        }),
        ct_event!(keycode press CONTROL-End) => event_flow!({
            execute_normal(Vim::Move(1, Motion::EndOfFile), Completed, state, vi)? //
        }),

        ct_event!(keycode press SHIFT-Left) => event_flow!({
            end_normal(state, vi);
            begin_visual(VSelect::Range, state, vi);
            execute_visual(Vim::Move(1, Motion::Left), Completed, state, vi)?
        }),
        ct_event!(keycode press SHIFT-Right) => event_flow!({
            end_normal(state, vi);
            begin_visual(VSelect::Range, state, vi);
            execute_visual(Vim::Move(1, Motion::Right), Completed, state, vi)?
        }),
        ct_event!(keycode press SHIFT-Up) => event_flow!({
            end_normal(state, vi);
            begin_visual(VSelect::Range, state, vi);
            execute_visual(Vim::Move(1, Motion::Up), Completed, state, vi)?
        }),
        ct_event!(keycode press SHIFT-Down) => event_flow!({
            end_normal(state, vi);
            begin_visual(VSelect::Range, state, vi);
            execute_visual(Vim::Move(1, Motion::Down), Completed, state, vi)?
        }),
        ct_event!(keycode press SHIFT-PageUp) => event_flow!({
            end_normal(state, vi);
            begin_visual(VSelect::Range, state, vi);
            execute_visual(Vim::Move(0, Motion::HalfPageUp), Completed, state, vi)?
        }),
        ct_event!(keycode press SHIFT-PageDown) => event_flow!({
            end_normal(state, vi);
            begin_visual(VSelect::Range, state, vi);
            execute_visual(Vim::Move(0, Motion::HalfPageDown), Completed, state, vi)?
        }),
        ct_event!(keycode press SHIFT-Home) => event_flow!({
            end_normal(state, vi);
            begin_visual(VSelect::Range, state, vi);
            execute_visual(Vim::Move(1, Motion::StartOfLineText), Completed, state, vi)?
        }),
        ct_event!(keycode press SHIFT-End) => event_flow!({
            end_normal(state, vi);
            begin_visual(VSelect::Range, state, vi);
            execute_visual(Vim::Move(1, Motion::EndOfLineText), Completed, state, vi)?
        }),
        _ => {}
    }

    Ok(TextOutcome::Continue)
}

/// Parse and execute a normal command.
fn parse_and_execute_normal(
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<TextOutcome, VimError> {
    let cmd_str = vi.take_cmd_str();
    let cmd_displayed = cmd_str.len() > 1;

    vi.set_cmd_unknown(String::default());

    let r = match parse_normal(&cmd_str, vi) {
        ParseResult::Continue | ParseResult::Invalid => {
            vi.set_cmd_unknown(cmd_str);
            vi.cmd_parsed = CommandState::Unknown;
            vi.cmd_executed = Vim::None;
            Ok(TextOutcome::Changed)
        }
        ParseResult::Incomplete => {
            vi.set_cmd_str(cmd_str);
            vi.cmd_parsed = CommandState::Incomplete;
            vi.cmd_executed = Vim::None;
            Ok(TextOutcome::Changed)
        }
        ParseResult::Break(cmd, Completed) => {
            vi.free_cmd_str(cmd_str);
            vi.cmd_parsed = CommandState::Execute;
            execute_normal(cmd, Completed, state, vi)
        }
        ParseResult::Break(cmd, Preliminary) => {
            vi.set_cmd_str(cmd_str);
            vi.cmd_parsed = CommandState::Preliminary;
            execute_normal(cmd, Preliminary, state, vi)
        }
    };

    let s = if cmd_displayed {
        TextOutcome::Changed
    } else {
        TextOutcome::Continue
    };

    Ok(max(r?, s))
}

/// Execute a normal command.
pub fn execute_normal(
    cmd: Vim,
    complete: Completeness,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<TextOutcome, VimError> {
    if is_normal_memo(&cmd) {
        vi.repeat_cmd = cmd.clone();
    }

    let r = if let Vim::Repeat(mul) = &cmd {
        let last_cmd = mem::take(&mut vi.repeat_cmd);

        let mut r = Ok(TextOutcome::Changed);
        let mut n = *mul;
        loop {
            if n == 0 {
                break;
            }
            match execute_repeat_normal(&last_cmd, state, vi) {
                Ok(v) => {
                    r = Ok(v);
                }
                Err(e) => {
                    r = Err(e);
                    break;
                }
            }
            n -= 1;
        }
        // reinstate cmd
        vi.repeat_cmd = last_cmd;
        r
    } else {
        if complete == Completed {
            execute_plain_normal(&cmd, state, vi)
        } else {
            execute_preliminary_normal(&cmd, state, vi)
        }
    };

    vi.set_last_exec(cmd);

    let s = if sync_styles(state, vi) {
        TextOutcome::Changed
    } else {
        TextOutcome::Unchanged
    };

    Ok(max(r?, s))
}

/// Some commands can be executed before being finished to produce some preview.
fn execute_preliminary_normal(
    vim: &Vim,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<TextOutcome, VimError> {
    Ok(match vim {
        Vim::None => TextOutcome::Unchanged,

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
    })
}

/// Repeat the last normal command.
fn execute_repeat_normal(
    cmd: &Vim,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<TextOutcome, VimError> {
    Ok(match cmd {
        Vim::None => TextOutcome::Unchanged,
        Vim::Append(mul) => {
            repeat_append(*mul, state, vi);
            TextOutcome::TextChanged
        }
        Vim::AppendLine(mul) => {
            repeat_append_line(*mul, state, vi);
            TextOutcome::TextChanged
        }
        Vim::Change(mul, m) => {
            change_text(*mul, m, state, vi)?;
            repeat_insert(1, state, vi);
            TextOutcome::TextChanged
        }
        Vim::Dedent(_mul) => return Err(VimError::Unimplemented),
        Vim::Delete(mul, register, m) => {
            if delete_text(*mul, *register, m, state, vi)? {
                TextOutcome::TextChanged
            } else {
                TextOutcome::Unchanged
            }
        }
        Vim::Indent(_mul) => return Err(VimError::Unimplemented),
        Vim::Insert(mul) => {
            repeat_insert(*mul, state, vi);
            TextOutcome::TextChanged
        }
        Vim::JoinLines(mul) => {
            if join_line(*mul, state, vi) {
                TextOutcome::TextChanged
            } else {
                TextOutcome::Unchanged
            }
        }
        Vim::Paste(mul, register, cursor, opt) => {
            if paste_text(*mul, *register, *cursor, *opt, state, vi)? {
                TextOutcome::TextChanged
            } else {
                TextOutcome::Unchanged
            }
        }
        Vim::PrependLine(mul) => {
            repeat_prepend_line(*mul, state, vi);
            TextOutcome::TextChanged
        }
        Vim::Replace(mul, c) => {
            if replace_text(*mul, *c, state, vi)? {
                TextOutcome::TextChanged
            } else {
                TextOutcome::Unchanged
            }
        }
        _ => return Err(VimError::InvalidCommand),
    })
}

/// Execute a command in Normal mode.
fn execute_plain_normal(
    cmd: &Vim,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<TextOutcome, VimError> {
    Ok(match cmd {
        Vim::None => TextOutcome::Unchanged,
        Vim::Append(_mul) => {
            end_normal(state, vi);
            append(state, vi);
            begin_insert(state, vi);
            TextOutcome::Changed
        }
        Vim::AppendLine(_mul) => {
            end_normal(state, vi);
            append_line(state, vi);
            begin_insert(state, vi);
            TextOutcome::TextChanged
        }
        Vim::Change(mul, m) => {
            end_normal(state, vi);
            change_text(*mul, m, state, vi)?;
            begin_insert(state, vi);
            TextOutcome::TextChanged
        }
        Vim::Dedent(_mul) => return Err(VimError::Unimplemented),
        Vim::Delete(mul, register, m) => {
            if delete_text(*mul, *register, m, state, vi)? {
                TextOutcome::TextChanged
            } else {
                TextOutcome::Unchanged
            }
        }
        Vim::History(mul, History::NextJump) => {
            jump_history(*mul as i32, state, vi);
            TextOutcome::Changed
        }
        Vim::History(mul, History::PrevJump) => {
            jump_history(-(*mul as i32), state, vi);
            TextOutcome::Changed
        }
        Vim::History(mul, History::NextChange) => {
            jump_change(*mul as i32, state, vi);
            TextOutcome::Changed
        }
        Vim::History(mul, History::PrevChange) => {
            jump_change(-(*mul as i32), state, vi);
            TextOutcome::Changed
        }
        Vim::Indent(_mul) => return Err(VimError::Unimplemented),
        Vim::Insert(_mul) => {
            begin_insert(state, vi);
            TextOutcome::Changed
        }
        Vim::JoinLines(mul) => {
            if join_line(*mul, state, vi) {
                TextOutcome::TextChanged
            } else {
                TextOutcome::Unchanged
            }
        }
        Vim::Mark(mark) => {
            set_mark(*mark, state, vi);
            TextOutcome::Changed
        }
        Vim::Move(mul, m) => {
            move_cursor(*mul, m, state, vi)?;
            TextOutcome::Changed
        }
        Vim::Paste(mul, register, cursor, opt) => {
            if paste_text(*mul, *register, *cursor, *opt, state, vi)? {
                TextOutcome::TextChanged
            } else {
                TextOutcome::Unchanged
            }
        }
        Vim::PrependLine(_mul) => {
            end_normal(state, vi);
            prepend_line(state, vi);
            begin_insert(state, vi);
            TextOutcome::TextChanged
        }
        Vim::Redo(mul) => {
            if redo(*mul, state, vi) {
                TextOutcome::TextChanged
            } else {
                TextOutcome::Unchanged
            }
        }
        Vim::Replace(mul, c) => {
            if replace_text(*mul, *c, state, vi)? {
                TextOutcome::Changed
            } else {
                TextOutcome::Unchanged
            }
        }
        Vim::Scroll(mul, Scrolling::PageUp) => {
            if scroll_page_up(*mul, state, vi) {
                TextOutcome::Changed
            } else {
                TextOutcome::Unchanged
            }
        }
        Vim::Scroll(mul, Scrolling::PageDown) => {
            if scroll_page_down(*mul, state, vi) {
                TextOutcome::Changed
            } else {
                TextOutcome::Unchanged
            }
        }
        Vim::Scroll(mul, Scrolling::Up) => {
            if scroll_up(*mul, state) {
                TextOutcome::Changed
            } else {
                TextOutcome::Unchanged
            }
        }
        Vim::Scroll(mul, Scrolling::Down) => {
            if scroll_down(*mul, state) {
                TextOutcome::Changed
            } else {
                TextOutcome::Unchanged
            }
        }
        Vim::Scroll(_, Scrolling::MiddleOfScreen) => {
            if scroll_cursor_to_middle(state) {
                TextOutcome::Changed
            } else {
                TextOutcome::Unchanged
            }
        }
        Vim::Scroll(_, Scrolling::TopOfScreen) => {
            if scroll_cursor_to_top(state) {
                TextOutcome::Changed
            } else {
                TextOutcome::Unchanged
            }
        }
        Vim::Scroll(_, Scrolling::BottomOfScreen) => {
            if scroll_cursor_to_bottom(state) {
                TextOutcome::Changed
            } else {
                TextOutcome::Unchanged
            }
        }
        Vim::Undo(mul) => {
            if undo(*mul, state, vi) {
                TextOutcome::TextChanged
            } else {
                TextOutcome::Unchanged
            }
        }
        Vim::Visual(block) => {
            begin_visual(*block, state, vi);
            TextOutcome::Changed
        }
        Vim::Yank(mul, register, m) => {
            if yank_text(*mul, *register, m, state, vi)? {
                TextOutcome::Changed
            } else {
                TextOutcome::Unchanged
            }
        }
        Vim::Char(_)
        | Vim::String(_)
        | Vim::Repeat(_)
        | Vim::VisualSwapDiagonal
        | Vim::VisualSwapLead => return Err(VimError::InvalidCommand),
    })
}

/// Remember the command for repeat?
fn is_normal_memo(vim: &Vim) -> bool {
    match vim {
        Vim::None => false,
        Vim::Append(..) => true,
        Vim::AppendLine(..) => true,
        Vim::Change(..) => true,
        Vim::Char(..) => false,
        Vim::Dedent(..) => true,
        Vim::Delete(..) => true,
        Vim::History(..) => false,
        Vim::Indent(..) => true,
        Vim::Insert(..) => true,
        Vim::JoinLines(..) => true,
        Vim::Mark(..) => false,
        Vim::Move(..) => false,
        Vim::Paste(..) => true,
        Vim::PrependLine(..) => true,
        Vim::Redo(..) => false,
        Vim::Repeat(..) => false,
        Vim::Replace(..) => true,
        Vim::Scroll(..) => false,
        Vim::String(_) => false,
        Vim::Undo(..) => false,
        Vim::Visual(..) => false,
        Vim::VisualSwapDiagonal => false,
        Vim::VisualSwapLead => false,
        Vim::Yank(..) => false,
    }
}
