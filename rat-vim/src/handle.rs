use crate::VI;
use crate::error::VimError;
use crate::handle::change_op::*;
use crate::handle::mark_op::*;
use crate::handle::modes_op::*;
use crate::handle::move_op::*;
use crate::handle::scroll_op::*;
use crate::handle::search_op::*;
use crate::handle::styles::*;
use crate::handle::visual_op::*;
use crate::parser::{Completeness, Completeness::*, ParseResult, ctrl, parse_normal, parse_visual};
use crate::vim_data::{CommandState, History, Mode, Motion, Scrolling, SyncRanges, Vim};
use rat_widget::event::{HandleEvent, MouseOnly, ScrollOutcome, TextOutcome, ct_event, event_flow};
use rat_widget::focus::HasFocus;
use rat_widget::scrolled::ScrollAreaState;
use rat_widget::text::upos_type;
use rat_widget::textarea::TextAreaState;
use ratatui_crossterm::crossterm::event::Event;
use std::cmp::max;
use std::mem;

mod change_op;
mod mark_op;
mod modes_op;
mod motion_op;
mod move_op;
mod query;
mod scroll_op;
mod search_op;
mod styles;
mod visual_op;

/// Event-Handler for VI style editing with a TextArea.
///
/// This takes a `&mut VI` for all the extra state that is needed.
/// Otherwise, it acts as a regular event-handler.
///
impl HandleEvent<Event, &mut VI, Result<TextOutcome, VimError>> for TextAreaState {
    fn handle(&mut self, event: &Event, vi: &mut VI) -> Result<TextOutcome, VimError> {
        if self.focus.gained() && matches!(event, ct_event!(keycode press Tab)) {
            return Ok(TextOutcome::Unchanged);
        }

        if self.is_focused() {
            match vi.mode {
                Mode::Normal => event_flow!(handle_normal(self, event, vi)?),
                Mode::Insert => event_flow!(handle_insert(self, event, vi)?),
                Mode::Visual => event_flow!(handle_visual(self, event, vi)?),
            }
        }

        Ok(handle_mouse(self, event))
    }
}

