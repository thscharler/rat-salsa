//!
//! Line numbers widget. 2nd edition.
//!
//! Render line numbers in sync with a text area.
//!
//! __Note__
//!
//! Rendering is a bit convoluted, as the layout needs the TextAreaState
//! for its width, but cannot render before the TextArea as the TextAreaState
//! will still be outdated.
//!
//! ```
//! # use ratatui_core::buffer::Buffer;
//! # use ratatui_core::layout::Rect;
//! # use ratatui_core::symbols::border::EMPTY;
//! # use ratatui_core::widgets::{StatefulWidget};
//! # use ratatui_widgets::block::{Block};
//! # use ratatui_widgets::borders::{Borders};
//! use rat_text::line_number2::LineNumbers2;
//! # use rat_text::text_area::TextAreaState;
//! # use rat_text::text_area::TextArea;
//!
//! # struct State {textarea: TextAreaState}
//! # let mut state = State {textarea: Default::default()};
//! # let mut buf = Buffer::default();
//! # let buf = &mut buf;
//! # let area = Rect::default();
//!
//! let mut ln = LineNumbers2::new();
//!
//! let (ln_area, txt_area) = ln.layout(area, &state.textarea);
//! TextArea::new().render(txt_area, buf, &mut state.textarea);
//! ln.render(ln_area, buf, &mut state.textarea);
//!
//! ```

use crate::line_number::LineNumberStyle;
use crate::text_area::TextAreaState;
use crate::upos_type;
use crate::util::block_padding;
use format_num_pattern::NumberFormat;
use ratatui_core::buffer::Buffer;
use ratatui_core::layout::Rect;
use ratatui_core::style::Style;
use ratatui_core::widgets::{StatefulWidget, Widget};
use ratatui_widgets::block::{Block, BlockExt, Padding};
use std::cmp::min;

///
/// Render line-numbers in sync with a TextArea.
///
#[derive(Debug, Default, Clone)]
pub struct LineNumbers2<'a> {
    collapse: bool,
    relative: bool,
    style: Style,
    cursor_style: Option<Style>,
    block: Option<Block<'a>>,

    areas: Option<(Rect, Rect)>,
}

pub type LineNumbers2Style = LineNumberStyle;

impl<'a> LineNumbers2<'a> {
    pub fn new() -> Self {
        Self::default()
    }

    /// Collapse the LineNumbers to nothing.
    pub fn collapse(mut self, collapse: bool) -> Self {
        self.collapse = collapse;
        self
    }

    /// Numbering relative to cursor
    pub fn relative(mut self, relative: bool) -> Self {
        self.relative = relative;
        self
    }

    /// Extra margin as (left-margin, right-margin).
    /// Sets it as padding on the Block.
    pub fn margin(mut self, margin: (u16, u16)) -> Self {
        if let Some(block) = self.block {
            self.block = Some(block.padding(Padding::new(margin.0, margin.1, 0, 0)));
        } else {
            self.block = Some(Block::new().padding(Padding::new(margin.0, margin.1, 0, 0)));
        }
        self
    }

    /// Complete set of styles.
    pub fn styles(mut self, styles: LineNumbers2Style) -> Self {
        self.style = styles.style;
        if let Some(cursor_style) = styles.cursor {
            self.cursor_style = Some(cursor_style);
        }
        if let Some(block) = styles.block {
            self.block = Some(block);
        }
        if let Some(margin) = styles.margin {
            if let Some(block) = self.block {
                self.block = Some(block.padding(Padding::new(margin.0, margin.1, 0, 0)));
            } else {
                self.block = Some(Block::new().padding(Padding::new(margin.0, margin.1, 0, 0)));
            }
        }
        self.block = self.block.map(|v| v.style(self.style));
        self
    }

