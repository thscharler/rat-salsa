use rat_ftable::selection::RowSelection;
use rat_ftable2::RowHeights;
use rat_ftable2::TableState;
use ratatui_core::layout::Rect;

// note: should be in sync with tests for rat_widget::List

#[test]
fn test_row_at_drag() {
    let mut s = TableState::<RowSelection>::new();
    s.table_area = Rect::new(5, 5, 10, 10);
    s.set_row_offset(100);
    s.row_areas = vec![
        Rect::new(5, 5, 10, 1),
        Rect::new(5, 6, 10, 1),
        Rect::new(5, 7, 10, 1),
        Rect::new(5, 8, 10, 1),
    ];

    assert_eq!(s.row_at_drag((10, 4)), 99);
    assert_eq!(s.row_at_drag((10, 5)), 100);
    assert_eq!(s.row_at_drag((10, 6)), 101);
    assert_eq!(s.row_at_drag((10, 7)), 102);
    assert_eq!(s.row_at_drag((10, 8)), 103);
    assert_eq!(s.row_at_drag((10, 9)), 104);
}

#[test]
fn test_scroll_to_past_rows() {
    let mut s = TableState::<RowSelection>::new();
    s.inner = Rect::new(5, 5, 10, 10);
    s.table_area = Rect::new(5, 5, 10, 10);
    s.row_heights = RowHeights::Uniform(1);
    s.rows = 10;

    assert_eq!(s.scroll_to_row(10), false);
    assert_eq!(s.scroll_to_row(11), false);
}

#[test]
fn test_scroll_to_before_render() {
    let mut s = TableState::<RowSelection>::new();
    s.table_area = Rect::default();
    s.row_heights = RowHeights::Uniform(1);
    s.rows = 100;

    assert_eq!(s.scroll_to_row(10), true);
    assert_eq!(s.row_offset(), 10);
    assert_eq!(s.scroll_to_row(11), true);
    assert_eq!(s.row_offset(), 11);
}

#[test]
fn test_scroll_to_row_height_0() {
    let mut s = TableState::<RowSelection>::new();
    s.table_area = Rect::default();
    s.row_heights = RowHeights::Uniform(0);
    s.rows = 100;

    assert_eq!(s.scroll_to_row(9), true);
    assert_eq!(s.row_offset(), 9);
    assert_eq!(s.scroll_to_row(10), true);
    assert_eq!(s.row_offset(), 10);
}

#[test]
fn test_scroll_to_uniform_1() {
    let mut s = TableState::<RowSelection>::new();
    s.inner = Rect::new(5, 5, 10, 10);
    s.table_area = Rect::new(5, 5, 10, 10);
    s.row_heights = RowHeights::Uniform(1);
    s.rows = 100;

    s.set_row_offset(10);
    assert_eq!(s.scroll_to_row(9), true);
    assert_eq!(s.row_offset(), 9);
    s.set_row_offset(10);
    assert_eq!(s.scroll_to_row(10), false);
    assert_eq!(s.row_offset(), 10);
    s.set_row_offset(10);
    assert_eq!(s.scroll_to_row(11), false);
    assert_eq!(s.row_offset(), 10);
    s.set_row_offset(10);
    assert_eq!(s.scroll_to_row(19), false);
    assert_eq!(s.row_offset(), 10);
    s.set_row_offset(10);
    assert_eq!(s.scroll_to_row(20), true);
    assert_eq!(s.row_offset(), 11);

    let mut s = TableState::<RowSelection>::new();
    s.inner = Rect::new(5, 5, 10, 10);
    s.table_area = Rect::new(5, 5, 10, 10);
    s.row_heights = RowHeights::Uniform(2);
    s.rows = 100;

    s.set_row_offset(10);
    assert_eq!(s.scroll_to_row(9), true);
    assert_eq!(s.row_offset(), 9);
    s.set_row_offset(10);
    assert_eq!(s.scroll_to_row(10), false);
    assert_eq!(s.row_offset(), 10);
    s.set_row_offset(10);
    assert_eq!(s.scroll_to_row(11), false);
    assert_eq!(s.row_offset(), 10);
    s.set_row_offset(10);
    assert_eq!(s.scroll_to_row(14), false);
    assert_eq!(s.row_offset(), 10);
    s.set_row_offset(10);
    assert_eq!(s.scroll_to_row(20), true);
    assert_eq!(s.row_offset(), 16);

    let mut s = TableState::<RowSelection>::new();
    s.inner = Rect::new(5, 5, 10, 10);
    s.table_area = Rect::new(5, 5, 10, 10);
    s.row_heights = RowHeights::Uniform(3);
    s.rows = 100;

    s.set_row_offset(10);
    assert_eq!(s.scroll_to_row(9), true);
    assert_eq!(s.row_offset(), 9);
    s.set_row_offset(10);
    assert_eq!(s.scroll_to_row(10), false);
    assert_eq!(s.row_offset(), 10);
    s.set_row_offset(10);
    assert_eq!(s.scroll_to_row(11), false);
    assert_eq!(s.row_offset(), 10);
    s.set_row_offset(10);
    assert_eq!(s.scroll_to_row(12), false);
    assert_eq!(s.row_offset(), 10);
    s.set_row_offset(10);
    assert_eq!(s.scroll_to_row(13), true);
    assert_eq!(s.row_offset(), 11);
    s.set_row_offset(10);
    assert_eq!(s.scroll_to_row(14), true);
    assert_eq!(s.row_offset(), 12);
    s.set_row_offset(10);
    assert_eq!(s.scroll_to_row(20), true);
    assert_eq!(s.row_offset(), 18);

    let mut s = TableState::<RowSelection>::new();
    s.inner = Rect::new(5, 5, 10, 10);
    s.table_area = Rect::new(5, 5, 10, 10);
    s.row_heights = RowHeights::Uniform(12);
    s.rows = 100;

    s.set_row_offset(10);
    assert_eq!(s.scroll_to_row(9), true);
    assert_eq!(s.row_offset(), 9);
    s.set_row_offset(10);
    assert_eq!(s.scroll_to_row(10), false);
    assert_eq!(s.row_offset(), 10);
    s.set_row_offset(10);
    assert_eq!(s.scroll_to_row(11), true);
    assert_eq!(s.row_offset(), 11);
}
