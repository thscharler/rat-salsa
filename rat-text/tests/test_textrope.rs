use rat_text::Cursor;
use rat_text::core::{TextRope, TextStore};
use rat_text::{TextError, TextRange};

fn newline() -> &'static str {
    "\n"
}

#[test]
fn test_string_0() {
    // positions
    let s = TextRope::new_text("asdfg", newline());

    assert_eq!(s.line_width(0).unwrap(), 5);

    assert_eq!(s.byte_range_at((0, 0).into()).unwrap(), 0..1);
    assert_eq!(s.byte_range_at((1, 0).into()).unwrap(), 1..2);
    assert_eq!(s.byte_range_at((2, 0).into()).unwrap(), 2..3);
    assert_eq!(s.byte_range_at((3, 0).into()).unwrap(), 3..4);
    assert_eq!(s.byte_range_at((4, 0).into()).unwrap(), 4..5);
    assert_eq!(s.byte_range_at((5, 0).into()).unwrap(), 5..5);
    assert_eq!(
        s.byte_range_at((6, 0).into()),
        Err(TextError::ColumnIndexOutOfBounds(6, 5))
    );
    assert_eq!(s.byte_range_at((0, 1).into()).unwrap(), 5..5);
    assert_eq!(s.byte_range_at((0, 2).into()).unwrap(), 5..5);
    assert!(matches!(s.byte_range_at((0, 3).into()), Err(_)));

    assert_eq!(s.byte_range(TextRange::new((1, 0), (4, 0))).unwrap(), 1..4);

    assert_eq!(s.byte_to_pos(0).unwrap(), (0, 0).into());
    assert_eq!(s.byte_to_pos(1).unwrap(), (1, 0).into());
    assert_eq!(s.byte_to_pos(2).unwrap(), (2, 0).into());
    assert_eq!(s.byte_to_pos(3).unwrap(), (3, 0).into());
    assert_eq!(s.byte_to_pos(4).unwrap(), (4, 0).into());
    assert_eq!(s.byte_to_pos(5).unwrap(), (5, 0).into());
    assert_eq!(s.byte_to_pos(6), Err(TextError::ByteIndexOutOfBounds(6, 5)));

    assert_eq!(
        s.bytes_to_range(1..4).unwrap(),
        TextRange::new((1, 0), (4, 0))
    );
}

#[test]
fn test_string_1() {
    // positions
    let s = TextRope::new_text("asdfg\nhjklö\r\n", newline());

    assert_eq!(s.line_width(0).unwrap(), 5);
    assert_eq!(s.line_width(1).unwrap(), 5);
    assert_eq!(s.line_width(2).unwrap(), 0);

    assert_eq!(s.rope().len_bytes(), 14);
    assert_eq!(s.rope().len_lines(), 3);

    assert_eq!(s.byte_range_at((0, 0).into()).unwrap(), 0..1);
    assert_eq!(s.byte_range_at((5, 0).into()).unwrap(), 5..6);
    assert_eq!(s.byte_range_at((6, 0).into()).unwrap(), 6..6);
    assert!(matches!(s.byte_range_at((7, 0).into()), Err(_)));
    assert_eq!(s.byte_range_at((0, 1).into()).unwrap(), 6..7);
    assert_eq!(s.byte_range_at((1, 1).into()).unwrap(), 7..8);
    assert_eq!(s.byte_range_at((2, 1).into()).unwrap(), 8..9);
    assert_eq!(s.byte_range_at((3, 1).into()).unwrap(), 9..10);
    assert_eq!(s.byte_range_at((4, 1).into()).unwrap(), 10..12);
    assert_eq!(s.byte_range_at((5, 1).into()).unwrap(), 12..14);
    assert_eq!(s.byte_range_at((6, 1).into()).unwrap(), 14..14);
    assert!(matches!(s.byte_range_at((7, 1).into()), Err(_)));
    assert_eq!(s.byte_range_at((0, 2).into()).unwrap(), 14..14);
    assert!(matches!(s.byte_range_at((1, 2).into()), Err(_)));
    assert_eq!(s.byte_range_at((0, 3).into()).unwrap(), 14..14);
    assert!(matches!(s.byte_range_at((0, 4).into()), Err(_)));

    assert_eq!(s.byte_range(TextRange::new((0, 1), (0, 2))).unwrap(), 6..14);
    assert_eq!(s.byte_range(TextRange::new((1, 0), (1, 1))).unwrap(), 1..7);

    assert_eq!(s.byte_to_pos(0).unwrap(), (0, 0).into());
    assert_eq!(s.byte_to_pos(1).unwrap(), (1, 0).into());
    assert_eq!(s.byte_to_pos(2).unwrap(), (2, 0).into());
    assert_eq!(s.byte_to_pos(3).unwrap(), (3, 0).into());
    assert_eq!(s.byte_to_pos(4).unwrap(), (4, 0).into());
    assert_eq!(s.byte_to_pos(5).unwrap(), (5, 0).into());
    assert_eq!(s.byte_to_pos(6).unwrap(), (0, 1).into());
    assert_eq!(s.byte_to_pos(7).unwrap(), (1, 1).into());
    assert_eq!(s.byte_to_pos(8).unwrap(), (2, 1).into());
    assert_eq!(s.byte_to_pos(9).unwrap(), (3, 1).into());
    assert_eq!(s.byte_to_pos(10).unwrap(), (4, 1).into()); // ö
    assert_eq!(s.byte_to_pos(11).unwrap(), (4, 1).into()); // ö
    assert_eq!(s.byte_to_pos(12).unwrap(), (5, 1).into()); // \r
    assert_eq!(s.byte_to_pos(13).unwrap(), (5, 1).into()); // \n
    assert_eq!(s.byte_to_pos(14).unwrap(), (0, 2).into());
    assert_eq!(
        s.byte_to_pos(15),
        Err(TextError::ByteIndexOutOfBounds(15, 14))
    );

    assert_eq!(
        s.bytes_to_range(1..4).unwrap(),
        TextRange::new((1, 0), (4, 0))
    );
}

#[test]
fn test_string_2() {
    // positions
    let s = TextRope::new_text("aöa", newline());

    assert_eq!(s.byte_range_at((0, 0).into()).unwrap(), 0..1);
    assert_eq!(s.byte_range_at((1, 0).into()).unwrap(), 1..3);
    assert_eq!(s.byte_range_at((2, 0).into()).unwrap(), 3..4);
    assert_eq!(s.byte_range_at((3, 0).into()).unwrap(), 4..4);

    assert_eq!(s.byte_to_pos(0).unwrap(), (0, 0).into());
    assert_eq!(s.byte_to_pos(1).unwrap(), (1, 0).into());
    assert_eq!(s.byte_to_pos(2).unwrap(), (1, 0).into());
    assert_eq!(s.byte_to_pos(3).unwrap(), (2, 0).into());
    assert_eq!(s.byte_to_pos(4).unwrap(), (3, 0).into());
}

