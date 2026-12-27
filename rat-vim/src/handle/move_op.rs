use crate::VI;
use crate::error::VimError;
use crate::handle::core_op::*;
use crate::handle::motion_op::*;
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
            q_set_mark(Mark::Jump, state.cursor(), vi);
        }
        state.scroll_to_pos(npos.end);
        state.set_cursor(npos.start, false);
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
        state.set_cursor(vi.marks.jump[vi.marks.jump_idx], false);
    }
}

/// Jump around in the change history.
pub fn jump_change(mul: i32, state: &mut TextAreaState, vi: &mut VI) {
    vi.marks.change_idx = vi.marks.change_idx.saturating_add_signed(mul as isize);
    if vi.marks.change_idx > vi.marks.change.len() {
        vi.marks.change_idx = vi.marks.change.len();
    }

    if vi.marks.change_idx < vi.marks.change.len() {
        state.set_cursor(vi.marks.change[vi.marks.change_idx].0, false);
    }
}
