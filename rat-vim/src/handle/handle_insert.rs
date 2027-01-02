use crate::VI;
use crate::error::VimError;
use crate::event::VimOutcome;
use crate::handle::change_op::*;
use crate::handle::fix_text_outcome;
use crate::handle::handle_visual::execute_visual;
use crate::handle::modes_op::*;
use crate::handle::move_op::*;
use crate::parser::Completeness::Completed;
use crate::parser::ctrl;
use crate::sync_styles::sync_styles;
use crate::vim_data::*;
use rat_widget::event::ct_event;
use rat_widget::textarea::TextAreaState;
use ratatui_crossterm::crossterm::event::Event;
use std::cmp::max;

/// Handle events for insert mode.
pub fn handle_insert(
    event: &Event,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<VimOutcome, VimError> {
    if event.is_key_press() || event.is_key_repeat() {
        vi.meta_change = 0;
    }

    let r = match event {
        ct_event!(keycode press Esc) | ct_event!(key press CONTROL-'c') => {
            vi.cmd_text_change = false;
            end_insert(state, vi)?;
            begin_normal(state, vi);
            sync_styles(state, vi);
            VimOutcome::Changed
        }

        ct_event!(key press c)
        | ct_event!(key press SHIFT-c)
        | ct_event!(key press CONTROL_ALT-c) => {
            to_change(execute_insert(Vim::Char(*c), state, vi)?) //
        }
        ct_event!(keycode press Tab) => {
            to_change(execute_insert(Vim::Char('\t'), state, vi)?) //
        }
        ct_event!(keycode press Enter) => {
            to_change(execute_insert(Vim::Char('\n'), state, vi)?) //
        }
        ct_event!(keycode press Backspace) => {
            to_change(execute_insert(Vim::Char(ctrl::BS), state, vi)?) //
        }
        ct_event!(keycode press Delete) => {
            to_change(execute_insert(
                Vim::Delete(1, Register::Default, Motion::Right),
                state,
                vi,
            )?) //
        }
        _ => VimOutcome::Continue,
    };

    let s = handle_insert_navigation(event, state, vi)?;

    Ok(fix_text_outcome(max(r, s), vi))
}

/// Arrow keys&company
#[inline(always)]
fn handle_insert_navigation(
    event: &Event,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<VimOutcome, VimError> {
    let r = match event {
        ct_event!(key press CONTROL-'v') => to_change(execute_insert(
            Vim::Paste(1, Register::Clipboard, PastePos::BeforeChar, PasteOpt::None),
            state,
            vi,
        )?),
        ct_event!(paste v) => {
            if !v.is_empty() {
                let mut buf = vi.tmp.alloc_str();
                buf.push_str(v);
                let cmd = Vim::String(buf);
                to_change(execute_insert(cmd, state, vi)?)
            } else {
                VimOutcome::Unchanged
            }
        }

        ct_event!(keycode press Down) => {
            to_change(execute_insert(Vim::Move(1, Motion::Down), state, vi)?) //
        }
        ct_event!(keycode press Up) => {
            to_change(execute_insert(Vim::Move(1, Motion::Up), state, vi)?) //
        }
        ct_event!(keycode press Left) => {
            to_change(execute_insert(Vim::Move(1, Motion::Left), state, vi)?) //
        }
        ct_event!(keycode press Right) => {
            to_change(execute_insert(Vim::Move(1, Motion::Right), state, vi)?) //
        }
        ct_event!(keycode press PageUp) => {
            to_change(execute_insert(Vim::Move(0, Motion::HalfPageUp), state, vi)?) //
        }
        ct_event!(keycode press PageDown) => {
            to_change(execute_insert(
                Vim::Move(0, Motion::HalfPageDown),
                state,
                vi,
            )?) //
        }
        ct_event!(keycode press Home) => {
            to_change(execute_insert(
                Vim::Move(1, Motion::StartOfLineText),
                state,
                vi,
            )?) //
        }
        ct_event!(keycode press End) => {
            to_change(execute_insert(
                Vim::Move(1, Motion::EndOfLineText),
                state,
                vi,
            )?) //
        }

        ct_event!(keycode press SHIFT-Left) => {
            let mut r = false;
            r |= end_insert(state, vi)?;
            r |= begin_visual(VisualSelect::Chars, state, vi);
            r |= execute_visual(Vim::Move(1, Motion::Left), Completed, state, vi)?;
            to_change(r)
        }
        ct_event!(keycode press SHIFT-Right) => {
            let mut r = false;
            r |= end_insert(state, vi)?;
            r |= begin_visual(VisualSelect::Chars, state, vi);
            r |= execute_visual(Vim::Move(1, Motion::Right), Completed, state, vi)?;
            to_change(r)
        }
        ct_event!(keycode press SHIFT-Up) => {
            let mut r = false;
            r |= end_insert(state, vi)?;
            r |= begin_visual(VisualSelect::Chars, state, vi);
            r |= execute_visual(Vim::Move(1, Motion::Up), Completed, state, vi)?;
            to_change(r)
        }
        ct_event!(keycode press SHIFT-Down) => {
            let mut r = false;
            r |= end_insert(state, vi)?;
            r |= begin_visual(VisualSelect::Chars, state, vi);
            r |= execute_visual(Vim::Move(1, Motion::Down), Completed, state, vi)?;
            to_change(r)
        }
        ct_event!(keycode press SHIFT-PageUp) => {
            let mut r = false;
            r |= end_insert(state, vi)?;
            r |= begin_visual(VisualSelect::Chars, state, vi);
            r |= execute_visual(Vim::Move(0, Motion::HalfPageUp), Completed, state, vi)?;
            to_change(r)
        }
        ct_event!(keycode press SHIFT-PageDown) => {
            let mut r = false;
            r |= end_insert(state, vi)?;
            r |= begin_visual(VisualSelect::Chars, state, vi);
            r |= execute_visual(Vim::Move(0, Motion::HalfPageDown), Completed, state, vi)?;
            to_change(r)
        }
        ct_event!(keycode press SHIFT-Home) => {
            let mut r = false;
            r |= end_insert(state, vi)?;
            r |= begin_visual(VisualSelect::Chars, state, vi);
            r |= execute_visual(Vim::Move(1, Motion::StartOfLineText), Completed, state, vi)?;
            to_change(r)
        }
        ct_event!(keycode press SHIFT-End) => {
            let mut r = false;
            r |= end_insert(state, vi)?;
            r |= begin_visual(VisualSelect::Chars, state, vi);
            r |= execute_visual(Vim::Move(1, Motion::EndOfLineText), Completed, state, vi)?;
            to_change(r)
        }
        _ => VimOutcome::Continue,
    };

    Ok(r)
}

#[inline]
fn to_change(v: bool) -> VimOutcome {
    if v {
        VimOutcome::Changed
    } else {
        VimOutcome::Unchanged
    }
}

/// Execute a text insert.
///
/// Move commands can be executed during insert too.
/// This is for mapping cursor keys etc.
/// Each move like this stops and restarts the insert.
pub fn execute_insert(cmd: Vim, state: &mut TextAreaState, vi: &mut VI) -> Result<bool, VimError> {
    vi.cmd_text_change = false;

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
