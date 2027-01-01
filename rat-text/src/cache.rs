use crate::text_area::TextWrap;
use crate::{TextPosition, TextRange, upos_type};
#[cfg(not(debug_assertions))]
use rustc_hash::FxBuildHasher;
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
#[cfg(not(debug_assertions))]
use std::collections::HashMap;
use std::fmt::Debug;
use std::ops::Range;
use std::rc::Rc;

#[cfg(not(debug_assertions))]
type Map<K, V> = HashMap<K, V, FxBuildHasher>;
#[cfg(debug_assertions)]
type Map<K, V> = BTreeMap<K, V>;

/// Glyph cache.
#[derive(Debug, Default, Clone)]
pub struct Cache {
    /// Cache validity: wrapping mode
    pub(crate) text_wrap: Cell<TextWrap>,
    /// Cache validity: left shift
    pub(crate) shift_left: Cell<upos_type>,
    /// Cache validity: rendered text-width.
    pub(crate) screen_width: Cell<upos_type>,
    /// Cache validity: rendered text-height.
    pub(crate) screen_height: Cell<upos_type>,
    /// Cache validity: show ctrl-chars (changes width!)
    pub(crate) screen_ctrl: Cell<bool>,

    /// len lines
    pub(crate) len_lines: Cell<Option<upos_type>>,
    /// line-width the same
    pub(crate) line_width: Rc<RefCell<Map<upos_type, LineWidthCache>>>,
    /// position to bytes, for glyphs2()
    pub(crate) pos_to_bytes: Rc<RefCell<Map<TextPosition, Range<usize>>>>,
    /// byte to position.
    pub(crate) byte_to_pos: Rc<RefCell<Map<usize, TextPosition>>>,
    /// start-byte to position.
    /// range to bytes, for glyphs2()
    pub(crate) range_to_bytes: Rc<RefCell<Map<TextRange, Range<usize>>>>,
    /// byte to range
    pub(crate) bytes_to_range: Rc<RefCell<Map<(usize, usize), TextRange>>>,

    /// Marks the byte-positions of each line-start.
    /// Used when text-wrap is ShiftText.
    pub(crate) line_start: Rc<RefCell<Map<upos_type, LineOffsetCache>>>,

    /// Has the specific line been fully wrapped from column 0 to width?
    /// If yes, contains the line-break caused by `\n`.
    pub(crate) skip_lines: Rc<RefCell<Map<upos_type, SkipLineCache>>>,

    /// All known line-breaks for wrapped text.
    /// Has the text-position of the glyph which is marked as 'line-break'.
    /// That means the line-break occurs *after* this position.
    pub(crate) line_break: Rc<RefCell<BTreeMap<TextPosition, LineBreakCache>>>,

