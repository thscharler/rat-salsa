use crate::VI;
use crate::error::VimError;
use crate::handle::query::*;
use crate::handle::scroll_op::scroll_to_pos;
use rat_widget::textarea::TextAreaState;

/// Search regex backwards.
pub fn search_back_preview(
    mul: u32,
    term: &str,
    tmp: bool,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<bool, VimError> {
    if let Some(pos) = q_search_fwd(mul, term, tmp, state, vi)? {
        scroll_to_pos(pos.end, state);
        Ok(true)
    } else {
        Ok(false)
    }
}

/// Search regex forwards.
pub fn search_fwd_preview(
    mul: u32,
    term: &str,
    tmp: bool,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<bool, VimError> {
    if let Some(pos) = q_search_back(mul, term, tmp, state, vi)? {
        scroll_to_pos(pos.end, state);
        Ok(true)
    } else {
        Ok(false)
    }
}
