use rat_focus::{FocusBuilder, FocusFlag, HasFocus, Navigation};
use ratatui_core::layout::Rect;

fn init_log() {
    // _ = fern::Dispatch::new()
    //     .format(|out, message, _record| out.finish(format_args!("{}", message)))
    //     .level(log::LevelFilter::Debug)
    //     .chain(std::io::stderr())
    //     .apply();
}

#[test]
fn test_focus() {
    init_log();

    let w0 = FocusFlag::new().with_name("w0");
    let w1 = FocusFlag::new().with_name("w1");
    let w2 = FocusFlag::new().with_name("w2");
    let w3 = FocusFlag::new().with_name("w3");

    let mut fb = FocusBuilder::new(None);
    fb.enable_log();
    fb.widget(&w0);
    fb.widget(&w1);
    fb.widget(&w2);
    let f = fb.build();

    assert!(f.is_valid_widget(&w0));
    assert!(f.is_valid_widget(&w1));
    assert!(f.is_valid_widget(&w2));
    assert!(!f.is_valid_widget(&w3));

    f.first();
    assert_eq!(f.focused(), Some(w0.clone()));
    f.next();
    assert_eq!(f.focused(), Some(w1.clone()));
    f.next();
    assert_eq!(f.focused(), Some(w2.clone()));
    f.next();
    assert_eq!(f.focused(), Some(w0.clone()));
    f.prev();
    assert_eq!(f.focused(), Some(w2.clone()));
    f.prev();
    assert_eq!(f.focused(), Some(w1.clone()));
}

#[test]
fn test_future() {
    init_log();

    let w0 = FocusFlag::new().with_name("w0");
    let w1 = FocusFlag::new().with_name("w1");
    let w2 = FocusFlag::new().with_name("w2");
    let w3 = FocusFlag::new().with_name("w3");

    let mut fb = FocusBuilder::new(None);
    fb.enable_log();
    fb.widget(&w0);
    fb.widget(&w1);
    fb.widget(&w2);
    let f = fb.build();

    assert!(f.is_valid_widget(&w0));
    assert!(f.is_valid_widget(&w1));
    assert!(f.is_valid_widget(&w2));
    assert!(!f.is_valid_widget(&w3));

    f.future(&w3);
    assert_eq!(f.focused(), None);
    assert!(w3.is_focused());
}

#[test]
fn test_container() {
    init_log();

    let w0 = FocusFlag::new().with_name("w0");
    let c0 = FocusFlag::new().with_name("c0");
    let w1 = FocusFlag::new().with_name("w1");
    let w2 = FocusFlag::new().with_name("w2");
    let w3 = FocusFlag::new().with_name("w3");
    let c1 = FocusFlag::new().with_name("c1");

    let mut fb = FocusBuilder::new(None);
    fb.enable_log();
    fb.widget(&w0);
    let cc = fb.start(&c0);
    fb.widget(&w1);
    fb.widget(&w2);
    fb.end(cc);
    fb.widget(&w3);
    let f = fb.build();

    assert!(f.is_valid_widget(&w0));
    assert!(f.is_valid_container(&c0));
    assert!(f.is_valid_widget(&w1));
    assert!(f.is_valid_widget(&w2));
    assert!(f.is_valid_widget(&w3));
    assert!(!f.is_valid_container(&c1));

    f.focus(&c0);
    assert_eq!(f.focused(), Some(w1.clone()));
    assert!(c0.is_focused());
    f.focus(&c1);
    assert_eq!(f.focused(), Some(w1.clone()));
    assert!(c0.is_focused());

    f.next();
    assert_eq!(f.focused(), Some(w2.clone()));
    assert!(c0.is_focused());
    f.next();
    assert_eq!(f.focused(), Some(w3.clone()));
    assert!(!c0.is_focused());
    f.next();
    assert_eq!(f.focused(), Some(w0.clone()));
    assert!(!c0.is_focused());
    f.next();
    assert_eq!(f.focused(), Some(w1.clone()));
    assert!(c0.is_focused());

    f.prev();
    assert_eq!(f.focused(), Some(w0.clone()));
    assert!(!c0.is_focused());
    f.prev();
    assert_eq!(f.focused(), Some(w3.clone()));
    assert!(!c0.is_focused());
    f.prev();
    assert_eq!(f.focused(), Some(w2.clone()));
    assert!(c0.is_focused());

    f.expel_focus(&c0);
    assert_eq!(f.focused(), Some(w3.clone()));
}