    /// screen-coords and text-coords for every glyph.
    pub(crate) screen: Rc<RefCell<ScreenCache>>,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct ScreenCache {
    pub(crate) start: TextPosition,
    pub(crate) end: TextPosition,
    pub(crate) screen: Vec<(ScreenPos, TextPosition)>,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct ScreenPos {
    pub y: u16,
    pub x: u16,
}

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct LineOffsetCache {
    // start column of the row
    pub pos_x: upos_type,
    // start screen column of the row
    pub screen_pos_x: upos_type,
    // byte pos of the line start offset
    pub byte_pos: usize,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct LineBreakCache {
    // start of new line.
    pub start_pos: TextPosition,
    // byte pos of the break
    pub byte_pos: usize,
    // synthetic
    pub synthetic: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct SkipLineCache {
    // byte pos of the break
    pub byte_pos: usize,
}

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct LineWidthCache {
    // line-width
    pub width: upos_type,
    // start byte pos of the line
    pub byte_pos: usize,
}

impl Cache {
    pub(crate) fn clear(&self) {
        self.len_lines.set(None);
        self.line_width.borrow_mut().clear();
        self.pos_to_bytes.borrow_mut().clear();
        self.byte_to_pos.borrow_mut().clear();
        self.range_to_bytes.borrow_mut().clear();
        self.bytes_to_range.borrow_mut().clear();
        self.shift_left.set(0);
        self.screen_width.set(0);
        self.screen_height.set(0);
        self.screen_ctrl.set(false);
        self.line_start.borrow_mut().clear();
        self.skip_lines.borrow_mut().clear();
        self.line_break.borrow_mut().clear();
    }

    /// Estimated size of the cache.
    ///
    /// __perma-unstable__
    ///
    /// Only for debugging purposes.
    pub fn cache_size(&self) -> Vec<(&'static str, usize, usize)> {
        let mut map = Vec::new();
        let mut size = 0usize;
        size += size_of::<Option<upos_type>>();
        size += self.line_width.borrow().len() * size_of::<(upos_type, LineWidthCache)>();
        size += self.pos_to_bytes.borrow().len() * size_of::<(TextPosition, Range<usize>)>();
        size += self.byte_to_pos.borrow().len() * size_of::<(usize, TextPosition)>();
        size += self.range_to_bytes.borrow().len() * size_of::<(TextRange, Range<usize>)>();
        size += self.bytes_to_range.borrow().len() * size_of::<((usize, usize), TextRange)>();
        size += self.line_start.borrow().len() * size_of::<(upos_type, LineOffsetCache)>();
        size += self.skip_lines.borrow().len() * size_of::<(upos_type, SkipLineCache)>();
        size += self.line_break.borrow().len() * size_of::<(upos_type, LineBreakCache)>();
        map.push(("total", 0, size));

        map.push(("len_lines", 0, size_of::<Option<upos_type>>()));
        map.push((
            "line_width",
            self.line_width.borrow().len(),
            self.line_width.borrow().len() * size_of::<(upos_type, LineWidthCache)>(),
        ));
        map.push((
            "pos_to_bytes",
            self.pos_to_bytes.borrow().len(),
            self.pos_to_bytes.borrow().len() * size_of::<(TextPosition, Range<usize>)>(),
        ));
        map.push((
            "byte_to_pos",
            self.byte_to_pos.borrow().len(),
            self.byte_to_pos.borrow().len() * size_of::<(usize, TextPosition)>(),
        ));
        map.push((
            "range_to_bytes",
            self.range_to_bytes.borrow().len(),
            self.range_to_bytes.borrow().len() * size_of::<(TextRange, Range<usize>)>(),
        ));
        map.push((
            "bytes_to_range",
            self.bytes_to_range.borrow().len(),
            self.bytes_to_range.borrow().len() * size_of::<((usize, usize), TextRange)>(),
        ));
        map.push((
            "line_start",
            self.line_start.borrow().len(),
            self.line_start.borrow().len() * size_of::<(upos_type, LineOffsetCache)>(),
        ));
        map.push((
            "skip_lines",
            self.skip_lines.borrow().len(),
            self.skip_lines.borrow().len() * size_of::<(upos_type, SkipLineCache)>(),
        ));
        map.push((
            "line_break",
            self.line_break.borrow().len(),
            self.line_break.borrow().len() * size_of::<(upos_type, LineBreakCache)>(),
        ));
        map
    }

    /// Clear out parts of the cache that correspond to
    /// text-changes after the given byte-position.
    #[inline]
    pub(crate) fn validate_byte_pos(&self, byte_pos: Option<usize>) {
        let Some(byte_pos) = byte_pos else {
            return;
        };

        self.len_lines.set(None);

        self.line_width
            .borrow_mut()
            .retain(|_, cache| cache.byte_pos < byte_pos);

        self.line_start
            .borrow_mut()
            .retain(|_, cache| cache.byte_pos < byte_pos);

        self.pos_to_bytes
            .borrow_mut()
            .retain(|_, cache| cache.end < byte_pos);
        self.byte_to_pos
            .borrow_mut()
            .retain(|test_pos, _| *test_pos < byte_pos);

        self.range_to_bytes
            .borrow_mut()
            .retain(|_, cache| cache.end < byte_pos);

        self.bytes_to_range
            .borrow_mut()
            .retain(|test, _| test.1 < byte_pos);

        self.line_break.borrow_mut().retain(|pos, cache| {
            if cache.byte_pos < byte_pos {
                true
            } else {
                // skip-line marker is affected too.
                self.skip_lines.borrow_mut().remove(&pos.y);
                false
            }
        });
    }

    /// Remove stuff from the cache, that doesn't match the parameters.
    pub(crate) fn validate(
        &self,
        text_wrap: TextWrap,
        shift_left: upos_type,
        screen_width: upos_type,
        screen_height: upos_type,
        screen_ctrl: bool,
        byte_pos: Option<usize>,
    ) {
        if text_wrap != self.text_wrap.get() {
            self.skip_lines.borrow_mut().clear();
            self.line_break.borrow_mut().clear();
            self.line_start.borrow_mut().clear();
        }

        match text_wrap {
            TextWrap::Shift => {
                if self.shift_left.get() != shift_left {
                    self.line_start.borrow_mut().clear();
                }
            }
            TextWrap::Hard | TextWrap::Word(_) => {
                self.line_start.borrow_mut().clear();
                if self.screen_width.get() != screen_width
                    || self.screen_height.get() != screen_height
                    || self.screen_ctrl.get() != screen_ctrl
                {
                    self.line_break.borrow_mut().clear();
                    self.skip_lines.borrow_mut().clear();
                }
            }
        }

        self.validate_byte_pos(byte_pos);

        self.text_wrap.set(text_wrap);
        self.shift_left.set(shift_left);
        self.screen_width.set(screen_width);
        self.screen_height.set(screen_height);
        self.screen_ctrl.set(screen_ctrl);
    }
}
