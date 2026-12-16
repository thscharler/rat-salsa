use rat_widget::list::selection::RowSelection;
use rat_widget::list::{ListState, RowHeights};
use ratatui_core::layout::Rect;
use ratatui_widgets::list::ListDirection;

// note: should be in sync with tests for rat_ftable2

#[test]
fn test_row_at_drag() {
    let mut s = ListState::<RowSelection>::new();
    s.inner = Rect::new(5, 5, 10, 10);
    s.set_offset(100);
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

    let mut s = ListState::<RowSelection>::new();
    s.inner = Rect::new(5, 5, 10, 10);
    s.set_offset(1);
    s.row_areas = vec![
        Rect::new(5, 5, 10, 1),
        Rect::new(5, 6, 10, 1),
        Rect::new(5, 7, 10, 1),
        Rect::new(5, 8, 10, 1),
    ];

    assert_eq!(s.row_at_drag((10, 0)), 0);
    assert_eq!(s.row_at_drag((10, 4)), 0);
    assert_eq!(s.row_at_drag((10, 5)), 1);
    assert_eq!(s.row_at_drag((10, 6)), 2);
    assert_eq!(s.row_at_drag((10, 7)), 3);
    assert_eq!(s.row_at_drag((10, 8)), 4);
    assert_eq!(s.row_at_drag((10, 9)), 5);
    assert_eq!(s.row_at_drag((10, 10000)), 9996);
}

#[test]
fn test_row_at_drag_2() {
    let mut s = ListState::<RowSelection>::new();
    s.inner = Rect::new(5, 5, 10, 10);
    s.set_offset(100);
    s.direction = ListDirection::BottomToTop;
    s.row_areas = vec![
        Rect::new(5, 14, 10, 1),
        Rect::new(5, 13, 10, 1),
        Rect::new(5, 12, 10, 1),
        Rect::new(5, 11, 10, 1),
    ];

    assert_eq!(s.row_at_drag((10, 4)), 110);
    assert_eq!(s.row_at_drag((10, 5)), 109);
    assert_eq!(s.row_at_drag((10, 6)), 108);
    assert_eq!(s.row_at_drag((10, 7)), 107);
    assert_eq!(s.row_at_drag((10, 8)), 106);
    assert_eq!(s.row_at_drag((10, 9)), 105);
    assert_eq!(s.row_at_drag((10, 10)), 104);
    assert_eq!(s.row_at_drag((10, 11)), 103);
    assert_eq!(s.row_at_drag((10, 12)), 102);
    assert_eq!(s.row_at_drag((10, 13)), 101);
    assert_eq!(s.row_at_drag((10, 14)), 100);
    assert_eq!(s.row_at_drag((10, 15)), 99);
    assert_eq!(s.row_at_drag((10, 16)), 98);
    assert_eq!(s.row_at_drag((10, 10000)), 0);
}

#[test]
fn test_scroll_to_past_rows() {
    let mut s = ListState::<RowSelection>::new();
    s.inner = Rect::new(5, 5, 10, 10);
    s.row_heights = RowHeights::Uniform(1);
    s.rows = 10;
    s.scroll.max_offset = 10;

    assert_eq!(s.scroll_to(10), false);
    assert_eq!(s.scroll_to(11), false);
}

#[test]
fn test_scroll_to_before_render() {
    let mut s = ListState::<RowSelection>::new();
    s.inner = Rect::default();
    s.row_heights = RowHeights::Uniform(1);
    s.rows = 100;
    s.scroll.max_offset = 100;

    assert_eq!(s.scroll_to(10), true);
    assert_eq!(s.offset(), 10);
    assert_eq!(s.scroll_to(11), true);
    assert_eq!(s.offset(), 11);
}

#[test]
fn test_scroll_to_row_height_0() {
    let mut s = ListState::<RowSelection>::new();
    s.inner = Rect::default();
    s.row_heights = RowHeights::Uniform(0);
    s.rows = 100;
    s.scroll.max_offset = 100;

    assert_eq!(s.scroll_to(9), true);
    assert_eq!(s.offset(), 9);
    assert_eq!(s.scroll_to(10), true);
    assert_eq!(s.offset(), 10);
}