#[test]
fn test_container2() {
    init_log();

    let w0 = FocusFlag::new().with_name("w0");
    let c0 = FocusFlag::new().with_name("c0");
    let w3 = FocusFlag::new().with_name("w3");
    let c1 = FocusFlag::new().with_name("c1");

    let mut fb = FocusBuilder::new(None);
    fb.enable_log();
    fb.widget(&w0);
    let cc = fb.start(&c0);
    fb.end(cc);
    fb.widget(&w3);
    let f = fb.build();

    assert!(f.is_valid_container(&c0));
    assert!(!f.is_valid_container(&c1));

    f.focus(&c0);
    assert_eq!(f.focused(), None);
    assert!(!c0.is_focused());
}

#[test]
fn test_lost_gained() {
    init_log();

    let w0 = FocusFlag::new().with_name("w0");
    let c0 = FocusFlag::new().with_name("c0");
    let w1 = FocusFlag::new().with_name("w1");
    let w2 = FocusFlag::new().with_name("w2");
    let w3 = FocusFlag::new().with_name("w3");

    let mut fb = FocusBuilder::new(None);
    fb.enable_log();
    fb.widget(&w0);
    let cc = fb.start(&c0);
    fb.widget(&w1);
    fb.widget(&w2);
    fb.end(cc);
    fb.widget(&w3);
    let f = fb.build();

    f.first();
    assert_eq!(f.focused(), Some(w0.clone()));
    assert_eq!(f.gained_focus(), Some(w0.clone()));
    assert_eq!(f.lost_focus(), None);
    assert!(!c0.gained_focus());
    assert!(!c0.lost_focus());

    f.next();
    assert_eq!(f.focused(), Some(w1.clone()));
    assert_eq!(f.gained_focus(), Some(w1.clone()));
    assert_eq!(f.lost_focus(), Some(w0.clone()));
    assert!(c0.gained_focus());
    assert!(!c0.lost_focus());

    f.next();
    assert_eq!(f.focused(), Some(w2.clone()));
    assert_eq!(f.gained_focus(), Some(w2.clone()));
    assert_eq!(f.lost_focus(), Some(w1.clone()));
    assert!(!c0.gained_focus());
    assert!(!c0.lost_focus());

    f.next();
    assert_eq!(f.focused(), Some(w3.clone()));
    assert_eq!(f.gained_focus(), Some(w3.clone()));
    assert_eq!(f.lost_focus(), Some(w2.clone()));
    assert!(!c0.gained_focus());
    assert!(c0.lost_focus());

    f.next();
    assert_eq!(f.focused(), Some(w0.clone()));
    assert_eq!(f.gained_focus(), Some(w0.clone()));
    assert_eq!(f.lost_focus(), Some(w3.clone()));
    assert!(!c0.gained_focus());
    assert!(!c0.lost_focus());

    f.prev();
    assert_eq!(f.focused(), Some(w3.clone()));
    assert_eq!(f.gained_focus(), Some(w3.clone()));
    assert_eq!(f.lost_focus(), Some(w0.clone()));
    assert!(!c0.gained_focus());
    assert!(!c0.lost_focus());

    f.prev();
    assert_eq!(f.focused(), Some(w2.clone()));
    assert_eq!(f.gained_focus(), Some(w2.clone()));
    assert_eq!(f.lost_focus(), Some(w3.clone()));
    assert!(c0.gained_focus());
    assert!(!c0.lost_focus());

    f.prev();
    assert_eq!(f.focused(), Some(w1.clone()));
    assert_eq!(f.gained_focus(), Some(w1.clone()));
    assert_eq!(f.lost_focus(), Some(w2.clone()));
    assert!(!c0.gained_focus());
    assert!(!c0.lost_focus());

    f.prev();
    assert_eq!(f.focused(), Some(w0.clone()));
    assert_eq!(f.gained_focus(), Some(w0.clone()));
    assert_eq!(f.lost_focus(), Some(w1.clone()));
    assert!(!c0.gained_focus());
    assert!(c0.lost_focus());
}