#[test]
fn test_string_3() {
    // different status
    let s = TextRope::new_text("asöfg", newline());
    assert_eq!(s.str_slice(TextRange::new((1, 0), (3, 0))).unwrap(), "sö");

    assert_eq!(s.line_at(0).unwrap(), "asöfg");
    assert_eq!(s.line_width(0).unwrap(), 5);
    assert_eq!(s.len_lines(), 2);

    let mut lines = s.lines_at(0).unwrap();
    assert_eq!(lines.next().unwrap(), "asöfg");
    assert_eq!(lines.next(), None);
}

#[test]
fn test_string_4() {
    // grapheme
    let s = TextRope::new_text("asöfg", newline());

    let range = s.byte_range(TextRange::new((1, 0), (4, 0))).expect("valid");
    let pos = s.byte_range_at((1, 0).into()).expect("valid");

    let mut g = s.graphemes_byte(range, pos.start).unwrap();
    let gg = g.next().unwrap();
    assert_eq!(gg.text_bytes(), 1..2);
    assert_eq!(gg.grapheme(), "s");
    let gg = g.next().unwrap();
    assert_eq!(gg.text_bytes(), 2..4);
    assert_eq!(gg.grapheme(), "ö");
    let gg = g.next().unwrap();
    assert_eq!(gg.text_bytes(), 4..5);
    assert_eq!(gg.grapheme(), "f");
    assert_eq!(g.next(), None);
}

#[test]
fn test_string_5() {
    // grapheme
    let s = TextRope::new_text("asöfg", newline());

    let mut g = s.line_graphemes(0).unwrap();
    let gg = g.next().unwrap();
    assert_eq!(gg.text_bytes(), 0..1);
    assert_eq!(gg.grapheme(), "a");
    let gg = g.next().unwrap();
    assert_eq!(gg.text_bytes(), 1..2);
    assert_eq!(gg.grapheme(), "s");
    let gg = g.next().unwrap();
    assert_eq!(gg.text_bytes(), 2..4);
    assert_eq!(gg.grapheme(), "ö");
    let gg = g.next().unwrap();
    assert_eq!(gg.text_bytes(), 4..5);
    assert_eq!(gg.grapheme(), "f");
    let gg = g.next().unwrap();
    assert_eq!(gg.text_bytes(), 5..6);
    assert_eq!(gg.grapheme(), "g");
    assert_eq!(g.next(), None);
}

#[test]
fn test_string_6() {
    // grapheme iterator at the boundaries.
    let s = TextRope::new_text("asöfg", newline());

    let range = s.byte_range(TextRange::new((1, 0), (4, 0))).expect("valid");
    let pos = s.byte_range_at((1, 0).into()).expect("valid");
    let mut g = s.graphemes_byte(range, pos.start).unwrap();
    assert_eq!(g.prev(), None);

    let range = s.byte_range(TextRange::new((1, 0), (4, 0))).expect("valid");
    let pos = s.byte_range_at((4, 0).into()).expect("valid");
    let mut g = s.graphemes_byte(range, pos.start).unwrap();
    assert_eq!(g.prev().unwrap(), "f");

    let range = s.byte_range(TextRange::new((1, 0), (4, 0))).expect("valid");
    let pos = s.byte_range_at((1, 0).into()).expect("valid");
    let mut g = s.graphemes_byte(range, pos.start).unwrap();
    assert_eq!(g.next().unwrap(), "s");

    let range = s.byte_range(TextRange::new((1, 0), (4, 0))).expect("valid");
    let pos = s.byte_range_at((4, 0).into()).expect("valid");
    let mut g = s.graphemes_byte(range, pos.start).unwrap();
    assert_eq!(g.next(), None);
}

#[test]
fn test_string_7() {
    let mut s = TextRope::new_text("asöfg", newline());

    assert_eq!(
        (TextRange::new((0, 0), (1, 0)), false, 0..1),
        s.insert_char((0, 0).into(), 'X').unwrap()
    );
    assert_eq!(
        (TextRange::new((3, 0), (4, 0)), false, 3..4),
        s.insert_char((3, 0).into(), 'X').unwrap()
    );
    assert_eq!(
        (TextRange::new((7, 0), (8, 0)), false, 8..9),
        s.insert_char((7, 0).into(), 'X').unwrap()
    );
    assert_eq!(s.string(), "XasXöfgX");
}

#[test]
fn test_string_8() {
    let mut s = TextRope::new_text("asöfg", newline());

    assert_eq!(
        s.insert_str((0, 0).into(), "XX").unwrap(),
        (TextRange::new((0, 0), (2, 0)), false, 0..2)
    );
    assert_eq!(
        s.insert_str((3, 0).into(), "XX").unwrap(),
        (TextRange::new((3, 0), (5, 0)), false, 3..5),
    );
    assert_eq!(
        s.insert_str((9, 0).into(), "XX").unwrap(),
        (TextRange::new((9, 0), (11, 0)), false, 10..12),
    );
    assert_eq!(s.string(), "XXaXXsöfgXX");
}

#[test]
fn test_string_9() {
    let mut s = TextRope::new_text("asöfg", newline());
    assert_eq!(
        ("s".to_string(), (TextRange::new((1, 0), (2, 0)), 1..2)),
        s.remove(TextRange::new((1, 0), (2, 0))).unwrap()
    );
    assert_eq!(s.string(), "aöfg");

    let mut s = TextRope::new_text("asöfg", newline());
    assert_eq!(
        ("asöfg".to_string(), (TextRange::new((0, 0), (5, 0)), 0..6)),
        s.remove(TextRange::new((0, 0), (5, 0))).unwrap()
    );
    assert_eq!(s.string(), "");
}

