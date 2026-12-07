use rat_scrolled::{Scroll, ScrollArea};
use ratatui_core::layout::Rect;

fn init_log() {
    // _ = fern::Dispatch::new()
    //     .format(|out, message, _record| out.finish(format_args!("{}", message)))
    //     .level(log::LevelFilter::Debug)
    //     .chain(std::io::stderr())
    //     .apply();
}

#[test]
fn test_margin() {
    init_log();

    let scroll = Scroll::vertical().start_margin(2).end_margin(3);
    let sa = ScrollArea::new().v_scroll(Some(&scroll));
    let (inner, hscroll, vscroll) = sa.layout(Rect::new(10, 10, 10, 10), None, None);
    assert_eq!(inner, Rect::new(10, 10, 9, 10));
    assert_eq!(hscroll, Rect::new(10, 10, 0, 0));
    assert_eq!(vscroll, Rect::new(19, 12, 1, 5));

    let scroll = Scroll::horizontal().start_margin(2).end_margin(3);
    let sa = ScrollArea::new().h_scroll(Some(&scroll));
    let (inner, hscroll, vscroll) = sa.layout(Rect::new(10, 10, 10, 10), None, None);
    assert_eq!(inner, Rect::new(10, 10, 10, 9));
    assert_eq!(hscroll, Rect::new(12, 19, 5, 1));
    assert_eq!(vscroll, Rect::new(10, 10, 0, 0));
}