#[test]
fn test_scroll_to_uniform_1() {
    let mut s = ListState::<RowSelection>::new();
    s.inner = Rect::new(5, 5, 10, 10);
    s.row_heights = RowHeights::Uniform(1);
    s.rows = 100;
    s.scroll.max_offset = 100;

    s.set_offset(10);
    assert_eq!(s.scroll_to(9), true);
    assert_eq!(s.offset(), 9);
    s.set_offset(10);
    assert_eq!(s.scroll_to(10), false);
    assert_eq!(s.offset(), 10);
    s.set_offset(10);
    assert_eq!(s.scroll_to(11), false);
    assert_eq!(s.offset(), 10);
    s.set_offset(10);
    assert_eq!(s.scroll_to(19), false);
    assert_eq!(s.offset(), 10);
    s.set_offset(10);
    assert_eq!(s.scroll_to(20), true);
    assert_eq!(s.offset(), 11);

    let mut s = ListState::<RowSelection>::new();
    s.inner = Rect::new(5, 5, 10, 10);
    s.row_heights = RowHeights::Uniform(2);
    s.rows = 100;
    s.scroll.max_offset = 100;

    s.set_offset(10);
    assert_eq!(s.scroll_to(9), true);
    assert_eq!(s.offset(), 9);
    s.set_offset(10);
    assert_eq!(s.scroll_to(10), false);
    assert_eq!(s.offset(), 10);
    s.set_offset(10);
    assert_eq!(s.scroll_to(11), false);
    assert_eq!(s.offset(), 10);
    s.set_offset(10);
    assert_eq!(s.scroll_to(14), false);
    assert_eq!(s.offset(), 10);
    s.set_offset(10);
    assert_eq!(s.scroll_to(20), true);
    assert_eq!(s.offset(), 16);

    let mut s = ListState::<RowSelection>::new();
    s.inner = Rect::new(5, 5, 10, 10);
    s.row_heights = RowHeights::Uniform(3);
    s.rows = 100;
    s.scroll.max_offset = 100;

    s.set_offset(10);
    assert_eq!(s.scroll_to(9), true);
    assert_eq!(s.offset(), 9);
    s.set_offset(10);
    assert_eq!(s.scroll_to(10), false);
    assert_eq!(s.offset(), 10);
    s.set_offset(10);
    assert_eq!(s.scroll_to(11), false);
    assert_eq!(s.offset(), 10);
    s.set_offset(10);
    assert_eq!(s.scroll_to(12), false);
    assert_eq!(s.offset(), 10);
    s.set_offset(10);
    assert_eq!(s.scroll_to(13), true);
    assert_eq!(s.offset(), 11);
    s.set_offset(10);
    assert_eq!(s.scroll_to(14), true);
    assert_eq!(s.offset(), 12);
    s.set_offset(10);
    assert_eq!(s.scroll_to(20), true);
    assert_eq!(s.offset(), 18);

    let mut s = ListState::<RowSelection>::new();
    s.inner = Rect::new(5, 5, 10, 10);
    s.row_heights = RowHeights::Uniform(12);
    s.rows = 100;
    s.scroll.max_offset = 100;

    s.set_offset(10);
    assert_eq!(s.scroll_to(9), true);
    assert_eq!(s.offset(), 9);
    s.set_offset(10);
    assert_eq!(s.scroll_to(10), false);
    assert_eq!(s.offset(), 10);
    s.set_offset(10);
    assert_eq!(s.scroll_to(11), true);
    assert_eq!(s.offset(), 11);
}

