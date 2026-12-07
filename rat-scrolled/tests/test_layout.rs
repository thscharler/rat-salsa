use rat_scrolled::{Scroll, ScrollArea};
use ratatui_core::layout::Rect;
use ratatui_widgets::block::Block;
use ratatui_widgets::borders::Borders;
use ratatui_widgets::scrollbar::ScrollbarOrientation;

fn init_log() {
    // _ = fern::Dispatch::new()
    //     .format(|out, message, _record| out.finish(format_args!("{}", message)))
    //     .level(log::LevelFilter::Debug)
    //     .chain(std::io::stderr())
    //     .apply();
}

#[test]
fn test_border() {
    init_log();

    let block = Block::bordered();
    let sa = ScrollArea::new().block(Some(&block));
    let inner = sa.inner(Rect::new(10, 10, 10, 10), None, None);
    assert_eq!(inner, Rect::new(11, 11, 8, 8));

    let block = Block::bordered().borders(Borders::TOP);
    let sa = ScrollArea::new().block(Some(&block));
    let inner = sa.inner(Rect::new(10, 10, 10, 10), None, None);
    assert_eq!(inner, Rect::new(10, 11, 10, 9));

    let block = Block::bordered().borders(Borders::BOTTOM);
    let sa = ScrollArea::new().block(Some(&block));
    let inner = sa.inner(Rect::new(10, 10, 10, 10), None, None);
    assert_eq!(inner, Rect::new(10, 10, 10, 9));

    let block = Block::bordered().borders(Borders::LEFT);
    let sa = ScrollArea::new().block(Some(&block));
    let inner = sa.inner(Rect::new(10, 10, 10, 10), None, None);
    assert_eq!(inner, Rect::new(11, 10, 9, 10));

    let sa = ScrollArea::new();
    let inner = sa.inner(Rect::new(10, 10, 10, 10), None, None);
    assert_eq!(inner, Rect::new(10, 10, 10, 10));
}

#[test]
fn test_layout() {
    init_log();

    let block = Block::bordered().borders(Borders::RIGHT);
    let scroll = Scroll::vertical().orientation(ScrollbarOrientation::VerticalRight);
    let sa = ScrollArea::new()
        .block(Some(&block))
        .v_scroll(Some(&scroll));
    let inner = sa.inner(Rect::new(10, 10, 10, 10), None, None);
    assert_eq!(inner, Rect::new(10, 10, 9, 10));

    let block = Block::bordered().borders(Borders::RIGHT);
    let scroll = Scroll::vertical().orientation(ScrollbarOrientation::VerticalLeft);
    let sa = ScrollArea::new()
        .block(Some(&block))
        .v_scroll(Some(&scroll));
    let inner = sa.inner(Rect::new(10, 10, 10, 10), None, None);
    assert_eq!(inner, Rect::new(11, 10, 8, 10));

    let block = Block::bordered().borders(Borders::LEFT);
    let scroll = Scroll::vertical().orientation(ScrollbarOrientation::VerticalLeft);
    let sa = ScrollArea::new()
        .block(Some(&block))
        .v_scroll(Some(&scroll));
    let inner = sa.inner(Rect::new(10, 10, 10, 10), None, None);
    assert_eq!(inner, Rect::new(11, 10, 9, 10));

    let block = Block::bordered().borders(Borders::LEFT);
    let scroll = Scroll::vertical().orientation(ScrollbarOrientation::VerticalRight);
    let sa = ScrollArea::new()
        .block(Some(&block))
        .v_scroll(Some(&scroll));
    let inner = sa.inner(Rect::new(10, 10, 10, 10), None, None);
    assert_eq!(inner, Rect::new(11, 10, 8, 10));
}

#[test]
fn test_layout2() {
    init_log();

    let block = Block::bordered().borders(Borders::BOTTOM);
    let scroll = Scroll::horizontal().orientation(ScrollbarOrientation::HorizontalBottom);
    let sa = ScrollArea::new()
        .block(Some(&block))
        .h_scroll(Some(&scroll));
    let inner = sa.inner(Rect::new(10, 10, 10, 10), None, None);
    assert_eq!(inner, Rect::new(10, 10, 10, 9));

    let block = Block::bordered().borders(Borders::BOTTOM);
    let scroll = Scroll::horizontal().orientation(ScrollbarOrientation::HorizontalBottom);
    let sa = ScrollArea::new()
        .block(Some(&block))
        .h_scroll(Some(&scroll));
    let inner = sa.inner(Rect::new(10, 10, 10, 10), None, None);
    assert_eq!(inner, Rect::new(10, 10, 10, 9));

    let block = Block::bordered().borders(Borders::TOP);
    let scroll = Scroll::horizontal().orientation(ScrollbarOrientation::HorizontalTop);
    let sa = ScrollArea::new()
        .block(Some(&block))
        .h_scroll(Some(&scroll));
    let inner = sa.inner(Rect::new(10, 10, 10, 10), None, None);
    assert_eq!(inner, Rect::new(10, 11, 10, 9));

    let block = Block::bordered().borders(Borders::TOP);
    let scroll = Scroll::horizontal().orientation(ScrollbarOrientation::HorizontalBottom);
    let sa = ScrollArea::new()
        .block(Some(&block))
        .h_scroll(Some(&scroll));
    let inner = sa.inner(Rect::new(10, 10, 10, 10), None, None);
    assert_eq!(inner, Rect::new(10, 11, 10, 8));
}

#[test]
fn test_layout3() {
    init_log();

    let scroll = Scroll::horizontal().orientation(ScrollbarOrientation::HorizontalBottom);
    let sa = ScrollArea::new().h_scroll(Some(&scroll));
    let inner = sa.inner(Rect::new(10, 10, 10, 10), None, None);
    assert_eq!(inner, Rect::new(10, 10, 10, 9));

    let scroll = Scroll::vertical().orientation(ScrollbarOrientation::VerticalRight);
    let sa = ScrollArea::new().v_scroll(Some(&scroll));
    let inner = sa.inner(Rect::new(10, 10, 10, 10), None, None);
    assert_eq!(inner, Rect::new(10, 10, 9, 10));

    let block = Block::bordered();
    let scroll = Scroll::horizontal().orientation(ScrollbarOrientation::HorizontalBottom);
    let sa = ScrollArea::new().block(Some(&block));
    let inner = sa.inner(Rect::new(10, 10, 10, 10), None, None);
    assert_eq!(inner, Rect::new(11, 11, 8, 8));

    let block = Block::bordered().borders(Borders::NONE);
    let hscroll = Scroll::horizontal().orientation(ScrollbarOrientation::HorizontalBottom);
    let vscroll = Scroll::vertical().orientation(ScrollbarOrientation::VerticalRight);
    let sa = ScrollArea::new()
        .block(Some(&block))
        .h_scroll(Some(&hscroll))
        .v_scroll(Some(&vscroll));
    let inner = sa.inner(Rect::new(10, 10, 10, 10), None, None);
    assert_eq!(inner, Rect::new(10, 10, 9, 9));
}