    /// Base style.
    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self.block = self.block.map(|v| v.style(style));
        self
    }

    /// Style for current line.
    pub fn cursor_style(mut self, style: Style) -> Self {
        self.cursor_style = Some(style);
        self
    }

    /// Block.
    pub fn block(mut self, block: Block<'a>) -> Self {
        self.block = Some(block.style(self.style));
        self
    }

    /// Creates a layout for the LineNumbers widget.
    /// Returns `Rect`'s for `(linenr, textarea)`.
    pub fn layout(&mut self, area: Rect, state: &TextAreaState) -> (Rect, Rect) {
        let (linenr, _inner, text) = self.layout_impl(area, state);
        (linenr, text)
    }

    /// Creates a layout for the LineNumbers widget.
    /// Returns Rects for `(linenr, linenr_inner, textarea)`.
    /// * linenr and textarea include any borders.
    fn layout_impl(&mut self, area: Rect, state: &TextAreaState) -> (Rect, Rect, Rect) {
        if self.collapse {
            return (
                Rect::new(area.x, area.y, 0, area.height),
                Rect::new(area.x, area.y, 0, area.height),
                area,
            );
        }

        let padding = block_padding(&self.block);
        let inner = self.block.inner_if_some(area);

        let start = if state.scroll_to_cursor.get() {
            state.cursor().y
        } else {
            state.offset().1 as upos_type
        };
        let end = if let Some(end) = state.relative_screen_to_pos((0, area.bottom() as i16)) {
            end.y
        } else {
            start + inner.height as upos_type
        };
        let log_end = if end == 0 { 1 } else { end.ilog10() as u16 + 1 };

        let line_nr_width = min(padding.left + log_end + padding.right, area.width);
        let nr_width = min(
            log_end,
            area.width.saturating_sub(padding.left + padding.right),
        );

        let line_nr_area = Rect::new(area.x, area.y, line_nr_width, area.height);
        let inner_area = Rect::new(
            area.x.saturating_add(padding.left),
            area.y.saturating_add(padding.top),
            nr_width,
            area.height
                .saturating_sub(padding.top)
                .saturating_sub(padding.bottom),
        );
        let text_area = Rect::new(
            area.x.saturating_add(line_nr_width),
            area.y,
            area.width.saturating_sub(line_nr_width),
            area.height,
        );

        self.areas = Some((line_nr_area, inner_area));

        (line_nr_area, inner_area, text_area)
    }
}

impl StatefulWidget for LineNumbers2<'_> {
    type State = TextAreaState;

    fn render(mut self, area: Rect, buf: &mut Buffer, state: &mut TextAreaState) {
        if self.areas.is_none() {
            self.layout_impl(area, state);
        }
        let Some((area, inner)) = self.areas else {
            unreachable!();
        };
        if area.is_empty() {
            return;
        }

        let format = {
            let mut f = "#".repeat(inner.width.saturating_sub(1) as usize);
            f.push('0');
            NumberFormat::new(f).expect("valid")
        };

        let cursor_style = if let Some(cursor_style) = self.cursor_style {
            cursor_style
        } else {
            self.style
        };

        if let Some(block) = self.block {
            block.render(area, buf);
        } else {
            buf.set_style(area, self.style);
        }

        let cursor = state.cursor();

        let mut tmp = String::new();
        let mut prev_nr = upos_type::MAX;

        for y in inner.top()..inner.bottom() {
            let nr;
            let rel_nr;
            let render_nr;
            let render_cursor;

            let rel_y = y - inner.y;
            if let Some(pos) = state.relative_screen_to_pos((0, rel_y as i16)) {
                nr = pos.y;
                if self.relative {
                    rel_nr = nr.abs_diff(cursor.y);
                } else {
                    rel_nr = nr;
                }
                render_nr = pos.y != prev_nr;
                render_cursor = pos.y == cursor.y;
            } else {
                nr = 0;
                rel_nr = 0;
                render_nr = false;
                render_cursor = false;
            }

            tmp.clear();
            if render_nr {
                _ = format.fmt_to(rel_nr, &mut tmp);
            }

            let style = if render_cursor {
                cursor_style
            } else {
                self.style
            };

            buf.set_stringn(inner.x, y, &tmp, inner.width as usize, style);

            prev_nr = nr;
        }
    }
}