#[test]
fn test_cr_0() {
    if cfg!(not(feature = "cr_lines")) {
        let mut s = TextRope::new_text("asdf", newline());
        assert_eq!(
            s.insert_char((2, 0).into(), '\r'),
            Ok((TextRange::new((2, 0), (3, 0)), false, 2..3))
        );
        assert_eq!(
            s.insert_char((3, 0).into(), '\n'),
            Ok((TextRange::new((3, 0), (0, 1)), false, 3..4))
        );
    }

    let mut s = TextRope::new_text("asdf", newline());
    assert_eq!(
        s.insert_char((2, 0).into(), '\n'),
        Ok((TextRange::new((2, 0), (0, 1)), false, 2..3))
    );
    assert_eq!(
        s.insert_char((2, 0).into(), '\r'),
        Ok((TextRange::new((2, 0), (2, 0)), false, 2..3))
    );

    let mut s = TextRope::new_text("X🙍♀X", newline());
    assert_eq!(
        s.insert_char((2, 0).into(), '‍'),
        Ok((TextRange::new((2, 0), (2, 0)), true, 5..8))
    );
    let mut s = TextRope::new_text("X🙍♀X", newline());
    assert_eq!(
        s.insert_char((2, 0).into(), '🏿'),
        Ok((TextRange::new((2, 0), (2, 0)), false, 5..9))
    );
    let mut s = TextRope::new_text("X🙍♀X", newline());
    assert_eq!(
        s.insert_char((2, 0).into(), 'A'),
        Ok((TextRange::new((2, 0), (3, 0)), false, 5..6))
    );

    let mut s = TextRope::new_text("asdf", newline());
    let mut pos = (2, 0).into();
    for c in "\r\n".chars() {
        let (r, _, _) = s.insert_char(pos, c).expect("fine");
        pos = r.end;
    }
}

#[test]
fn test_cr_1() {
    let mut s = TextRope::new_text("asdf", newline());

    assert_eq!(
        s.insert_str((2, 0).into(), "\r\n"),
        Ok((TextRange::new((2, 0), (0, 1)), false, 2..4))
    );
}

#[test]
fn test_byte_range_at() {
    let s = TextRope::new_text("", newline());
    assert_eq!(s.byte_range_at((0, 0).into()), Ok(0..0));
    assert!(matches!(s.byte_range_at((1, 0).into()), Err(_)));
    assert_eq!(s.byte_range_at((0, 1).into()), Ok(0..0));
    assert!(matches!(s.byte_range_at((0, 2).into()), Err(_)));

    let s = TextRope::new_text("abcd", newline());
    assert_eq!(s.byte_range_at((0, 0).into()), Ok(0..1));
    assert_eq!(s.byte_range_at((1, 0).into()), Ok(1..2));
    assert_eq!(s.byte_range_at((2, 0).into()), Ok(2..3));
    assert_eq!(s.byte_range_at((3, 0).into()), Ok(3..4));
    assert_eq!(s.byte_range_at((4, 0).into()), Ok(4..4));
    assert_eq!(s.byte_range_at((0, 1).into()), Ok(4..4));
    assert_eq!(s.byte_range_at((0, 2).into()), Ok(4..4));
    assert!(matches!(s.byte_range_at((0, 3).into()), Err(_)));
    let s = TextRope::new_text("abcd\n", newline());
    assert_eq!(s.byte_range_at((0, 0).into()), Ok(0..1));
    assert_eq!(s.byte_range_at((1, 0).into()), Ok(1..2));
    assert_eq!(s.byte_range_at((2, 0).into()), Ok(2..3));
    assert_eq!(s.byte_range_at((3, 0).into()), Ok(3..4));
    assert_eq!(s.byte_range_at((4, 0).into()), Ok(4..5));
    assert_eq!(s.byte_range_at((5, 0).into()), Ok(5..5));
    assert_eq!(s.byte_range_at((0, 1).into()), Ok(5..5));
    assert_eq!(s.byte_range_at((0, 2).into()), Ok(5..5));
    assert!(matches!(s.byte_range_at((0, 3).into()), Err(_)));
}

#[test]
fn test_byte_range() {
    let s = TextRope::new_text("", newline());
    assert_eq!(s.byte_range(TextRange::new((0, 0), (0, 0))), Ok(0..0));
    assert!(matches!(
        s.byte_range(TextRange::new((1, 0), (1, 0))),
        Err(_)
    ));
    assert!(matches!(
        s.byte_range(TextRange::new((0, 0), (1, 0))),
        Err(_)
    ));
    assert_eq!(s.byte_range(TextRange::new((0, 1), (0, 1))), Ok(0..0));
    assert!(matches!(
        s.byte_range(TextRange::new((0, 2), (0, 2))),
        Err(_)
    ));

    let s = TextRope::new_text("abcd", newline());
    assert_eq!(s.byte_range(TextRange::new((0, 0), (1, 0))), Ok(0..1));
    assert_eq!(s.byte_range(TextRange::new((1, 0), (3, 0))), Ok(1..3));
    assert_eq!(s.byte_range(TextRange::new((1, 0), (4, 0))), Ok(1..4));
    assert!(matches!(
        s.byte_range(TextRange::new((1, 0), (5, 0))),
        Err(_)
    ));
    assert_eq!(s.byte_range(TextRange::new((1, 0), (0, 1))), Ok(1..4));
    assert_eq!(s.byte_range(TextRange::new((0, 1), (0, 2))), Ok(4..4));
    assert!(matches!(
        s.byte_range(TextRange::new((0, 2), (0, 3))),
        Err(_)
    ));
    let s = TextRope::new_text("abcd\n", newline());
    assert_eq!(s.byte_range(TextRange::new((0, 0), (1, 0))), Ok(0..1));
    assert_eq!(s.byte_range(TextRange::new((1, 0), (3, 0))), Ok(1..3));
    assert_eq!(s.byte_range(TextRange::new((1, 0), (4, 0))), Ok(1..4));
    assert_eq!(s.byte_range(TextRange::new((1, 0), (5, 0))), Ok(1..5));
    assert!(matches!(
        s.byte_range(TextRange::new((1, 0), (6, 0))),
        Err(_)
    ));
    assert_eq!(s.byte_range(TextRange::new((1, 0), (0, 1))), Ok(1..5));
    assert_eq!(s.byte_range(TextRange::new((0, 1), (0, 2))), Ok(5..5));
    assert!(matches!(
        s.byte_range(TextRange::new((0, 2), (0, 3))),
        Err(_)
    ));
}

