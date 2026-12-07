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
fn test_constraint_left() {
    init_log();

    // place left
    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(10, 5, 10, 1);
    let popup_area = Rect::new(0, 0, 10, 10);
    let p = PopupCore::new()
        .constraint(PopupConstraint::Left(Alignment::Left, widget_area))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(0, 5, 10, 10));

    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(10, 5, 10, 1);
    let popup_area = Rect::new(0, 0, 10, 10);
    let p = PopupCore::new()
        .constraint(PopupConstraint::Left(Alignment::Center, widget_area))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(0, 1, 10, 10));

    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(10, 5, 10, 1);
    let popup_area = Rect::new(0, 0, 10, 10);
    let p = PopupCore::new()
        .constraint(PopupConstraint::Left(Alignment::Right, widget_area))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(0, 0, 10, 10));

    // widget bigger than popup
    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(10, 5, 10, 10);
    let popup_area = Rect::new(0, 0, 5, 5);
    let p = PopupCore::new()
        .constraint(PopupConstraint::Left(Alignment::Left, widget_area))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(5, 5, 5, 5));

    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(10, 5, 10, 10);
    let popup_area = Rect::new(0, 0, 5, 5);
    let p = PopupCore::new()
        .constraint(PopupConstraint::Left(Alignment::Center, widget_area))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(5, 7, 5, 5));

    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(10, 5, 10, 10);
    let popup_area = Rect::new(0, 0, 5, 5);
    let p = PopupCore::new()
        .constraint(PopupConstraint::Left(Alignment::Right, widget_area))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(5, 10, 5, 5));

    // limit to buffer
    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(8, 0, 10, 1);
    let popup_area = Rect::new(0, 0, 10, 10);
    let p = PopupCore::new()
        .constraint(PopupConstraint::Left(Alignment::Left, widget_area))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(0, 0, 10, 10));

    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(10, 19, 10, 1);
    let popup_area = Rect::new(0, 0, 10, 10);
    let p = PopupCore::new()
        .constraint(PopupConstraint::Left(Alignment::Left, widget_area))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(0, 10, 10, 10));

    // limit to buffer
    let mut buf = Buffer::empty(Rect::new(0, 0, 8, 8));
    let widget_area = Rect::new(8, 0, 10, 1);
    let popup_area = Rect::new(0, 0, 10, 10);
    let p = PopupCore::new()
        .constraint(PopupConstraint::Left(Alignment::Left, widget_area))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(0, 0, 8, 8));
}

#[test]
fn test_constraint_right() {
    init_log();

    // place right
    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(10, 5, 10, 1);
    let popup_area = Rect::new(0, 0, 10, 10);
    let p = PopupCore::new()
        .constraint(PopupConstraint::Right(Alignment::Left, widget_area))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(10, 5, 10, 10));

    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(10, 5, 10, 1);
    let popup_area = Rect::new(0, 0, 10, 10);
    let p = PopupCore::new()
        .constraint(PopupConstraint::Right(Alignment::Center, widget_area))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(10, 1, 10, 10));

    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(10, 5, 10, 1);
    let popup_area = Rect::new(0, 0, 10, 10);
    let p = PopupCore::new()
        .constraint(PopupConstraint::Right(Alignment::Right, widget_area))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(10, 0, 10, 10));

    // widget bigger than popup
    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(10, 5, 10, 10);
    let popup_area = Rect::new(10, 0, 5, 5);
    let p = PopupCore::new()
        .constraint(PopupConstraint::Right(Alignment::Left, widget_area))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(15, 5, 5, 5));

    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(10, 5, 10, 10);
    let popup_area = Rect::new(10, 0, 5, 5);
    let p = PopupCore::new()
        .constraint(PopupConstraint::Right(Alignment::Center, widget_area))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(15, 7, 5, 5));

    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(10, 5, 10, 10);
    let popup_area = Rect::new(10, 0, 5, 5);
    let p = PopupCore::new()
        .constraint(PopupConstraint::Right(Alignment::Right, widget_area))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(15, 10, 5, 5));

    // limit to buffer
    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(8, 0, 10, 1);
    let popup_area = Rect::new(0, 0, 10, 10);
    let p = PopupCore::new()
        .constraint(PopupConstraint::Right(Alignment::Left, widget_area))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(10, 0, 10, 10));

    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(10, 19, 10, 1);
    let popup_area = Rect::new(0, 0, 10, 10);
    let p = PopupCore::new()
        .constraint(PopupConstraint::Right(Alignment::Left, widget_area))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(10, 10, 10, 10));

    // limit to buffer
    let mut buf = Buffer::empty(Rect::new(0, 0, 8, 8));
    let widget_area = Rect::new(8, 0, 4, 1);
    let popup_area = Rect::new(0, 0, 10, 10);
    let p = PopupCore::new()
        .constraint(PopupConstraint::Right(Alignment::Left, widget_area))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(0, 0, 8, 8));
}

