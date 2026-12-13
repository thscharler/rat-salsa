use rat_text::clipboard::LocalClipboard;
use rat_text::core::core_op::{insert_tab, remove_next_char, remove_prev_char};
use rat_text::core::{TextCore, TextRope, TextStore};
use rat_text::undo_buffer::UndoVec;
use rat_text::{TextPosition, TextRange};

#[test]
fn test_undo() {
    let mut s = TextCore::<TextRope>::new(
        Some(Box::new(UndoVec::new(40))),
        Some(Box::new(LocalClipboard::new())),
    );

    s.set_text(TextRope::new_text("asdf\njklö\nqwer\nuiop\n"));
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

    s.set_text(TextRope::new_text("asdf\njklö\nqwer\nuiop\n"));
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
    assert_eq!(s.cursor(), TextPosition::new(0, 3));
}

#[test]
fn insert_char() {
    let mut s = TextCore::<TextRope>::new(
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
