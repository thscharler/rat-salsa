use crate::_private::Sealed;
use crate::grapheme::{RopeGraphemes, StrGraphemes};
use crate::text_store::{Cursor, TextStore};
use crate::{TextError, TextPosition, TextRange, upos_type};
use ropey::{Rope, RopeSlice};
use std::borrow::Cow;
use std::cell::Cell;
use std::cmp::min;
use std::ops::Range;

/// Text store with a rope.
#[derive(Debug, Clone)]
pub struct TextRope {
    text: Rope,
    // newline
    newline: String,
    // minimum byte position changed since last reset.
    min_changed: Cell<Option<usize>>,
}

impl Default for TextRope {
    #[inline]
    fn default() -> Self {
        #[cfg(windows)]
        const LINE_ENDING: &str = "\r\n";

        #[cfg(not(windows))]
        const LINE_ENDING: &str = "\n";

        Self {
            text: Default::default(),
            newline: LINE_ENDING.to_string(),
            min_changed: Default::default(),
        }
    }
}

impl TextRope {
    /// New empty.
    #[inline]
    pub fn new(newline: &str) -> Self {
        Self {
            text: Default::default(),
            newline: newline.to_string(),
            min_changed: Default::default(),
        }
    }

    /// New from string.
    #[inline]
    pub fn new_text(t: &str, newline: &str) -> Self {
        Self {
            text: Rope::from_str(t),
            newline: newline.into(),
            min_changed: Default::default(),
        }
    }

    /// New from rope.
    #[inline]
    pub fn new_rope(r: Rope, newline: &str) -> Self {
        Self {
            text: r,
            newline: newline.into(),
            min_changed: Default::default(),
        }
    }

    /// Borrow the rope
    #[inline]
    pub fn rope(&self) -> &Rope {
        &self.text
    }
}

impl TextRope {
    fn invalidate_cache(&self, byte_pos: usize) {
        self.min_changed.update(|v| match v {
            None => Some(byte_pos),
            Some(w) => Some(min(byte_pos, w)),
        });
    }

    #[inline]
    fn validate_row(&self, pos_y: upos_type) -> Result<upos_type, TextError> {
        let len = self.len_lines();
        if pos_y > len {
            Err(TextError::LineIndexOutOfBounds(pos_y, len))
        } else {
            Ok(pos_y)
        }
    }

    #[inline]
    fn validate_pos(&self, pos: TextPosition) -> Result<(usize, usize), TextError> {
        let len = self.len_lines();
        if pos.y > len {
            Err(TextError::LineIndexOutOfBounds(pos.y, len))
        } else if pos.x > 0 && pos.y == len {
            Err(TextError::ColumnIndexOutOfBounds(pos.x, 0))
        } else if pos.x > 0 && pos.y == len - 1 && !self.has_final_newline() {
            Err(TextError::ColumnIndexOutOfBounds(pos.x, 0))
        } else if pos.x == 0 && (pos.y == len || pos.y == len - 1) {
            let pos_byte = self.byte_range_at(pos)?;
            let char_pos = self
                .text
                .try_byte_to_char(pos_byte.start)
                .expect("valid-pos");
            Ok((char_pos, pos_byte.start))
        } else {
            let pos_byte = self.byte_range_at(pos)?;
            let char_pos = self
                .text
                .try_byte_to_char(pos_byte.start)
                .expect("valid-pos");
            Ok((char_pos, pos_byte.start))
        }
    }

