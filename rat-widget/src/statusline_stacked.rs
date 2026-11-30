//! A status-line widget that can stack up indicators
//! on the left and right end.
//!
//! If you use the constants SLANT_TL_BR and SLANT_BL_TR as
//! separator you can do neo-vim a neovim style statusline.
//!
//! ```
//!
//! # use std::time::Duration;
//! use ratatui_core::buffer::Buffer;
//! # use ratatui_core::layout::Rect;
//! # use ratatui_core::style::{Color, Style, Stylize};
//! # use ratatui_core::text::Span;
//! # use ratatui_core::widgets::Widget;
//! use rat_widget::statusline_stacked::{StatusLineStacked, SLANT_BL_TR, SLANT_TL_BR};
//!
//! # let area = Rect::default();
//! # let mut buf = Buffer::default();
//! # let buf = &mut buf;
//!
//! let color_0 = Color::DarkGray;
//! let color_1 = Color::Green;
//! let color_3 = Color::Cyan;
//! let color_4 = Color::DarkGray;
//!
//! StatusLineStacked::new()
//!     .start(
//!         Span::from(" STATUS-0 ")
//!             .style(Style::new().fg(Color::Black).bg(color_0)),
//!         Span::from(SLANT_TL_BR).style(Style::new().fg(color_0).bg(color_1)),
//!     )
//!     .start(
//!         Span::from(" STATUS-1 ").style(Style::new().fg(Color::Black).bg(color_1)),
//!         Span::from(SLANT_TL_BR).style(Style::new().fg(color_1)),
//!     )
//!     .center_margin(1)
//!     .center("Some status message ...")
//!     .end(
//!         Span::from(format!("R[{:.0?} ", Duration::from_micros(25)))
//!             .style(Style::new().fg(Color::Black).bg(color_3)),
//!         Span::from(SLANT_BL_TR).style(Style::new().fg(color_3).bg(color_4)),
//!     )
//!     .end(
//!         "",
//!         Span::from(SLANT_BL_TR).style(Style::new().fg(color_4).bg(color_3)),
//!     )
//!     .end(
//!         Span::from(format!("E[{:.0?}", Duration::from_micros(17)))
//!             .style(Style::new().fg(Color::Black).bg(color_3)),
//!         Span::from(SLANT_BL_TR).style(Style::new().fg(color_3).bg(color_4)),
//!     )
//!     .end(
//!         "",
//!         Span::from(SLANT_BL_TR).style(Style::new().fg(color_4).bg(color_3)),
//!     )
//!     .end("", Span::from(SLANT_BL_TR).style(Style::new().fg(color_4)))
//!     .render(area, buf);
//!
//! ```
//!
use ratatui_core::buffer::Buffer;
use ratatui_core::layout::Rect;
use ratatui_core::style::Style;
use ratatui_core::text::Line;
use ratatui_core::widgets::Widget;
use std::marker::PhantomData;

/// Block cut at the diagonal.
pub const SLANT_TL_BR: &str = "\u{e0b8}";
/// Block cut at the diagonal.
pub const SLANT_BL_TR: &str = "\u{e0ba}";

/// Statusline with indicators on the left and right side.
#[derive(Debug, Default, Clone)]
pub struct StatusLineStacked<'a> {
    style: Style,

    start_spacing: u16,
    center_margin: u16,
    end_spacing: u16,

    start: Vec<Line<'a>>,
    center: Line<'a>,
    end: Vec<Line<'a>>,

    phantom: PhantomData<&'a ()>,
}

impl<'a> StatusLineStacked<'a> {
    pub fn new() -> Self {
        Self::default()
    }

    /// Baseline style.
    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }

    /// Spacing between status elements in the
    /// left/start group.
    pub fn start_spacing(mut self, spacing: u16) -> Self {
        self.start_spacing = spacing;
        self
    }

    /// Add to the start group of status flags.
    /// These stack from left to right in the order
    /// of adding.
    ///
    /// Gap filler is rendered *right* of the text.
    pub fn start(mut self, text: impl Into<Line<'a>>, gap: impl Into<Line<'a>>) -> Self {
        self.start.push(text.into());
        self.start.push(gap.into());
        self
    }

    /// Add to the start group of status flags.
    /// These stack from left to right in the order
    /// of adding.
    pub fn start_bare(mut self, text: impl Into<Line<'a>>) -> Self {
        self.start.push(text.into());
        self
    }

    /// Add a gap filler to the start group.
    pub fn start_gap(mut self, gap: impl Into<Line<'a>>) -> Self {
        self.start.push(gap.into());
        self
    }

    /// Margin around centered text rendered in x
    pub fn center_margin(mut self, margin: u16) -> Self {
        self.center_margin = margin;
        self
    }

    /// Centered text.
    ///
    /// Renders a single Line in the area left over between the
    /// start and end elements.
    pub fn center(mut self, text: impl Into<Line<'a>>) -> Self {
        self.center = text.into();
        self
    }

    /// Spacing between status elements in the
    /// right/end group.
    pub fn end_spacing(mut self, spacing: u16) -> Self {
        self.end_spacing = spacing;
        self
    }

    /// Add to the end group of status flags.
    /// These stack from right to left in the order
    /// of adding.
    ///
    /// Gap filler is rendered *left* of the text.
    pub fn end(mut self, text: impl Into<Line<'a>>, gap: impl Into<Line<'a>>) -> Self {
        self.end.push(gap.into());
        self.end.push(text.into());
        self
    }

    /// Add to the end group of status flags.
    /// These stack from right to left in the order
    /// of adding.
    pub fn end_bare(mut self, text: impl Into<Line<'a>>) -> Self {
        self.end.push(text.into());
        self
    }

    /// Add a gap filler to the end group.
    pub fn end_gap(mut self, gap: impl Into<Line<'a>>) -> Self {
        self.end.push(gap.into());
        self
    }
}

impl<'a> Widget for StatusLineStacked<'a> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let mut x_end = area.right();
        for item in self.end {
            let width = item.width() as u16;
            let x_start = x_end.saturating_sub(width);
            buf.set_style(Rect::new(x_start, area.y, width, 1), self.style);
            item.render(Rect::new(x_start, area.y, width, 1), buf);
            x_end = x_start;
        }

        let mut x_start = area.x;
        for item in self.start {
            let width = item.width() as u16;
            buf.set_style(Rect::new(x_start, area.y, width, 1), self.style);
            item.render(Rect::new(x_start, area.y, width, 1), buf);
            x_start += width;
        }

        // complete middle area
        buf.set_style(
            Rect::new(x_start, area.y, x_end.saturating_sub(x_start), 1),
            self.style,
        );
        let center_width = x_end
            .saturating_sub(x_start)
            .saturating_sub(self.center_margin * 2);
        self.center.render(
            Rect::new(x_start + self.center_margin, area.y, center_width, 1),
            buf,
        );
    }
}
