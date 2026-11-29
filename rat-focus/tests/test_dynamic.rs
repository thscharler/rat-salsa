use log::debug;
use rat_focus::{FocusBuilder, FocusFlag, HasFocus, Navigation};
use ratatui_core::layout::Rect;

fn init_log() {
    // _ = fern::Dispatch::new()
    //     .format(|out, message, _record| out.finish(format_args!("{}", message)))
    //     .level(log::LevelFilter::Debug)
    //     .chain(std::io::stderr())
    //     .apply();
}

struct C0 {
    pub c0: FocusFlag,
    pub w1: FocusFlag,
    pub w2: FocusFlag,
}

struct C1 {
    pub c1: FocusFlag,
    pub w3: FocusFlag,
    pub w4: FocusFlag,
}

struct C2 {
    pub c2: FocusFlag,
    pub flag: bool,
    pub w1: FocusFlag,
    pub w2: FocusFlag,
    pub w3: FocusFlag,
    pub w4: FocusFlag,
}

impl Default for C0 {
    fn default() -> Self {
        Self {
            c0: FocusFlag::default().with_name("c0"),
            w1: FocusFlag::default().with_name("w1"),
            w2: FocusFlag::default().with_name("w2"),
        }
    }
}

impl HasFocus for C0 {
    fn build(&self, builder: &mut FocusBuilder) {
        let cc = builder.start(&self.c0);
        builder.leaf_widget(&self.w1);
        builder.leaf_widget(&self.w2);
        builder.end(cc);
    }

    fn focus(&self) -> FocusFlag {
        self.c0.clone()
    }

    fn area(&self) -> Rect {
        Rect::default()
    }
}

impl Default for C1 {
    fn default() -> Self {
        Self {
            c1: FocusFlag::default().with_name("c1"),
            w3: FocusFlag::default().with_name("w3"),
            w4: FocusFlag::default().with_name("w4"),
        }
    }
}

impl HasFocus for C1 {
    fn build(&self, builder: &mut FocusBuilder) {
        let cc = builder.start(&self.c1);
        builder.leaf_widget(&self.w3);
        builder.leaf_widget(&self.w4);
        builder.end(cc);
    }

    fn focus(&self) -> FocusFlag {
        self.c1.clone()
    }

    fn area(&self) -> Rect {
        Rect::default()
    }
}

impl Default for C2 {
    fn default() -> Self {
        let z = Self {
            c2: FocusFlag::default().with_name("c1"),
            flag: false,
            w1: FocusFlag::default().with_name("w1"),
            w2: FocusFlag::default().with_name("w2"),
            w3: FocusFlag::default().with_name("w3"),
            w4: FocusFlag::default().with_name("w4"),
        };
        z.w1.on_gained(|| debug!("** w1 gained"));
        z.w1.on_lost(|| debug!("** w1 lost"));
        z
    }
}

impl HasFocus for C2 {
    fn build(&self, builder: &mut FocusBuilder) {
        let cc = builder.start(&self.c2);
        if !self.flag {
            builder.leaf_widget(&self.w1);
            builder.leaf_widget(&self.w2);
        } else {
            builder.leaf_widget(&self.w3);
            builder.leaf_widget(&self.w4);
        }
        builder.end(cc);
    }

    fn focus(&self) -> FocusFlag {
        self.c2.clone()
    }

    fn area(&self) -> Rect {
        Rect::default()
    }
}

#[test]
fn test_remove() {
    init_log();

    let w0 = FocusFlag::new().with_name("w0");
    let c1 = C0::default();
    let w3 = FocusFlag::new().with_name("w5");

    let mut fb = FocusBuilder::new(None);
    fb.enable_log();
    fb.widget(&w0);
    fb.widget(&c1);
    fb.widget(&w3);

    let mut f = fb.build();
    f.focus(&c1);
    f.remove_container(&c1);

    assert!(!f.is_valid_container(&c1));
    assert!(!f.is_valid_widget(&c1.w1));
    assert!(!c1.is_focused());
    assert!(!c1.gained_focus());
    assert!(!c1.lost_focus());
    assert_eq!(f.focused(), None);
}

