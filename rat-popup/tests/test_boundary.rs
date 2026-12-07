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
fn test_boundary() {
    init_log();

    let mut buf = Buffer::empty(Rect::new(0, 0, 30, 30));
    let widget_area = Rect::new(10, 5, 10, 1);
    let popup_area = Rect::new(0, 0, 10, 5);
    let p = PopupCore::new()
        .constraint(PopupConstraint::Left(Alignment::Left, widget_area))
        .boundary(Rect::new(10, 5, 10, 15))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(10, 5, 10, 5));

    let mut buf = Buffer::empty(Rect::new(0, 0, 30, 30));
    let widget_area = Rect::new(10, 5, 10, 1);
    let popup_area = Rect::new(0, 0, 10, 5);
    let p = PopupCore::new()
        .constraint(PopupConstraint::Right(Alignment::Left, widget_area))
        .boundary(Rect::new(0, 0, 20, 6))
        .layout(popup_area, &mut buf);
    assert_eq!(p, Rect::new(10, 1, 10, 5));
}
