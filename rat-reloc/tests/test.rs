use rat_reloc::{relocate_area, relocate_dark_offset, relocate_pos_tuple, relocate_position};
use ratatui_core::layout::{Position, Rect};

#[test]
fn test_relocate_area() {
    let area = Rect::new(5, 5, 10, 10);
    let clip = Rect::new(2, 2, 16, 16);

    let r = relocate_area(area, (2, 0), clip);
    assert_eq!(r, Rect::new(7, 5, 10, 10));
    let r = relocate_area(area, (-2, 0), clip);
    assert_eq!(r, Rect::new(3, 5, 10, 10));
    let r = relocate_area(area, (0, 2), clip);
    assert_eq!(r, Rect::new(5, 7, 10, 10));
    let r = relocate_area(area, (0, -2), clip);
    assert_eq!(r, Rect::new(5, 3, 10, 10));

    let r = relocate_area(area, (4, 0), clip);
    assert_eq!(r, Rect::new(9, 5, 9, 10));
    let r = relocate_area(area, (-4, 0), clip);
    assert_eq!(r, Rect::new(2, 5, 9, 10));
    let r = relocate_area(area, (0, 4), clip);
    assert_eq!(r, Rect::new(5, 9, 10, 9));
    let r = relocate_area(area, (0, -4), clip);
    assert_eq!(r, Rect::new(5, 2, 10, 9));

    let r = relocate_area(area, (-5, 0), clip);
    assert_eq!(r, Rect::new(2, 5, 8, 10));
    let r = relocate_area(area, (-10, 0), clip);
    assert_eq!(r, Rect::new(2, 5, 3, 10));
    let r = relocate_area(area, (-12, 0), clip);
    assert_eq!(r, Rect::new(2, 5, 1, 10));
    let r = relocate_area(area, (-13, 0), clip);
    assert_eq!(r, Rect::new(0, 0, 0, 0));

    let r = relocate_area(area, (0, -5), clip);
    assert_eq!(r, Rect::new(5, 2, 10, 8));
    let r = relocate_area(area, (0, -10), clip);
    assert_eq!(r, Rect::new(5, 2, 10, 3));
    let r = relocate_area(area, (0, -12), clip);
    assert_eq!(r, Rect::new(5, 2, 10, 1));
    let r = relocate_area(area, (0, -13), clip);
    assert_eq!(r, Rect::new(0, 0, 0, 0));
}

#[test]
fn test_relocate_position() {
    let pos = Position::new(5, 5);
    let clip = Rect::new(2, 2, 16, 16);

    let r = relocate_position(pos, (2, 0), clip);
    assert_eq!(r, Some(Position::new(7, 5)));
    let r = relocate_position(pos, (-2, 0), clip);
    assert_eq!(r, Some(Position::new(3, 5)));
    let r = relocate_position(pos, (0, 2), clip);
    assert_eq!(r, Some(Position::new(5, 7)));
    let r = relocate_position(pos, (0, -2), clip);
    assert_eq!(r, Some(Position::new(5, 3)));

    let r = relocate_position(pos, (4, 0), clip);
    assert_eq!(r, Some(Position::new(9, 5)));
    let r = relocate_position(pos, (-4, 0), clip);
    assert_eq!(r, None);
    let r = relocate_position(pos, (0, 4), clip);
    assert_eq!(r, Some(Position::new(5, 9)));
    let r = relocate_position(pos, (0, -4), clip);
    assert_eq!(r, None);

    let r = relocate_position(pos, (-3, 0), clip);
    assert_eq!(r, Some(Position::new(2, 5)));
    let r = relocate_position(pos, (-5, 0), clip);
    assert_eq!(r, None);
    let r = relocate_position(pos, (-10, 0), clip);
    assert_eq!(r, None);
    let r = relocate_position(pos, (-12, 0), clip);
    assert_eq!(r, None);
    let r = relocate_position(pos, (-13, 0), clip);
    assert_eq!(r, None);

    let r = relocate_position(pos, (0, -3), clip);
    assert_eq!(r, Some(Position::new(5, 2)));
    let r = relocate_position(pos, (0, -5), clip);
    assert_eq!(r, None);
    let r = relocate_position(pos, (0, -10), clip);
    assert_eq!(r, None);
    let r = relocate_position(pos, (0, -12), clip);
    assert_eq!(r, None);
    let r = relocate_position(pos, (0, -13), clip);
    assert_eq!(r, None);
}

