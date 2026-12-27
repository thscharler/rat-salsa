use crate::VI;
use crate::error::VimError;
use crate::handle::change_op::*;
use crate::handle::handle_visual::execute_visual;
use crate::handle::modes_op::*;
use crate::handle::move_op::*;
use crate::handle::styles::*;
use crate::parser::Completeness::Completed;
use crate::parser::ctrl;
use crate::vim_data::{
    BlockCursor, CommandState, Mode, Motion, PasteOpt, Register, SyncRanges, VSelect, Vim,
};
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
            execute_insert(
                &Vim::Paste(
                    1,
                    Register::Clipboard,
                    BlockCursor::BeforeChar,
                    PasteOpt::None,
                ),
                state,
                vi,
            )?
        }),
        ct_event!(paste v) => event_flow!({
            if !v.is_empty() {
                let mut buf = vi.alloc_tmp();
                buf.push_str(v);
                let cmd = Vim::String(buf);
                let r = execute_insert(&cmd, state, vi)?;
                vi.free_cmd_vim(cmd);
                r
            } else {
                TextOutcome::Unchanged
            }
        }),
        ct_event!(mouse down Middle for x,y) => event_flow!({
            execute_insert(
                &Vim::Paste(
                    1,
                    Register::Clipboard,
                    BlockCursor::BeforeChar,
                    PasteOpt::None,
                ),
                state,
                vi,
            )?
        }),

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

        ct_event!(keycode press SHIFT-Left) => event_flow!({
            end_insert(state, vi)?;
            begin_visual(VSelect::Range, state, vi);
            execute_visual(&Vim::Move(1, Motion::Left), Completed, state, vi)?
        }),
        ct_event!(keycode press SHIFT-Right) => event_flow!({
            end_insert(state, vi)?;
            begin_visual(VSelect::Range, state, vi);
            execute_visual(&Vim::Move(1, Motion::Right), Completed, state, vi)?
        }),
        ct_event!(keycode press SHIFT-Up) => event_flow!({
            end_insert(state, vi)?;
            begin_visual(VSelect::Range, state, vi);
            execute_visual(&Vim::Move(1, Motion::Up), Completed, state, vi)?
        }),
        ct_event!(keycode press SHIFT-Down) => event_flow!({
            end_insert(state, vi)?;
            begin_visual(VSelect::Range, state, vi);
            execute_visual(&Vim::Move(1, Motion::Down), Completed, state, vi)?
        }),
        ct_event!(keycode press SHIFT-PageUp) => event_flow!({
            end_insert(state, vi)?;
            begin_visual(VSelect::Range, state, vi);
            execute_visual(&Vim::Move(0, Motion::HalfPageUp), Completed, state, vi)?
        }),
        ct_event!(keycode press SHIFT-PageDown) => event_flow!({
            end_insert(state, vi)?;
            begin_visual(VSelect::Range, state, vi);
            execute_visual(&Vim::Move(0, Motion::HalfPageDown), Completed, state, vi)?
        }),
        ct_event!(keycode press SHIFT-Home) => event_flow!({
            end_insert(state, vi)?;
            begin_visual(VSelect::Range, state, vi);
            execute_visual(&Vim::Move(1, Motion::StartOfLineText), Completed, state, vi)?
        }),
        ct_event!(keycode press SHIFT-End) => event_flow!({
            end_insert(state, vi)?;
            begin_visual(VSelect::Range, state, vi);
            execute_visual(&Vim::Move(1, Motion::EndOfLineText), Completed, state, vi)?
        }),

        _ => {}
    }

    Ok(TextOutcome::Continue)
}

/// Execute a text insert.
///
/// Move commands can be executed during insert too.
/// This is for mapping cursor keys etc.
/// Each move like this stops and restarts the insert.
pub fn execute_insert(
    cmd: &Vim,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<TextOutcome, VimError> {
    let r = match cmd {
        Vim::Char(ch) => {
            insert_char(*ch, state, vi);
            TextOutcome::TextChanged
        }
        Vim::String(s) => {
            insert_str(s, state, vi);
            TextOutcome::TextChanged
        }
        Vim::Move(mul, m) => {
            end_insert(state, vi)?;
            move_cursor(*mul, m, state, vi)?;
            begin_insert(state, vi);
            TextOutcome::Changed
        }
        Vim::Paste(mul, register, cursor, opt) => {
            end_insert(state, vi)?;
            paste_text(*mul, *register, *cursor, *opt, state, vi)?;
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
