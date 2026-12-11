use chrono::NaiveDate;
use pure_rust_locales::Locale;
use rat_text::date_input::DateInputState;
use rat_text::text_input_mask::mask_token::{EditDirection, Mask, MaskToken};

#[test]
fn test_format() {
    let mut state = DateInputState::new();
    state.set_format("%d.%m.%Y").expect("fine");

    let mut mask = vec![
        MaskToken::new(0, 0, Mask::Digit0(EditDirection::Rtol)),
        MaskToken::new(0, 0, Mask::Digit0(EditDirection::Rtol)),
        MaskToken::new(1, 1, Mask::Separator(Box::from("."))),
        MaskToken::new(2, 2, Mask::Digit0(EditDirection::Rtol)),
        MaskToken::new(2, 2, Mask::Digit0(EditDirection::Rtol)),
        MaskToken::new(3, 3, Mask::Separator(Box::from("."))),
        MaskToken::new(4, 4, Mask::Digit0(EditDirection::Rtol)),
        MaskToken::new(4, 4, Mask::Digit0(EditDirection::Rtol)),
        MaskToken::new(4, 4, Mask::Digit0(EditDirection::Rtol)),
        MaskToken::new(4, 4, Mask::Digit0(EditDirection::Rtol)),
    ];
    mask = MaskToken::build_mask(mask);
    assert_eq!(state.widget.mask_vec(), mask);
}

#[test]
fn test_iso8601() {
    let mut state = DateInputState::new();
    state.set_format("%F").expect("fine");

    let mut mask = vec![
        MaskToken::new(0, 0, Mask::Digit0(EditDirection::Rtol)),
        MaskToken::new(0, 0, Mask::Digit0(EditDirection::Rtol)),
        MaskToken::new(0, 0, Mask::Digit0(EditDirection::Rtol)),
        MaskToken::new(0, 0, Mask::Digit0(EditDirection::Rtol)),
        MaskToken::new(1, 1, Mask::Separator(Box::from("-"))),
        MaskToken::new(2, 2, Mask::Digit0(EditDirection::Rtol)),
        MaskToken::new(2, 2, Mask::Digit0(EditDirection::Rtol)),
        MaskToken::new(3, 3, Mask::Separator(Box::from("-"))),
        MaskToken::new(4, 4, Mask::Digit0(EditDirection::Rtol)),
        MaskToken::new(4, 4, Mask::Digit0(EditDirection::Rtol)),
    ];
    mask = MaskToken::build_mask(mask);
    assert_eq!(state.widget.mask_vec(), mask);
}

#[test]
fn test_local() {
    let mut state = DateInputState::new();
    state.set_format("%x").expect("fine");

    let mut mask = vec![
        MaskToken::new(0, 0, Mask::Digit0(EditDirection::Rtol)),
        MaskToken::new(0, 0, Mask::Digit0(EditDirection::Rtol)),
        MaskToken::new(1, 1, Mask::Separator(Box::from("/"))),
        MaskToken::new(2, 2, Mask::Digit0(EditDirection::Rtol)),
        MaskToken::new(2, 2, Mask::Digit0(EditDirection::Rtol)),
        MaskToken::new(3, 3, Mask::Separator(Box::from("/"))),
        MaskToken::new(4, 4, Mask::Digit0(EditDirection::Rtol)),
        MaskToken::new(4, 4, Mask::Digit0(EditDirection::Rtol)),
    ];
    mask = MaskToken::build_mask(mask);
    assert_eq!(state.widget.mask_vec(), mask);
}

#[test]
fn test_local_at() {
    let mut state = DateInputState::new();
    state.set_format_loc("%x", Locale::de_AT).expect("fine");

    let mut mask = vec![
        MaskToken::new(0, 0, Mask::Digit0(EditDirection::Rtol)),
        MaskToken::new(0, 0, Mask::Digit0(EditDirection::Rtol)),
        MaskToken::new(0, 0, Mask::Digit0(EditDirection::Rtol)),
        MaskToken::new(0, 0, Mask::Digit0(EditDirection::Rtol)),
        MaskToken::new(1, 1, Mask::Separator(Box::from("-"))),
        MaskToken::new(2, 2, Mask::Digit0(EditDirection::Rtol)),
        MaskToken::new(2, 2, Mask::Digit0(EditDirection::Rtol)),
        MaskToken::new(3, 3, Mask::Separator(Box::from("-"))),
        MaskToken::new(4, 4, Mask::Digit0(EditDirection::Rtol)),
        MaskToken::new(4, 4, Mask::Digit0(EditDirection::Rtol)),
    ];
    dbg!(state.widget.mask_vec());
    mask = MaskToken::build_mask(mask);
    assert_eq!(state.widget.mask_vec(), mask);
}

#[test]
fn test_roundtrip_1() {
    let mut state = DateInputState::new();
    state.set_format_loc("%x", Locale::de_AT).expect("fine");

    let d = NaiveDate::from_ymd_opt(2026, 3, 4).expect("fine");
    state.set_value(d);
    let v = state.value().expect("fine");
    assert_eq!(v, d);
}
