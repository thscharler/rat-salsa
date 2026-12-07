use rat_popup::{PopupConstraint, PopupCore};
use ratatui_core::buffer::Buffer;
use ratatui_core::layout::{Alignment, Rect};

fn init_log() {
    // _ = fern::Dispatch::new()
    //     .format(|out, message, _record| out.finish(format_args!("{}", message)))
    //     .level(log::LevelFilter::Debug)
    //     .chain(std::io::stderr())
    //     .apply();
}

#[test]
fn test_left() {
    init_log();

    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(10, 10, 1, 1);
    let popup_area = Rect::new(0, 0, 5, 1);
    let p = PopupCore::new()
        .constraint(PopupConstraint::Left(Alignment::Left, widget_area))
        .offset((1, 2))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(6, 12, 5, 1));

    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(10, 10, 1, 1);
    let popup_area = Rect::new(0, 0, 5, 1);
    let p = PopupCore::new()
        .constraint(PopupConstraint::Left(Alignment::Left, widget_area))
        .offset((-1, -2))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(4, 8, 5, 1));
}

#[test]
fn test_right() {
    init_log();

    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(10, 10, 1, 1);
    let popup_area = Rect::new(0, 0, 5, 1);
    let p = PopupCore::new()
        .constraint(PopupConstraint::Right(Alignment::Left, widget_area))
        .offset((1, 2))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(12, 12, 5, 1));

    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(10, 10, 1, 1);
    let popup_area = Rect::new(0, 0, 5, 1);
    let p = PopupCore::new()
        .constraint(PopupConstraint::Right(Alignment::Left, widget_area))
        .offset((-1, -2))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(10, 8, 5, 1));
}

#[test]
fn test_left_or_right() {
    init_log();

    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(5, 10, 1, 1);
    let popup_area = Rect::new(0, 0, 5, 1);
    let p = PopupCore::new()
        .constraint(PopupConstraint::LeftOrRight(Alignment::Left, widget_area))
        .offset((1, 2))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(1, 12, 5, 1));

    // should switch and flip offset
    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(5, 10, 1, 1);
    let popup_area = Rect::new(0, 0, 7, 1);
    let p = PopupCore::new()
        .constraint(PopupConstraint::LeftOrRight(Alignment::Left, widget_area))
        .offset((1, -2))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(5, 8, 7, 1));
}

#[test]
fn test_right_or_left() {
    init_log();

    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(13, 10, 1, 1);
    let popup_area = Rect::new(0, 0, 5, 1);
    let p = PopupCore::new()
        .constraint(PopupConstraint::RightOrLeft(Alignment::Left, widget_area))
        .offset((1, 2))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(15, 12, 5, 1));

    // should switch and flip offset
    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(13, 10, 1, 1);
    let popup_area = Rect::new(0, 0, 6, 1);
    let p = PopupCore::new()
        .constraint(PopupConstraint::RightOrLeft(Alignment::Left, widget_area))
        .offset((1, -2))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(6, 8, 6, 1));
}

#[test]
fn test_above() {
    init_log();

    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(10, 10, 1, 1);
    let popup_area = Rect::new(0, 0, 1, 5);
    let p = PopupCore::new()
        .constraint(PopupConstraint::Above(Alignment::Left, widget_area))
        .offset((1, 2))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(11, 7, 1, 5));

    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(10, 10, 1, 1);
    let popup_area = Rect::new(0, 0, 1, 5);
    let p = PopupCore::new()
        .constraint(PopupConstraint::Above(Alignment::Left, widget_area))
        .offset((-1, -2))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(9, 3, 1, 5));
}

#[test]
fn test_below() {
    init_log();

    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(10, 10, 1, 1);
    let popup_area = Rect::new(0, 0, 1, 5);
    let p = PopupCore::new()
        .constraint(PopupConstraint::Below(Alignment::Left, widget_area))
        .offset((1, 2))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(11, 13, 1, 5));

    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(10, 10, 1, 1);
    let popup_area = Rect::new(0, 0, 1, 5);
    let p = PopupCore::new()
        .constraint(PopupConstraint::Below(Alignment::Left, widget_area))
        .offset((-1, -2))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(9, 9, 1, 5));
}

#[test]
fn test_above_or_below() {
    init_log();

    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(10, 5, 1, 1);
    let popup_area = Rect::new(0, 0, 1, 5);
    let p = PopupCore::new()
        .constraint(PopupConstraint::AboveOrBelow(Alignment::Left, widget_area))
        .offset((2, 1))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(12, 1, 1, 5));

    // should switch and flip offset
    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(10, 5, 1, 1);
    let popup_area = Rect::new(0, 0, 1, 7);
    let p = PopupCore::new()
        .constraint(PopupConstraint::AboveOrBelow(Alignment::Left, widget_area))
        .offset((-2, 1))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(8, 5, 1, 7));
}

#[test]
fn test_below_or_above() {
    init_log();

    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(10, 13, 1, 1);
    let popup_area = Rect::new(0, 0, 1, 5);
    let p = PopupCore::new()
        .constraint(PopupConstraint::BelowOrAbove(Alignment::Left, widget_area))
        .offset((2, 1))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(12, 15, 1, 5));

    // should switch and flip offset
    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(10, 13, 1, 1);
    let popup_area = Rect::new(0, 0, 1, 6);
    let p = PopupCore::new()
        .constraint(PopupConstraint::BelowOrAbove(Alignment::Left, widget_area))
        .offset((-2, 1))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(8, 6, 1, 6));
}
