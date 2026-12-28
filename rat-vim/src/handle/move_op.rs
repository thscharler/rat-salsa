use crate::VI;
use crate::error::VimError;
use crate::handle::core_op::*;
use crate::handle::motion_op::*;
use crate::handle::query::*;
use crate::handle::scroll_op::*;
use crate::vim_data::{Mark, Motion};
use rat_widget::textarea::TextAreaState;
use std::cmp::min;

/// Move the cursor.
pub fn move_cursor(
    mul: u32,
    motion: &Motion,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<bool, VimError> {
    if let Some(npos) = motion_as_move(mul, motion, state, vi)? {
        if is_motion_a_jump(motion) {
            q_set_mark(Mark::Jump, q_cursor(state), vi);
        }
        scroll_to_pos(npos.end, state);
        Ok(q_set_cursor(npos.start, state))
    } else {
        Ok(false)
    }
}

/// Jump around in the jump history.
pub fn jump_history(mul: i32, state: &mut TextAreaState, vi: &mut VI) -> bool {
    if vi.marks.jump.is_empty() {
        vi.marks.jump_idx = None;
        return false;
    }
    let idx = if let Some(idx) = vi.marks.jump_idx {
        min(idx, vi.marks.jump.len())
    } else {
        vi.marks.jump.len()
    };

    let new_idx = min(
        idx.saturating_add_signed(mul as isize),
        vi.marks.jump.len() - 1,
    );
    vi.marks.jump_idx = Some(new_idx);

    q_set_cursor(vi.marks.jump[new_idx], state)
}

/// Jump around in the change history.
pub fn jump_change(mul: i32, state: &mut TextAreaState, vi: &mut VI) -> bool {
    if vi.marks.change.is_empty() {
        vi.marks.change_idx = None;
        return false;
    }
    let idx = if let Some(idx) = vi.marks.change_idx {
        min(idx, vi.marks.change.len())
    } else {
        vi.marks.change.len()
    };

    let new_idx = min(
        idx.saturating_add_signed(mul as isize),
        vi.marks.change.len() - 1,
    );
    vi.marks.change_idx = Some(new_idx);

    q_set_cursor(vi.marks.change[new_idx].0, state)
}
