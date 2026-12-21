//!
//! Render a span as a hyperlink.
//!
//! __experimental__
//!

use ratatui_core::buffer::{Buffer, CellDiffOption};
use ratatui_core::layout::{Position, Rect};
use ratatui_core::style::{Style, Styled};
use ratatui_core::widgets::Widget;
use std::marker::PhantomData;
use std::num::NonZeroU16;
use unicode_segmentation::UnicodeSegmentation;

/// Renders a hyperlink.
///
/// Split hyperlinks are currently not supported.
///
/// Text and link are both cleaned of control chars before rendering.
#[derive(Debug, Default, Clone)]
pub struct Hyperlink<'a> {
    text: String,
    link: String,
    style: Option<Style>,
    _phantom: PhantomData<&'a ()>,
}

impl<'a> Hyperlink<'a> {
    pub fn new(text: impl Into<String>, link: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            link: link.into(),
            style: Default::default(),
            _phantom: Default::default(),
        }
    }

    /// Text to display.
    ///
    /// The text will be stripped of control characters before displaying.
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }

    /// Hyperlink.
    ///
    /// The text will be stripped of control characters before displaying.
    pub fn link(mut self, link: impl Into<String>) -> Self {
        self.link = link.into();
        self
    }

    /// Style
    pub fn style<S: Into<Style>>(mut self, style: S) -> Self {
        self.style = Some(style.into());
        self
    }

    /// Width
    pub fn width(&self) -> usize {
        unicode_display_width::width(&self.text) as usize
    }
}

impl Styled for Hyperlink<'_> {
    type Item = Self;

    fn style(&self) -> Style {
        self.style.unwrap_or_default()
    }

    fn set_style<S: Into<Style>>(self, style: S) -> Self::Item {
        self.style(style)
    }
}

impl<'a> Widget for Hyperlink<'a> {
    #[allow(clippy::manual_range_contains)]
    fn render(self, area: Rect, buf: &mut Buffer)
    where
        Self: Sized,
    {
        let area = area.intersection(buf.area);
        if area.is_empty() {
            return;
        }

        // Control breakout: Strip C0 (\x00–\x1F), DEL, and C1 (\x80–\x9F)
        let Rect { mut x, .. } = area;
        let mut text = String::new();
        for grapheme in self.text.graphemes(true) {
            if let Some(c) = grapheme.chars().next() {
                if c <= '\u{1f}' || c == '\u{7f}' || c >= '\u{80}' && c <= '\u{9f}' {
                    continue;
                }
            }

            let symbol_width = unicode_display_width::width(grapheme) as u16;

            let next_x = x.saturating_add(symbol_width);
            if next_x > area.right() {
                break;
            }

            text.push_str(grapheme);

            x = next_x;
        }

        // Control breakout: Strip C0 (\x00–\x1F), DEL, and C1 (\x80–\x9F)
        let mut link = String::new();
        for c in self.link.chars() {
            if c <= '\u{1f}' || c == '\u{7f}' || c >= '\u{80}' && c <= '\u{9f}' {
                continue;
            }
            link.push(c);
        }

        if let Some(cell) = buf.cell_mut(Position::new(area.x, area.y)) {
            if let Some(style) = self.style {
                cell.set_style(style);
            }
            cell.set_symbol(
                format!("\u{1B}]8;;{}\u{1B}\\{}\u{1B}]8;;\u{1B}\\", link, text).as_str(),
            );
            cell.set_diff_option(CellDiffOption::ForcedWidth(
                NonZeroU16::new(1).expect("fine"),
            ));
        }

        let Rect { mut x, y, .. } = area;
        for grapheme in text.graphemes(true) {
            let symbol_width = unicode_display_width::width(grapheme) as u16;
            let next_x = x.saturating_add(symbol_width);
            if next_x > area.right() {
                break;
            }

            if x == area.x {
                // don't skip the first cell
            } else {
                for x_hidden in x..next_x {
                    buf[(x_hidden, y)].set_diff_option(CellDiffOption::Skip);
                }
            }

            x = next_x;
        }
    }
}