#[test]
fn test_str_slice() {
    let s = TextRope::new_text("abcd", newline());
    assert_eq!(s.str_slice(((0, 0)..(1, 0)).into()).expect("valid"), "a");
    assert_eq!(s.str_slice(((0, 0)..(4, 0)).into()).expect("valid"), "abcd");
    assert_eq!(s.str_slice(((0, 0)..(0, 1)).into()).expect("valid"), "abcd");
    assert_eq!(s.str_slice(((0, 1)..(0, 1)).into()).expect("valid"), "");

    let s = TextRope::new_text("abcd\r\n", newline());
    assert_eq!(s.str_slice(((0, 0)..(1, 0)).into()).expect("valid"), "a");
    assert_eq!(s.str_slice(((0, 0)..(4, 0)).into()).expect("valid"), "abcd");
    assert_eq!(
        s.str_slice(((0, 0)..(5, 0)).into()).expect("valid"),
        "abcd\r\n"
    );
    assert!(matches!(s.str_slice(((0, 0)..(6, 0)).into()), Err(_)));
    assert_eq!(
        s.str_slice(((0, 0)..(0, 1)).into()).expect("valid"),
        "abcd\r\n"
    );
    assert_eq!(s.str_slice(((0, 1)..(0, 1)).into()).expect("valid"), "");
    assert_eq!(s.str_slice(((0, 2)..(0, 2)).into()).expect("valid"), "");
    assert!(matches!(s.str_slice(((0, 0)..(0, 3)).into()), Err(_)));
}

#[test]
fn test_line_at() {
    let s = TextRope::new_text("", newline());
    assert_eq!(s.line_at(0).expect("valid"), "");
    assert!(matches!(s.line_at(1), Err(_)));
    assert!(matches!(s.line_at(2), Err(_)));

    let s = TextRope::new_text("abcd", newline());
    assert_eq!(s.line_at(0).expect("valid"), "abcd");
    assert_eq!(s.line_at(1).expect("valid"), "");
    assert!(matches!(s.line_at(2), Err(_)));
    let s = TextRope::new_text("abcd\n", newline());
    assert_eq!(s.line_at(0).expect("valid"), "abcd\n");
    assert_eq!(s.line_at(1).expect("valid"), "");
    assert!(matches!(s.line_at(2), Err(_)));
    assert!(matches!(s.line_at(3), Err(_)));
    if cfg!(feature = "cr_lines") {
        let s = TextRope::new_text("abcd\r", newline());
        assert_eq!(s.line_at(0).expect("valid"), "abcd\r");
        assert_eq!(s.line_at(1).expect("valid"), "");
        assert!(matches!(s.line_at(2), Err(_)));
        assert!(matches!(s.line_at(3), Err(_)));
    }
    let s = TextRope::new_text("abcd\r\n", newline());
    assert_eq!(s.line_at(0).expect("valid"), "abcd\r\n");
    assert_eq!(s.line_at(1).expect("valid"), "");
    assert!(matches!(s.line_at(2), Err(_)));
    assert!(matches!(s.line_at(3), Err(_)));
}

#[test]
fn test_lines_at() {
    let s = TextRope::new_text("", newline());
    assert!(matches!(s.lines_at(0), Ok(_)));
    assert!(matches!(s.lines_at(1), Err(_)));
    assert!(matches!(s.lines_at(2), Err(_)));

    let s = TextRope::new_text("abcd", newline());
    assert!(matches!(s.lines_at(0), Ok(_)));
    assert!(matches!(s.lines_at(1), Ok(_)));
    assert!(matches!(s.lines_at(2), Err(_)));
    let s = TextRope::new_text("abcd\n", newline());
    assert!(matches!(s.lines_at(0), Ok(_)));
    assert!(matches!(s.line_at(1), Ok(_)));
    assert!(matches!(s.line_at(2), Err(_)));
    assert!(matches!(s.line_at(3), Err(_)));
    if cfg!(feature = "cr_lines") {
        let s = TextRope::new_text("abcd\r", newline());
        assert!(matches!(s.lines_at(0), Ok(_)));
        assert!(matches!(s.line_at(1), Ok(_)));
        assert!(matches!(s.line_at(2), Err(_)));
        assert!(matches!(s.line_at(3), Err(_)));
    }
    let s = TextRope::new_text("abcd\r\n", newline());
    assert!(matches!(s.lines_at(0), Ok(_)));
    assert!(matches!(s.line_at(1), Ok(_)));
    assert!(matches!(s.line_at(2), Err(_)));
    assert!(matches!(s.line_at(3), Err(_)));

    let s = TextRope::new_text("1234\nabcd", newline());
    assert!(matches!(s.lines_at(0), Ok(_)));
    assert!(matches!(s.line_at(1), Ok(_)));
    assert!(matches!(s.line_at(2), Ok(_)));
    assert!(matches!(s.line_at(3), Err(_)));
    let s = TextRope::new_text("1234\nabcd\n", newline());
    assert!(matches!(s.lines_at(0), Ok(_)));
    assert!(matches!(s.line_at(1), Ok(_)));
    assert!(matches!(s.line_at(2), Ok(_)));
    assert!(matches!(s.line_at(3), Err(_)));
}

#[test]
fn test_line_grapheme_0() {
    let s = TextRope::new_text("abcd", newline());
    assert!(matches!(s.line_graphemes(0), Ok(_)));
    assert!(matches!(s.line_graphemes(1), Ok(_)));
    assert!(matches!(s.line_graphemes(2), Ok(_)));
    assert!(matches!(s.line_graphemes(3), Err(_)));
    let s = TextRope::new_text("abcd\n", newline());
    assert!(matches!(s.line_graphemes(0), Ok(_)));
    assert!(matches!(s.line_graphemes(1), Ok(_)));
    assert!(matches!(s.line_graphemes(2), Ok(_)));
    assert!(matches!(s.line_graphemes(3), Err(_)));
    if cfg!(feature = "cr_lines") {
        let s = TextRope::new_text("abcd\r", newline());
        assert!(matches!(s.line_graphemes(0), Ok(_)));
        assert!(matches!(s.line_graphemes(1), Ok(_)));
        assert!(matches!(s.line_graphemes(2), Ok(_)));
        assert!(matches!(s.line_graphemes(3), Err(_)));
    }
    let s = TextRope::new_text("abcd\r\n", newline());
    assert!(matches!(s.line_graphemes(0), Ok(_)));
    assert!(matches!(s.line_graphemes(1), Ok(_)));
    assert!(matches!(s.line_graphemes(2), Ok(_)));
    assert!(matches!(s.line_graphemes(3), Err(_)));

    let s = TextRope::new_text("abcd\na", newline());
    assert!(matches!(s.line_graphemes(2), Ok(_)));
    assert!(matches!(s.line_graphemes(3), Ok(_)));
    assert!(matches!(s.line_graphemes(4), Err(_)));
    if cfg!(feature = "cr_lines") {
        let s = TextRope::new_text("abcd\ra", newline());
        assert!(matches!(s.line_graphemes(2), Ok(_)));
        assert!(matches!(s.line_graphemes(3), Ok(_)));
        assert!(matches!(s.line_graphemes(4), Err(_)));
    }
    let s = TextRope::new_text("abcd\r\na", newline());
    assert!(matches!(s.line_graphemes(2), Ok(_)));
    assert!(matches!(s.line_graphemes(3), Ok(_)));
    assert!(matches!(s.line_graphemes(4), Err(_)));

    let s = TextRope::new_text("abcd\na", newline());
    assert!(matches!(s.line_graphemes(2), Ok(_)));
    assert!(matches!(s.line_graphemes(3), Ok(_)));
    assert!(matches!(s.line_graphemes(4), Err(_)));
    let s = TextRope::new_text("abcd\na\n", newline());
    assert!(matches!(s.line_graphemes(2), Ok(_)));
    assert!(matches!(s.line_graphemes(3), Ok(_)));
    assert!(matches!(s.line_graphemes(4), Err(_)));
}

