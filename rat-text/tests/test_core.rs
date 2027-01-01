use rat_text::clipboard::LocalClipboard;
use rat_text::core::core_op::{insert_tab, remove_next_char, remove_prev_char};
use rat_text::core::{TextCore, TextRope, TextStore, TextString};
use rat_text::undo_buffer::UndoVec;
use rat_text::{TextError, TextPosition, TextRange};

#[test]
fn reversed_text_ranges_are_rejected_by_text_stores() {
    let range = TextRange::from(TextPosition::new(0, 1)..TextPosition::new(0, 0));
    assert!(!range.is_valid());

    let text_string = TextCore::<TextString>::new(None, None);
    assert_eq!(
        text_string.bytes_at_range(range),
        Err(TextError::TextRangeInvalid(range))
    );
    assert_eq!(
        text_string.str_slice(range),
        Err(TextError::TextRangeInvalid(range))
    );
    assert_eq!(
        text_string.text().clone().remove(range),
        Err(TextError::TextRangeInvalid(range))
    );

    let text_rope = TextCore::<TextRope>::new(None, None);
    assert_eq!(
        text_rope.bytes_at_range(range),
        Err(TextError::TextRangeInvalid(range))
    );
    assert_eq!(
        text_rope.str_slice(range),
        Err(TextError::TextRangeInvalid(range))
    );
    assert_eq!(
        text_rope.text().clone().remove(range),
        Err(TextError::TextRangeInvalid(range))
    );
}

fn assert_text_store_range_operations_are_safe<S: TextStore + Clone>(mut store: S) {
    store.set_string("a\nb\n");

    let positions = [
        TextPosition::new(0, 0),
        TextPosition::new(1, 0),
        TextPosition::new(2, 0),
        TextPosition::new(0, 1),
        TextPosition::new(1, 1),
        TextPosition::new(0, 2),
        TextPosition::new(u32::MAX, 0),
        TextPosition::new(0, u32::MAX),
        TextPosition::new(u32::MAX, u32::MAX),
    ];

    for start in positions {
        for end in positions {
            let range = TextRange::new(start, end);
            let _ = store.byte_range(range);
            let _ = store.str_slice(range);
            let _ = store.clone().remove(range);
        }
    }
}

#[test]
fn text_store_range_operations_handle_arbitrary_ranges() {
    assert_text_store_range_operations_are_safe(TextString::new());
    assert_text_store_range_operations_are_safe(TextRope::default());
}

#[test]
fn test_undo() {
    let mut s = TextCore::<TextRope>::new(
        Some(Box::new(UndoVec::new(40))),
        Some(Box::new(LocalClipboard::new())),
    );

    s.set_text(TextRope::new_text("asdf\njklö\nqwer\nuiop\n", "\n".into()));
    assert_eq!(s.text().string(), "asdf\njklö\nqwer\nuiop\n");

    s.insert_char(TextPosition::new(0, 1), 'x').unwrap();
    s.insert_char(TextPosition::new(0, 1), 'y').unwrap();
    s.insert_char(TextPosition::new(0, 1), 'z').unwrap();
    assert_eq!(s.text().string(), "asdf\nzyxjklö\nqwer\nuiop\n");
    s.undo();
    s.undo();
    s.undo();
    assert_eq!(s.text().string(), "asdf\njklö\nqwer\nuiop\n");
    s.redo();
    s.redo();
    s.redo();
    assert_eq!(s.text().string(), "asdf\nzyxjklö\nqwer\nuiop\n");

    remove_next_char(&mut s, TextPosition::new(0, 2)).unwrap();
    remove_next_char(&mut s, TextPosition::new(0, 2)).unwrap();
    assert_eq!(s.text().string(), "asdf\nzyxjklö\ner\nuiop\n");
    s.undo();
    assert_eq!(s.text().string(), "asdf\nzyxjklö\nqwer\nuiop\n");
    s.redo();
    assert_eq!(s.text().string(), "asdf\nzyxjklö\ner\nuiop\n");

    insert_tab(&mut s, TextPosition::new(0, 3), true, 8).unwrap();
    assert_eq!(s.text().string(), "asdf\nzyxjklö\ner\n        uiop\n");
    s.undo();
    assert_eq!(s.text().string(), "asdf\nzyxjklö\ner\nuiop\n");
    s.redo();
    assert_eq!(s.text().string(), "asdf\nzyxjklö\ner\n        uiop\n");

    s.insert_str(TextPosition::new(8, 3), "567").unwrap();
    assert_eq!(s.text().string(), "asdf\nzyxjklö\ner\n        567uiop\n");
    s.undo();
    assert_eq!(s.text().string(), "asdf\nzyxjklö\ner\n        uiop\n");
    s.redo();
    assert_eq!(s.text().string(), "asdf\nzyxjklö\ner\n        567uiop\n");

    remove_prev_char(&mut s, TextPosition::new(2, 1)).unwrap();
    remove_prev_char(&mut s, TextPosition::new(1, 1)).unwrap();
    assert_eq!(s.text().string(), "asdf\nxjklö\ner\n        567uiop\n");
    s.undo();
    assert_eq!(s.text().string(), "asdf\nzyxjklö\ner\n        567uiop\n");
    s.redo();
    assert_eq!(s.text().string(), "asdf\nxjklö\ner\n        567uiop\n");

    s.remove_str_range(TextRange::new((0, 2), (0, 4))).unwrap();
    assert_eq!(s.text().string(), "asdf\nxjklö\n");
    s.undo();
    assert_eq!(s.text().string(), "asdf\nxjklö\ner\n        567uiop\n");
    s.redo();
    assert_eq!(s.text().string(), "asdf\nxjklö\n");
}