    #[inline]
    fn has_final_newline(&self) -> bool {
        if cfg!(feature = "unicode_lines") {
            let len = self.text.len_bytes();
            if len >= 3 {
                match (
                    self.text.get_byte(len - 3).expect("valid_pos"),
                    self.text.get_byte(len - 2).expect("valid_pos"),
                    self.text.get_byte(len - 1).expect("valid_pos"),
                ) {
                    (_, _, b'\n')
                    | (_, _, b'\r')
                    | (_, _, 0x0c)
                    | (_, _, 0x0b)
                    | (_, 0xC2, 0x85)
                    | (0xE2, 0x80, 0xA8)
                    | (0xE2, 0x80, 0xA9) => true,
                    _ => false,
                }
            } else if len >= 2 {
                match (
                    self.text.get_byte(len - 2).expect("valid_pos"),
                    self.text.get_byte(len - 1).expect("valid_pos"),
                ) {
                    (_, b'\n') | (_, b'\r') | (_, 0x0c) | (_, 0x0b) | (0xC2, 0x85) => true,
                    _ => false,
                }
            } else if len >= 1 {
                match self.text.get_byte(len - 1).expect("valid_pos") {
                    b'\n' | b'\r' | 0x0c | 0x0b => true,
                    _ => false,
                }
            } else {
                false
            }
        } else if cfg!(feature = "cr_lines") {
            let len = self.text.len_bytes();
            if len >= 1 {
                match self.text.get_byte(len - 1).expect("valid_pos") {
                    b'\n' | b'\r' => true,
                    _ => false,
                }
            } else {
                false
            }
        } else {
            let len = self.text.len_bytes();
            if len >= 1 {
                match self.text.get_byte(len - 1).expect("valid_pos") {
                    b'\n' => true,
                    _ => false,
                }
            } else {
                false
            }
        }
    }
}

impl Sealed for TextRope {}

impl TextStore for TextRope {
    type GraphemeIter<'a> = RopeGraphemes<'a>;

    /// Can store multi-line content?
    ///
    /// If this returns false it is an error to call any function with
    /// a row other than `0`.
    #[inline]
    fn is_multi_line(&self) -> bool {
        true
    }

    /// Line ending.
    #[inline]
    fn set_newline(&mut self, newline: &str) {
        self.newline = newline.into();
    }

    /// Minimum byte position that has been changed
    /// since the last call of min_changed().
    ///
    /// Used to invalidate caches.
    #[inline]
    fn cache_validity(&self) -> Option<usize> {
        self.min_changed.take()
    }

    /// Content as string.
    #[inline]
    fn string(&self) -> String {
        self.text.to_string()
    }

    /// Set content.
    #[inline]
    fn set_string(&mut self, t: &str) {
        self.invalidate_cache(0);
        self.text = Rope::from_str(t);
    }

    /// Grapheme position to byte position.
    /// This is the (start,end) position of the single grapheme after pos.
    ///
    /// * pos must be a valid position: row <= len_lines, col <= line_width of the row.
    fn byte_range_at(&self, pos: TextPosition) -> Result<Range<usize>, TextError> {
        let it_line = self.line_graphemes(pos.y)?;

        let mut col = 0;
        let mut byte_end = it_line.text_offset();
        for grapheme in it_line {
            if col == pos.x {
                return Ok(grapheme.text_bytes());
            }
            col += 1;
            byte_end = grapheme.text_bytes().end;
        }
        // one past the end is ok.
        if col == pos.x {
            Ok(byte_end..byte_end)
        } else {
            Err(TextError::ColumnIndexOutOfBounds(pos.x, col))
        }
    }

    /// Grapheme range to byte range.
    ///
    /// * range must be a valid range. row <= len_lines, col <= line_width of the row.
    fn byte_range(&self, range: TextRange) -> Result<Range<usize>, TextError> {
        if !range.is_valid() {
            return Err(TextError::TextRangeInvalid(range));
        }

        if range.start.y == range.end.y {
            let it_line = self.line_graphemes(range.start.y)?;

            let mut range_start = None;
            let mut range_end = None;
            let mut col = 0;
            let mut byte_end = it_line.text_offset();
            for grapheme in it_line {
                if col == range.start.x {
                    range_start = Some(grapheme.text_bytes().start);
                }
                if col == range.end.x {
                    range_end = Some(grapheme.text_bytes().start);
                }
                if range_start.is_some() && range_end.is_some() {
                    break;
                }
                col += 1;
                byte_end = grapheme.text_bytes().end;
            }
            // one past the end is ok.
            if col == range.start.x {
                range_start = Some(byte_end);
            }
            if col == range.end.x {
                range_end = Some(byte_end);
            }

            let Some(range_start) = range_start else {
                return Err(TextError::ColumnIndexOutOfBounds(range.start.x, col));
            };
            let Some(range_end) = range_end else {
                return Err(TextError::ColumnIndexOutOfBounds(range.end.x, col));
            };

            Ok(range_start..range_end)
        } else {
            let range_start = self.byte_range_at(range.start)?;
            let range_end = self.byte_range_at(range.end)?;

            Ok(range_start.start..range_end.start)
        }
    }

