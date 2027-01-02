use crate::error::VimError;
use crate::handle::change_op::*;
use crate::handle::core_op::*;
use crate::handle::query::*;
use crate::handle::visual_op::*;
use crate::vim_data::{CommandState, Mark, Mode, Motion, Synchronize, Vim, VisualSelect};
use crate::{META_CMD, META_INSERT, META_MODE, VI};
use rat_widget::textarea::TextAreaState;
use std::mem;

/// Begin normal mode.
#[inline]
pub fn begin_normal(_state: &mut TextAreaState, vi: &mut VI) -> bool {
    vi.meta_change |= META_MODE;
    vi.mode = Mode::Normal;
    true
}

#[inline]
pub fn end_normal(_state: &mut TextAreaState, vi: &mut VI) -> bool {
    vi.meta_change |= META_CMD;
    vi.cmd_str.clear();
    vi.cmd_unknown.clear();
    vi.cmd_parsed = CommandState::None;
    vi.matches.clear();
    vi.finds.clear();
    true
}

/// Begin visual mode.
#[inline]
pub fn begin_visual(block: VisualSelect, state: &mut TextAreaState, vi: &mut VI) -> bool {
    vi.meta_change |= META_MODE;
    vi.mode = Mode::Visual;
    vi.visual.mode = block;
    vi.visual.anchor = q_cursor(state);
    vi.visual.lead = q_cursor(state);
    vi.visual.sync = Synchronize::ToTextArea;
    true
}

#[inline]
pub fn end_visual(_state: &mut TextAreaState, vi: &mut VI) -> bool {
    vi.meta_change |= META_CMD;
    vi.cmd_str.clear();
    vi.cmd_unknown.clear();
    vi.cmd_parsed = CommandState::None;
    vi.visual.clear();
    true
}

/// Start insert mode.
pub fn begin_insert(state: &mut TextAreaState, vi: &mut VI) -> bool {
    vi.meta_change |= META_MODE | META_INSERT;
    vi.mode = Mode::Insert;
    vi.insert.insert_text.clear();
    let pos = q_cursor(state);
    q_set_mark(Mark::Insert, pos..pos, state, vi);
    q_set_mark(Mark::Change, pos..pos, state, vi);
    true
}

/// End insert mode.
pub fn end_insert(state: &mut TextAreaState, vi: &mut VI) -> Result<bool, VimError> {
    vi.meta_change |= 0;

    let last_cmd = mem::take(&mut vi.repeat_cmd);

    let r = match &last_cmd {
        Vim::Insert(mul) => repeat_insert(mul.saturating_sub(1), state, vi),
        Vim::Change(_, _, Motion::Visual) => end_visual_change(state, vi),
        Vim::Change(_, _, _) => false,
        Vim::Append(mul) => repeat_append(mul.saturating_sub(1), state, vi),
        Vim::AppendLine(mul) => repeat_append_line(mul.saturating_sub(1), state, vi),
        Vim::PrependLine(mul) => repeat_prepend_line(mul.saturating_sub(1), state, vi),
        _ => return Err(VimError::InvalidCommand),
    };

    let pos = q_cursor(state);
    q_set_mark(Mark::Change, pos..pos, state, vi);

    vi.repeat_cmd = last_cmd;

    Ok(r)
}