#[test]
fn test_undo2() {
    let mut s = TextCore::<TextRope>::new(
        Some(Box::new(UndoVec::new(40))),
        Some(Box::new(LocalClipboard::new())),
    );

    s.set_text(TextRope::new_text("asdf\njklö\nqwer\nuiop\n", "\n".into()));
    assert_eq!(s.text().string(), "asdf\njklö\nqwer\nuiop\n");

    s.insert_char(TextPosition::new(0, 1), 'x').unwrap();
    s.insert_char(TextPosition::new(0, 1), 'y').unwrap();
    s.insert_char(TextPosition::new(0, 1), 'z').unwrap();
    assert_eq!(s.text().string(), "asdf\nzyxjklö\nqwer\nuiop\n");

    remove_next_char(&mut s, TextPosition::new(0, 2)).unwrap();
    remove_next_char(&mut s, TextPosition::new(0, 2)).unwrap();
    assert_eq!(s.text().string(), "asdf\nzyxjklö\ner\nuiop\n");

    insert_tab(&mut s, TextPosition::new(0, 3), true, 8).unwrap();
    assert_eq!(s.text().string(), "asdf\nzyxjklö\ner\n        uiop\n");

    s.insert_str(TextPosition::new(8, 3), "567").unwrap();
    assert_eq!(s.text().string(), "asdf\nzyxjklö\ner\n        567uiop\n");

    remove_prev_char(&mut s, TextPosition::new(2, 1)).unwrap();
    remove_prev_char(&mut s, TextPosition::new(1, 1)).unwrap();
    assert_eq!(s.text().string(), "asdf\nxjklö\ner\n        567uiop\n");

    s.remove_str_range(TextRange::new((0, 2), (0, 4))).unwrap();
    assert_eq!(s.text().string(), "asdf\nxjklö\n");

    s.undo();
    assert_eq!(s.text().string(), "asdf\nxjklö\ner\n        567uiop\n");
    s.undo();
    assert_eq!(s.text().string(), "asdf\nzyxjklö\ner\n        567uiop\n");
    s.undo();
    assert_eq!(s.text().string(), "asdf\nzyxjklö\ner\n        uiop\n");
    s.undo();
    assert_eq!(s.text().string(), "asdf\nzyxjklö\ner\nuiop\n");
    s.undo();
    assert_eq!(s.text().string(), "asdf\nzyxjklö\nqwer\nuiop\n");
    s.undo();
    s.undo();
    s.undo();
    assert_eq!(s.text().string(), "asdf\njklö\nqwer\nuiop\n");

    s.redo();
    s.redo();
    s.redo();
    assert_eq!(s.text().string(), "asdf\nzyxjklö\nqwer\nuiop\n");
    s.redo();
    assert_eq!(s.text().string(), "asdf\nzyxjklö\ner\nuiop\n");
    s.redo();

    assert_eq!(s.text().string(), "asdf\nzyxjklö\ner\n        uiop\n");
    s.redo();
    assert_eq!(s.text().string(), "asdf\nzyxjklö\ner\n        567uiop\n");
    s.redo();
    assert_eq!(s.text().string(), "asdf\nxjklö\ner\n        567uiop\n");
    s.redo();
    assert_eq!(s.text().string(), "asdf\nxjklö\n");
}

#[test]
fn test_tab() {
    let mut s = TextCore::<TextRope>::new(
        Some(Box::new(UndoVec::new(40))),
        Some(Box::new(LocalClipboard::new())),
    );

    assert_eq!(
        insert_tab(&mut s, TextPosition::new(0, 0), false, 0),
        Ok(true)
    );
    assert_eq!(s.text().string(), "\t");
    s.clear();

    assert_eq!(
        insert_tab(&mut s, TextPosition::new(0, 0), true, 4),
        Ok(true)
    );
    assert_eq!(s.text().string(), "    ");
    s.clear();

    assert_eq!(
        insert_tab(&mut s, TextPosition::new(0, 0), true, 0),
        Ok(false)
    );
    assert_eq!(s.text().string(), "");
    s.clear();
}

