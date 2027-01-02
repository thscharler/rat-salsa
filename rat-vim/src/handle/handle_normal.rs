use crate::VI;
use crate::error::VimError;
use crate::event::VimOutcome;
use crate::handle::change_op::*;
use crate::handle::fix_text_outcome;
use crate::handle::handle_visual::execute_visual;
use crate::handle::mark_op::*;
use crate::handle::modes_op::*;
use crate::handle::move_op::*;
use crate::handle::scroll_op::*;
use crate::handle::search_op::*;
use crate::parser::{Completeness, Completeness::*, ParseResult, ctrl, parse_normal};
use crate::sync_styles::*;
use crate::vim_data::{
    CommandState, History, Motion, PasteOpt, PastePos, Register, Scrolling, Vim, VisualSelect,
};
use rat_widget::event::{ct_event, event_flow};
use rat_widget::textarea::TextAreaState;
use ratatui_crossterm::crossterm::event::Event;
use std::cmp::max;
use std::mem;

/// Handle events for normal mode.
pub fn handle_normal(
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
            end_normal(state, vi);
            begin_normal(state, vi);
            sync_styles(state, vi);
            VimOutcome::Changed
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
                VimOutcome::Unchanged
            }
        }),
        _ => {}
    }

    event_flow!(handle_normal_navigation(event, state, vi)?);

    Ok(VimOutcome::Continue)
}

