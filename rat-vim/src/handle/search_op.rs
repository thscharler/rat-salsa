use crate::VI;
use crate::error::VimError;
use crate::handle::query::*;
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
        state.scroll_to_pos(pos.end);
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
        state.scroll_to_pos(pos.end);
        Ok(true)
    } else {
        Ok(false)
    }
}