#[test]
fn test_replace() {
    init_log();

    let w0 = FocusFlag::new().with_name("w0");
    let c1 = C0::default();
    let c2 = C1::default();
    let w5 = FocusFlag::new().with_name("w5");

    let mut fb = FocusBuilder::new(None);
    fb.enable_log();
    fb.widget(&w0);
    fb.widget(&c1);
    fb.widget(&w5);

    let mut f = fb.build();
    f.focus(&c1);
    f.replace_container(&c1, &c2);

    assert!(!f.is_valid_container(&c1));
    assert!(!f.is_valid_widget(&c1.w1));
    assert!(f.is_valid_container(&c2));
    assert!(f.is_valid_widget(&c2.w3));
    assert!(!c1.is_focused());
    assert!(!c1.gained_focus());
    assert!(!c1.lost_focus());
    assert_eq!(f.focused(), None);
}

#[test]
fn test_update() {
    init_log();

    let cx = FocusFlag::new().with_name("cx");
    let w0 = FocusFlag::new().with_name("w0");
    let c2 = C2::default();
    let w5 = FocusFlag::new().with_name("w5");

    let mut fb = FocusBuilder::new(None);
    fb.enable_log();
    let cc = fb.start(&cx);
    fb.widget(&w0);
    fb.widget(&c2);
    fb.widget(&w5);
    fb.end(cc);

    let mut f = fb.build();
    f.focus(&c2);
    f.update_container(&c2);

    assert!(f.is_valid_container(&c2));
    assert!(f.is_valid_widget(&c2.w1));
    assert!(!f.is_valid_widget(&c2.w3));
    assert!(c2.w1.is_focused());
    assert!(c2.w1.gained_focus());
    assert!(!c2.w1.lost_focus());
    assert!(c2.is_focused());
    assert!(c2.gained_focus());
    assert!(!c2.lost_focus());
    assert!(cx.is_focused());
    assert!(cx.gained_focus());
    assert!(!cx.lost_focus());
    assert_eq!(f.focused(), Some(c2.w1.clone()));
}

#[test]
fn test_update2() {
    init_log();

    let cx = FocusFlag::new().with_name("cx");
    let w0 = FocusFlag::new().with_name("w0");
    let mut c2 = C2::default();
    let w5 = FocusFlag::new().with_name("w5");

    let mut fb = FocusBuilder::new(None);
    fb.enable_log();
    let cc = fb.start(&cx);
    fb.widget(&w0);
    fb.widget(&c2);
    fb.widget(&w5);
    fb.end(cc);

    let mut f = fb.build();
    f.focus(&c2);

    c2.flag = true;
    f.update_container(&c2);

    assert!(f.is_valid_container(&c2));
    assert!(!f.is_valid_widget(&c2.w1));
    assert!(f.is_valid_widget(&c2.w3));
    assert!(!c2.w1.is_focused());
    assert!(!c2.w1.gained_focus());
    assert!(!c2.w1.lost_focus());
    assert!(!c2.is_focused());
    assert!(!c2.gained_focus());
    assert!(!c2.lost_focus());
    assert!(!cx.is_focused());
    assert!(!cx.gained_focus());
    assert!(!cx.lost_focus());
    assert_eq!(f.focused(), None);
}

#[test]
fn test_update3() {
    init_log();

    let cx = FocusFlag::new().with_name("cx");
    cx.on_gained(|| debug!("** cx gained"));
    cx.on_lost(|| debug!("** cx lost"));
    let w0 = FocusFlag::new().with_name("w0");
    let mut c2 = C2::default();
    let w5 = FocusFlag::new().with_name("w5");

    let mut fb = FocusBuilder::new(None);
    fb.enable_log();
    let cc = fb.start(&cx);
    fb.widget(&w0);
    fb.widget(&c2);
    fb.widget(&w5);
    fb.end(cc);

    let mut f = fb.build();

    c2.flag = true;
    c2.w3.set(true);
    c2.w3.set_gained(true);
    f.update_container(&c2);

    assert!(cx.is_focused());
    assert_eq!(f.focused(), Some(c2.w3.clone()));
}
