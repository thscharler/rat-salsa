use crate::error::VimError;
use crate::handle::core_op::*;
use crate::handle::motion_op::*;
use crate::handle::query::*;
use crate::vim_data::{Mark, Motion};
use crate::{META_MARKS, VI};
use rat_widget::textarea::TextAreaState;
use std::cmp::min;

/// Move the cursor.
pub fn move_cursor(
    mul: u32,
    motion: &Motion,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<bool, VimError> {
    let npos = motion_as_move(mul, motion, state, vi)?;
    let r = if let Some(npos) = npos {
        if is_motion_a_jump(motion) {
            let pos = q_cursor(state);
            q_set_mark(Mark::Jump, pos..pos, state, vi);
        }
        let r = q_set_cursor(npos.start, state);
        Ok(r)
    } else {
        Ok(false)
    };
    r
}

/// Jump around in the jump history.
pub fn jump_history(mul: i32, state: &mut TextAreaState, vi: &mut VI) -> bool {
    vi.meta_change |= META_MARKS;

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
    vi.meta_change |= META_MARKS;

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

    q_set_cursor(vi.marks.change[new_idx].start, state)
}
