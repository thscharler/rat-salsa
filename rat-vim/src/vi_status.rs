//!
//! Widget for a VIM like status line.
//!

use crate::VI;
use crate::vim_data::Mode;
use rat_widget::statusline_stacked::{SLANT_BL_TR, StatusLineStacked};
use rat_widget::textarea::TextAreaState;
use ratatui_core::buffer::Buffer;
use ratatui_core::layout::Rect;
use ratatui_core::style::{Color, Style};
use ratatui_core::text::{Line, Span};
use ratatui_core::widgets::{StatefulWidget, Widget};
use std::marker::PhantomData;
use std::mem;

///
/// Render data from a VI struct.
///
#[derive(Debug, Default)]
pub struct VIStatus<'a> {
    style: Style,
    normal_style: Option<Style>,
    insert_style: Option<Style>,
    visual_style: Option<Style>,
    pos_style: Option<Style>,
    start: Vec<Line<'a>>,
    center: Line<'a>,
    end: Vec<Line<'a>>,
    _phantom: PhantomData<&'a ()>,
}

impl<'a> VIStatus<'a> {
    pub fn new() -> Self {
        Self {
            style: Default::default(),
            normal_style: Default::default(),
            insert_style: Default::default(),
            visual_style: Default::default(),
            pos_style: Default::default(),
            start: Default::default(),
            center: Default::default(),
            end: Default::default(),
            _phantom: Default::default(),
        }
    }

    /// Base style.
    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }

    /// Style for normal mode
    pub fn normal_style(mut self, style: Style) -> Self {
        self.normal_style = Some(style);
        self
    }

    /// Style for insert mode.
    pub fn insert_style(mut self, style: Style) -> Self {
        self.insert_style = Some(style);
        self
    }

    /// Style for visual mode.
    pub fn visual_style(mut self, style: Style) -> Self {
        self.visual_style = Some(style);
        self
    }

    /// Style for the text position.
    pub fn pos_style(mut self, style: Style) -> Self {
        self.pos_style = Some(style);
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
}

impl<'a> StatefulWidget for VIStatus<'a> {
    type State = (&'a mut TextAreaState, &'a mut VI);

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        let (state, vim) = state;

        let pos_style = self.pos_style.unwrap_or(self.style);
        let normal_style = self.normal_style.unwrap_or(Style::new().on_green());
        let insert_style = self.insert_style.unwrap_or(Style::new().on_blue());
        let visual_style = self.visual_style.unwrap_or(Style::new().on_yellow());

        let mut status = StatusLineStacked::new().style(self.style);

        for l in self.start {
            status = status.start(l);
        }
        status = status.center(self.center);
        for l in self.end {
            status = status.end(l);
        }

        let mut cmd_idx = None;
        if !vim.cmd_str.is_empty() && vim.cmd_str.starts_with(":") {
            status = status.start(Span::from(&vim.cmd_str).style(self.style));
            cmd_idx = Some(status.start_idx());
            status = status.end(" ");
        } else if !vim.cmd_str.is_empty() && !vim.cmd_str.starts_with(":") {
            status = status.end(Span::from(&vim.cmd_str).style(self.style));
            cmd_idx = Some(status.end_idx());
            status = status.end(" ");
        }
        if vim.cmd_str == "/" {
            status = status.end(Span::from(" -/-".to_string()));
        } else if !vim.finds.list.is_empty() {
            let idx = vim.finds.idx.unwrap_or(0) + 1;
            status = status
                .end(Span::from(format!(" {}/{}", idx, vim.finds.list.len())).style(self.style));
        }
        if !vim.matches.list.is_empty() {
            let idx = vim.matches.idx.unwrap_or(0) + 1;
            status = status
                .end(Span::from(format!("{}/{}", idx, vim.matches.list.len())).style(self.style));
        }
        status = status.end(" ").end(
            Span::from(SLANT_BL_TR).style(
                Style::new()
                    .fg(pos_style.bg.unwrap_or(Color::White))
                    .bg(self.style.bg.unwrap_or(Color::Black)),
            ),
        );
        status = status.end(
            Span::from(format!(
                " {}:{} ",
                state.cursor().x + 1,
                state.cursor().y + 1
            ))
            .style(pos_style),
        );

        match vim.mode {
            Mode::Normal => {
                status = status
                    .end(
                        Span::from(SLANT_BL_TR).style(
                            Style::new()
                                .fg(normal_style.bg.unwrap_or(Color::Reset))
                                .bg(self.style.bg.unwrap_or(Color::Reset)),
                        ),
                    )
                    .end(Span::from(" Normal ").style(normal_style));
            }
            Mode::Insert => {
                status = status
                    .end(
                        Span::from(SLANT_BL_TR).style(
                            Style::new()
                                .fg(insert_style.bg.unwrap_or(Color::Reset))
                                .bg(self.style.bg.unwrap_or(Color::Reset)),
                        ),
                    )
                    .end(Span::from(" Insert ").style(insert_style));
            }
            Mode::Visual => {
                status = status
                    .end(
                        Span::from(SLANT_BL_TR).style(
                            Style::new()
                                .fg(visual_style.bg.unwrap_or(Color::Reset))
                                .bg(self.style.bg.unwrap_or(Color::Reset)),
                        ),
                    )
                    .end(Span::from(" Visual ").style(visual_style));
            }
        }

        if let Some(cmd_idx) = cmd_idx {
            let cmd_area = status.layout(area)[cmd_idx];
            vim.scr_cursor = Some((cmd_area.right(), cmd_area.y));
        } else {
            vim.scr_cursor = None;
        }

        status.render(area, buf);
    }
}

pub fn revert_style(mut style: Style) -> Style {
    if style.fg.is_some() || style.bg.is_some() {
        mem::swap(&mut style.fg, &mut style.bg);
        style
    } else {
        style.black().on_white()
    }
}