/// Arrow keys&company
#[inline(always)]
fn handle_normal_navigation(
    event: &Event,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<VimOutcome, VimError> {
    let r = match event {
        ct_event!(key press CONTROL-'v') => to_change(execute_normal(
            Vim::Paste(1, Register::Clipboard, PastePos::BeforeChar, PasteOpt::None),
            Completed,
            state,
            vi,
        )?),

        ct_event!(keycode press Down) => to_change(execute_normal(
            Vim::Move(1, Motion::Down),
            Completed,
            state,
            vi,
        )?),
        ct_event!(keycode press Up) => to_change(execute_normal(
            Vim::Move(1, Motion::Up),
            Completed,
            state,
            vi,
        )?),
        ct_event!(keycode press Left) => to_change(execute_normal(
            Vim::Move(1, Motion::Left),
            Completed,
            state,
            vi,
        )?),
        ct_event!(keycode press Right) => to_change(execute_normal(
            Vim::Move(1, Motion::Right),
            Completed,
            state,
            vi,
        )?),
        ct_event!(keycode press PageUp) => to_change(execute_normal(
            Vim::Move(0, Motion::HalfPageUp),
            Completed,
            state,
            vi,
        )?),
        ct_event!(keycode press PageDown) => to_change(execute_normal(
            Vim::Move(0, Motion::HalfPageDown),
            Completed,
            state,
            vi,
        )?),
        ct_event!(keycode press Home) => to_change(execute_normal(
            Vim::Move(1, Motion::StartOfLineText),
            Completed,
            state,
            vi,
        )?),
        ct_event!(keycode press End) => to_change(execute_normal(
            Vim::Move(1, Motion::EndOfLineText),
            Completed,
            state,
            vi,
        )?),
        ct_event!(keycode press CONTROL-Left) => to_change(execute_normal(
            Vim::Move(1, Motion::PrevWordStart),
            Completed,
            state,
            vi,
        )?),
        ct_event!(keycode press CONTROL-Right) => to_change(execute_normal(
            Vim::Move(1, Motion::NextWordStart),
            Completed,
            state,
            vi,
        )?),
        ct_event!(keycode press CONTROL-Home) => to_change(execute_normal(
            Vim::Move(1, Motion::StartOfFile),
            Completed,
            state,
            vi,
        )?),
        ct_event!(keycode press CONTROL-End) => to_change(execute_normal(
            Vim::Move(1, Motion::EndOfFile),
            Completed,
            state,
            vi,
        )?),

        ct_event!(keycode press SHIFT-Left) => {
            let mut r = false;
            r |= end_normal(state, vi);
            r |= begin_visual(VisualSelect::Chars, state, vi);
            r |= execute_visual(Vim::Move(1, Motion::Left), Completed, state, vi)?;
            to_change(r)
        }
        ct_event!(keycode press SHIFT-Right) => {
            let mut r = false;
            r |= end_normal(state, vi);
            r |= begin_visual(VisualSelect::Chars, state, vi);
            r |= execute_visual(Vim::Move(1, Motion::Right), Completed, state, vi)?;
            to_change(r)
        }
        ct_event!(keycode press SHIFT-Up) => {
            let mut r = false;
            r |= end_normal(state, vi);
            r |= begin_visual(VisualSelect::Chars, state, vi);
            r |= execute_visual(Vim::Move(1, Motion::Up), Completed, state, vi)?;
            to_change(r)
        }
        ct_event!(keycode press SHIFT-Down) => {
            let mut r = false;
            r |= end_normal(state, vi);
            r |= begin_visual(VisualSelect::Chars, state, vi);
            r |= execute_visual(Vim::Move(1, Motion::Down), Completed, state, vi)?;
            to_change(r)
        }
        ct_event!(keycode press SHIFT-PageUp) => {
            let mut r = false;
            r |= end_normal(state, vi);
            r |= begin_visual(VisualSelect::Chars, state, vi);
            r |= execute_visual(Vim::Move(0, Motion::HalfPageUp), Completed, state, vi)?;
            to_change(r)
        }
        ct_event!(keycode press SHIFT-PageDown) => {
            let mut r = false;
            r |= end_normal(state, vi);
            r |= begin_visual(VisualSelect::Chars, state, vi);
            r |= execute_visual(Vim::Move(0, Motion::HalfPageDown), Completed, state, vi)?;
            to_change(r)
        }
        ct_event!(keycode press SHIFT-Home) => {
            let mut r = false;
            r |= end_normal(state, vi);
            r |= begin_visual(VisualSelect::Chars, state, vi);
            r |= execute_visual(Vim::Move(1, Motion::StartOfLineText), Completed, state, vi)?;
            to_change(r)
        }
        ct_event!(keycode press SHIFT-End) => {
            let mut r = false;
            r |= end_normal(state, vi);
            r |= begin_visual(VisualSelect::Chars, state, vi);
            r |= execute_visual(Vim::Move(1, Motion::EndOfLineText), Completed, state, vi)?;
            to_change(r)
        }
        _ => VimOutcome::Continue,
    };

    Ok(fix_text_outcome(r, vi))
}

/// Parse and execute a normal command.
fn parse_and_execute_normal(
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<VimOutcome, VimError> {
    let cmd_str = vi.take_cmd_str();

    vi.set_timer();
    let cmd = parse_normal(&cmd_str, vi);
    vi.timing("p_norm");

    let r = match cmd {
        Ok(Some((cmd, Preliminary))) => {
            vi.set_cmd_str(cmd_str);
            vi.set_cmd_unknown(String::default());
            vi.cmd_parsed = CommandState::Preliminary;
            to_change(execute_normal(cmd, Preliminary, state, vi)?)
        }
        Ok(Some((cmd, Completed))) => {
            vi.free_cmd_str(cmd_str);
            vi.set_cmd_unknown(String::default());
            vi.cmd_parsed = CommandState::Execute;
            to_change(execute_normal(cmd, Completed, state, vi)?)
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

/// Execute a normal command.
pub fn execute_normal(
    cmd: Vim,
    complete: Completeness,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<bool, VimError> {
    vi.set_timer();

    vi.cmd_text_change = false;
    if is_normal_memo(&cmd) {
        vi.repeat_cmd = cmd.clone();
    }

    let r = if let Vim::Repeat(mul) = &cmd {
        let last_cmd = mem::take(&mut vi.repeat_cmd);

        let mut r = Ok(false);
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
    vi.timing("x_norm");

    vi.set_last_exec(cmd);

    vi.set_timer();
    let s = sync_styles(state, vi);
    vi.timing("sync_styles");

    Ok(max(r?, s))
}

/// Some commands can be executed before being finished to produce some preview.
fn execute_preliminary_normal(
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

/// Repeat the last normal command.
fn execute_repeat_normal(
    cmd: &Vim,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<bool, VimError> {
    Ok(match cmd {
        Vim::None => false,
        Vim::Append(mul) => repeat_append(*mul, state, vi),
        Vim::AppendLine(mul) => repeat_append_line(*mul, state, vi),
        Vim::Change(mul, register, m) => {
            let mut r = false;
            r |= change_text(*mul, *register, m, state, vi)?;
            r |= repeat_insert(1, state, vi);
            r
        }
        Vim::Dedent(_mul) => return Err(VimError::Unimplemented),
        Vim::Delete(mul, register, m) => delete_text(*mul, *register, m, state, vi)?,
        Vim::Indent(_mul) => return Err(VimError::Unimplemented),
        Vim::Insert(mul) => repeat_insert(*mul, state, vi),
        Vim::JoinLines(mul) => join_line(*mul, state, vi),
        Vim::Paste(mul, register, cursor, opt) => {
            paste_text(*mul, *register, *cursor, *opt, state, vi)?
        }
        Vim::PrependLine(mul) => repeat_prepend_line(*mul, state, vi),
        Vim::Replace(mul, c) => replace_text(*mul, *c, state, vi)?,
        _ => return Err(VimError::InvalidCommand),
    })
}

/// Execute a command in Normal mode.
fn execute_plain_normal(
    cmd: &Vim,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<bool, VimError> {
    Ok(match cmd {
        Vim::None => false,
        Vim::Append(_mul) => {
            let mut r = false;
            r |= end_normal(state, vi);
            r |= append(state, vi);
            r |= begin_insert(state, vi);
            r
        }
        Vim::AppendLine(_mul) => {
            let mut r = false;
            r |= end_normal(state, vi);
            r |= append_line(state, vi);
            r |= begin_insert(state, vi);
            r
        }
        Vim::Change(mul, register, m) => {
            let mut r = false;
            r |= end_normal(state, vi);
            r |= change_text(*mul, *register, m, state, vi)?;
            r |= begin_insert(state, vi);
            r
        }
        Vim::Dedent(_mul) => return Err(VimError::Unimplemented),
        Vim::Delete(mul, register, m) => delete_text(*mul, *register, m, state, vi)?,
        Vim::History(mul, History::NextJump) => jump_history(*mul as i32, state, vi),
        Vim::History(mul, History::PrevJump) => jump_history(-(*mul as i32), state, vi),
        Vim::History(mul, History::NextChange) => jump_change(*mul as i32, state, vi),
        Vim::History(mul, History::PrevChange) => jump_change(-(*mul as i32), state, vi),
        Vim::Indent(_mul) => return Err(VimError::Unimplemented),
        Vim::Insert(_mul) => begin_insert(state, vi),
        Vim::JoinLines(mul) => join_line(*mul, state, vi),
        Vim::Mark(mark) => set_mark(*mark, state, vi),
        Vim::Move(mul, m) => move_cursor(*mul, m, state, vi)?,
        Vim::Paste(mul, register, cursor, opt) => {
            paste_text(*mul, *register, *cursor, *opt, state, vi)?
        }
        Vim::PrependLine(_mul) => {
            let mut r = false;
            r |= end_normal(state, vi);
            r |= prepend_line(state, vi);
            r |= begin_insert(state, vi);
            r
        }
        Vim::Redo(mul) => redo(*mul, state, vi),
        Vim::Replace(mul, c) => replace_text(*mul, *c, state, vi)?,
        Vim::Scroll(mul, Scrolling::PageUp) => scroll_page_up(*mul, state),
        Vim::Scroll(mul, Scrolling::PageDown) => scroll_page_down(*mul, state),
        Vim::Scroll(mul, Scrolling::Up) => scroll_up(*mul, state),
        Vim::Scroll(mul, Scrolling::Down) => scroll_down(*mul, state),
        Vim::Scroll(_, Scrolling::MiddleOfScreen) => scroll_cursor_to_middle(state),
        Vim::Scroll(_, Scrolling::TopOfScreen) => scroll_cursor_to_top(state),
        Vim::Scroll(_, Scrolling::BottomOfScreen) => scroll_cursor_to_bottom(state),
        Vim::Undo(mul) => undo(*mul, state, vi),
        Vim::Visual(block) => begin_visual(*block, state, vi),
        Vim::Yank(mul, register, m) => yank_text(*mul, *register, m, state, vi)?,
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

#[inline]
fn to_change(v: bool) -> VimOutcome {
    if v {
        VimOutcome::Changed
    } else {
        VimOutcome::Unchanged
    }
}