#[test]
fn test_cursor() {
    let mut s = TextCore::<TextRope>::new(
        Some(Box::new(UndoVec::new(40))),
        Some(Box::new(LocalClipboard::new())),
    );

    assert_eq!(s.set_cursor(TextPosition::new(0, 0), false), false); // default not changed
    assert_eq!(s.cursor(), TextPosition::new(0, 0));
    assert_eq!(s.set_cursor(TextPosition::new(0, 1), false), true);
    assert_eq!(s.cursor(), TextPosition::new(0, 1));
    assert_eq!(s.set_cursor(TextPosition::new(1, 1), false), false);
    assert_eq!(s.cursor(), TextPosition::new(0, 1));

    s.insert_str(TextPosition::new(0, 0), "asdf").expect("fine");

    assert_eq!(s.set_cursor(TextPosition::new(4, 0), false), true);
    assert_eq!(s.cursor(), TextPosition::new(4, 0));
    assert_eq!(s.set_cursor(TextPosition::new(0, 1), false), true);
    assert_eq!(s.cursor(), TextPosition::new(0, 1));
    assert_eq!(s.set_cursor(TextPosition::new(4, 0), false), true);
    assert_eq!(s.cursor(), TextPosition::new(4, 0));
    assert_eq!(s.set_cursor(TextPosition::new(1, 1), false), true);
    assert_eq!(s.cursor(), TextPosition::new(0, 1));

    s.insert_char(TextPosition::new(4, 0), '\n').expect("fine");
    s.insert_str(TextPosition::new(0, 1), "jklö").expect("fine");

    assert_eq!(s.text().string(), "asdf\njklö");

    // cursor moved with the insert
    assert_eq!(s.set_cursor(TextPosition::new(0, 2), false), false);
    assert_eq!(s.cursor(), TextPosition::new(0, 2));
    assert_eq!(s.set_cursor(TextPosition::new(4, 1), false), true);
    assert_eq!(s.cursor(), TextPosition::new(4, 1));

    assert_eq!(s.set_cursor(TextPosition::new(192912, 299291), false), true);
    assert_eq!(s.cursor(), TextPosition::new(0, 2));
}

#[test]
fn insert_char1() {
    insert_char::<TextString>()
}

#[test]
fn insert_char2() {
    insert_char::<TextRope>()
}

fn insert_char<T: TextStore + Default>() {
    let mut s = TextCore::<T>::new(
        Some(Box::new(UndoVec::new(40))),
        Some(Box::new(LocalClipboard::new())),
    );

    assert_eq!(
        s.insert_char(TextPosition::new(0, 0), 'a').expect("fine"),
        true
    );
    assert_eq!(s.cursor(), TextPosition::new(1, 0));

    assert_eq!(
        s.insert_char(TextPosition::new(0, 0), 'b').expect("fine"),
        true
    );
    assert_eq!(s.cursor(), TextPosition::new(2, 0));
    assert_eq!(s.text().string(), "ba");

    assert_eq!(s.set_cursor(TextPosition::new(0, 0), true), true);
    assert_eq!(s.cursor(), TextPosition::new(0, 0));
    assert_eq!(s.anchor(), TextPosition::new(2, 0));

    assert_eq!(
        s.insert_char(TextPosition::new(0, 0), 'c').expect("fine"),
        true
    );
    assert_eq!(s.cursor(), TextPosition::new(1, 0));
    assert_eq!(s.anchor(), TextPosition::new(3, 0));

    assert_eq!(
        s.insert_char(TextPosition::new(2, 0), '!').expect("fine"),
        true
    );
    assert_eq!(s.cursor(), TextPosition::new(1, 0));
    assert_eq!(s.anchor(), TextPosition::new(4, 0));
    assert_eq!(s.text().string(), "cb!a");
}

