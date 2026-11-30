use rat_event::crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use rat_event::util::{Clicks, MouseFlags, MouseFlagsN};
use ratatui_core::layout::Rect;
use std::ops::Sub;
use std::time::{Duration, SystemTime};

fn mouse(kind: MouseEventKind, column: u16, row: u16) -> MouseEvent {
    MouseEvent {
        kind,
        column,
        row,
        modifiers: KeyModifiers::NONE,
    }
}

#[test]
fn test_hover() {
    let m = MouseFlagsN::default();
    let area = [
        Rect::new(5, 5, 10, 10),
        Rect::new(5, 10, 10, 10),
        Rect::new(5, 20, 10, 10),
    ];
    let area = &area;

    m.hover(area, &mouse(MouseEventKind::Moved, 5, 0));
    assert_eq!(m.hover.get(), None);
    m.hover(area, &mouse(MouseEventKind::Moved, 5, 4));
    assert_eq!(m.hover.get(), None);
    m.hover(area, &mouse(MouseEventKind::Moved, 5, 5));
    assert_eq!(m.hover.get(), Some(0));
    m.hover(area, &mouse(MouseEventKind::Moved, 5, 14));
    assert_eq!(m.hover.get(), Some(0));
    m.hover(area, &mouse(MouseEventKind::Moved, 5, 15));
    assert_eq!(m.hover.get(), Some(1));
}

#[test]
fn test_drag() {
    let m = MouseFlagsN::default();
    let area = [
        Rect::new(5, 5, 10, 10),
        Rect::new(5, 10, 10, 10),
        Rect::new(5, 20, 10, 10),
    ];
    let area = &area;

    let r = m.drag(area, &mouse(MouseEventKind::Down(MouseButton::Left), 5, 0));
    assert_eq!(m.drag.get(), None);
    assert_eq!(r, false);
    let r = m.drag(area, &mouse(MouseEventKind::Drag(MouseButton::Left), 5, 0));
    assert_eq!(m.drag.get(), None);
    assert_eq!(r, false);
    let r = m.drag(area, &mouse(MouseEventKind::Drag(MouseButton::Left), 5, 5));
    assert_eq!(m.drag.get(), None);
    assert_eq!(r, false);
    let r = m.drag(area, &mouse(MouseEventKind::Drag(MouseButton::Left), 5, 15));
    assert_eq!(m.drag.get(), None);
    assert_eq!(r, false);

    let r = m.drag(area, &mouse(MouseEventKind::Down(MouseButton::Left), 5, 5));
    assert_eq!(m.drag.get(), Some(0));
    assert_eq!(r, false);
    let r = m.drag(area, &mouse(MouseEventKind::Drag(MouseButton::Left), 0, 0));
    assert_eq!(m.drag.get(), Some(0));
    assert_eq!(r, true);
    let r = m.drag(area, &mouse(MouseEventKind::Drag(MouseButton::Left), 5, 5));
    assert_eq!(m.drag.get(), Some(0));
    assert_eq!(r, true);
    let r = m.drag(area, &mouse(MouseEventKind::Drag(MouseButton::Left), 5, 15));
    assert_eq!(m.drag.get(), Some(0));
    assert_eq!(r, true);
    let r = m.drag(area, &mouse(MouseEventKind::Drag(MouseButton::Left), 5, 20));
    assert_eq!(m.drag.get(), Some(0));
    assert_eq!(r, true);

    let r = m.drag(area, &mouse(MouseEventKind::Moved, 5, 5));
    assert_eq!(m.drag.get(), None);
    assert_eq!(r, false);
}

