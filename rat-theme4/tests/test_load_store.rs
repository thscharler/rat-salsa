use rat_theme4::palettes::dark::IMPERIAL;
use rat_theme4::{load_palette, store_palette};
use std::borrow::Cow;
use std::fs::{File, create_dir_all};

#[test]
fn store_g() {
    create_dir_all("tmp").expect("tmp");

    let mut p = IMPERIAL;
    p.generator = Cow::Borrowed("color-1");
    p.generate().expect("fine");
    store_palette(&p, File::create("tmp/color-1.pal").expect("file")).expect("fine");
    let l = load_palette(File::open("tmp/color-1.pal").expect("file")).expect("fine");
    assert_eq!(l, p);

    let mut p = IMPERIAL;
    p.generator = Cow::Borrowed("color-2");
    p.generate().expect("fine");
    store_palette(&p, File::create("tmp/color-2.pal").expect("file")).expect("fine");
    let l = load_palette(File::open("tmp/color-2.pal").expect("file")).expect("fine");
    assert_eq!(l, p);

    let mut p = IMPERIAL;
    p.generator = Cow::Borrowed("color-4");
    p.generate().expect("fine");
    store_palette(&p, File::create("tmp/color-4.pal").expect("file")).expect("fine");
    let l = load_palette(File::open("tmp/color-4.pal").expect("file")).expect("fine");
    assert_eq!(l, p);

    let mut p = IMPERIAL;
    p.generator = Cow::Borrowed("color-4-dark:63");
    p.generate().expect("fine");
    store_palette(&p, File::create("tmp/color-4-dark.pal").expect("file")).expect("fine");
    let l = load_palette(File::open("tmp/color-4-dark.pal").expect("file")).expect("fine");
    assert_eq!(l, p);

    let mut p = IMPERIAL;
    p.generator = Cow::Borrowed("color-8");
    p.generate().expect("fine");
    store_palette(&p, File::create("tmp/color-8.pal").expect("file")).expect("fine");
    let l = load_palette(File::open("tmp/color-8.pal").expect("file")).expect("fine");
    assert_eq!(l, p);
}
