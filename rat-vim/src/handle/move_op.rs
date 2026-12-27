use crate::VI;
use crate::error::VimError;
use crate::handle::core_op::*;
use crate::handle::motion_op::*;
use crate::handle::query::*;
use crate::handle::scroll_op::*;
use crate::vim_data::{Mark, Motion};
use rat_widget::textarea::TextAreaState;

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
        q_set_cursor(npos.start, state);
    }
    Ok(true)
}

/// Jump around in the jump history.
pub fn jump_history(mul: i32, state: &mut TextAreaState, vi: &mut VI) {
    vi.marks.jump_idx = vi.marks.jump_idx.saturating_add_signed(mul as isize);
    if vi.marks.jump_idx > vi.marks.jump.len() {
        vi.marks.jump_idx = vi.marks.jump.len();
    }

    if vi.marks.jump_idx < vi.marks.jump.len() {
        q_set_cursor(vi.marks.jump[vi.marks.jump_idx], state);
    }
}

/// Jump around in the change history.
pub fn jump_change(mul: i32, state: &mut TextAreaState, vi: &mut VI) {
    vi.marks.change_idx = vi.marks.change_idx.saturating_add_signed(mul as isize);
    if vi.marks.change_idx > vi.marks.change.len() {
        vi.marks.change_idx = vi.marks.change.len();
    }

    if vi.marks.change_idx < vi.marks.change.len() {
        q_set_cursor(vi.marks.change[vi.marks.change_idx].0, state);
    }
}