#[test]
fn test_doubleclick() {
    let m = MouseFlagsN::default();
    let area = [
        Rect::new(5, 5, 10, 10),
        Rect::new(5, 10, 10, 10),
        Rect::new(5, 20, 10, 10),
    ];
    let area = &area;

    // down, up, down, up
    let r = m.doubleclick(area, &mouse(MouseEventKind::Down(MouseButton::Left), 5, 5));
    assert_eq!(r, false);
    assert_eq!(m.click.get(), Clicks::Down1(0));
    let r = m.doubleclick(area, &mouse(MouseEventKind::Up(MouseButton::Left), 5, 5));
    assert_eq!(r, false);
    assert_eq!(m.click.get(), Clicks::Up1(0));
    let r = m.doubleclick(area, &mouse(MouseEventKind::Down(MouseButton::Left), 5, 5));
    assert_eq!(r, false);
    assert_eq!(m.click.get(), Clicks::Down2(0));
    let r = m.doubleclick(area, &mouse(MouseEventKind::Up(MouseButton::Left), 5, 5));
    assert_eq!(r, true);
    assert_eq!(m.click.get(), Clicks::None);

    // different area: down, up, down, up
    let r = m.doubleclick(area, &mouse(MouseEventKind::Down(MouseButton::Left), 5, 5));
    assert_eq!(r, false);
    assert_eq!(m.click.get(), Clicks::Down1(0));
    let r = m.doubleclick(area, &mouse(MouseEventKind::Up(MouseButton::Left), 5, 5));
    assert_eq!(r, false);
    assert_eq!(m.click.get(), Clicks::Up1(0));
    let r = m.doubleclick(area, &mouse(MouseEventKind::Down(MouseButton::Left), 5, 15));
    assert_eq!(r, false);
    assert_eq!(m.click.get(), Clicks::Down1(1));
    let r = m.doubleclick(area, &mouse(MouseEventKind::Up(MouseButton::Left), 5, 15));
    assert_eq!(r, false);
    assert_eq!(m.click.get(), Clicks::Up1(1));

    // down, up, up
    let r = m.doubleclick(area, &mouse(MouseEventKind::Down(MouseButton::Left), 5, 5));
    assert_eq!(r, false);
    assert_eq!(m.click.get(), Clicks::Down1(0));
    let r = m.doubleclick(area, &mouse(MouseEventKind::Up(MouseButton::Left), 5, 5));
    assert_eq!(r, false);
    assert_eq!(m.click.get(), Clicks::Up1(0));
    let r = m.doubleclick(area, &mouse(MouseEventKind::Up(MouseButton::Left), 5, 5));
    assert_eq!(r, true);
    assert_eq!(m.click.get(), Clicks::None);

    // long delay: down up ... new_down
    let r = m.doubleclick(area, &mouse(MouseEventKind::Down(MouseButton::Left), 5, 5));
    assert_eq!(r, false);
    assert_eq!(m.click.get(), Clicks::Down1(0));
    let r = m.doubleclick(area, &mouse(MouseEventKind::Up(MouseButton::Left), 5, 5));
    assert_eq!(r, false);
    assert_eq!(m.click.get(), Clicks::Up1(0));
    m.time
        .set(m.time.get().map(|v| v.sub(Duration::from_millis(1000))));
    let r = m.doubleclick(area, &mouse(MouseEventKind::Down(MouseButton::Left), 5, 5));
    assert_eq!(r, false);
    assert_eq!(m.click.get(), Clicks::Down1(0));

    // long delay: down, up, ... new_up
    let r = m.doubleclick(area, &mouse(MouseEventKind::Down(MouseButton::Left), 5, 5));
    assert_eq!(r, false);
    assert_eq!(m.click.get(), Clicks::Down1(0));
    let r = m.doubleclick(area, &mouse(MouseEventKind::Up(MouseButton::Left), 5, 5));
    assert_eq!(r, false);
    assert_eq!(m.click.get(), Clicks::Up1(0));
    m.time
        .set(m.time.get().map(|v| v.sub(Duration::from_millis(1000))));
    let r = m.doubleclick(area, &mouse(MouseEventKind::Up(MouseButton::Left), 5, 5));
    assert_eq!(r, true); // this is correct
    assert_eq!(m.click.get(), Clicks::None);

    // reset: down, down
    let r = m.doubleclick(area, &mouse(MouseEventKind::Down(MouseButton::Left), 5, 5));
    assert_eq!(r, false);
    assert_eq!(m.click.get(), Clicks::Down1(0));
    let tt0 = m.time.get().map(|v| v.sub(Duration::from_millis(10)));
    m.time.set(tt0);
    let r = m.doubleclick(area, &mouse(MouseEventKind::Down(MouseButton::Left), 5, 5));
    assert_eq!(r, false);
    assert_eq!(m.click.get(), Clicks::Down1(0));
    assert_ne!(m.time.get(), tt0);

    m.click.set(Clicks::None);
}
