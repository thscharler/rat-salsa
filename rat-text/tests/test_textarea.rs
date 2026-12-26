use rat_text::text_area::{TextAreaState, TextWrap};
use ratatui_core::layout::Size;

#[test]
fn test_scroll_up_down() {
    let mut s = TextAreaState::new();
    s.rendered = Size::new(40, 10);
    s.text_wrap = TextWrap::Word(8);
    s.set_text("Scott übernahm die Regie bei dem Film Hannibal (2001), der Fortsetzung zu Das Schweigen der Lämmer (1991). 2005/2006 folgte in zwei Versionen der Film Königreich der Himmel. 2006 erschien Ein gutes Jahr nach dem Roman Ein guter Jahrgang seines Landsmannes Peter Mayle.");

    assert_eq!(s.scroll_down(1), true);
    assert_eq!(s.vertical_offset(), 0);
    assert_eq!(s.sub_row_offset, 38);

    assert_eq!(s.scroll_down(1), true);
    assert_eq!(s.sub_row_offset, 74);

    assert_eq!(s.scroll_down(4), true);
    assert_eq!(s.sub_row_offset, 218);

    assert_eq!(s.scroll_down(1), true);
    assert_eq!(s.sub_row_offset, 256);

    assert_eq!(s.scroll_down(1), true);
    assert_eq!(s.vscroll.offset, 1);
    assert_eq!(s.sub_row_offset, 0);

    assert_eq!(s.scroll_down(1), false);
    assert_eq!(s.vscroll.offset, 1);
    assert_eq!(s.sub_row_offset, 0);

    // up
    assert_eq!(s.scroll_up(1), true);
    assert_eq!(s.vscroll.offset, 0);
    assert_eq!(s.sub_row_offset, 256);

    assert_eq!(s.scroll_up(1), true);
    assert_eq!(s.vscroll.offset, 0);
    assert_eq!(s.sub_row_offset, 218);

    assert_eq!(s.scroll_up(4), true);
    assert_eq!(s.vscroll.offset, 0);
    assert_eq!(s.sub_row_offset, 74);

    assert_eq!(s.scroll_up(1), true);
    assert_eq!(s.sub_row_offset, 38);

    assert_eq!(s.scroll_up(1), true);
    assert_eq!(s.sub_row_offset, 0);

    assert_eq!(s.scroll_up(1), false);
    assert_eq!(s.sub_row_offset, 0);
}