#[test]
fn test_zwj_insert_str1() {
    let mut s = TextCore::<TextString>::new(
        Some(Box::new(UndoVec::new(40))),
        Some(Box::new(LocalClipboard::new())),
    );

    // join at 0
    s.insert_str(TextPosition::new(0, 0), "\u{200d}\u{1f680}")
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(2, 0));
    assert_eq!(s.line_width(0).expect("fine"), 2);
    s.insert_str(TextPosition::new(0, 0), "\u{1f469}")
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(1, 0));
    assert_eq!(s.line_width(0).expect("fine"), 1);
    assert_eq!(s.line_graphemes(0).expect("fine").count(), 1);
    s.clear();

    // join at 0
    s.insert_str(
        TextPosition::new(0, 0),
        "\u{200d}\u{1f468}\u{200d}\u{1f469}",
    )
    .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(2, 0));
    assert_eq!(s.line_width(0).expect("fine"), 2);
    s.insert_str(TextPosition::new(0, 0), "\u{1f467}")
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(1, 0));
    assert_eq!(s.line_width(0).expect("fine"), 1);
    assert_eq!(s.line_graphemes(0).expect("fine").count(), 1);
    s.clear();

    // non-join at 0
    s.insert_str(
        TextPosition::new(0, 0),
        "\u{200c}\u{1f468}\u{200d}\u{1f469}",
    )
    .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(2, 0));
    assert_eq!(s.line_width(0).expect("fine"), 2);
    s.insert_str(TextPosition::new(0, 0), "\u{1f467}")
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(2, 0));
    assert_eq!(s.line_width(0).expect("fine"), 2);
    assert_eq!(s.line_graphemes(0).expect("fine").count(), 2);
    s.clear();

    // acute
    s.insert_str(TextPosition::new(0, 0), "\u{301}bbb")
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(4, 0));
    assert_eq!(s.line_width(0).expect("fine"), 4);
    s.insert_str(TextPosition::new(0, 0), "e").expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(4, 0));
    assert_eq!(s.line_width(0).expect("fine"), 4);
    assert_eq!(s.line_graphemes(0).expect("fine").count(), 4);
    s.clear();

    // other path
    s.insert_str(TextPosition::new(0, 0), "\u{1f468}\u{200d}\u{1f469}")
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(1, 0));
    assert_eq!(s.line_width(0).expect("fine"), 1);
    s.insert_str(TextPosition::new(0, 0), "\u{1f467}\u{200d}")
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(1, 0));
    assert_eq!(s.line_width(0).expect("fine"), 1);
    assert_eq!(s.line_graphemes(0).expect("fine").count(), 1);
    s.clear();

    // other path
    s.insert_str(
        TextPosition::new(0, 0),
        "\u{200d}\u{1f468}\u{200d}\u{1f469}",
    )
    .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(2, 0));
    assert_eq!(s.line_width(0).expect("fine"), 2);
    s.insert_str(TextPosition::new(0, 0), "\u{1f467}")
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(1, 0));
    assert_eq!(s.line_width(0).expect("fine"), 1);
    assert_eq!(s.line_graphemes(0).expect("fine").count(), 1);
    s.clear();

    // longer sequence, join after
    s.insert_str(
        TextPosition::new(0, 0),
        "\u{1f468}\u{200d}\u{1f469}\u{200d}",
    )
    .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(1, 0));
    assert_eq!(s.line_width(0).expect("fine"), 1);
    s.insert_str(TextPosition::new(1, 0), "\u{1f467}")
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(1, 0));
    assert_eq!(s.line_width(0).expect("fine"), 1);
    assert_eq!(s.line_graphemes(0).expect("fine").count(), 1);
    s.clear();

    // not a join
    s.insert_str(TextPosition::new(0, 0), "\u{200d}")
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(1, 0));
    assert_eq!(s.line_width(0).expect("fine"), 1);
    s.insert_str(TextPosition::new(1, 0), "\u{1f467}")
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(2, 0));
    assert_eq!(s.line_width(0).expect("fine"), 2);
    assert_eq!(s.line_graphemes(0).expect("fine").count(), 2);
    s.clear();

    s.insert_str(TextPosition::new(0, 0), "\u{200d}")
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(1, 0));
    assert_eq!(s.line_width(0).expect("fine"), 1);
    s.insert_str(TextPosition::new(0, 0), "\u{1f467}")
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(1, 0));
    assert_eq!(s.line_width(0).expect("fine"), 1);
    assert_eq!(s.line_graphemes(0).expect("fine").count(), 1);
    s.clear();

    // insert join
    s.insert_str(TextPosition::new(0, 0), "\u{1f469}\u{1f680}")
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(2, 0));
    assert_eq!(s.line_width(0).expect("fine"), 2);
    s.insert_str(TextPosition::new(1, 0), "\u{200d}")
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(1, 0));
    assert_eq!(s.line_width(0).expect("fine"), 1);
    assert_eq!(s.line_graphemes(0).expect("fine").count(), 1);
    s.clear();
}

