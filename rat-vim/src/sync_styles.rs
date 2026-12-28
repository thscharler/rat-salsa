use crate::vim_data::Synchronize;
use crate::{STYLE_FIND, STYLE_MATCHES, STYLE_VISUAL, VI};
use rat_widget::textarea::TextAreaState;

/// Synchronizes styles for Matches, Finds and the Visual selection.
///
/// Can sync both ways depending on each sync setting.
pub fn sync_styles(state: &mut TextAreaState, vi: &mut VI) -> bool {
    let mut r = false;
    r |= sync_matches(state, vi);
    r |= sync_finds(state, vi);
    r |= sync_visual(state, vi);
    vi.marks.sync = Synchronize::None;
    r
}

/// Synchronize matches.
fn sync_matches(state: &mut TextAreaState, vi: &mut VI) -> bool {
    match vi.matches.sync {
        Synchronize::None => false,
        Synchronize::ToTextArea => {
            vi.matches.sync = Synchronize::None;
            state.remove_style_fully(STYLE_MATCHES);
            for r in &vi.matches.list {
                state.add_style(r.0.clone(), STYLE_MATCHES)
            }
            true
        }
        Synchronize::FromTextArea => {
            vi.matches.sync = Synchronize::None;
            vi.matches.list.clear();
            state.styles_in_match(0..state.len_bytes(), STYLE_MATCHES, &mut vi.matches.list);
            false
        }
    }
}

/// Synchronize finds.
fn sync_finds(state: &mut TextAreaState, vi: &mut VI) -> bool {
    match vi.finds.sync {
        Synchronize::None => false,
        Synchronize::ToTextArea => {
            vi.finds.sync = Synchronize::None;
            state.remove_style_fully(STYLE_FIND);
            for r in &vi.finds.list {
                state.add_style(r.0.clone(), STYLE_FIND)
            }
            true
        }
        Synchronize::FromTextArea => {
            vi.finds.sync = Synchronize::None;
            vi.finds.list.clear();
            state.styles_in_match(0..state.len_bytes(), STYLE_FIND, &mut vi.finds.list);
            false
        }
    }
}

/// Synchronize the visual selection.
fn sync_visual(state: &mut TextAreaState, vi: &mut VI) -> bool {
    match vi.visual.sync {
        Synchronize::None => false,
        Synchronize::ToTextArea => {
            vi.visual.sync = Synchronize::None;
            state.remove_style_fully(STYLE_VISUAL);
            for r in &vi.visual.list {
                state.add_style(r.0.clone(), STYLE_VISUAL)
            }
            true
        }
        Synchronize::FromTextArea => {
            unreachable!("no sync");
        }
    }
}