/// Handle events for normal mode.
fn handle_normal(
    state: &mut TextAreaState,
    event: &Event,
    vi: &mut VI,
) -> Result<TextOutcome, VimError> {
    match event {
        ct_event!(keycode press Esc) | ct_event!(key press CONTROL-'c') => event_flow!({
            vi.mode = Mode::Normal;
            vi.cmd_str.clear();
            vi.cmd_state = CommandState::Execute;
            vi.exec_cmd = Vim::NoOp;
            vi.matches.clear();
            vi.finds.clear();

            sync_styles(state, vi);

            state.scroll_cursor_to_visible();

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

        ct_event!(keycode press Down) => event_flow!({
            execute_normal(&Vim::Move(1, Motion::Down), Completed, state, vi)? //
        }),
        ct_event!(keycode press Up) => event_flow!({
            execute_normal(&Vim::Move(1, Motion::Up), Completed, state, vi)? //
        }),
        ct_event!(keycode press Left) => event_flow!({
            execute_normal(&Vim::Move(1, Motion::Left), Completed, state, vi)? //
        }),
        ct_event!(keycode press Right) => event_flow!({
            execute_normal(&Vim::Move(1, Motion::Right), Completed, state, vi)? //
        }),
        ct_event!(keycode press PageUp) => event_flow!({
            execute_normal(&Vim::Move(0, Motion::HalfPageUp), Completed, state, vi)? //
        }),
        ct_event!(keycode press PageDown) => event_flow!({
            execute_normal(&Vim::Move(0, Motion::HalfPageDown), Completed, state, vi)? //
        }),
        ct_event!(keycode press Home) => event_flow!({
            execute_normal(&Vim::Move(1, Motion::StartOfLineText), Completed, state, vi)? //
        }),
        ct_event!(keycode press End) => event_flow!({
            execute_normal(&Vim::Move(1, Motion::EndOfLineText), Completed, state, vi)? //
        }),
        _ => {}
    }

    Ok(TextOutcome::Continue)
}

/// Handle events for insert mode.
fn handle_insert(
    state: &mut TextAreaState,
    event: &Event,
    vi: &mut VI,
) -> Result<TextOutcome, VimError> {
    match event {
        ct_event!(keycode press Esc) | ct_event!(key press CONTROL-'c') => event_flow!({
            end_insert(state, vi)?;

            vi.mode = Mode::Normal;
            vi.cmd_str.clear();
            vi.cmd_state = CommandState::Execute;
            vi.exec_cmd = Vim::NoOp;
            vi.matches.sync = SyncRanges::FromTextArea;
            vi.finds.sync = SyncRanges::FromTextArea;

            sync_styles(state, vi);

            state.scroll_cursor_to_visible();

            TextOutcome::TextChanged
        }),

        ct_event!(key press c)
        | ct_event!(key press SHIFT-c)
        | ct_event!(key press CONTROL_ALT-c) => {
            event_flow!(execute_insert(&Vim::Char(*c), state, vi)?)
        }
        ct_event!(keycode press Tab) => event_flow!(execute_insert(&Vim::Char('\t'), state, vi)?),
        ct_event!(keycode press Enter) => event_flow!(execute_insert(&Vim::Char('\n'), state, vi)?),
        ct_event!(keycode press Backspace) => {
            event_flow!(execute_insert(&Vim::Char(ctrl::BS), state, vi)?)
        }
        ct_event!(keycode press Delete) => {
            event_flow!(execute_insert(&Vim::Char(ctrl::DEL), state, vi)?)
        }

        ct_event!(keycode press Down) => event_flow!({
            execute_insert(&Vim::Move(1, Motion::Down), state, vi)? //
        }),
        ct_event!(keycode press Up) => event_flow!({
            execute_insert(&Vim::Move(1, Motion::Up), state, vi)? //
        }),
        ct_event!(keycode press Left) => event_flow!({
            execute_insert(&Vim::Move(1, Motion::Left), state, vi)? //
        }),
        ct_event!(keycode press Right) => event_flow!({
            execute_insert(&Vim::Move(1, Motion::Right), state, vi)? //
        }),
        ct_event!(keycode press PageUp) => event_flow!({
            execute_insert(&Vim::Move(0, Motion::HalfPageUp), state, vi)? //
        }),
        ct_event!(keycode press PageDown) => event_flow!({
            execute_insert(&Vim::Move(0, Motion::HalfPageDown), state, vi)? //
        }),
        ct_event!(keycode press Home) => event_flow!({
            execute_insert(&Vim::Move(1, Motion::StartOfLineText), state, vi)? //
        }),
        ct_event!(keycode press End) => event_flow!({
            execute_insert(&Vim::Move(1, Motion::EndOfLineText), state, vi)? //
        }),

        _ => {}
    }

    Ok(TextOutcome::Continue)
}

/// Handle events for visual mode.
fn handle_visual(
    state: &mut TextAreaState,
    event: &Event,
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
        _ => {}
    }

    Ok(TextOutcome::Continue)
}

/// Mouse handling.
/// A bit minimalistic. todo.
fn handle_mouse(state: &mut TextAreaState, event: &Event) -> TextOutcome {
    if state.is_obscured() {
        return TextOutcome::Continue;
    }

    state.focus.set_dragging(false);

    let r = match event {
        ct_event!(mouse down Left for column,row) => {
            if state.inner.contains((*column, *row).into()) {
                let cx = (column - state.inner.x) as i16;
                let cy = (row - state.inner.y) as i16;
                if state.set_screen_cursor((cx, cy), false) {
                    TextOutcome::Changed
                } else {
                    TextOutcome::Unchanged
                }
            } else {
                TextOutcome::Continue
            }
        }
        _ => TextOutcome::Continue,
    };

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

    max(r, s)
}

/// Parse and execute a normal command.
fn parse_and_execute_normal(
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<TextOutcome, VimError> {
    let cmd_str = vi.take_cmd();

    match parse_normal(&cmd_str, vi) {
        ParseResult::Continue => {
            vi.cmd_state = CommandState::Unknown;
            vi.free_cmd(cmd_str);
            Ok(TextOutcome::Changed)
        }
        ParseResult::Incomplete => {
            vi.cmd_state = CommandState::Incomplete;
            vi.set_cmd(cmd_str);
            Ok(TextOutcome::Changed)
        }
        ParseResult::Break(cmd, Completed) => {
            vi.cmd_state = CommandState::Execute;
            vi.free_cmd(cmd_str);
            let r = execute_normal(&cmd, Completed, state, vi);
            vi.set_last_exec(cmd);
            r
        }
        ParseResult::Break(cmd, Preliminary) => {
            vi.cmd_state = CommandState::Execute;
            vi.set_cmd(cmd_str);
            let r = execute_normal(&cmd, Preliminary, state, vi);
            vi.set_last_exec(cmd);
            r
        }
    }
}

/// Execute a normal command.
fn execute_normal(
    cmd: &Vim,
    complete: Completeness,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<TextOutcome, VimError> {
    if is_normal_memo(cmd) {
        vi.repeat_cmd = cmd.clone();
    }

    if let Vim::Repeat(mul) = cmd {
        let last_cmd = mem::take(&mut vi.repeat_cmd);
        let mut last_result = Ok(TextOutcome::Changed);
        let mut mul = *mul;
        loop {
            if mul == 0 {
                break;
            }
            match execute_repeat_normal(&last_cmd, state, vi) {
                Ok(v) => last_result = Ok(v),
                Err(e) => {
                    last_result = Err(e);
                    break;
                }
            }
            mul -= 1;
        }
        vi.repeat_cmd = last_cmd;
        last_result
    } else {
        if complete == Completed {
            execute_plain_normal(cmd, state, vi)
        } else {
            execute_preliminary_normal(cmd, state, vi)
        }
    }
}

/// Some commands can be executed before being finished to produce some preview.
fn execute_preliminary_normal(
    vim: &Vim,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<TextOutcome, VimError> {
    let r = match vim {
        Vim::NoOp => TextOutcome::Unchanged,

        Vim::Change(mul, Motion::SearchForward(s))
        | Vim::Delete(mul, Motion::SearchForward(s))
        | Vim::Move(mul, Motion::SearchForward(s))
        | Vim::Yank(mul, _, Motion::SearchForward(s)) => {
            if search_fwd_preview(*mul, s, true, state, vi)? {
                TextOutcome::Changed
            } else {
                TextOutcome::Unchanged
            }
        }
        Vim::Change(mul, Motion::SearchBack(s))
        | Vim::Delete(mul, Motion::SearchBack(s))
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

/// Repeat the last normal command.
fn execute_repeat_normal(
    cmd: &Vim,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<TextOutcome, VimError> {
    let r = match cmd {
        Vim::NoOp => TextOutcome::Unchanged,
        Vim::Append(mul) => {
            append_str(*mul, state, vi);
            TextOutcome::TextChanged
        }
        Vim::AppendLine(mul) => {
            append_line_str(*mul, state, vi);
            TextOutcome::TextChanged
        }
        Vim::Change(mul, m) => {
            change_text_str(*mul, m, state, vi)?;
            insert_str(1, state, vi);
            TextOutcome::TextChanged
        }
        Vim::Dedent(_mul) => return Err(VimError::Unimplemented),
        Vim::Delete(mul, m) => {
            if delete_text(*mul, m, state, vi)? {
                TextOutcome::TextChanged
            } else {
                TextOutcome::Unchanged
            }
        }
        Vim::Indent(_mul) => return Err(VimError::Unimplemented),
        Vim::Insert(mul) => {
            insert_str(*mul, state, vi);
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
            prepend_line_str(*mul, state, vi);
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
    };

    let s = if sync_styles(state, vi) {
        TextOutcome::Changed
    } else {
        TextOutcome::Unchanged
    };

    Ok(max(r, s))
}

/// Execute a command in Normal mode.
fn execute_plain_normal(
    cmd: &Vim,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<TextOutcome, VimError> {
    let r = match cmd {
        Vim::NoOp => TextOutcome::Unchanged,
        Vim::Append(_mul) => {
            begin_append(state, vi);
            TextOutcome::Changed
        }
        Vim::AppendLine(_mul) => {
            begin_append_line(state, vi);
            TextOutcome::TextChanged
        }
        Vim::Change(mul, m) => {
            begin_change_text(*mul, m, state, vi)?;
            TextOutcome::TextChanged
        }
        Vim::Dedent(_mul) => return Err(VimError::Unimplemented),
        Vim::Delete(mul, m) => {
            if delete_text(*mul, m, state, vi)? {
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
            begin_prepend_line(state, vi);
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
        _ => return Err(VimError::InvalidCommand),
    };

    let s = if sync_styles(state, vi) {
        TextOutcome::Changed
    } else {
        TextOutcome::Unchanged
    };

    Ok(max(r, s))
}

/// Execute a text insert.
///
/// Move commands can be executed during insert too.
/// This is for mapping cursor keys etc.
/// Each move like this stops and restarts the insert.
fn execute_insert(
    cmd: &Vim,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<TextOutcome, VimError> {
    let r = match cmd {
        Vim::Char(ch) => {
            insert_char(*ch, state, vi);
            TextOutcome::TextChanged
        }
        Vim::Move(mul, m) => {
            end_insert(state, vi)?;
            move_cursor(*mul, m, state, vi)?;
            begin_insert(state, vi);
            TextOutcome::Changed
        }
        Vim::NoOp => TextOutcome::Unchanged,
        _ => return Err(VimError::InvalidCommand),
    };

    let s = if sync_styles(state, vi) {
        TextOutcome::Changed
    } else {
        TextOutcome::Unchanged
    };

    Ok(max(r, s))
}

/// Parse a visual command and execute when done.
fn parse_and_execute_visual(
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<TextOutcome, VimError> {
    let cmd_str = vi.take_cmd();

    match parse_visual(&cmd_str, vi) {
        ParseResult::Continue => {
            vi.cmd_state = CommandState::Unknown;
            vi.free_cmd(cmd_str);
            Ok(TextOutcome::Changed)
        }
        ParseResult::Incomplete => {
            vi.cmd_state = CommandState::Incomplete;
            vi.set_cmd(cmd_str);
            Ok(TextOutcome::Changed)
        }
        ParseResult::Break(cmd, Completed) => {
            vi.cmd_state = CommandState::Execute;
            vi.free_cmd(cmd_str);
            let r = execute_visual(&cmd, Completed, state, vi);
            vi.set_last_exec(cmd);
            r
        }
        ParseResult::Break(cmd, Preliminary) => {
            vi.cmd_state = CommandState::Execute;
            vi.set_cmd(cmd_str);
            let r = execute_visual(&cmd, Preliminary, state, vi);
            vi.set_last_exec(cmd);
            r
        }
    }
}

/// Execute visual command.
fn execute_visual(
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
        Vim::Change(_, _) => {
            visual_change(state, vi);
            TextOutcome::Changed
        }
        Vim::Delete(_, _) => {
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
        | Vim::Delete(mul, Motion::SearchForward(s))
        | Vim::Move(mul, Motion::SearchForward(s))
        | Vim::Yank(mul, _, Motion::SearchForward(s)) => {
            if search_fwd_preview(*mul, s, true, state, vi)? {
                TextOutcome::Changed
            } else {
                TextOutcome::Unchanged
            }
        }
        Vim::Change(mul, Motion::SearchBack(s))
        | Vim::Delete(mul, Motion::SearchBack(s))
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

/// Remember the command for repeat?
fn is_normal_memo(vim: &Vim) -> bool {
    match vim {
        Vim::NoOp => false,
        Vim::Invalid => false,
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
        Vim::Undo(..) => false,
        Vim::Visual(..) => false,
        Vim::VisualSwapDiagonal => false,
        Vim::VisualSwapLead => false,
        Vim::Yank(..) => false,
    }
}
