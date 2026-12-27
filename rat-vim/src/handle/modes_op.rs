use crate::TextPosition;
use crate::VI;
use crate::error::VimError;
use crate::handle::change_op::*;
use crate::handle::query::*;
use crate::handle::visual_op::*;
use crate::vim_data::{CommandState, Mark, Mode, Motion, SyncRanges, VSelect, Vim};
use rat_widget::textarea::TextAreaState;
use std::mem;

/// Begin normal mode.
#[inline]
pub fn begin_normal(_state: &mut TextAreaState, vi: &mut VI) -> bool {
    vi.mode = Mode::Normal;
    vi.cmd_str.clear();
    vi.cmd_state = CommandState::Execute;
    vi.exec_cmd = Vim::NoOp;

    true
}

#[inline]
pub fn end_normal(_state: &mut TextAreaState, vi: &mut VI) -> bool {
    vi.matches.clear();
    vi.finds.clear();
    true
}

/// Begin visual mode.
#[inline]
pub fn begin_visual(block: VSelect, state: &mut TextAreaState, vi: &mut VI) -> bool {
    vi.mode = Mode::Visual;
    vi.visual.block = block == VSelect::Block;
    vi.visual.anchor = state.cursor();
    vi.visual.lead = state.cursor();
    vi.visual.sync = SyncRanges::ToTextArea;
    true
}

#[inline]
pub fn end_visual(_state: &mut TextAreaState, vi: &mut VI) -> bool {
    vi.visual.clear();
    true
}

/// Start insert mode.
pub fn begin_insert(state: &mut TextAreaState, vi: &mut VI) -> bool {
    vi.mode = Mode::Insert;
    vi.repeat_insert_text.clear();
    q_set_mark(Mark::ChangeStart, state.cursor(), vi);
    true
}

/// End insert mode.
pub fn end_insert(state: &mut TextAreaState, vi: &mut VI) -> Result<bool, VimError> {
    let mut last_cmd = mem::take(&mut vi.repeat_cmd);

    match &last_cmd {
        Vim::Insert(mul) => {
            repeat_insert(mul.saturating_sub(1), state, vi);
        }
        Vim::Change(_, Motion::Visual) => {
            end_visual_change(state, vi)?;
            // don't allow repeat
            last_cmd = Vim::NoOp;
        }
        Vim::Change(_, _) => {}
        Vim::Append(mul) => {
            append_str(mul.saturating_sub(1), state, vi);
        }
        Vim::AppendLine(mul) => {
            append_line_str(mul.saturating_sub(1), state, vi);
        }
        Vim::PrependLine(mul) => {
            prepend_line_str(mul.saturating_sub(1), state, vi);
        }
        _ => return Err(VimError::InvalidCommand),
    };

    q_set_mark(Mark::Insert, state.cursor(), vi);
    q_set_mark(Mark::ChangeEnd, state.cursor(), vi);

    vi.repeat_cmd = last_cmd;

    Ok(true)
}

/// Begin a text append on the previous line in insert mode.
pub fn begin_prepend_line(state: &mut TextAreaState, vi: &mut VI) -> bool {
    vi.mode = Mode::Insert;
    vi.repeat_insert_text.clear();
    q_set_mark(Mark::ChangeStart, state.cursor(), vi);
    let c = state.cursor();
    state.set_cursor(TextPosition::new(0, c.y), false);
    state.insert_newline();
    state.set_cursor(TextPosition::new(0, c.y), false);

    true
}

/// Begin a text append on a new line in insert mode.
pub fn begin_append_line(state: &mut TextAreaState, vi: &mut VI) -> bool {
    vi.mode = Mode::Insert;
    vi.repeat_insert_text.clear();
    q_set_mark(Mark::ChangeStart, state.cursor(), vi);
    let c = state.cursor();
    let width = state.line_width(c.y);
    state.set_cursor(TextPosition::new(width, c.y), false);
    state.insert_newline();

    true
}

/// Begin a text append in insert mode.
pub fn begin_append(state: &mut TextAreaState, vi: &mut VI) -> bool {
    vi.mode = Mode::Insert;
    vi.repeat_insert_text.clear();
    q_set_mark(Mark::ChangeStart, state.cursor(), vi);
    state.move_right(1, false);

    true
}

/// Begin a text change in insert mode.
pub fn begin_change_text(
    mul: u32,
    motion: &Motion,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<bool, VimError> {
    vi.mode = Mode::Insert;
    vi.repeat_insert_text.clear();
    q_set_mark(Mark::ChangeStart, state.cursor(), vi);
    change_text_str(mul, motion, state, vi)?;

    Ok(true)
}
