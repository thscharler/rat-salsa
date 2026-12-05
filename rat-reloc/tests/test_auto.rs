use rat_reloc::{
    RelocatableState, impl_relocatable_state, relocate_area, relocate_areas, relocate_dark_offset,
    relocate_pos_tuple, relocate_pos_tuple_opt, relocate_position, relocate_positions,
};
use ratatui_core::layout::{Position, Rect};

#[test]
fn relocate_area_clips_edges_and_empty_rectangles() {
    let clip = Rect::new(5, 5, 4, 4);

    assert_eq!(
        relocate_area(Rect::new(4, 5, 6, 3), (2, -1), Rect::new(5, 3, 4, 4)),
        Rect::new(6, 4, 3, 3)
    );
    assert_eq!(
        relocate_area(Rect::new(2, 6, 5, 2), (0, 0), clip),
        Rect::new(5, 6, 2, 2)
    );
    assert_eq!(
        relocate_area(Rect::new(7, 6, 5, 2), (0, 0), clip),
        Rect::new(7, 6, 2, 2)
    );
    assert_eq!(
        relocate_area(Rect::new(6, 2, 2, 5), (0, 0), clip),
        Rect::new(6, 5, 2, 2)
    );
    assert_eq!(
        relocate_area(Rect::new(6, 7, 2, 5), (0, 0), clip),
        Rect::new(6, 7, 2, 2)
    );

    assert_eq!(
        relocate_area(Rect::new(0, 5, 5, 3), (0, 0), clip),
        Rect::default()
    );
    assert_eq!(
        relocate_area(Rect::new(20, 20, 2, 2), (0, 0), clip),
        Rect::default()
    );
    assert_eq!(
        relocate_area(Rect::new(6, 6, 0, 2), (0, 0), clip),
        Rect::default()
    );
    assert_eq!(
        relocate_area(Rect::new(6, 6, 2, 0), (0, 0), clip),
        Rect::default()
    );
}

#[test]
fn relocate_area_saturates_at_coordinate_limits() {
    let clip = Rect::new(0, 0, u16::MAX, u16::MAX);

    assert_eq!(
        relocate_area(Rect::new(0, 3, 5, 2), (-2, 0), clip),
        Rect::new(0, 3, 3, 2)
    );
    assert_eq!(
        relocate_area(Rect::new(u16::MAX - 3, 3, 3, 2), (2, 0), clip),
        Rect::new(u16::MAX - 1, 3, 1, 2)
    );
    assert_eq!(
        relocate_area(Rect::new(u16::MAX - 2, 3, 2, 2), (3, 0), clip),
        Rect::default()
    );
}

#[test]
fn relocate_positions_respects_inclusive_and_exclusive_clip_edges() {
    let clip = Rect::new(5, 6, 3, 2);

    assert_eq!(
        relocate_position(Position::new(4, 6), (1, 0), clip),
        Some(Position::new(5, 6))
    );
    assert_eq!(
        relocate_position(Position::new(5, 6), (0, 0), clip),
        Some(Position::new(5, 6))
    );
    assert_eq!(relocate_position(Position::new(7, 6), (1, 0), clip), None);
    assert_eq!(relocate_position(Position::new(5, 7), (0, 1), clip), None);
    assert_eq!(relocate_pos_tuple((4, 6), (1, 0), clip), Some((5, 6)));
    assert_eq!(relocate_pos_tuple((7, 6), (1, 0), clip), None);
    assert_eq!(relocate_pos_tuple((5, 7), (0, 1), clip), None);
    assert_eq!(relocate_pos_tuple_opt(None, (1, 1), clip), None);
    assert_eq!(
        relocate_pos_tuple_opt(Some((4, 6)), (1, 0), clip),
        Some((5, 6))
    );
}

#[test]
fn relocate_slice_helpers_match_single_item_helpers() {
    let clip = Rect::new(2, 2, 5, 5);
    let original_areas = [Rect::new(1, 3, 3, 2), Rect::new(8, 8, 2, 2)];
    let expected_areas = original_areas.map(|area| relocate_area(area, (1, 0), clip));
    let mut areas = original_areas;
    relocate_areas(&mut areas, (1, 0), clip);
    assert_eq!(areas, expected_areas);

    let mut empty_areas: [Rect; 0] = [];
    relocate_areas(&mut empty_areas, (1, 0), clip);
    assert!(empty_areas.is_empty());

    let original_positions = [Position::new(1, 2), Position::new(20, 20)];
    let expected_positions =
        original_positions.map(|pos| relocate_position(pos, (1, 0), clip).unwrap_or_default());
    let mut positions = original_positions;
    relocate_positions(&mut positions, (1, 0), clip);
    assert_eq!(positions, expected_positions);

    let mut empty_positions: [Position; 0] = [];
    relocate_positions(&mut empty_positions, (1, 0), clip);
    assert!(empty_positions.is_empty());
}

struct AutoRelocState {
    area: Rect,
    popup_area: Rect,
}

impl_relocatable_state!(area, popup_area for AutoRelocState);

#[test]
fn relocatable_state_implementations_and_macro_relocate_areas() {
    let clip = Rect::new(3, 3, 5, 5);

    let mut area = Rect::new(2, 4, 3, 2);
    area.relocate((1, 0), clip);
    assert_eq!(area, Rect::new(3, 4, 3, 2));

    let mut areas = [Rect::new(2, 4, 3, 2), Rect::new(4, 4, 2, 2)];
    areas.as_mut_slice().relocate((1, 0), clip);
    assert_eq!(areas, [Rect::new(3, 4, 3, 2), Rect::new(5, 4, 2, 2)]);

    let mut unit = ();
    unit.relocate((1, 2), clip);

    let mut state = AutoRelocState {
        area: Rect::new(2, 4, 3, 2),
        popup_area: Rect::new(4, 4, 2, 2),
    };
    state.relocate((1, 0), clip);
    assert_eq!(state.area, Rect::new(3, 4, 3, 2));
    assert_eq!(state.popup_area, Rect::new(5, 4, 2, 2));

    let before_popup_relocation = (state.area, state.popup_area);
    state.relocate_popup((1, 1), clip);
    assert_eq!((state.area, state.popup_area), before_popup_relocation);
}

#[derive(Default)]
struct RelocationProbe {
    regular: Option<((i16, i16), Rect)>,
    popup: Option<((i16, i16), Rect)>,
}

impl RelocatableState for RelocationProbe {
    fn relocate(&mut self, shift: (i16, i16), clip: Rect) {
        self.regular = Some((shift, clip));
    }

    fn relocate_popup(&mut self, shift: (i16, i16), clip: Rect) {
        self.popup = Some((shift, clip));
    }
}

#[test]
fn hidden_relocation_uses_zero_shift_and_empty_clip() {
    let mut probe = RelocationProbe::default();

    probe.relocate_hidden();
    assert_eq!(probe.regular, Some(((0, 0), Rect::default())));

    probe.relocate_popup_hidden();
    assert_eq!(probe.popup, Some(((0, 0), Rect::default())));
}

#[test]
fn relocate_dark_offset_handles_both_axes_and_positive_shifts() {
    let area = Rect::new(5, 5, 10, 10);
    let clip = Rect::new(2, 2, 16, 16);

    assert_eq!(relocate_dark_offset(area, (-5, -7), clip), (2, 4));
    assert_eq!(relocate_dark_offset(area, (2, 3), clip), (0, 0));
}