#[test]
fn test_constraint_above() {
    init_log();

    // place above
    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(5, 10, 5, 1);
    let popup_area = Rect::new(0, 0, 10, 10);
    let p = PopupCore::new()
        .constraint(PopupConstraint::Above(Alignment::Left, widget_area))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(5, 0, 10, 10));

    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(5, 10, 5, 1);
    let popup_area = Rect::new(0, 0, 10, 10);
    let p = PopupCore::new()
        .constraint(PopupConstraint::Above(Alignment::Center, widget_area))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(3, 0, 10, 10));

    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(5, 10, 5, 1);
    let popup_area = Rect::new(0, 0, 10, 10);
    let p = PopupCore::new()
        .constraint(PopupConstraint::Above(Alignment::Right, widget_area))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(0, 0, 10, 10));

    // widget bigger than popup
    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(5, 10, 10, 1);
    let popup_area = Rect::new(0, 0, 5, 10);
    let p = PopupCore::new()
        .constraint(PopupConstraint::Above(Alignment::Left, widget_area))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(5, 0, 5, 10));

    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(5, 10, 10, 1);
    let popup_area = Rect::new(0, 0, 5, 10);
    let p = PopupCore::new()
        .constraint(PopupConstraint::Above(Alignment::Center, widget_area))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(7, 0, 5, 10));

    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(5, 10, 10, 1);
    let popup_area = Rect::new(0, 0, 5, 10);
    let p = PopupCore::new()
        .constraint(PopupConstraint::Above(Alignment::Right, widget_area))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(10, 0, 5, 10));
}

#[test]
fn test_constraint_below() {
    init_log();

    // place below
    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(5, 10, 5, 1);
    let popup_area = Rect::new(0, 0, 10, 10);
    let p = PopupCore::new()
        .constraint(PopupConstraint::Below(Alignment::Left, widget_area))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(5, 10, 10, 10));

    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(5, 10, 5, 1);
    let popup_area = Rect::new(0, 0, 10, 10);
    let p = PopupCore::new()
        .constraint(PopupConstraint::Below(Alignment::Center, widget_area))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(3, 10, 10, 10));

    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(5, 10, 5, 1);
    let popup_area = Rect::new(0, 0, 10, 10);
    let p = PopupCore::new()
        .constraint(PopupConstraint::Below(Alignment::Right, widget_area))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(0, 10, 10, 10));

    // widget bigger than popup
    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(5, 10, 10, 1);
    let popup_area = Rect::new(0, 0, 5, 10);
    let p = PopupCore::new()
        .constraint(PopupConstraint::Below(Alignment::Left, widget_area))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(5, 10, 5, 10));

    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(5, 10, 10, 1);
    let popup_area = Rect::new(0, 0, 5, 10);
    let p = PopupCore::new()
        .constraint(PopupConstraint::Below(Alignment::Center, widget_area))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(7, 10, 5, 10));

    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(5, 10, 10, 1);
    let popup_area = Rect::new(0, 0, 5, 10);
    let p = PopupCore::new()
        .constraint(PopupConstraint::Below(Alignment::Right, widget_area))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(10, 10, 5, 10));
}

#[test]
fn test_constraint_above_or_below() {
    init_log();

    // fits both
    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(10, 10, 1, 1);
    let popup_area = Rect::new(0, 0, 1, 5);
    let p = PopupCore::new()
        .constraint(PopupConstraint::AboveOrBelow(Alignment::Left, widget_area))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(10, 5, 1, 5));

    // fits above
    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(10, 5, 1, 1);
    let popup_area = Rect::new(0, 0, 1, 5);
    let p = PopupCore::new()
        .constraint(PopupConstraint::AboveOrBelow(Alignment::Left, widget_area))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(10, 0, 1, 5));

    // fits below
    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(10, 5, 1, 1);
    let popup_area = Rect::new(0, 0, 1, 6);
    let p = PopupCore::new()
        .constraint(PopupConstraint::AboveOrBelow(Alignment::Left, widget_area))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(10, 6, 1, 6));

    // fit neither
    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(10, 10, 1, 1);
    let popup_area = Rect::new(0, 0, 1, 11);
    let p = PopupCore::new()
        .constraint(PopupConstraint::AboveOrBelow(Alignment::Left, widget_area))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(10, 0, 1, 11));
}