#[test]
fn test_zwj_insert_str2() {
    let mut s = TextCore::<TextRope>::new(
        Some(Box::new(UndoVec::new(40))),
        Some(Box::new(LocalClipboard::new())),
    );

    // join at 0
    s.insert_str(TextPosition::new(0, 0), "\u{200d}\u{1f680}")
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(2, 0));
    assert_eq!(s.line_width(0).expect("fine"), 2);
    s.insert_str(TextPosition::new(0, 0), "\u{1f469}")
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(1, 0));
    assert_eq!(s.line_width(0).expect("fine"), 1);
    assert_eq!(s.line_graphemes(0).expect("fine").count(), 1);
    s.clear();

    // join at 0
    s.insert_str(
        TextPosition::new(0, 0),
        "\u{200d}\u{1f468}\u{200d}\u{1f469}",
    )
    .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(2, 0));
    assert_eq!(s.line_width(0).expect("fine"), 2);
    s.insert_str(TextPosition::new(0, 0), "\u{1f467}")
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(1, 0));
    assert_eq!(s.line_width(0).expect("fine"), 1);
    assert_eq!(s.line_graphemes(0).expect("fine").count(), 1);
    s.clear();

    // non-join at 0
    s.insert_str(
        TextPosition::new(0, 0),
        "\u{200c}\u{1f468}\u{200d}\u{1f469}",
    )
    .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(2, 0));
    assert_eq!(s.line_width(0).expect("fine"), 2);
    s.insert_str(TextPosition::new(0, 0), "\u{1f467}")
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(2, 0));
    assert_eq!(s.line_width(0).expect("fine"), 2);
    assert_eq!(s.line_graphemes(0).expect("fine").count(), 2);
    s.clear();

    // acute
    s.insert_str(TextPosition::new(0, 0), "\u{301}bbb")
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(4, 0));
    assert_eq!(s.line_width(0).expect("fine"), 4);
    s.insert_str(TextPosition::new(0, 0), "e").expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(4, 0));
    assert_eq!(s.line_width(0).expect("fine"), 4);
    assert_eq!(s.line_graphemes(0).expect("fine").count(), 4);
    s.clear();

    // other path
    s.insert_str(TextPosition::new(0, 0), "\u{1f468}\u{200d}\u{1f469}")
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(1, 0));
    assert_eq!(s.line_width(0).expect("fine"), 1);
    s.insert_str(TextPosition::new(0, 0), "XXX\n\u{1f467}\u{200d}")
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(1, 1));
    assert_eq!(s.line_width(0).expect("fine"), 3);
    assert_eq!(s.line_width(1).expect("fine"), 1);
    assert_eq!(s.line_graphemes(0).expect("fine").count(), 4);
    s.clear();

    // other path
    s.insert_str(
        TextPosition::new(0, 0),
        "\u{200d}\u{1f468}\u{200d}\u{1f469}",
    )
    .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(2, 0));
    assert_eq!(s.line_width(0).expect("fine"), 2);
    s.insert_str(TextPosition::new(0, 0), "XXX\n\u{1f467}")
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(1, 1));
    assert_eq!(s.line_width(0).expect("fine"), 3);
    assert_eq!(s.line_width(1).expect("fine"), 1);
    assert_eq!(s.line_graphemes(0).expect("fine").count(), 4);
    s.clear();

    // longer sequence, join after
    s.insert_str(
        TextPosition::new(0, 0),
        "\u{1f468}\u{200d}\u{1f469}\u{200d}",
    )
    .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(1, 0));
    assert_eq!(s.line_width(0).expect("fine"), 1);
    s.insert_str(TextPosition::new(1, 0), "\u{1f467}")
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(1, 0));
    assert_eq!(s.line_width(0).expect("fine"), 1);
    assert_eq!(s.line_graphemes(0).expect("fine").count(), 1);
    s.clear();

    // not a join
    s.insert_str(TextPosition::new(0, 0), "\u{200d}")
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(1, 0));
    assert_eq!(s.line_width(0).expect("fine"), 1);
    s.insert_str(TextPosition::new(1, 0), "\u{1f467}")
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(2, 0));
    assert_eq!(s.line_width(0).expect("fine"), 2);
    assert_eq!(s.line_graphemes(0).expect("fine").count(), 2);
    s.clear();

    s.insert_str(TextPosition::new(0, 0), "\u{200d}")
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(1, 0));
    assert_eq!(s.line_width(0).expect("fine"), 1);
    s.insert_str(TextPosition::new(0, 0), "\u{1f467}")
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(1, 0));
    assert_eq!(s.line_width(0).expect("fine"), 1);
    assert_eq!(s.line_graphemes(0).expect("fine").count(), 1);
    s.clear();

    // insert join
    s.insert_str(TextPosition::new(0, 0), "\u{1f469}\u{1f680}")
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(2, 0));
    assert_eq!(s.line_width(0).expect("fine"), 2);
    s.insert_str(TextPosition::new(1, 0), "\u{200d}")
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(1, 0));
    assert_eq!(s.line_width(0).expect("fine"), 1);
    assert_eq!(s.line_graphemes(0).expect("fine").count(), 1);
    s.clear();
}