#[test]
fn test_line_width() {
    let s = TextRope::new_text("", newline());
    assert_eq!(s.line_width(0), Ok(0));
    assert_eq!(s.line_width(1), Ok(0));
    assert!(matches!(s.line_width(2), Err(_)));
    assert!(matches!(s.line_width(2), Err(_)));

    let s = TextRope::new_text("abcd", newline());
    assert_eq!(s.line_width(0), Ok(4));
    assert_eq!(s.line_width(1), Ok(0));
    assert_eq!(s.line_width(2), Ok(0));
    assert!(matches!(s.line_width(3), Err(_)));
    let s = TextRope::new_text("abcd\n", newline());
    assert_eq!(s.line_width(0), Ok(4));
    assert_eq!(s.line_width(1), Ok(0));
    assert_eq!(s.line_width(2), Ok(0));
    assert!(matches!(s.line_width(3), Err(_)));
    if cfg!(feature = "cr_lines") {
        let s = TextRope::new_text("abcd\r", newline());
        assert_eq!(s.line_width(0), Ok(4));
        assert_eq!(s.line_width(1), Ok(0));
        assert_eq!(s.line_width(2), Ok(0));
        assert!(matches!(s.line_width(3), Err(_)));
    }
    let s = TextRope::new_text("abcd\r\n", newline());
    assert_eq!(s.line_width(0), Ok(4));
    assert_eq!(s.line_width(1), Ok(0));
    assert_eq!(s.line_width(2), Ok(0));
    assert!(matches!(s.line_width(3), Err(_)));

    let s = TextRope::new_text("abcd\nefghi", newline());
    assert_eq!(s.line_width(0), Ok(4));
    assert_eq!(s.line_width(1), Ok(5));
    assert_eq!(s.line_width(2), Ok(0));
    assert_eq!(s.line_width(3), Ok(0));
    assert!(matches!(s.line_width(4), Err(_)));
    let s = TextRope::new_text("abcd\nefghi\n", newline());
    assert_eq!(s.line_width(0), Ok(4));
    assert_eq!(s.line_width(1), Ok(5));
    assert_eq!(s.line_width(2), Ok(0));
    assert_eq!(s.line_width(3), Ok(0));
    assert!(matches!(s.line_width(4), Err(_)));
}

#[test]
fn test_insert_char_0() {
    let s = TextRope::new_text("", newline());
    let (r, _, b) = s.clone().insert_char((0, 0).into(), 'x').expect("valid");
    assert_eq!(r, ((0, 0)..(1, 0)).into());
    assert_eq!(b, 0..1);

    let s = TextRope::new_text("1234", newline());
    let (r, _, b) = s.clone().insert_char((0, 0).into(), 'x').expect("valid");
    assert_eq!(r, ((0, 0)..(1, 0)).into());
    assert_eq!(b, 0..1);

    let (r, _, b) = s.clone().insert_char((4, 0).into(), 'x').expect("valid");
    assert_eq!(r, ((4, 0)..(5, 0)).into());
    assert_eq!(b, 4..5);
    assert_eq!(s.len_lines(), 2);

    let (r, _, b) = s.clone().insert_char((0, 1).into(), 'x').expect("valid");
    assert_eq!(r, ((0, 1)..(1, 1)).into());
    assert_eq!(b, 4..6);

    let (r, _, b) = s.clone().insert_char((0, 2).into(), 'x').expect("valid");
    assert_eq!(r, ((0, 2)..(0, 2)).into());
    assert_eq!(b, 4..6);
    assert!(matches!(s.clone().insert_char((0, 3).into(), 'x'), Err(_)));

    let s = TextRope::new_text("1234\n", newline());
    let (r, _, b) = s.clone().insert_char((0, 1).into(), 'x').expect("valid");
    assert_eq!(r, ((0, 1)..(1, 1)).into());
    assert_eq!(b, 5..6);
    let (r, _, b) = s.clone().insert_char((0, 2).into(), 'x').expect("valid");
    assert_eq!(r, ((0, 2)..(1, 2)).into());
    assert_eq!(b, 5..7);
    assert!(matches!(s.clone().insert_char((0, 3).into(), 'x'), Err(_)));
}

#[test]
fn test_insert_char_1() {
    // multi byte
    let s = TextRope::new_text("1234", newline());
    let (r, _, b) = s.clone().insert_char((0, 0).into(), 'ß').expect("valid");
    assert_eq!(r, ((0, 0)..(1, 0)).into());
    assert_eq!(b, 0..2);
    let (r, _, b) = s.clone().insert_char((4, 0).into(), 'ß').expect("valid");
    assert_eq!(r, ((4, 0)..(5, 0)).into());
    assert_eq!(b, 4..6);
    let (r, _, b) = s.clone().insert_char((0, 1).into(), 'ß').expect("valid");
    assert_eq!(r, ((0, 1)..(1, 1)).into());
    assert_eq!(b, 4..7);
    let (r, _, b) = s.clone().insert_char((0, 2).into(), 'ß').expect("valid");
    assert_eq!(r, ((0, 2)..(0, 2)).into());
    assert_eq!(b, 4..7);
    assert!(matches!(s.clone().insert_char((0, 3).into(), 'ß'), Err(_)));
}