#[test]
fn test_relocate_pos_tuple() {
    let pos = (5, 5);
    let clip = Rect::new(2, 2, 16, 16);

    let r = relocate_pos_tuple(pos, (2, 0), clip);
    assert_eq!(r, Some((7, 5)));
    let r = relocate_pos_tuple(pos, (-2, 0), clip);
    assert_eq!(r, Some((3, 5)));
    let r = relocate_pos_tuple(pos, (0, 2), clip);
    assert_eq!(r, Some((5, 7)));
    let r = relocate_pos_tuple(pos, (0, -2), clip);
    assert_eq!(r, Some((5, 3)));

    let r = relocate_pos_tuple(pos, (4, 0), clip);
    assert_eq!(r, Some((9, 5)));
    let r = relocate_pos_tuple(pos, (-4, 0), clip);
    assert_eq!(r, None);
    let r = relocate_pos_tuple(pos, (0, 4), clip);
    assert_eq!(r, Some((5, 9)));
    let r = relocate_pos_tuple(pos, (0, -4), clip);
    assert_eq!(r, None);

    let r = relocate_pos_tuple(pos, (-3, 0), clip);
    assert_eq!(r, Some((2, 5)));
    let r = relocate_pos_tuple(pos, (-5, 0), clip);
    assert_eq!(r, None);
    let r = relocate_pos_tuple(pos, (-10, 0), clip);
    assert_eq!(r, None);
    let r = relocate_pos_tuple(pos, (-12, 0), clip);
    assert_eq!(r, None);
    let r = relocate_pos_tuple(pos, (-13, 0), clip);
    assert_eq!(r, None);

    let r = relocate_pos_tuple(pos, (0, -3), clip);
    assert_eq!(r, Some((5, 2)));
    let r = relocate_pos_tuple(pos, (0, -5), clip);
    assert_eq!(r, None);
    let r = relocate_pos_tuple(pos, (0, -10), clip);
    assert_eq!(r, None);
    let r = relocate_pos_tuple(pos, (0, -12), clip);
    assert_eq!(r, None);
    let r = relocate_pos_tuple(pos, (0, -13), clip);
    assert_eq!(r, None);
}

#[test]
fn test_relocate_dark_offset() {
    let area = Rect::new(5, 5, 10, 10);
    let clip = Rect::new(2, 2, 16, 16);

    let r = relocate_dark_offset(area, (2, 0), clip);
    assert_eq!(r, (0, 0));
    let r = relocate_dark_offset(area, (-2, 0), clip);
    assert_eq!(r, (0, 0));
    let r = relocate_dark_offset(area, (0, 2), clip);
    assert_eq!(r, (0, 0));
    let r = relocate_dark_offset(area, (0, -2), clip);
    assert_eq!(r, (0, 0));

    let r = relocate_dark_offset(area, (4, 0), clip);
    assert_eq!(r, (0, 0));
    let r = relocate_dark_offset(area, (-4, 0), clip);
    assert_eq!(r, (1, 0));
    let r = relocate_dark_offset(area, (0, 4), clip);
    assert_eq!(r, (0, 0));
    let r = relocate_dark_offset(area, (0, -4), clip);
    assert_eq!(r, (0, 1));

    let r = relocate_dark_offset(area, (-5, 0), clip);
    assert_eq!(r, (2, 0));
    let r = relocate_dark_offset(area, (-10, 0), clip);
    assert_eq!(r, (7, 0));
    let r = relocate_dark_offset(area, (-12, 0), clip);
    assert_eq!(r, (9, 0));
    let r = relocate_dark_offset(area, (-13, 0), clip);
    assert_eq!(r, (10, 0));

    let r = relocate_dark_offset(area, (0, -5), clip);
    assert_eq!(r, (0, 2));
    let r = relocate_dark_offset(area, (0, -10), clip);
    assert_eq!(r, (0, 7));
    let r = relocate_dark_offset(area, (0, -12), clip);
    assert_eq!(r, (0, 9));
    let r = relocate_dark_offset(area, (0, -13), clip);
    assert_eq!(r, (0, 10));
}