    /// Byte position to grapheme position.
    /// Returns the position that contains the given byte index.
    ///
    /// * byte must <= byte-len.
    fn byte_to_pos(&self, byte_pos: usize) -> Result<TextPosition, TextError> {
        let Ok(row) = self.text.try_byte_to_line(byte_pos) else {
            return Err(TextError::ByteIndexOutOfBounds(
                byte_pos,
                self.text.len_bytes(),
            ));
        };
        let row = row as upos_type;

        let mut col = 0;
        let it_line = self.line_graphemes(row)?;
        for grapheme in it_line {
            if byte_pos < grapheme.text_bytes().end {
                break;
            }
            col += 1;
        }

        Ok(TextPosition::new(col, row))
    }

    /// Byte range to grapheme range.
    ///
    /// * byte must <= byte-len.
    fn bytes_to_range(&self, bytes: Range<usize>) -> Result<TextRange, TextError> {
        if bytes.start > bytes.end {
            return Err(TextError::ByteRangeInvalid(bytes.start, bytes.end));
        }

        let Ok(start_row) = self.text.try_byte_to_line(bytes.start) else {
            return Err(TextError::ByteIndexOutOfBounds(
                bytes.start,
                self.text.len_bytes(),
            ));
        };
        let start_row = start_row as upos_type;
        let Ok(end_row) = self.text.try_byte_to_line(bytes.end) else {
            return Err(TextError::ByteIndexOutOfBounds(
                bytes.end,
                self.text.len_bytes(),
            ));
        };
        let end_row = end_row as upos_type;

        if start_row == end_row {
            let mut col = 0;
            let mut start = None;
            let mut end = None;
            let it_line = self.line_graphemes(start_row)?;
            for grapheme in it_line {
                if bytes.start < grapheme.text_bytes().end {
                    if start.is_none() {
                        start = Some(col);
                    }
                }
                if bytes.end < grapheme.text_bytes().end {
                    if end.is_none() {
                        end = Some(col);
                    }
                }
                if start.is_some() && end.is_some() {
                    break;
                }
                col += 1;
            }
            if bytes.start == self.text.len_bytes() {
                start = Some(col);
            }
            if bytes.end == self.text.len_bytes() {
                end = Some(col);
            }

            let Some(start) = start else {
                return Err(TextError::ByteIndexOutOfBounds(
                    bytes.start,
                    self.text.len_bytes(),
                ));
            };
            let Some(end) = end else {
                return Err(TextError::ByteIndexOutOfBounds(
                    bytes.end,
                    self.text.len_bytes(),
                ));
            };

            Ok(TextRange::new((start, start_row), (end, end_row)))
        } else {
            let start = self.byte_to_pos(bytes.start)?;
            let end = self.byte_to_pos(bytes.end)?;

            Ok(TextRange::new(start, end))
        }
    }

