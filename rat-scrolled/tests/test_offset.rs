use rat_scrolled::ScrollState;

fn init_log() {
    // _ = fern::Dispatch::new()
    //     .format(|out, message, _record| out.finish(format_args!("{}", message)))
    //     .level(log::LevelFilter::Debug)
    //     .chain(std::io::stderr())
    //     .apply();
}

#[test]
fn test_offset() {
    init_log();

    let mut s = ScrollState {
        offset: 10,
        max_offset: 20,
        overscroll_by: Some(1),
        ..ScrollState::default()
    };
    s.scroll_up(1);
    s.scroll_down(1);
    assert_eq!(s.offset, 10);

    let mut s = ScrollState {
        offset: 10,
        max_offset: 20,
        overscroll_by: Some(1),
        ..ScrollState::default()
    };
    s.scroll_up(10);
    assert_eq!(s.offset, 0);

    let mut s = ScrollState {
        offset: 10,
        max_offset: 20,
        overscroll_by: Some(1),
        ..ScrollState::default()
    };
    s.scroll_up(11);
    assert_eq!(s.offset, 0);

    let mut s = ScrollState {
        offset: 10,
        max_offset: 20,
        overscroll_by: Some(1),
        ..ScrollState::default()
    };
    s.scroll_up(11);
    assert_eq!(s.offset, 0);

    let mut s = ScrollState {
        offset: 10,
        max_offset: 20,
        overscroll_by: Some(1),
        ..ScrollState::default()
    };
    s.scroll_down(10);
    assert_eq!(s.offset, 20);

    let mut s = ScrollState {
        offset: 10,
        max_offset: 20,
        overscroll_by: Some(1),
        ..ScrollState::default()
    };
    s.scroll_down(11);
    assert_eq!(s.offset, 21);

    let mut s = ScrollState {
        offset: 10,
        max_offset: 20,
        overscroll_by: Some(1),
        ..ScrollState::default()
    };
    s.scroll_down(12);
    assert_eq!(s.offset, 21);
}

#[test]
fn test_items_removed() {
    init_log();

    let mut s = ScrollState {
        offset: 10,
        ..ScrollState::default()
    };
    s.items_removed(9, 1);
    assert_eq!(s.offset, 9);

    let mut s = ScrollState {
        offset: 10,
        ..ScrollState::default()
    };
    s.items_removed(10, 1);
    assert_eq!(s.offset, 10);

    let mut s = ScrollState {
        offset: 10,
        ..ScrollState::default()
    };
    s.items_removed(11, 1);
    assert_eq!(s.offset, 10);

    let mut s = ScrollState {
        offset: 10,
        ..ScrollState::default()
    };
    s.items_removed(8, 1);
    assert_eq!(s.offset, 9);

    let mut s = ScrollState {
        offset: 10,
        ..ScrollState::default()
    };
    s.items_removed(8, 2);
    assert_eq!(s.offset, 8);

    let mut s = ScrollState {
        offset: 10,
        ..ScrollState::default()
    };
    s.items_removed(8, 3);
    assert_eq!(s.offset, 8);
}

#[test]
fn test_items_added() {
    init_log();

    let mut s = ScrollState {
        offset: 10,
        ..ScrollState::default()
    };
    s.items_added(8, 1);
    assert_eq!(s.offset, 11);

    let mut s = ScrollState {
        offset: 10,
        ..ScrollState::default()
    };
    s.items_added(9, 1);
    assert_eq!(s.offset, 11);

    let mut s = ScrollState {
        offset: 10,
        ..ScrollState::default()
    };
    s.items_added(10, 1);
    assert_eq!(s.offset, 11);

    let mut s = ScrollState {
        offset: 10,
        ..ScrollState::default()
    };
    s.items_added(11, 1);
    assert_eq!(s.offset, 10);
}
