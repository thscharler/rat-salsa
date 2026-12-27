use crate::VI;
use crate::error::VimError;
use crate::handle::change_op::insert_str;
use crate::handle::modes_op::{begin_visual, end_insert};
use crate::handle::{execute_insert, execute_normal, execute_visual};
use crate::parser::Completeness::Completed;
use crate::vim_data::{BlockCursor, Motion, PasteOpt, Register, VSelect, Vim};
use rat_widget::event::{TextOutcome, ct_event, event_flow};
use rat_widget::textarea::TextAreaState;
use ratatui_crossterm::crossterm::event::Event;

/// Arrow keys&company
pub fn handle_normal_navigation(
    event: &Event,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<TextOutcome, VimError> {
    match event {
        ct_event!(key press CONTROL-'v') => event_flow!({
            execute_normal(
                &Vim::Paste(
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
        ct_event!(keycode press CONTROL-Left) => event_flow!({
            execute_normal(&Vim::Move(1, Motion::PrevWordStart), Completed, state, vi)? //
        }),
        ct_event!(keycode press CONTROL-Right) => event_flow!({
            execute_normal(&Vim::Move(1, Motion::NextWordStart), Completed, state, vi)? //
        }),
        ct_event!(keycode press CONTROL-Home) => event_flow!({
            execute_normal(&Vim::Move(1, Motion::StartOfFile), Completed, state, vi)? //
        }),
        ct_event!(keycode press CONTROL-End) => event_flow!({
            execute_normal(&Vim::Move(1, Motion::EndOfFile), Completed, state, vi)? //
        }),

        ct_event!(keycode press SHIFT-Left) => event_flow!({
            begin_visual(VSelect::Range, state, vi);
            execute_visual(&Vim::Move(1, Motion::Left), Completed, state, vi)?
        }),
        ct_event!(keycode press SHIFT-Right) => event_flow!({
            begin_visual(VSelect::Range, state, vi);
            execute_visual(&Vim::Move(1, Motion::Right), Completed, state, vi)?
        }),
        ct_event!(keycode press SHIFT-Up) => event_flow!({
            begin_visual(VSelect::Range, state, vi);
            execute_visual(&Vim::Move(1, Motion::Up), Completed, state, vi)?
        }),
        ct_event!(keycode press SHIFT-Down) => event_flow!({
            begin_visual(VSelect::Range, state, vi);
            execute_visual(&Vim::Move(1, Motion::Down), Completed, state, vi)?
        }),
        ct_event!(keycode press SHIFT-PageUp) => event_flow!({
            begin_visual(VSelect::Range, state, vi);
            execute_visual(&Vim::Move(0, Motion::HalfPageUp), Completed, state, vi)?
        }),
        ct_event!(keycode press SHIFT-PageDown) => event_flow!({
            begin_visual(VSelect::Range, state, vi);
            execute_visual(&Vim::Move(0, Motion::HalfPageDown), Completed, state, vi)?
        }),
        ct_event!(keycode press SHIFT-Home) => event_flow!({
            begin_visual(VSelect::Range, state, vi);
            execute_visual(&Vim::Move(1, Motion::StartOfLineText), Completed, state, vi)?
        }),
        ct_event!(keycode press SHIFT-End) => event_flow!({
            begin_visual(VSelect::Range, state, vi);
            execute_visual(&Vim::Move(1, Motion::EndOfLineText), Completed, state, vi)?
        }),

        _ => {}
    }

    Ok(TextOutcome::Continue)
}

/// Arrow keys&company
pub fn handle_visual_navigation(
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

/// Arrow keys&company
pub fn handle_insert_navigation(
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