#[test]
fn test_insert_char_2() {
    // lf
    let s = TextRope::new_text("1234", newline());
    let (r, _, b) = s.clone().insert_char((0, 0).into(), '\n').expect("valid");
    assert_eq!(r, ((0, 0)..(0, 1)).into());
    assert_eq!(b, 0..1);
    let (r, _, b) = s.clone().insert_char((4, 0).into(), '\n').expect("valid");
    assert_eq!(r, ((4, 0)..(0, 1)).into());
    assert_eq!(b, 4..5);
    let (r, _, b) = s.clone().insert_char((0, 1).into(), '\n').expect("valid");
    assert_eq!(r, ((0, 1)..(0, 2)).into());
    assert_eq!(b, 4..6);

    if cfg!(feature = "cr_lines") {
        let s = TextRope::new_text("1234\rabcd", newline());
        let (r, _, b) = s.clone().insert_char((0, 0).into(), '\n').expect("valid");
        assert_eq!(r, ((0, 0)..(0, 1)).into());
        assert_eq!(b, 0..1);
        let (r, _, b) = s.clone().insert_char((4, 0).into(), '\n').expect("valid");
        assert_eq!(s.len_lines(), 3);
        assert_eq!(r, ((4, 0)..(0, 1)).into());
        assert_eq!(b, 4..5);
        let (r, _, b) = s.clone().insert_char((5, 0).into(), '\n').expect("valid");
        assert_eq!(s.len_lines(), 3);
        assert_eq!(r, ((5, 0)..(5, 0)).into());
        assert_eq!(b, 5..6);
        let (r, _, b) = s.clone().insert_char((0, 1).into(), '\n').expect("valid");
        assert_eq!(r, ((0, 1)..(0, 1)).into());
        assert_eq!(b, 5..6);
        let (r, _, b) = s.clone().insert_char((0, 2).into(), '\n').expect("valid");
        assert_eq!(r, ((0, 2)..(0, 3)).into());
        assert_eq!(b, 9..11);
        let (r, _, b) = s.clone().insert_char((0, 3).into(), '\n').expect("valid");
        assert_eq!(r, ((0, 3)..(0, 4)).into());
        assert_eq!(b, 9..11);
        assert!(matches!(s.clone().insert_char((0, 4).into(), '\n'), Err(_)));
    }
}

#[test]
fn test_insert_char_3() {
    let s = TextRope::new_text("1234", newline());
    if cfg!(feature = "cr_lines") {
        let (r, _, b) = s.clone().insert_char((0, 0).into(), '\r').expect("valid");
        assert_eq!(r, ((0, 0)..(0, 1)).into());
        assert_eq!(b, 0..1);

        let (r, _, b) = s.clone().insert_char((4, 0).into(), '\r').expect("valid");
        assert_eq!(r, ((4, 0)..(0, 1)).into());
        assert_eq!(b, 4..5);

        let (r, _, b) = s.clone().insert_char((0, 1).into(), '\r').expect("valid");
        assert_eq!(r, ((0, 1)..(0, 2)).into());
        assert_eq!(b, 4..6);
    }
}

#[test]
fn test_insert_str_2() {
    // lf
    let s = TextRope::new_text("1234", newline());
    let (r, _, b) = s.clone().insert_str((0, 0).into(), "\n").expect("valid");
    assert_eq!(r, ((0, 0)..(0, 1)).into());
    assert_eq!(b, 0..1);
    let (r, _, b) = s.clone().insert_str((4, 0).into(), "\n").expect("valid");
    assert_eq!(r, ((4, 0)..(0, 1)).into());
    assert_eq!(b, 4..5);
    let (r, _, b) = s.clone().insert_str((0, 1).into(), "\n").expect("valid");
    assert_eq!(r, ((0, 1)..(0, 2)).into());
    assert_eq!(b, 4..6);
    if cfg!(feature = "cr_lines") {
        let (r, _, b) = s.clone().insert_str((0, 0).into(), "\r").expect("valid");
        assert_eq!(r, ((0, 0)..(0, 1)).into());
        assert_eq!(b, 0..1);
        let (r, _, b) = s.clone().insert_str((4, 0).into(), "\r").expect("valid");
        assert_eq!(r, ((4, 0)..(0, 1)).into());
        assert_eq!(b, 4..5);
        let (r, _, b) = s.clone().insert_str((0, 1).into(), "\r").expect("valid");
        assert_eq!(r, ((0, 1)..(0, 2)).into());
        assert_eq!(b, 4..6);
    }

    if cfg!(feature = "cr_lines") {
        let s = TextRope::new_text("1234\r", newline());

        let (r, _, b) = s.clone().insert_str((0, 0).into(), "\n").expect("valid");
        assert_eq!(r, ((0, 0)..(0, 1)).into());
        assert_eq!(b, 0..1);
        let (r, _, b) = s.clone().insert_str((4, 0).into(), "\n").expect("valid");
        assert_eq!(r, ((4, 0)..(0, 1)).into());
        assert_eq!(b, 4..5);
        let (r, _, b) = s.clone().insert_str((5, 0).into(), "\n").expect("valid");
        assert_eq!(r, ((5, 0)..(0, 1)).into());
        assert_eq!(b, 5..6);
        let (r, _, b) = s.clone().insert_str((0, 1).into(), "\n").expect("valid");
        assert_eq!(r, ((0, 1)..(0, 1)).into());
        assert_eq!(b, 5..6);
        let (r, _, b) = s.clone().insert_str((0, 2).into(), "\n").expect("valid");
        assert_eq!(r, ((0, 2)..(0, 2)).into());
        assert_eq!(b, 5..7);
        assert!(matches!(s.clone().insert_str((0, 3).into(), "\n"), Err(_)));
        assert!(matches!(s.clone().insert_str((0, 4).into(), "\n"), Err(_)));
    }
}

#[test]
fn test_remove_1() {
    let s = TextRope::new_text("1234", newline());
    assert_eq!(
        s.clone().remove(((0, 0)..(0, 0)).into()).expect("fine"),
        (String::from(""), (((0, 0)..(0, 0)).into(), 0..0))
    );
    assert_eq!(
        s.clone().remove(((3, 0)..(4, 0)).into()).expect("fine"),
        (String::from("4"), (((3, 0)..(4, 0)).into(), 3..4))
    );
    assert_eq!(
        s.clone().remove(((4, 0)..(0, 1)).into()).expect("fine"),
        (String::from(""), (((4, 0)..(0, 1)).into(), 4..4))
    );
    assert_eq!(
        s.clone().remove(((0, 1)..(0, 1)).into()).expect("fine"),
        (String::from(""), (((0, 1)..(0, 1)).into(), 4..4))
    );
}

#[test]
fn test_remove_2() {
    let s = TextRope::new_text("1234\n", newline());
    assert_eq!(
        s.clone().remove(((0, 0)..(0, 0)).into()).expect("fine"),
        (String::from(""), (((0, 0)..(0, 0)).into(), 0..0))
    );
    assert_eq!(
        s.clone().remove(((3, 0)..(4, 0)).into()).expect("fine"),
        (String::from("4"), (((3, 0)..(4, 0)).into(), 3..4))
    );
    assert_eq!(
        s.clone().remove(((4, 0)..(0, 1)).into()).expect("fine"),
        (String::from("\n"), (((4, 0)..(0, 1)).into(), 4..5))
    );
    assert_eq!(
        s.clone().remove(((0, 1)..(0, 1)).into()).expect("fine"),
        (String::from(""), (((0, 1)..(0, 1)).into(), 5..5))
    );
    assert_eq!(
        s.clone().remove(((0, 2)..(0, 2)).into()).expect("fine"),
        (String::from(""), (((0, 2)..(0, 2)).into(), 5..5))
    );
    assert!(matches!(s.clone().remove(((0, 3)..(0, 3)).into()), Err(_)));
}

