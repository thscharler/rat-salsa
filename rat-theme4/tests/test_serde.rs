use anyhow::Error;
use rat_theme4::palette::Palette;
use rat_theme4::palettes::dark::IMPERIAL;
use std::borrow::Cow;
use std::fs;
use std::fs::create_dir_all;

#[test]
fn store_g() {
    create_dir_all("tmp").expect("tmp");

    let mut p = IMPERIAL;
    p.generator = Cow::Borrowed("color-1");
    p.generate().expect("fine");
    fs::write(
        "tmp/color-1.json",
        serde_json::to_string_pretty(&p).expect("json"),
    )
    .expect("fine");
    let json = fs::read_to_string("tmp/color-1.json").expect("fine");
    assert_eq!(p, serde_json::from_str::<Palette>(&json).expect("json"));

    let mut p = IMPERIAL;
    p.generator = Cow::Borrowed("color-2");
    p.generate().expect("fine");
    fs::write(
        "tmp/color-2.json",
        serde_json::to_string_pretty(&p).expect("json"),
    )
    .expect("fine");
    let json = fs::read_to_string("tmp/color-2.json").expect("fine");
    assert_eq!(p, serde_json::from_str::<Palette>(&json).expect("json"));

    let mut p = IMPERIAL;
    p.generator = Cow::Borrowed("color-4");
    p.generate().expect("fine");
    fs::write(
        "tmp/color-4.json",
        serde_json::to_string_pretty(&p).expect("json"),
    )
    .expect("fine");
    let json = fs::read_to_string("tmp/color-4.json").expect("fine");
    assert_eq!(p, serde_json::from_str::<Palette>(&json).expect("json"));

    let mut p = IMPERIAL;
    p.generator = Cow::Borrowed("color-4-dark:63");
    p.generate().expect("fine");
    fs::write(
        "tmp/color-4-dark.json",
        serde_json::to_string_pretty(&p).expect("json"),
    )
    .expect("fine");
    let json = fs::read_to_string("tmp/color-4-dark.json").expect("fine");
    assert_eq!(p, serde_json::from_str::<Palette>(&json).expect("json"));

    let mut p = IMPERIAL;
    p.generator = Cow::Borrowed("color-8");
    p.generate().expect("fine");
    fs::write(
        "tmp/color-8.json",
        serde_json::to_string_pretty(&p).expect("json"),
    )
    .expect("fine");
    let json = fs::read_to_string("tmp/color-8.json").expect("fine");
    assert_eq!(p, serde_json::from_str::<Palette>(&json).expect("json"));
}