#[test]
fn test_empty_focus() {
    init_log();

    let fb = FocusBuilder::new(None);
    fb.enable_log();
    let f = fb.build();

    f.first();
    assert_eq!(f.focused(), None);
}

#[test]
fn test_navigation_none() {
    init_log();

    let w0 = FocusFlag::new().with_name("w0");
    let w1 = FocusFlag::new().with_name("w1");
    let w2 = FocusFlag::new().with_name("w2");

    let mut fb = FocusBuilder::new(None);
    fb.enable_log();
    fb.widget_navigate(&w0, Navigation::None);
    fb.widget_navigate(&w1, Navigation::None);
    fb.widget_navigate(&w2, Navigation::None);
    let f = fb.build();

    f.first();
    assert_eq!(f.focused(), None);
    f.next();
    assert_eq!(f.focused(), None);
    f.prev();
    assert_eq!(f.focused(), None);
}

#[test]
fn test_initial_and_none() {
    init_log();

    let w0 = FocusFlag::new().with_name("w0");
    let w1 = FocusFlag::new().with_name("w1");
    let w2 = FocusFlag::new().with_name("w2");

    let mut fb = FocusBuilder::new(None);
    fb.enable_log();
    fb.widget_navigate(&w0, Navigation::Regular);
    fb.widget_navigate(&w1, Navigation::Regular);
    fb.widget_navigate(&w2, Navigation::Regular);
    let f = fb.build();

    f.next();
    assert_eq!(f.focused(), Some(w0.clone()));
    f.none();
    assert_eq!(f.focused(), None);
    f.prev();
    assert_eq!(f.focused(), Some(w2.clone()));
}

#[test]
fn test_navigation_mouse() {
    init_log();

    let w0 = FocusFlag::new().with_name("w0");
    let w1 = FocusFlag::new().with_name("w1");
    let w2 = FocusFlag::new().with_name("w2");

    let mut fb = FocusBuilder::new(None);
    fb.enable_log();
    fb.widget_navigate(&w0, Navigation::Regular);
    fb.widget_navigate(&w1, Navigation::Mouse);
    fb.widget_navigate(&w2, Navigation::Regular);
    let f = fb.build();

    f.first();
    assert_eq!(f.focused(), Some(w0.clone()));
    f.next();
    assert_eq!(f.focused(), Some(w2.clone()));
    f.prev();
    assert_eq!(f.focused(), Some(w0.clone()));
}

#[test]
fn test_navigation_leave() {
    init_log();

    let w0 = FocusFlag::new().with_name("w0");
    let w1 = FocusFlag::new().with_name("w1");
    let w2 = FocusFlag::new().with_name("w2");

    let mut fb = FocusBuilder::new(None);
    fb.enable_log();
    fb.widget_navigate(&w0, Navigation::Regular);
    fb.widget_navigate(&w1, Navigation::Leave);
    fb.widget_navigate(&w2, Navigation::Regular);
    let f = fb.build();

    f.first();
    assert_eq!(f.focused(), Some(w0.clone()));
    f.next();
    assert_eq!(f.focused(), Some(w2.clone()));
    f.prev();
    assert_eq!(f.focused(), Some(w0.clone()));

    f.focus(&w1);
    assert_eq!(f.focused(), Some(w1.clone()));
    f.next();
    assert_eq!(f.focused(), Some(w2.clone()));

    f.focus(&w1);
    assert_eq!(f.focused(), Some(w1.clone()));
    f.prev();
    assert_eq!(f.focused(), Some(w0.clone()));
}

