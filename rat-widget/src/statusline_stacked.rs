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
//!
//!
//! StatusLineStacked::new()
//!     .start(Span::from(" STATUS-0 ").style(Style::new().fg(Color::Black).bg(color_0)))
//!     .start(Span::from(SLANT_TL_BR).style(Style::new().fg(color_0).bg(color_1)))
//!     .start(Span::from(" STATUS-1 ").style(Style::new().fg(Color::Black).bg(color_1)))
//!     .start(Span::from(SLANT_TL_BR).style(Style::new().fg(color_1)))
//!     .center_margin(1)
//!     .center("Some status message ...")
//!     .end(Span::from(SLANT_BL_TR).style(Style::new().fg(color_4)))
//!     .end(Span::from(SLANT_BL_TR).style(Style::new().fg(color_4).bg(color_3)))
//!     .end(Span::from(SLANT_BL_TR).style(Style::new().fg(color_3).bg(color_4)))
//!     .end(Span::from(format!("E[{:.0?}", Duration::from_micros(17))).style(Style::new().fg(Color::Black).bg(color_3)))
//!     .end(Span::from(SLANT_BL_TR).style(Style::new().fg(color_4).bg(color_3)))
//!     .end(Span::from(SLANT_BL_TR).style(Style::new().fg(color_3).bg(color_4)))
//!     .end(Span::from(format!("R[{:.0?} ", Duration::from_micros(25))).style(Style::new().fg(Color::Black).bg(color_3)))
//!     .render(area, buf);
//! ```
//!
use ratatui_core::buffer::Buffer;
use ratatui_core::layout::{Constraint, Layout, Margin, Rect};
use ratatui_core::style::Style;
use ratatui_core::text::Line;
use ratatui_core::widgets::Widget;
use std::marker::PhantomData;
use std::rc::Rc;

/// Block cut at the diagonal.
pub const SLANT_TL_BR: &str = "\u{e0b8}";
/// Block cut at the diagonal.
pub const SLANT_BL_TR: &str = "\u{e0ba}";

/// Statusline with indicators on the left and right side.
#[derive(Debug, Default, Clone)]
pub struct StatusLineStacked<'a> {
    style: Style,

    margin: u16,
    center_margin: u16,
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

    /// Margin left and right
    pub fn margin(mut self, margin: u16) -> Self {
        self.margin = margin;
        self
    }

    /// Add to the start group of status flags.
    /// These stack from left to right in the order
    /// of addition.
    pub fn start(mut self, text: impl Into<Line<'a>>) -> Self {
        self.start.push(text.into());
        self
    }

    /// Get the layout-index for the last start flag.
    ///
    /// __Panic__
    ///
    /// Panics if there is no start item.
    pub fn start_idx(&mut self) -> usize {
        self.start.len() - 1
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

    /// Add to the end group of status flags.
    /// These also stack from **left to right** in the order
    /// of adding.
    pub fn end(mut self, text: impl Into<Line<'a>>) -> Self {
        self.end.push(text.into());
        self
    }

    /// Get the layout-index for the last end flag.
    ///
    /// __Panic__
    ///
    /// Panics if there is no start item.
    pub fn end_idx(&mut self) -> usize {
        self.start.len() + 1 + (self.end.len() - 1)
    }

    /// Get the layout for all the status-line items.
    pub fn layout(&self, area: Rect) -> Rc<[Rect]> {
        let mut constraints = Vec::new();
        for item in self.start.iter() {
            constraints.push(Constraint::Length(item.width() as u16))
        }
        constraints.push(Constraint::Fill(1));
        for item in self.end.iter() {
            constraints.push(Constraint::Length(item.width() as u16))
        }

        Layout::horizontal(constraints)
            .margin(self.margin)
            .split(area)
    }
}

impl<'a> Widget for StatusLineStacked<'a> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let layout = self.layout(area);

        buf.set_style(area, self.style);

        let mut idx = 0;
        for item in self.start.iter() {
            item.render(layout[idx], buf);
            idx += 1;
        }
        let center_area = layout[idx].inner(Margin::new(self.center_margin, 0));
        self.center.render(center_area, buf);
        idx += 1;
        for item in self.end.iter() {
            item.render(layout[idx], buf);
            idx += 1;
        }
    }
}