#[test]
fn test_remove_3() {
    let s = TextRope::new_text("1234\r", newline());
    assert_eq!(
        s.clone().remove(((0, 0)..(0, 0)).into()).expect("fine"),
        (String::from(""), (((0, 0)..(0, 0)).into(), 0..0))
    );
    assert_eq!(
        s.clone().remove(((3, 0)..(4, 0)).into()).expect("fine"),
        (String::from("4"), (((3, 0)..(4, 0)).into(), 3..4))
    );
    assert_eq!(
        s.clone().remove(((4, 0)..(0, 1)).into()).expect("fine"),
        (String::from("\r"), (((4, 0)..(0, 1)).into(), 4..5))
    );
    assert_eq!(
        s.clone().remove(((0, 1)..(0, 1)).into()).expect("fine"),
        (String::from(""), (((0, 1)..(0, 1)).into(), 5..5))
    );
    if cfg!(feature = "cr_lines") {
        assert!(s.clone().remove(((0, 2)..(0, 2)).into()).is_ok());
        assert!(matches!(s.clone().remove(((0, 3)..(0, 3)).into()), Err(_)));
    }
    if cfg!(not(feature = "cr_lines")) {
        assert!(s.clone().remove(((0, 2)..(0, 2)).into()).is_err());
        assert!(matches!(s.clone().remove(((0, 3)..(0, 3)).into()), Err(_)));
    }
}

#[test]
fn test_remove_4() {
    let s = TextRope::new_text("1234\r\n", newline());
    assert_eq!(
        s.clone().remove(((0, 0)..(0, 0)).into()).expect("fine"),
        (String::from(""), (((0, 0)..(0, 0)).into(), 0..0))
    );
    assert_eq!(
        s.clone().remove(((3, 0)..(4, 0)).into()).expect("fine"),
        (String::from("4"), (((3, 0)..(4, 0)).into(), 3..4))
    );
    assert_eq!(
        s.clone().remove(((4, 0)..(0, 1)).into()).expect("fine"),
        (String::from("\r\n"), (((4, 0)..(0, 1)).into(), 4..6))
    );
    assert_eq!(
        s.clone().remove(((5, 0)..(0, 1)).into()).expect("fine"),
        (String::from(""), (((5, 0)..(0, 1)).into(), 6..6))
    );
    assert_eq!(
        s.clone().remove(((0, 1)..(0, 1)).into()).expect("fine"),
        (String::from(""), (((0, 1)..(0, 1)).into(), 6..6))
    );
    assert_eq!(
        s.clone().remove(((0, 2)..(0, 2)).into()).expect("fine"),
        (String::from(""), (((0, 2)..(0, 2)).into(), 6..6))
    );
    assert!(matches!(s.clone().remove(((0, 3)..(0, 3)).into()), Err(_)));
}

#[test]
fn test_len_lines() {
    let s = TextRope::new_text("", newline());
    assert_eq!(s.len_lines(), 1);
    let s = TextRope::new_text("\n", newline());
    assert_eq!(s.len_lines(), 2);
    let s = TextRope::new_text("\n\n", newline());
    assert_eq!(s.len_lines(), 3);

    let s = TextRope::new_text("abcde", newline());
    assert_eq!(s.len_lines(), 2);
    let s = TextRope::new_text("abcde\n", newline());
    assert_eq!(s.len_lines(), 2);
    if cfg!(feature = "cr_lines") {
        let s = TextRope::new_text("abcde\r", newline());
        assert_eq!(s.len_lines(), 2);
    }
    let s = TextRope::new_text("abcde\r\n", newline());
    assert_eq!(s.len_lines(), 2);

    let s = TextRope::new_text("abcde\nfghij", newline());
    assert_eq!(s.len_lines(), 3);
    let s = TextRope::new_text("abcde\nfghij\n", newline());
    assert_eq!(s.len_lines(), 3);

    let s = TextRope::new_text("abcde\nfghij\nklmno", newline());
    assert_eq!(s.len_lines(), 4);
    let s = TextRope::new_text("abcde\nfghij\nklmno\n", newline());
    assert_eq!(s.len_lines(), 4);
}