#[test]
fn test_zwj_insert_char1() {
    let mut s = TextCore::<TextString>::new(
        Some(Box::new(UndoVec::new(40))),
        Some(Box::new(LocalClipboard::new())),
    );

    // join at 0
    s.insert_str(TextPosition::new(0, 0), "\u{200d}\u{1f680}")
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(2, 0));
    assert_eq!(s.line_width(0).expect("fine"), 2);
    s.insert_char(TextPosition::new(0, 0), '\u{1f469}')
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(1, 0));
    assert_eq!(s.line_width(0).expect("fine"), 1);
    assert_eq!(s.line_graphemes(0).expect("fine").count(), 1);
    s.clear();

    // join at 0
    s.insert_str(TextPosition::new(0, 0), "\u{200d}\u{1f680}")
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(2, 0));
    assert_eq!(s.line_width(0).expect("fine"), 2);
    s.insert_char(TextPosition::new(0, 0), 'X').expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(2, 0));
    assert_eq!(s.line_width(0).expect("fine"), 2);
    assert_eq!(s.line_graphemes(0).expect("fine").count(), 2);
    s.clear();

    // non-join at 0
    s.insert_str(
        TextPosition::new(0, 0),
        "\u{200c}\u{1f468}\u{200d}\u{1f469}",
    )
    .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(2, 0));
    assert_eq!(s.line_width(0).expect("fine"), 2);
    s.insert_char(TextPosition::new(0, 0), '\u{1f467}')
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(2, 0));
    assert_eq!(s.line_width(0).expect("fine"), 2);
    assert_eq!(s.line_graphemes(0).expect("fine").count(), 2);
    s.clear();

    // acute
    s.insert_str(TextPosition::new(0, 0), "\u{301}bbb")
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(4, 0));
    assert_eq!(s.line_width(0).expect("fine"), 4);
    s.insert_char(TextPosition::new(0, 0), 'e').expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(4, 0));
    assert_eq!(s.line_width(0).expect("fine"), 4);
    assert_eq!(s.line_graphemes(0).expect("fine").count(), 4);
    s.clear();

    // other path
    s.insert_str(TextPosition::new(0, 0), "\u{1f468}\u{200d}\u{1f469}")
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(1, 0));
    assert_eq!(s.line_width(0).expect("fine"), 1);
    s.insert_char(TextPosition::new(0, 0), '\u{200d}')
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(2, 0));
    assert_eq!(s.line_width(0).expect("fine"), 2);
    assert_eq!(s.line_graphemes(0).expect("fine").count(), 2);
    s.insert_char(TextPosition::new(0, 0), '\u{1f467}')
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(1, 0));
    assert_eq!(s.line_width(0).expect("fine"), 1);
    assert_eq!(s.line_graphemes(0).expect("fine").count(), 1);
    s.clear();

    // other path
    s.insert_str(
        TextPosition::new(0, 0),
        "\u{200d}\u{1f468}\u{200d}\u{1f469}",
    )
    .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(2, 0));
    assert_eq!(s.line_width(0).expect("fine"), 2);
    s.insert_char(TextPosition::new(0, 0), '\u{1f467}')
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(1, 0));
    assert_eq!(s.line_width(0).expect("fine"), 1);
    assert_eq!(s.line_graphemes(0).expect("fine").count(), 1);
    s.clear();

    // longer sequence, join after
    s.insert_str(
        TextPosition::new(0, 0),
        "\u{1f468}\u{200d}\u{1f469}\u{200d}",
    )
    .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(1, 0));
    assert_eq!(s.line_width(0).expect("fine"), 1);
    s.insert_char(TextPosition::new(1, 0), '\u{1f467}')
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(1, 0));
    assert_eq!(s.line_width(0).expect("fine"), 1);
    assert_eq!(s.line_graphemes(0).expect("fine").count(), 1);
    s.clear();

    // not a join
    s.insert_str(TextPosition::new(0, 0), "\u{200d}")
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(1, 0));
    assert_eq!(s.line_width(0).expect("fine"), 1);
    s.insert_char(TextPosition::new(1, 0), '\u{1f467}')
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(2, 0));
    assert_eq!(s.line_width(0).expect("fine"), 2);
    assert_eq!(s.line_graphemes(0).expect("fine").count(), 2);
    s.clear();

    s.insert_str(TextPosition::new(0, 0), "\u{200d}")
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(1, 0));
    assert_eq!(s.line_width(0).expect("fine"), 1);
    s.insert_char(TextPosition::new(0, 0), '\u{1f467}')
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(1, 0));
    assert_eq!(s.line_width(0).expect("fine"), 1);
    assert_eq!(s.line_graphemes(0).expect("fine").count(), 1);
    s.clear();

    // cant insert between 200d 200d
    s.insert_str(
        TextPosition::new(0, 0),
        "\u{1f467}\u{200d}\u{200d}\u{1f469}",
    )
    .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(2, 0));
    assert_eq!(s.line_width(0).expect("fine"), 2);
    s.insert_char(TextPosition::new(1, 0), '\u{1f468}')
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(3, 0));
    assert_eq!(s.line_width(0).expect("fine"), 3);
    assert_eq!(s.line_graphemes(0).expect("fine").count(), 3);
    s.clear();

    // insert join
    s.insert_str(TextPosition::new(0, 0), "\u{1f469}\u{1f680}")
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(2, 0));
    assert_eq!(s.line_width(0).expect("fine"), 2);
    s.insert_char(TextPosition::new(1, 0), '\u{200d}')
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(1, 0));
    assert_eq!(s.line_width(0).expect("fine"), 1);
    assert_eq!(s.line_graphemes(0).expect("fine").count(), 1);
    s.clear();
}

