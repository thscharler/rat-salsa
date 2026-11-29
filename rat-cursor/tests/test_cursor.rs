use rat_cursor::{HasScreenCursor, screen_cursor};

struct C0;
struct C1;
struct C2;

impl HasScreenCursor for C0 {
    fn screen_cursor(&self) -> Option<(u16, u16)> {
        None
    }
}

impl HasScreenCursor for C1 {
    fn screen_cursor(&self) -> Option<(u16, u16)> {
        Some((1, 1))
    }
}

impl HasScreenCursor for C2 {
    fn screen_cursor(&self) -> Option<(u16, u16)> {
        Some((2, 2))
    }
}

#[test]
fn test() {
    let s = screen_cursor([]);
    assert_eq!(s, None);

    let s = screen_cursor([&C0, &C0]);
    assert_eq!(s, None);

    let s = screen_cursor([&C1, &C1]);
    assert_eq!(s, Some((1, 1)));

    let s = screen_cursor([&C0, &C1]);
    assert_eq!(s, Some((1, 1)));

    let s = screen_cursor([&C1, &C2]);
    assert_eq!(s, Some((1, 1)));
}