#[test]
fn test_scroll_to_uniform_padded_1() {
    let mut s = ListState::<RowSelection>::new();
    s.inner = Rect::new(5, 5, 10, 10);
    s.row_heights = RowHeights::Uniform(1);
    s.scroll_padding = 1;
    s.rows = 100;
    s.scroll.max_offset = 100;

    s.set_offset(10);
    assert_eq!(s.scroll_to(9), true);
    assert_eq!(s.offset(), 8);
    s.set_offset(10);
    assert_eq!(s.scroll_to(10), true);
    assert_eq!(s.offset(), 9);
    s.set_offset(10);
    assert_eq!(s.scroll_to(11), false);
    assert_eq!(s.offset(), 10);
    s.set_offset(10);
    assert_eq!(s.scroll_to(12), false);
    assert_eq!(s.offset(), 10);
    s.set_offset(10);
    assert_eq!(s.scroll_to(18), false);
    assert_eq!(s.offset(), 10);
    s.set_offset(10);
    assert_eq!(s.scroll_to(19), true);
    assert_eq!(s.offset(), 11);
    s.set_offset(10);
    assert_eq!(s.scroll_to(20), true);
    assert_eq!(s.offset(), 12);

    let mut s = ListState::<RowSelection>::new();
    s.inner = Rect::new(5, 5, 10, 10);
    s.row_heights = RowHeights::Uniform(1);
    s.scroll_padding = 4;
    s.rows = 100;
    s.scroll.max_offset = 100;

    s.set_offset(10);
    assert_eq!(s.scroll_to(9), true);
    assert_eq!(s.offset(), 5);
    s.set_offset(10);
    assert_eq!(s.scroll_to(10), true);
    assert_eq!(s.offset(), 6);
    s.set_offset(10);
    assert_eq!(s.scroll_to(11), true);
    assert_eq!(s.offset(), 7);
    s.set_offset(10);
    assert_eq!(s.scroll_to(12), true);
    assert_eq!(s.offset(), 8);
    s.set_offset(10);
    assert_eq!(s.scroll_to(13), true);
    assert_eq!(s.offset(), 9);
    s.set_offset(10);
    assert_eq!(s.scroll_to(14), false);
    assert_eq!(s.offset(), 10);
    s.set_offset(10);
    assert_eq!(s.scroll_to(15), false);
    assert_eq!(s.offset(), 10);
    s.set_offset(10);
    assert_eq!(s.scroll_to(16), true);
    assert_eq!(s.offset(), 11);
    s.set_offset(10);
    assert_eq!(s.scroll_to(17), true);
    assert_eq!(s.offset(), 12);
    s.set_offset(10);
    assert_eq!(s.scroll_to(20), true);
    assert_eq!(s.offset(), 15);

    let mut s = ListState::<RowSelection>::new();
    s.inner = Rect::new(5, 5, 10, 10);
    s.row_heights = RowHeights::Uniform(1);
    s.scroll_padding = 5; // same as 4
    s.rows = 100;
    s.scroll.max_offset = 100;

    s.set_offset(10);
    assert_eq!(s.scroll_to(9), true);
    assert_eq!(s.offset(), 5);
    s.set_offset(10);
    assert_eq!(s.scroll_to(10), true);
    assert_eq!(s.offset(), 6);
    s.set_offset(10);
    assert_eq!(s.scroll_to(11), true);
    assert_eq!(s.offset(), 7);
    s.set_offset(10);
    assert_eq!(s.scroll_to(12), true);
    assert_eq!(s.offset(), 8);
    s.set_offset(10);
    assert_eq!(s.scroll_to(13), true);
    assert_eq!(s.offset(), 9);
    s.set_offset(10);
    assert_eq!(s.scroll_to(14), false);
    assert_eq!(s.offset(), 10);
    s.set_offset(10);
    assert_eq!(s.scroll_to(15), false);
    assert_eq!(s.offset(), 10);
    s.set_offset(10);
    assert_eq!(s.scroll_to(16), true);
    assert_eq!(s.offset(), 11);
    s.set_offset(10);
    assert_eq!(s.scroll_to(17), true);
    assert_eq!(s.offset(), 12);
    s.set_offset(10);
    assert_eq!(s.scroll_to(20), true);
    assert_eq!(s.offset(), 15);

    let mut s = ListState::<RowSelection>::new();
    s.inner = Rect::new(5, 5, 10, 10);
    s.row_heights = RowHeights::Uniform(12);
    s.scroll_padding = 2; // possible, overriden
    s.rows = 100;
    s.scroll.max_offset = 100;

    s.set_offset(10);
    assert_eq!(s.scroll_to(9), true);
    assert_eq!(s.offset(), 9);
    s.set_offset(10);
    assert_eq!(s.scroll_to(10), false);
    assert_eq!(s.offset(), 10);
    s.set_offset(10);
    assert_eq!(s.scroll_to(11), true);
    assert_eq!(s.offset(), 11);
}

#[test]
fn test_scroll_to_varying_1() {
    let mut s = ListState::<RowSelection>::new();
    s.inner = Rect::new(5, 5, 10, 10);
    s.row_heights = RowHeights::Varying(vec![1, 2, 3, 1, 2, 3, 1, 2, 3, 1, 2, 3, 1, 2, 3, 1, 2, 3]);
    s.scroll_padding = 0;
    s.rows = 18;
    s.scroll.max_offset = 8;

    assert_eq!(s.scroll_to(0), false);
    assert_eq!(s.scroll_to(1), false);
    assert_eq!(s.scroll_to(4), false);
    assert_eq!(s.scroll_to(5), true);
    dbg!(s.offset());
}

#[test]
fn test_scroll_to_backward_padding_keeps_target_visible() {
    let mut s = ListState::<RowSelection>::new();
    s.inner = Rect::new(5, 5, 10, 10);
    s.row_heights = RowHeights::Varying(vec![1, 1, 1, 1, 10, 1, 1, 1, 1, 1, 1, 1]);
    s.scroll_padding = 2;
    s.rows = 12;
    s.scroll.max_offset = 12;
    s.set_offset(6);

    assert!(s.scroll_to(5));
    assert_eq!(s.offset(), 5);
}