#[test]
fn test_constraint_below_or_above() {
    init_log();

    // fits both
    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(10, 10, 1, 1);
    let popup_area = Rect::new(0, 0, 1, 5);
    let p = PopupCore::new()
        .constraint(PopupConstraint::BelowOrAbove(Alignment::Left, widget_area))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(10, 11, 1, 5));

    // fits below
    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(10, 14, 1, 1);
    let popup_area = Rect::new(0, 0, 1, 5);
    let p = PopupCore::new()
        .constraint(PopupConstraint::BelowOrAbove(Alignment::Left, widget_area))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(10, 15, 1, 5));

    // fits above
    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(10, 14, 1, 1);
    let popup_area = Rect::new(0, 0, 1, 6);
    let p = PopupCore::new()
        .constraint(PopupConstraint::BelowOrAbove(Alignment::Left, widget_area))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(10, 8, 1, 6));

    // fit neither
    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(10, 10, 1, 1);
    let popup_area = Rect::new(0, 0, 1, 11);
    let p = PopupCore::new()
        .constraint(PopupConstraint::BelowOrAbove(Alignment::Left, widget_area))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(10, 9, 1, 11));
}

#[test]
fn test_constraint_left_or_right() {
    init_log();

    // fits both
    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(10, 10, 1, 1);
    let popup_area = Rect::new(0, 0, 5, 1);
    let p = PopupCore::new()
        .constraint(PopupConstraint::LeftOrRight(Alignment::Left, widget_area))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(5, 10, 5, 1));

    // fits above
    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(5, 10, 1, 1);
    let popup_area = Rect::new(0, 0, 5, 1);
    let p = PopupCore::new()
        .constraint(PopupConstraint::LeftOrRight(Alignment::Left, widget_area))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(0, 10, 5, 1));

    // fits below
    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(5, 10, 1, 1);
    let popup_area = Rect::new(0, 0, 6, 1);
    let p = PopupCore::new()
        .constraint(PopupConstraint::LeftOrRight(Alignment::Left, widget_area))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(6, 10, 6, 1));

    // fit neither
    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(10, 10, 1, 1);
    let popup_area = Rect::new(0, 0, 11, 1);
    let p = PopupCore::new()
        .constraint(PopupConstraint::LeftOrRight(Alignment::Left, widget_area))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(0, 10, 11, 1));
}

#[test]
fn test_constraint_right_or_left() {
    init_log();

    // fits both
    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(10, 10, 1, 1);
    let popup_area = Rect::new(0, 0, 5, 1);
    let p = PopupCore::new()
        .constraint(PopupConstraint::RightOrLeft(Alignment::Left, widget_area))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(11, 10, 5, 1));

    // fits below
    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(14, 10, 1, 1);
    let popup_area = Rect::new(0, 0, 5, 1);
    let p = PopupCore::new()
        .constraint(PopupConstraint::RightOrLeft(Alignment::Left, widget_area))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(15, 10, 5, 1));

    // fits above
    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(14, 10, 1, 1);
    let popup_area = Rect::new(0, 0, 6, 1);
    let p = PopupCore::new()
        .constraint(PopupConstraint::RightOrLeft(Alignment::Left, widget_area))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(8, 10, 6, 1));

    // fit neither
    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let widget_area = Rect::new(10, 10, 1, 1);
    let popup_area = Rect::new(0, 0, 11, 1);
    let p = PopupCore::new()
        .constraint(PopupConstraint::RightOrLeft(Alignment::Left, widget_area))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(9, 10, 11, 1));
}

#[test]
fn test_constraint_position() {
    init_log();

    // place left
    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let popup_area = Rect::new(0, 0, 10, 10);
    let p = PopupCore::new()
        .constraint(PopupConstraint::Position(5, 5))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(5, 5, 10, 10));
}

#[test]
fn test_constraint_none() {
    init_log();

    // place left
    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 20));
    let popup_area = Rect::new(1, 1, 10, 10);
    let p = PopupCore::new()
        .constraint(PopupConstraint::None)
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(1, 1, 10, 10));
}