#[test]
fn test_navigation_reach() {
    init_log();

    let w0 = FocusFlag::new().with_name("w0");
    let w1 = FocusFlag::new().with_name("w1");
    let w2 = FocusFlag::new().with_name("w2");

    let mut fb = FocusBuilder::new(None);
    fb.enable_log();
    fb.widget_navigate(&w0, Navigation::Regular);
    fb.widget_navigate(&w1, Navigation::Reach);
    fb.widget_navigate(&w2, Navigation::Regular);
    let f = fb.build();

    f.first();
    assert_eq!(f.focused(), Some(w0.clone()));
    f.next();
    assert_eq!(f.focused(), Some(w1.clone()));
    f.next();
    assert_eq!(f.focused(), Some(w1.clone()));
    f.prev();
    assert_eq!(f.focused(), Some(w1.clone()));
}

#[test]
fn test_navigation_reach_leave_back() {
    init_log();

    let w0 = FocusFlag::new().with_name("w0");
    let w1 = FocusFlag::new().with_name("w1");
    let w2 = FocusFlag::new().with_name("w2");

    let mut fb = FocusBuilder::new(None);
    fb.enable_log();
    fb.widget_navigate(&w0, Navigation::Regular);
    fb.widget_navigate(&w1, Navigation::ReachLeaveBack);
    fb.widget_navigate(&w2, Navigation::Regular);
    let f = fb.build();

    f.first();
    assert_eq!(f.focused(), Some(w0.clone()));
    f.next();
    assert_eq!(f.focused(), Some(w1.clone()));
    f.next();
    assert_eq!(f.focused(), Some(w2.clone()));
    f.prev();
    assert_eq!(f.focused(), Some(w1.clone()));
    f.prev();
    assert_eq!(f.focused(), Some(w1.clone()));
}

#[test]
fn test_navigation_reach_leave_front() {
    init_log();

    let w0 = FocusFlag::new().with_name("w0");
    let w1 = FocusFlag::new().with_name("w1");
    let w2 = FocusFlag::new().with_name("w2");

    let mut fb = FocusBuilder::new(None);
    fb.enable_log();
    fb.widget_navigate(&w0, Navigation::Regular);
    fb.widget_navigate(&w1, Navigation::ReachLeaveFront);
    fb.widget_navigate(&w2, Navigation::Regular);
    let f = fb.build();

    f.first();
    assert_eq!(f.focused(), Some(w0.clone()));
    f.next();
    assert_eq!(f.focused(), Some(w1.clone()));
    f.next();
    assert_eq!(f.focused(), Some(w1.clone()));
    f.prev();
    assert_eq!(f.focused(), Some(w0.clone()));
}

#[test]
fn test_navigation_lock() {
    init_log();

    let w0 = FocusFlag::new().with_name("w0");
    let w1 = FocusFlag::new().with_name("w1");
    // already needs to have the focus beforehand.
    w1.set(true);
    let w2 = FocusFlag::new().with_name("w2");

    let mut fb = FocusBuilder::new(None);
    fb.enable_log();
    fb.widget_navigate(&w0, Navigation::Regular);
    fb.widget_navigate(&w1, Navigation::Lock);
    fb.widget_navigate(&w2, Navigation::Regular);
    let f = fb.build();

    f.next();
    assert_eq!(f.focused(), Some(w1.clone()));
    f.prev();
    assert_eq!(f.focused(), Some(w1.clone()));
    f.focus_at(0, 0);
    assert_eq!(f.focused(), Some(w1.clone()));
}

