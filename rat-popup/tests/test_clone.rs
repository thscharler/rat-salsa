use rat_popup::PopupCoreState;
use std::rc::Rc;

fn init_log() {
    // _ = fern::Dispatch::new()
    //     .format(|out, message, _record| out.finish(format_args!("{}", message)))
    //     .level(log::LevelFilter::Debug)
    //     .chain(std::io::stderr())
    //     .apply();
}

#[test]
fn test_clone() {
    init_log();

    let state = PopupCoreState::new();
    let cloned = state.clone();

    assert_ne!(Rc::as_ptr(&state.active), Rc::as_ptr(&cloned.active));
}