#[test]
fn test_end_positions() {
    // let s = TextRope::new_text("", newline());
    // assert_eq!(s.len_lines(), 1);
    // {
    //     let mut s = s.clone();
    //     s.insert_char((0, 1).into(), 'A').expect("fine");
    //     assert_eq!(s.string(), "\nA");
    // }
    // {
    //     let mut s = s.clone();
    //     assert!(s.insert_char((0, 2).into(), 'A').is_err());
    // }
    //
    // let s = TextRope::new_text("\n", newline());
    // assert_eq!(s.len_lines(), 2);
    // {
    //     let mut s = s.clone();
    //     s.insert_char((0, 2).into(), 'A').expect("fine");
    //     assert_eq!(s.string(), "\n\nA");
    // }
    // {
    //     let mut s = s.clone();
    //     assert!(s.insert_char((0, 3).into(), 'A').is_err());
    // }
    // let s = TextRope::new_text("\n\n", newline());
    // assert_eq!(s.len_lines(), 3);
    // {
    //     let mut s = s.clone();
    //     s.insert_char((0, 2).into(), 'A').expect("fine");
    //     assert_eq!(s.string(), "\n\nA");
    // }
    // {
    //     let mut s = s.clone();
    //     s.insert_char((0, 3).into(), 'A').expect("fine");
    //     assert_eq!(s.string(), "\n\n\nA");
    // }
    // {
    //     let mut s = s.clone();
    //     assert!(s.insert_char((0, 4).into(), 'A').is_err());
    // }
    //
    // let s = TextRope::new_text("abcde", newline());
    // assert_eq!(s.len_lines(), 2);
    // {
    //     let mut s = s.clone();
    //     s.insert_char((0, 1).into(), 'A').expect("fine");
    //     assert_eq!(s.string(), "abcde\nA");
    // }
    // {
    //     let mut s = s.clone();
    //     s.insert_char((0, 2).into(), 'A').expect("fine");
    //     assert_eq!(s.string(), "abcde\nA");
    // }
    // {
    //     let mut s = s.clone();
    //     assert!(s.insert_char((0, 3).into(), 'A').is_err());
    // }
    //
    // let s = TextRope::new_text("abcde\n", newline());
    // assert_eq!(s.len_lines(), 2);
    // {
    //     let mut s = s.clone();
    //     s.insert_char((0, 1).into(), 'A').expect("fine");
    //     assert_eq!(s.string(), "abcde\nA");
    // }
    // {
    //     let mut s = s.clone();
    //     s.insert_char((0, 2).into(), 'A').expect("fine");
    //     assert_eq!(s.string(), "abcde\n\nA");
    // }
    // {
    //     let mut s = s.clone();
    //     assert!(s.insert_char((0, 3).into(), 'A').is_err());
    // }

    if cfg!(feature = "cr_lines") {
        let s = TextRope::new_text("abcde\r", "\r");
        assert_eq!(s.len_lines(), 2);
        {
            let mut s = s.clone();
            s.insert_char((0, 1).into(), 'A').expect("fine");
            assert_eq!(s.string(), "abcde\rA");
        }
        {
            let mut s = s.clone();
            assert!(s.insert_char((0, 2).into(), 'A').is_ok());
            dbg!(s.string());
            assert_eq!(s.string(), "abcde\r\rA");
        }
        {
            let mut s = s.clone();
            assert!(s.insert_char((0, 2).into(), 'A').is_ok());
            assert_eq!(s.string(), "abcde\r\rA");
        }
        {
            let mut s = s.clone();
            assert!(s.insert_char((0, 3).into(), 'A').is_err());
        }
    }
    if cfg!(not(feature = "cr_lines")) {
        let s = TextRope::new_text("abcde\r", "\n");
        assert_eq!(s.len_lines(), 1);
        {
            let mut s = s.clone();
            s.insert_char((0, 1).into(), 'A').expect("fine");
            assert_eq!(s.string(), "abcde\r\nA");
        }
        {
            let mut s = s.clone();
            assert!(s.insert_char((0, 2).into(), 'A').is_err());
            assert_eq!(s.string(), "abcde\r");
        }
        {
            let mut s = s.clone();
            assert!(s.insert_char((0, 2).into(), 'A').is_err());
            assert_eq!(s.string(), "abcde\r");
        }
        {
            let mut s = s.clone();
            assert!(s.insert_char((0, 3).into(), 'A').is_err());
        }
    }

    let s = TextRope::new_text("abcde\r\n", newline());
    assert_eq!(s.len_lines(), 2);
    {
        let mut s = s.clone();
        s.insert_char((0, 1).into(), 'A').expect("fine");
        assert_eq!(s.string(), "abcde\r\nA");
    }
    {
        let mut s = s.clone();
        s.insert_char((0, 2).into(), 'A').expect("fine");
        assert_eq!(s.string(), "abcde\r\n\nA");
    }
    {
        let mut s = s.clone();
        assert!(s.insert_char((0, 3).into(), 'A').is_err());
    }

    let s = TextRope::new_text("abcde\nfghij", newline());
    assert_eq!(s.len_lines(), 3);
    {
        let mut s = s.clone();
        s.insert_char((0, 1).into(), 'A').expect("fine");
        assert_eq!(s.string(), "abcde\nAfghij");
    }
    {
        let mut s = s.clone();
        s.insert_char((0, 2).into(), 'A').expect("fine");
        assert_eq!(s.string(), "abcde\nfghij\nA");
    }
    {
        let mut s = s.clone();
        s.insert_char((0, 3).into(), 'A').expect("fine");
        assert_eq!(s.string(), "abcde\nfghij\nA");
    }
    {
        let mut s = s.clone();
        assert!(s.insert_char((0, 4).into(), 'A').is_err());
    }
    let s = TextRope::new_text("abcde\nfghij\n", newline());
    assert_eq!(s.len_lines(), 3);
    {
        let mut s = s.clone();
        s.insert_char((0, 1).into(), 'A').expect("fine");
        assert_eq!(s.string(), "abcde\nAfghij\n");
    }
    {
        let mut s = s.clone();
        s.insert_char((0, 2).into(), 'A').expect("fine");
        assert_eq!(s.string(), "abcde\nfghij\nA");
    }
    {
        let mut s = s.clone();
        s.insert_char((0, 3).into(), 'A').expect("fine");
        assert_eq!(s.string(), "abcde\nfghij\n\nA");
    }
    {
        let mut s = s.clone();
        assert!(s.insert_char((0, 4).into(), 'A').is_err());
    }

    let s = TextRope::new_text("abcde\nfghij\nklmno", newline());
    assert_eq!(s.len_lines(), 4);
    {
        let mut s = s.clone();
        s.insert_char((0, 1).into(), 'A').expect("fine");
        assert_eq!(s.string(), "abcde\nAfghij\nklmno");
    }
    {
        let mut s = s.clone();
        s.insert_char((0, 2).into(), 'A').expect("fine");
        assert_eq!(s.string(), "abcde\nfghij\nAklmno");
    }
    {
        let mut s = s.clone();
        s.insert_char((0, 3).into(), 'A').expect("fine");
        assert_eq!(s.string(), "abcde\nfghij\nklmno\nA");
    }
    {
        let mut s = s.clone();
        s.insert_char((0, 4).into(), 'A').expect("fine");
        assert_eq!(s.string(), "abcde\nfghij\nklmno\nA");
    }
    {
        let mut s = s.clone();
        assert!(s.insert_char((0, 5).into(), 'A').is_err());
    }
    let s = TextRope::new_text("abcde\nfghij\nklmno\n", newline());
    assert_eq!(s.len_lines(), 4);
    {
        let mut s = s.clone();
        s.insert_char((0, 1).into(), 'A').expect("fine");
        assert_eq!(s.string(), "abcde\nAfghij\nklmno\n");
    }
    {
        let mut s = s.clone();
        s.insert_char((0, 2).into(), 'A').expect("fine");
        assert_eq!(s.string(), "abcde\nfghij\nAklmno\n");
    }
    {
        let mut s = s.clone();
        s.insert_char((0, 3).into(), 'A').expect("fine");
        assert_eq!(s.string(), "abcde\nfghij\nklmno\nA");
    }
    {
        let mut s = s.clone();
        s.insert_char((0, 4).into(), 'A').expect("fine");
        assert_eq!(s.string(), "abcde\nfghij\nklmno\n\nA");
    }
    {
        let mut s = s.clone();
        assert!(s.insert_char((0, 5).into(), 'A').is_err());
    }
}
