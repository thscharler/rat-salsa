use crate::vim_data::Synchronize;
use crate::{
    META_FINDS, META_MARKS, META_MATCHES, META_VISUAL, STYLE_FIND, STYLE_MARK_A, STYLE_MARK_Z,
    STYLE_MATCHES, STYLE_VISUAL, VI,
};
use rat_widget::textarea::TextAreaState;

/// Synchronizes styles for Matches, Finds and the Visual selection.
///
/// Can sync both ways depending on each sync setting.
pub fn sync_styles(state: &mut TextAreaState, vi: &mut VI) -> bool {
    let mut r = false;
    r |= sync_matches(state, vi);
    r |= sync_finds(state, vi);
    r |= sync_visual(state, vi);
    r |= sync_marks(state, vi);
    r
}

/// Synchronize matches.
fn sync_matches(state: &mut TextAreaState, vi: &mut VI) -> bool {
    match vi.matches.sync {
        Synchronize::None => false,
        Synchronize::ToTextArea => {
            vi.meta_change |= META_MATCHES;
            vi.matches.sync = Synchronize::None;
            state.remove_style_fully(STYLE_MATCHES);
            for r in &vi.matches.list {
                state.add_style(r.0.clone(), STYLE_MATCHES)
            }
            true
        }
        Synchronize::FromTextArea => {
            vi.meta_change |= META_MATCHES;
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
            vi.meta_change |= META_FINDS;
            vi.finds.sync = Synchronize::None;
            state.remove_style_fully(STYLE_FIND);
            for r in &vi.finds.list {
                state.add_style(r.0.clone(), STYLE_FIND)
            }
            true
        }
        Synchronize::FromTextArea => {
            vi.meta_change |= META_FINDS;
            vi.finds.sync = Synchronize::None;
            vi.finds.list.clear();
            state.styles_in_match(0..state.len_bytes(), STYLE_FIND, &mut vi.finds.list);
            false
        }
    }
}

/// Synchronize marks.
fn sync_marks(state: &mut TextAreaState, vi: &mut VI) -> bool {
    match vi.marks.sync {
        Synchronize::None => false,
        Synchronize::ToTextArea => {
            vi.meta_change |= META_MARKS;
            vi.marks.sync = Synchronize::None;
            for s in STYLE_MARK_A..=STYLE_MARK_Z {
                state.remove_style_fully(s);
            }
            for (n, pos) in vi.marks.list.iter().enumerate() {
                if let Some(range) = pos {
                    state.add_style(range.clone(), STYLE_MARK_A + n)
                }
            }
            true
        }
        Synchronize::FromTextArea => {
            vi.meta_change |= META_MARKS;
            vi.marks.sync = Synchronize::None;

            for n in STYLE_MARK_A..=STYLE_MARK_Z {
                state.styles_in_match(
                    0..state.len_bytes(),
                    STYLE_MARK_A + n,
                    &mut vi.tmp.tmp_style,
                );
                if let Some((range, _)) = vi.tmp.tmp_style.first() {
                    vi.marks.list[n] = Some(range.clone());
                } else {
                    vi.marks.list[n] = None;
                }
                vi.tmp.tmp_style.clear();
            }
            false
        }
    }
}

/// Synchronize the visual selection.
fn sync_visual(state: &mut TextAreaState, vi: &mut VI) -> bool {
    match vi.visual.sync {
        Synchronize::None => false,
        Synchronize::ToTextArea => {
            vi.meta_change |= META_VISUAL;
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