#[test]
fn test_zwj_insert_char2() {
    let mut s = TextCore::<TextRope>::new(
        Some(Box::new(UndoVec::new(40))),
        Some(Box::new(LocalClipboard::new())),
    );

    // join at 0
    s.insert_str(TextPosition::new(0, 0), "\u{200d}\u{1f680}")
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(2, 0));
    assert_eq!(s.line_width(0).expect("fine"), 2);
    s.insert_char(TextPosition::new(0, 0), '\u{1f469}')
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(1, 0));
    assert_eq!(s.line_width(0).expect("fine"), 1);
    assert_eq!(s.line_graphemes(0).expect("fine").count(), 1);
    s.clear();

    // non-join at 0
    s.insert_str(
        TextPosition::new(0, 0),
        "\u{200c}\u{1f468}\u{200d}\u{1f469}",
    )
    .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(2, 0));
    assert_eq!(s.line_width(0).expect("fine"), 2);
    s.insert_char(TextPosition::new(0, 0), '\u{1f467}')
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(2, 0));
    assert_eq!(s.line_width(0).expect("fine"), 2);
    assert_eq!(s.line_graphemes(0).expect("fine").count(), 2);
    s.clear();

    // acute
    s.insert_str(TextPosition::new(0, 0), "\u{301}bbb")
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(4, 0));
    assert_eq!(s.line_width(0).expect("fine"), 4);
    s.insert_char(TextPosition::new(0, 0), 'e').expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(4, 0));
    assert_eq!(s.line_width(0).expect("fine"), 4);
    assert_eq!(s.line_graphemes(0).expect("fine").count(), 4);
    s.clear();

    // other path
    s.insert_str(TextPosition::new(0, 0), "\u{1f468}\u{200d}\u{1f469}")
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(1, 0));
    assert_eq!(s.line_width(0).expect("fine"), 1);
    s.insert_char(TextPosition::new(0, 0), '\u{200d}')
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(2, 0));
    assert_eq!(s.line_width(0).expect("fine"), 2);
    assert_eq!(s.line_graphemes(0).expect("fine").count(), 2);
    s.insert_char(TextPosition::new(0, 0), '\u{1f467}')
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(1, 0));
    assert_eq!(s.line_width(0).expect("fine"), 1);
    assert_eq!(s.line_graphemes(0).expect("fine").count(), 1);
    s.clear();

    // other path
    s.insert_str(
        TextPosition::new(0, 0),
        "\u{200d}\u{1f468}\u{200d}\u{1f469}",
    )
    .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(2, 0));
    assert_eq!(s.line_width(0).expect("fine"), 2);
    s.insert_char(TextPosition::new(0, 0), '\u{1f467}')
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(1, 0));
    assert_eq!(s.line_width(0).expect("fine"), 1);
    assert_eq!(s.line_graphemes(0).expect("fine").count(), 1);
    s.clear();

    // longer sequence, join after
    s.insert_str(
        TextPosition::new(0, 0),
        "\u{1f468}\u{200d}\u{1f469}\u{200d}",
    )
    .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(1, 0));
    assert_eq!(s.line_width(0).expect("fine"), 1);
    s.insert_char(TextPosition::new(1, 0), '\u{1f467}')
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(1, 0));
    assert_eq!(s.line_width(0).expect("fine"), 1);
    assert_eq!(s.line_graphemes(0).expect("fine").count(), 1);
    s.clear();

    // not a join
    s.insert_str(TextPosition::new(0, 0), "\u{200d}")
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(1, 0));
    assert_eq!(s.line_width(0).expect("fine"), 1);
    s.insert_char(TextPosition::new(1, 0), '\u{1f467}')
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(2, 0));
    assert_eq!(s.line_width(0).expect("fine"), 2);
    assert_eq!(s.line_graphemes(0).expect("fine").count(), 2);
    s.clear();

    s.insert_str(TextPosition::new(0, 0), "\u{200d}")
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(1, 0));
    assert_eq!(s.line_width(0).expect("fine"), 1);
    s.insert_char(TextPosition::new(0, 0), '\u{1f467}')
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(1, 0));
    assert_eq!(s.line_width(0).expect("fine"), 1);
    assert_eq!(s.line_graphemes(0).expect("fine").count(), 1);
    s.clear();

    // more
    // X  \u0301  \u0301  \u200D  \u1F468
    s.insert_str(TextPosition::new(0, 0), "\u{301}\u{200d}\u{1f468}")
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(2, 0));
    assert_eq!(s.line_width(0).expect("fine"), 2);
    s.insert_char(TextPosition::new(0, 0), 'X').expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(2, 0));
    assert_eq!(s.line_width(0).expect("fine"), 2);
    assert_eq!(s.line_graphemes(0).expect("fine").count(), 2);
    s.clear();

    // insert join
    s.insert_str(TextPosition::new(0, 0), "\u{1f469}\u{1f680}")
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(2, 0));
    assert_eq!(s.line_width(0).expect("fine"), 2);
    s.insert_char(TextPosition::new(1, 0), '\u{200d}')
        .expect("fine");
    assert_eq!(s.cursor(), TextPosition::new(1, 0));
    assert_eq!(s.line_width(0).expect("fine"), 1);
    assert_eq!(s.line_graphemes(0).expect("fine").count(), 1);
    s.clear();
}

#[test]
fn test_line_width() {
    let mut s = TextCore::<TextRope>::new(
        Some(Box::new(UndoVec::new(40))),
        Some(Box::new(LocalClipboard::new())),
    );

    s.insert_str(TextPosition::new(0, 0), "\n  \n ")
        .expect("fine");
    assert_eq!(s.line_width(0).expect("fine"), 0);
    assert_eq!(s.line_width(1).expect("fine"), 2);
    assert_eq!(s.line_width(2).expect("fine"), 1);
    assert_eq!(s.line_width(3).expect("fine"), 0);
}

