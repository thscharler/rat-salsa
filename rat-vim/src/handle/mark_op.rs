use crate::VI;
use crate::handle::core_op::*;
use crate::handle::query::*;
use crate::vim_data::Mark;
use rat_widget::textarea::TextAreaState;

/// Set a text-mark.
pub fn set_mark(mark: Mark, state: &mut TextAreaState, vi: &mut VI) -> bool {
    let pos = q_cursor(state);
    let end = q_move_right(1, state);
    q_set_mark(mark, pos..end, state, vi);
    false
}
