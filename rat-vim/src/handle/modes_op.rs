use crate::VI;
use crate::error::VimError;
use crate::handle::change_op::*;
use crate::handle::core_op::*;
use crate::handle::query::*;
use crate::handle::visual_op::*;
use crate::vim_data::{CommandState, Mark, Mode, Motion, Synchronize, Vim, VisualSelect};
use rat_widget::textarea::TextAreaState;
use std::mem;

/// Begin normal mode.
#[inline]
pub fn begin_normal(_state: &mut TextAreaState, vi: &mut VI) -> bool {
    vi.mode = Mode::Normal;
    true
}

#[inline]
pub fn end_normal(_state: &mut TextAreaState, vi: &mut VI) -> bool {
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
    vi.mode = Mode::Visual;
    vi.visual.mode = block;
    vi.visual.anchor = q_cursor(state);
    vi.visual.lead = q_cursor(state);
    vi.visual.sync = Synchronize::ToTextArea;
    true
}

#[inline]
pub fn end_visual(_state: &mut TextAreaState, vi: &mut VI) -> bool {
    vi.cmd_str.clear();
    vi.cmd_unknown.clear();
    vi.cmd_parsed = CommandState::None;
    vi.visual.last_anchor = vi.visual.anchor;
    vi.visual.last_lead = vi.visual.lead;
    vi.visual.anchor = Default::default();
    vi.visual.lead = Default::default();
    vi.visual.clear();
    true
}

/// Start insert mode.
pub fn begin_insert(state: &mut TextAreaState, vi: &mut VI) -> bool {
    vi.mode = Mode::Insert;
    vi.repeat_insert_text.clear();
    q_set_mark(Mark::Insert, q_cursor(state), vi);
    q_set_mark(Mark::ChangeStart, q_cursor(state), vi);
    true
}

/// End insert mode.
pub fn end_insert(state: &mut TextAreaState, vi: &mut VI) -> Result<bool, VimError> {
    let last_cmd = mem::take(&mut vi.repeat_cmd);

    match &last_cmd {
        Vim::Insert(mul) => {
            repeat_insert(mul.saturating_sub(1), state, vi);
        }
        Vim::Change(_, _, Motion::Visual) => {
            end_visual_change(state, vi);
        }
        Vim::Change(_, _, _) => {}
        Vim::Append(mul) => {
            repeat_append(mul.saturating_sub(1), state, vi);
        }
        Vim::AppendLine(mul) => {
            repeat_append_line(mul.saturating_sub(1), state, vi);
        }
        Vim::PrependLine(mul) => {
            repeat_prepend_line(mul.saturating_sub(1), state, vi);
        }
        _ => return Err(VimError::InvalidCommand),
    };

    q_set_mark(Mark::ChangeEnd, q_cursor(state), vi);

    vi.repeat_cmd = last_cmd;

    Ok(true)
}