#[test]
fn test_len_lines() {
    let mut s0 = TextCore::<TextString>::new(
        Some(Box::new(UndoVec::new(40))),
        Some(Box::new(LocalClipboard::new())),
    );

    assert_eq!(s0.len_lines(), 1);
    assert!(s0.byte_at(TextPosition::new(0, 1)).is_ok());

    s0.insert_str(TextPosition::new(0, 0), " ").expect("fine");
    assert_eq!(s0.len_lines(), 1);
    assert!(s0.byte_at(TextPosition::new(0, 1)).is_ok());
    s0.clear();

    s0.insert_str(TextPosition::new(0, 0), "\n").expect("fine");
    assert_eq!(s0.len_lines(), 1);
    s0.clear();

    s0.insert_str(TextPosition::new(0, 0), " \n").expect("fine");
    assert_eq!(s0.len_lines(), 1);
    s0.clear();

    s0.insert_str(TextPosition::new(0, 0), "\n\n")
        .expect("fine");
    assert_eq!(s0.len_lines(), 1);
    s0.clear();
}

#[test]
fn test_len_lines2() {
    let mut s1 = TextCore::<TextRope>::new(
        Some(Box::new(UndoVec::new(40))),
        Some(Box::new(LocalClipboard::new())),
    );

    assert_eq!(s1.len_lines(), 1);
    assert!(s1.byte_at(TextPosition::new(0, 1)).is_ok());

    s1.insert_str(TextPosition::new(0, 0), " ").expect("fine");
    assert_eq!(s1.len_lines(), 1);
    assert!(s1.byte_at(TextPosition::new(0, 2)).is_err());
    s1.clear();

    s1.insert_str(TextPosition::new(0, 0), "\n").expect("fine");
    assert_eq!(s1.len_lines(), 2);
    assert!(s1.byte_at(TextPosition::new(0, 2)).is_ok());
    s1.clear();

    s1.insert_str(TextPosition::new(0, 0), " \n").expect("fine");
    assert_eq!(s1.len_lines(), 2);
    assert!(s1.byte_at(TextPosition::new(0, 2)).is_ok());
    s1.clear();
    s1.insert_str(TextPosition::new(0, 0), "abcd\r\n")
        .expect("fine");
    assert_eq!(s1.len_lines(), 2);
    assert!(s1.byte_at(TextPosition::new(0, 2)).is_ok());
    s1.clear();

    s1.insert_str(TextPosition::new(0, 0), " \n ")
        .expect("fine");
    assert_eq!(s1.len_lines(), 2);
    assert!(s1.byte_at(TextPosition::new(0, 3)).is_err());
    s1.clear();

    s1.insert_str(TextPosition::new(0, 0), "\n\n")
        .expect("fine");
    assert_eq!(s1.len_lines(), 3);
    assert!(s1.byte_at(TextPosition::new(0, 3)).is_ok());
    s1.clear();
}

#[test]
fn test_remove_prev_next_char_at_eof1() {
    let mut s = TextCore::<TextString>::new(
        Some(Box::new(UndoVec::new(40))),
        Some(Box::new(LocalClipboard::new())),
    );

    assert_eq!(
        remove_prev_char(&mut s, TextPosition::new(0, 1)).expect("fine"),
        true
    );
    assert_eq!(
        remove_next_char(&mut s, TextPosition::new(0, 1)).expect("fine"),
        false
    );

    s.insert_str(TextPosition::new(0, 0), " ").expect("fine");
    assert_eq!(
        remove_prev_char(&mut s, TextPosition::new(0, 1)).expect("fine"),
        true
    );
}

#[test]
fn test_remove_prev_next_char_at_eof2() {
    let mut s1 = TextCore::<TextRope>::new(
        Some(Box::new(UndoVec::new(40))),
        Some(Box::new(LocalClipboard::new())),
    );

    assert_eq!(
        remove_prev_char(&mut s1, TextPosition::new(0, 1)).expect("fine"),
        true
    );
    assert_eq!(
        remove_next_char(&mut s1, TextPosition::new(0, 1)).expect("fine"),
        false
    );

    s1.insert_str(TextPosition::new(0, 0), " ").expect("fine");
    s1.set_cursor(TextPosition::new(0, 1), false);
    assert_eq!(s1.cursor(), TextPosition::new(0, 1));
    assert_eq!(
        remove_prev_char(&mut s1, TextPosition::new(0, 1)).expect("fine"),
        true
    );
    assert_eq!(s1.cursor(), TextPosition::new(1, 0));
    assert_eq!(s1.text().string(), " ");
    s1.clear();

    s1.insert_str(TextPosition::new(0, 0), " \n").expect("fine");
    s1.set_cursor(TextPosition::new(0, 2), false);
    let cur = s1.cursor();
    assert_eq!(remove_prev_char(&mut s1, cur).expect("fine"), true);
    assert_eq!(s1.cursor(), TextPosition::new(0, 1));
    let cur = s1.cursor();
    assert_eq!(remove_prev_char(&mut s1, cur).expect("fine"), true);
    assert_eq!(s1.cursor(), TextPosition::new(1, 0));
    let cur = s1.cursor();
    assert_eq!(remove_prev_char(&mut s1, cur).expect("fine"), true);
    assert_eq!(s1.cursor(), TextPosition::new(0, 0));
    assert_eq!(s1.text().string(), "");
}
