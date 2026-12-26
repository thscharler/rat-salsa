use crate::VI;
use rat_widget::textarea::TextAreaState;

/// Scroll to the current match.
pub fn scroll_to_search_idx(state: &mut TextAreaState, vi: &mut VI) {
    if let Some(idx) = vi.matches.idx {
        let pos = state.byte_pos(vi.matches.list[idx].0.start);
        state.scroll_to_pos(pos);
    }
}

/// Scroll the cursor line to the middle.
pub fn scroll_cursor_to_middle(state: &mut TextAreaState) -> bool {
    let c = state.cursor();
    if let Some((_rx, ry)) = state.pos_to_relative_screen(c) {
        let noy = ry - (state.rendered.height as i16) / 2;
        if let Some(no) = state.relative_screen_to_pos((0, noy)) {
            let mut r = false;
            r |= state.set_sub_row_offset(no.x);
            r |= state.set_offset((0, no.y));
            r
        } else {
            state.scroll_cursor_to_visible();
            true
        }
    } else {
        state.scroll_cursor_to_visible();
        true
    }
}

/// Scroll the cursor line to the bottom.
pub fn scroll_cursor_to_bottom(state: &mut TextAreaState) -> bool {
    let c = state.cursor();
    if let Some((_rx, ry)) = state.pos_to_relative_screen(c) {
        let noy = ry - state.rendered.height.saturating_sub(1) as i16;
        if let Some(no) = state.relative_screen_to_pos((0, noy)) {
            let mut r = false;
            r |= state.set_sub_row_offset(no.x);
            r |= state.set_offset((0, no.y));
            r
        } else {
            state.scroll_cursor_to_visible();
            true
        }
    } else {
        state.scroll_cursor_to_visible();
        true
    }
}

/// Scroll the cursor line to the top.
pub fn scroll_cursor_to_top(state: &mut TextAreaState) -> bool {
    let c = state.cursor();
    if let Some((_rx, ry)) = state.pos_to_relative_screen(c) {
        if let Some(no) = state.relative_screen_to_pos((0, ry)) {
            let mut r = false;
            r |= state.set_sub_row_offset(no.x);
            r |= state.set_offset((0, no.y));
            r
        } else {
            state.scroll_cursor_to_visible();
            true
        }
    } else {
        state.scroll_cursor_to_visible();
        true
    }
}

/// Scroll up lines.
pub fn scroll_up(mul: u32, state: &mut TextAreaState) -> bool {
    state.scroll_up(mul)
}

/// Scroll down lines.
pub fn scroll_down(mul: u32, state: &mut TextAreaState) -> bool {
    state.scroll_down(mul)
}

/// Scroll up mul pages.
pub fn scroll_page_up(mul: u32, state: &mut TextAreaState, vi: &mut VI) -> bool {
    if vi.page.0 != state.vertical_page() {
        vi.page = (state.vertical_page(), state.vertical_page() / 2);
    }

    state.scroll_up((vi.page.0 * mul).saturating_sub(2))
}

/// Scroll down mul pages.
pub fn scroll_page_down(mul: u32, state: &mut TextAreaState, vi: &mut VI) -> bool {
    if vi.page.0 != state.vertical_page() {
        vi.page = (state.vertical_page(), state.vertical_page() / 2);
    }

    state.scroll_down((vi.page.0 * mul).saturating_sub(2))
}
