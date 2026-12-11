use rat_text::text_input_mask::mask_token::{EditDirection, Mask, MaskToken};

#[test]
fn test_masktoken() {
    let mut mask = vec![
        MaskToken::new(0, 0, Mask::Digit(EditDirection::Rtol)),
        MaskToken::new(0, 0, Mask::Digit(EditDirection::Rtol)),
        MaskToken::new(0, 0, Mask::Digit(EditDirection::Rtol)),
        MaskToken::new(0, 0, Mask::Digit(EditDirection::Rtol)),
    ];
    mask = MaskToken::build_mask(mask);
    assert_eq!(mask[4].peek_left, Mask::Digit(EditDirection::Rtol));
    assert_eq!(mask[4].right, Mask::None);
    assert_eq!(mask[4].sec_id, u16::MAX);
    assert_eq!(mask[4].sec_start, 4);
    assert_eq!(mask[4].sec_end, 4);
    assert_eq!(mask[4].sub_id, u16::MAX);
    assert_eq!(mask[4].sub_start, 4);
    assert_eq!(mask[4].sub_end, 4);
}

#[test]
fn test_masktoken2() {
    let mut mask = vec![
        MaskToken::new(0, 0, Mask::Digit(EditDirection::Rtol)),
        MaskToken::new(0, 0, Mask::Digit(EditDirection::Rtol)),
        MaskToken::new(0, 1, Mask::DecimalSep),
        MaskToken::new(0, 2, Mask::Digit(EditDirection::Ltor)),
        MaskToken::new(0, 2, Mask::Digit(EditDirection::Ltor)),
    ];
    mask = MaskToken::build_mask(mask);

    assert_eq!(mask[0].peek_left, Mask::None);
    assert_eq!(mask[0].sec_start, 0);
    assert_eq!(mask[0].sec_end, 5);
    assert_eq!(mask[0].sub_start, 0);
    assert_eq!(mask[0].sub_end, 2);

    assert_eq!(mask[1].peek_left, Mask::Digit(EditDirection::Rtol));
    assert_eq!(mask[1].sec_start, 0);
    assert_eq!(mask[1].sec_end, 5);
    assert_eq!(mask[1].sub_start, 0);
    assert_eq!(mask[1].sub_end, 2);

    assert_eq!(mask[2].peek_left, Mask::Digit(EditDirection::Rtol));
    assert_eq!(mask[2].sec_start, 0);
    assert_eq!(mask[2].sec_end, 5);
    assert_eq!(mask[2].sub_start, 2);
    assert_eq!(mask[2].sub_end, 3);

    assert_eq!(mask[3].peek_left, Mask::DecimalSep);
    assert_eq!(mask[3].sec_start, 0);
    assert_eq!(mask[3].sec_end, 5);
    assert_eq!(mask[3].sub_start, 3);
    assert_eq!(mask[3].sub_end, 5);

    assert_eq!(mask[4].peek_left, Mask::Digit(EditDirection::Ltor));
    assert_eq!(mask[4].sec_start, 0);
    assert_eq!(mask[4].sec_end, 5);
    assert_eq!(mask[4].sub_start, 3);
    assert_eq!(mask[4].sub_end, 5);

    assert_eq!(mask[5].peek_left, Mask::Digit(EditDirection::Ltor));
    assert_eq!(mask[5].right, Mask::None);
    assert_eq!(mask[5].sec_id, u16::MAX);
    assert_eq!(mask[5].sec_start, 5);
    assert_eq!(mask[5].sec_end, 5);
    assert_eq!(mask[5].sub_id, u16::MAX);
    assert_eq!(mask[5].sub_start, 5);
    assert_eq!(mask[5].sub_end, 5);
}