#[test]
fn test_mouse() {
    init_log();

    let w0 = FocusFlag::new().with_name("w0");
    let area0 = Rect::new(0, 0, 10, 10);
    let w1 = FocusFlag::new().with_name("w1");
    let area1 = Rect::new(5, 5, 10, 10);
    let w2 = FocusFlag::new().with_name("w2");
    let area2 = Rect::new(10, 10, 10, 10);

    let mut fb = FocusBuilder::new(None);
    fb.enable_log();
    fb.leaf_with_flags(w0.clone(), area0, 0, Navigation::Regular);
    fb.leaf_with_flags(w1.clone(), area1, 0, Navigation::Regular);
    fb.leaf_with_flags(w2.clone(), area2, 0, Navigation::Regular);
    let f = fb.build();

    f.focus_at(0, 0);
    assert_eq!(f.focused(), Some(w0.clone()));
    // later added area wins.
    f.focus_at(5, 5);
    assert_eq!(f.focused(), Some(w1.clone()));
    // later added area wins.
    f.focus_at(10, 10);
    assert_eq!(f.focused(), Some(w2.clone()));
}

#[test]
fn test_mouse_z() {
    init_log();

    let w0 = FocusFlag::new().with_name("w0");
    let area0 = Rect::new(0, 0, 10, 10);
    let w1 = FocusFlag::new().with_name("w1");
    let area1 = Rect::new(5, 5, 10, 10);
    let w2 = FocusFlag::new().with_name("w2");
    let area2 = Rect::new(10, 10, 10, 10);

    let mut fb = FocusBuilder::new(None);
    fb.enable_log();
    fb.leaf_with_flags(w0.clone(), area0, 0, Navigation::Regular);
    fb.leaf_with_flags(w1.clone(), area1, 1, Navigation::Regular);
    fb.leaf_with_flags(w2.clone(), area2, 0, Navigation::Regular);
    let f = fb.build();

    f.focus_at(0, 0);
    assert_eq!(f.focused(), Some(w0.clone()));
    // later added area wins.
    f.focus_at(5, 5);
    assert_eq!(f.focused(), Some(w1.clone()));
    // area with higher z wins.
    f.focus_at(10, 10);
    assert_eq!(f.focused(), Some(w1.clone()));
}

#[test]
fn test_mouse_container() {
    init_log();

    let w0 = FocusFlag::new().with_name("w0");
    let area0 = Rect::new(0, 0, 10, 10);
    let c0 = FocusFlag::new();
    let w1 = FocusFlag::new().with_name("w1");
    let area1 = Rect::new(5, 5, 10, 10);
    let w2 = FocusFlag::new().with_name("w2");
    let area2 = Rect::new(10, 10, 10, 10);

    let mut fb = FocusBuilder::new(None);
    fb.enable_log();
    fb.leaf_with_flags(w0.clone(), area0, 0, Navigation::Regular);
    let cc = fb.start_with_flags(c0.clone(), area1, 1);
    fb.leaf_with_flags(w1.clone(), area1, 0, Navigation::Regular);
    fb.end(cc);
    fb.leaf_with_flags(w2.clone(), area2, 0, Navigation::Regular);
    let f = fb.build();

    f.focus_at(0, 0);
    assert_eq!(f.focused(), Some(w0.clone()));
    // later added area wins.
    f.focus_at(5, 5);
    assert_eq!(f.focused(), Some(w1.clone()));
    // area with higher z wins.
    f.focus_at(10, 10);
    assert_eq!(f.focused(), Some(w1.clone()));
}

#[test]
fn test_rebuild() {
    init_log();

    let w0 = FocusFlag::new().with_name("w0");
    let w1 = FocusFlag::new().with_name("w1");
    let w2 = FocusFlag::new().with_name("w2");

    let mut fb = FocusBuilder::new(None);
    fb.enable_log();
    fb.widget_navigate(&w0, Navigation::Regular);
    fb.widget_navigate(&w1, Navigation::Regular);
    fb.widget_navigate(&w2, Navigation::Regular);
    let f = fb.build();

    f.focus(&w1);
    assert!(w1.is_focused());

    let mut fb = FocusBuilder::new(Some(f));
    fb.enable_log();
    fb.widget_navigate(&w0, Navigation::Regular);
    fb.widget_navigate(&w2, Navigation::Regular);
    let f = fb.build();

    assert!(!w1.is_focused());
    assert_eq!(f.focused(), None);
}
