use rat_popup::PopupCoreState;

#[test]
fn test_area_z() {
    let mut s = PopupCoreState::new();
    assert_eq!(s.area_z, 1);
    s.clear_areas();
    assert_eq!(s.area_z, 1);
}