    /// A range of the text as `Cow<str>`.
    ///
    /// * range must be a valid range. row <= len_lines, col <= line_width of the row.
    /// * pos must be inside of range.
    fn str_slice(&self, range: TextRange) -> Result<Cow<'_, str>, TextError> {
        let range = self.byte_range(range)?;
        let v = self.text.byte_slice(range);
        match v.as_str() {
            Some(v) => Ok(Cow::Borrowed(v)),
            None => Ok(Cow::Owned(v.to_string())),
        }
    }

    /// A range of the text as `Cow<str>`.
    ///
    /// The byte-range must be a valid range.
    fn str_slice_byte(&self, range: Range<usize>) -> Result<Cow<'_, str>, TextError> {
        let Some(v) = self.text.get_byte_slice(range.clone()) else {
            return Err(TextError::ByteRangeOutOfBounds(
                Some(range.start),
                Some(range.end),
                self.text.len_bytes(),
            ));
        };
        match v.as_str() {
            Some(v) => Ok(Cow::Borrowed(v)),
            None => Ok(Cow::Owned(v.to_string())),
        }
    }

    /// Return a cursor over the graphemes of the range, start at the given position.
    ///
    /// * range must be a valid byte-range.
    /// * pos must be inside of range.
    fn graphemes_byte(
        &self,
        range: Range<usize>,
        pos: usize,
    ) -> Result<Self::GraphemeIter<'_>, TextError> {
        if range.start > range.end {
            return Err(TextError::ByteRangeInvalid(range.start, range.end));
        }

        if !range.contains(&pos) && range.end != pos {
            return Err(TextError::ByteIndexOutOfBounds(pos, range.end));
        }

        let Some(s) = self.text.get_byte_slice(range.clone()) else {
            return Err(TextError::ByteRangeInvalid(range.start, range.end));
        };

        let test_pos = self.text.char_to_byte(self.text.byte_to_char(pos));
        if pos != test_pos {
            return Err(TextError::ByteIndexNotCharBoundary(pos));
        }

        let r = RopeGraphemes::new_offset(range.start, s, pos - range.start)?;

        Ok(r)
    }

    /// Line as str.
    ///
    /// * row must be <= len_lines
    fn line_at(&self, row: upos_type) -> Result<Cow<'_, str>, TextError> {
        let len = self.len_lines() as upos_type;
        if row < len {
            if row < self.text.len_lines() as upos_type {
                let v = self.text.get_line(row as usize).expect("valid_row");
                match v.as_str() {
                    Some(v) => Ok(Cow::Borrowed(v)),
                    None => Ok(Cow::Owned(v.to_string())),
                }
            } else {
                Ok(Cow::Borrowed(""))
            }
        } else {
            Err(TextError::LineIndexOutOfBounds(row, len))
        }
    }

    /// Iterate over text-lines, starting at line-offset.
    ///
    /// * row must be <= len_lines
    fn lines_at(&self, row: upos_type) -> Result<impl Iterator<Item = Cow<'_, str>>, TextError> {
        let len = self.len_lines() as upos_type;
        if row < len {
            let it = self.text.get_lines_at(row as usize).expect("valid_row");
            Ok(it.map(|v| match v.as_str() {
                Some(v) => Cow::Borrowed(v),
                None => Cow::Owned(v.to_string()),
            }))
        } else {
            Err(TextError::LineIndexOutOfBounds(row, len))
        }
    }

    /// Return a line as an iterator over the graphemes.
    /// This contains the '\n' at the end.
    ///
    /// * row must be <= len_lines
    fn line_graphemes(&self, row: upos_type) -> Result<Self::GraphemeIter<'_>, TextError> {
        let row = self.validate_row(row)?;
        if row < self.text.len_lines() as upos_type {
            let line_byte = self.text.try_line_to_byte(row as usize)?;
            let line = self.text.get_line(row as usize).expect("valid_row");
            Ok(RopeGraphemes::new(line_byte, line))
        } else if row <= self.len_lines() {
            let line_byte = self.text.len_bytes();
            let line = RopeSlice::from("");
            Ok(RopeGraphemes::new(line_byte, line))
        } else {
            Err(TextError::LineIndexOutOfBounds(row, self.len_lines()))
        }
    }

    /// Line width as grapheme count.
    /// Excludes the terminating '\n'.
    ///
    /// * row must be <= len_lines
    fn line_width(&self, row: upos_type) -> Result<upos_type, TextError> {
        let row = self.validate_row(row)?;

        if row < self.text.len_lines() as upos_type {
            let r = self.text.get_line(row as usize).expect("valid_row");
            let len = RopeGraphemes::new(0, r)
                .filter(|g| !g.is_line_break())
                .count() as upos_type;
            Ok(len)
        } else {
            Ok(0)
        }
    }

    #[inline]
    fn len_bytes(&self) -> usize {
        self.text.len_bytes()
    }

    #[inline]
    fn len_lines(&self) -> upos_type {
        let l = self.text.len_lines();
        let t = if self.has_final_newline() || self.text.len_bytes() == 0 {
            0
        } else {
            1
        };
        (l + t) as upos_type
    }

    /// Insert a char at the given position.
    ///
    /// * range must be a valid range. row <= len_lines, col <= line_width of the row.
    fn insert_char(
        &mut self,
        pos: TextPosition,
        ch: char,
    ) -> Result<(TextRange, bool, Range<usize>), TextError> {
        let (start_char_pos, start_byte_pos) = self.validate_pos(pos)?;

        let mut byte_pos = start_byte_pos;
        let mut char_pos = start_char_pos;

        // auto insert a newline
        let len = self.len_lines();
        if pos.x == 0 && (pos.y == len || pos.y == len - 1) {
            let normal = self.byte_to_pos(byte_pos).expect("valid-byte");
            if pos != normal {
                self.text
                    .try_insert(char_pos, &self.newline)
                    .expect("valid_chars");

                byte_pos += self.newline.len();
                char_pos = self.text.try_byte_to_char(byte_pos).expect("valid_bytes");
            }
        }

        self.invalidate_cache(start_byte_pos);

        let prev_ch = if char_pos > 0 {
            self.text.get_char(char_pos - 1)
        } else {
            None
        };
        let next_ch = self.text.get_char(char_pos);

        let mut zwj = false;
        let insert_range = if ch == '\n' {
            self.text
                .try_insert_char(char_pos, ch)
                .expect("valid_chars");

            if let Some(prev_ch) = prev_ch {
                if prev_ch == '\r' {
                    if cfg!(feature = "cr_lines") || cfg!(feature = "unicode_lines") {
                        TextRange::new(pos, pos)
                    } else {
                        TextRange::new(pos, (0, pos.y + 1))
                    }
                } else {
                    TextRange::new(pos, (0, pos.y + 1))
                }
            } else {
                TextRange::new(pos, (0, pos.y + 1))
            }
        } else if ch == '\r' {
            self.text
                .try_insert_char(char_pos, ch)
                .expect("valid_chars");

            if let Some(next_ch) = next_ch {
                if next_ch == '\n' {
                    TextRange::new(pos, pos)
                } else {
                    if cfg!(feature = "cr_lines") || cfg!(feature = "unicode_lines") {
                        TextRange::new(pos, (0, pos.y + 1))
                    } else {
                        TextRange::new(pos, (pos.x + 1, pos.y))
                    }
                }
            } else {
                if cfg!(feature = "cr_lines") || cfg!(feature = "unicode_lines") {
                    TextRange::new(pos, (0, pos.y + 1))
                } else {
                    TextRange::new(pos, (pos.x + 1, pos.y))
                }
            }
        } else if cfg!(feature = "unicode_lines")
            && (ch == '\u{000C}'
                || ch == '\u{000B}'
                || ch == '\u{0085}'
                || ch == '\u{2028}'
                || ch == '\u{2029}')
        {
            self.text
                .try_insert_char(char_pos, ch)
                .expect("valid_chars");

            TextRange::new(pos, (0, pos.y + 1))
        } else {
            // no easy way to know if the insert text combines with a surrounding char.
            // the difference of the grapheme len seems safe though.
            // and one line is a sensible boundary.
            let old_len = self.line_width(pos.y).expect("valid_line");
            self.text
                .try_insert_char(char_pos, ch)
                .expect("valid_chars");
            let new_len = self.line_width(pos.y).expect("valid_line");

            if new_len >= old_len {
                TextRange::new(pos, (pos.x + (new_len - old_len), pos.y))
            } else {
                // with ZWJ we get even **less** than we had before.
                // textrange is bounded at 0, so we return an extra zwj bool.
                zwj = true;
                TextRange::new(pos, (pos.x, pos.y))
            }
        };

        Ok((insert_range, zwj, start_byte_pos..byte_pos + ch.len_utf8()))
    }

    /// Insert a text str at the given position.
    ///
    /// * range must be a valid range. row <= len_lines, col <= line_width of the row.
    fn insert_str(
        &mut self,
        pos: TextPosition,
        txt: &str,
    ) -> Result<(TextRange, bool, Range<usize>), TextError> {
        let (start_char_pos, start_byte_pos) = self.validate_pos(pos)?;

        let mut byte_pos = start_byte_pos;
        let mut char_pos = start_char_pos;

        if txt.is_empty() {
            return Ok((
                TextRange::new(pos, pos),
                false,
                start_byte_pos..start_byte_pos,
            ));
        }

        // auto insert a newline
        let len = self.len_lines();
        if pos.x == 0 && (pos.y == len || pos.y == len - 1) {
            let normal = self.byte_to_pos(byte_pos).expect("valid-byte");
            if pos != normal {
                self.text
                    .try_insert(char_pos, &self.newline)
                    .expect("valid_chars");

                byte_pos += self.newline.len();
                char_pos = self.text.try_byte_to_char(byte_pos).expect("valid_bytes");
            }
        }

        self.invalidate_cache(start_byte_pos);

        let mut line_count = 0;
        let mut last_linebreak_idx = 0;
        for c in StrGraphemes::new(0, txt) {
            let test = if cfg!(feature = "unicode_lines") {
                c == "\r"
                    || c == "\n"
                    || c == "\r\n"
                    || c == "\u{000C}"
                    || c == "\u{000B}"
                    || c == "\u{0085}"
                    || c == "\u{2028}"
                    || c == "\u{2029}"
            } else if cfg!(feature = "cr_lines") {
                c == "\r" || c == "\n" || c == "\r\n"
            } else {
                c == "\n" || c == "\r\n"
            };

            if test {
                line_count += 1;
                last_linebreak_idx = c.text_bytes().end;
            }
        }

        let mut zwj = false;
        let insert_range = if line_count > 0 {
            // text before the last line-break is not problematic.
            self.text
                .try_insert(char_pos, &txt[..last_linebreak_idx])
                .expect("valid_pos");
            let pos_char = self
                .text
                .try_byte_to_char(byte_pos + last_linebreak_idx)
                .expect("valid_bytes");

            let line_start_pos = self.byte_to_pos(byte_pos + last_linebreak_idx)?;

            // no easy way to know if the insert text combines with a surrounding char.
            // the difference of the grapheme len seems safe though.
            let old_len = self.line_width(line_start_pos.y).expect("valid_line");
            self.text
                .try_insert(pos_char, &txt[last_linebreak_idx..])
                .expect("valid_pos");
            let new_len = self.line_width(line_start_pos.y).expect("valid_line");

            if new_len >= old_len {
                TextRange::new(pos, (new_len - old_len, line_start_pos.y))
            } else {
                // with ZWJ we get even **less** than we had before.
                // textrange is bounded at 0, so we return an extra zwj bool.
                zwj = true;
                TextRange::new(pos, (0, line_start_pos.y))
            }
        } else {
            // no easy way to know if the insert text combines with a surrounding char.
            // the difference of the grapheme len seems safe though.
            let old_len = self.line_width(pos.y).expect("valid_line");
            self.text.try_insert(char_pos, txt).expect("valid_pos");
            let new_len = self.line_width(pos.y).expect("valid_line");

            if new_len >= old_len {
                TextRange::new(pos, (pos.x + (new_len - old_len), pos.y))
            } else {
                // with ZWJ we get even **less** than we had before.
                // textrange is bounded at 0, so we return an extra zwj bool.
                zwj = true;
                TextRange::new(pos, (pos.x, pos.y))
            }
        };

        Ok((insert_range, zwj, start_byte_pos..byte_pos + txt.len()))
    }

    /// Remove the given text range.
    ///
    /// * range must be a valid range. row <= len_lines, col <= line_width of the row.
    fn remove(
        &mut self,
        range: TextRange,
    ) -> Result<(String, (TextRange, Range<usize>)), TextError> {
        if !range.is_valid() {
            return Err(TextError::TextRangeInvalid(range));
        }

        let (start_char_pos, start_byte_pos) = self.validate_pos(range.start)?;
        let (end_char_pos, end_byte_pos) = self.validate_pos(range.end)?;

        self.invalidate_cache(start_byte_pos);

        let old_text = self
            .text
            .get_byte_slice(start_byte_pos..end_byte_pos)
            .expect("valid_bytes");
        let old_text = old_text.to_string();

        self.text
            .try_remove(start_char_pos..end_char_pos)
            .expect("valid_pos");

        Ok((old_text, (range, start_byte_pos..end_byte_pos)))
    }

    /// Insert a string at the given byte index.
    /// Call this only for undo.
    ///
    /// byte_pos must be <= len bytes.
    fn insert_b(&mut self, byte_pos: usize, t: &str) -> Result<(), TextError> {
        let pos_char = self.text.try_byte_to_char(byte_pos)?;

        self.invalidate_cache(byte_pos);
        self.text.try_insert(pos_char, t).expect("valid_pos");
        Ok(())
    }

    /// Remove the given byte-range.
    /// Call this only for undo.
    ///
    /// byte_pos must be <= len bytes.
    fn remove_b(&mut self, range: Range<usize>) -> Result<(), TextError> {
        if range.start > range.end {
            return Err(TextError::ByteRangeInvalid(range.start, range.end));
        }

        let start_char = self.text.try_byte_to_char(range.start)?;
        let end_char = self.text.try_byte_to_char(range.end)?;

        self.invalidate_cache(range.start);
        self.text
            .try_remove(start_char..end_char)
            .expect("valid_range");
        Ok(())
    }
}

impl From<ropey::Error> for TextError {
    fn from(err: ropey::Error) -> Self {
        use ropey::Error;
        match err {
            Error::ByteIndexOutOfBounds(i, l) => TextError::ByteIndexOutOfBounds(i, l),
            Error::CharIndexOutOfBounds(i, l) => TextError::CharIndexOutOfBounds(i, l),
            Error::LineIndexOutOfBounds(i, l) => {
                TextError::LineIndexOutOfBounds(i as upos_type, l as upos_type)
            }
            Error::Utf16IndexOutOfBounds(_, _) => {
                unreachable!("{:?}", err)
            }
            Error::ByteIndexNotCharBoundary(i) => TextError::ByteIndexNotCharBoundary(i),
            Error::ByteRangeNotCharBoundary(s, e) => TextError::ByteRangeNotCharBoundary(s, e),
            Error::ByteRangeInvalid(s, e) => TextError::ByteRangeInvalid(s, e),
            Error::CharRangeInvalid(s, e) => TextError::CharRangeInvalid(s, e),
            Error::ByteRangeOutOfBounds(s, e, l) => TextError::ByteRangeOutOfBounds(s, e, l),
            Error::CharRangeOutOfBounds(s, e, l) => TextError::CharRangeOutOfBounds(s, e, l),
            _ => {
                unreachable!("{:?}", err)
            }
        }
    }
}

#[cfg(test)]
mod test {
    use super::TextRope;

    fn newline() -> &'static str {
        "\n"
    }

    #[test]
    fn test_final_newline() {
        let s = TextRope::new_text("", newline());
        assert!(!s.has_final_newline());

        let s = TextRope::new_text("abcd", newline());
        assert!(!s.has_final_newline());

        let s = TextRope::new_text("abcd\n", newline());
        assert!(s.has_final_newline());
        if cfg!(feature = "cr_lines") {
            let s = TextRope::new_text("abcd\r", newline());
            assert!(s.has_final_newline());
        }
        if cfg!(not(feature = "cr_lines")) {
            let s = TextRope::new_text("abcd\r", newline());
            assert!(!s.has_final_newline());
        }
        let s = TextRope::new_text("abcd\r\n", newline());
        assert!(s.has_final_newline());
    }
}
