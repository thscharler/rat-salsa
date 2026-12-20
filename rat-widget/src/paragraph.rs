//!
//! Extensions for ratatui Paragraph.
//!

use crate::_private::NonExhaustive;
use crate::text::HasScreenCursor;
use crate::util::revert_style;
use rat_event::{HandleEvent, MouseOnly, Outcome, Regular, ct_event, event_flow};
use rat_focus::{FocusBuilder, FocusFlag, HasFocus};
use rat_reloc::{RelocatableState, relocate_area};
use rat_scrolled::event::ScrollOutcome;
use rat_scrolled::{Scroll, ScrollArea, ScrollAreaState, ScrollState, ScrollStyle};
use ratatui_core::buffer::Buffer;
use ratatui_core::layout::{Alignment, Position, Rect};
use ratatui_core::style::Style;
use ratatui_core::text::Text;
use ratatui_core::widgets::{StatefulWidget, Widget};
use ratatui_crossterm::crossterm::event::Event;
use ratatui_widgets::block::Block;
use ratatui_widgets::paragraph::Wrap;
use std::cell::RefCell;
use std::cmp::min;
use std::mem;
use std::ops::DerefMut;

/// List widget.
///
/// Fully compatible with ratatui Paragraph.
/// Add Scroll and event-handling.
#[derive(Debug, Clone, Default)]
pub struct Paragraph<'a> {
    style: Style,
    block: Option<Block<'a>>,
    vscroll: Option<Scroll<'a>>,
    hscroll: Option<Scroll<'a>>,

    hide_focus: bool,
    focus_style: Option<Style>,

    wrap: Option<Wrap>,
    para: RefCell<ratatui_widgets::paragraph::Paragraph<'a>>,
}

#[derive(Debug, Clone)]
pub struct ParagraphStyle {
    pub style: Style,
    pub block: Option<Block<'static>>,
    pub border_style: Option<Style>,
    pub title_style: Option<Style>,
    pub scroll: Option<ScrollStyle>,

    pub hide_focus: Option<bool>,
    pub focus: Option<Style>,

    pub non_exhaustive: NonExhaustive,
}

/// State & event handling.
#[derive(Debug)]
pub struct ParagraphState {
    /// Full area of the widget.
    /// __readonly__. renewed for each render.
    pub area: Rect,
    /// Inner area of the widget.
    /// __readonly__. renewed for each render.
    pub inner: Rect,

    /// Text lines
    pub lines: usize,

    /// Vertical scroll.
    /// __read+write__
    pub vscroll: ScrollState,
    /// Horizontal scroll.
    /// __read+write__
    pub hscroll: ScrollState,

    /// Focus.
    /// __read+write__
    pub focus: FocusFlag,

    pub non_exhaustive: NonExhaustive,
}

impl Default for ParagraphStyle {
    fn default() -> Self {
        Self {
            style: Default::default(),
            block: Default::default(),
            border_style: Default::default(),
            title_style: Default::default(),
            scroll: Default::default(),
            hide_focus: Default::default(),
            focus: Default::default(),
            non_exhaustive: NonExhaustive,
        }
    }
}

impl<'a> Paragraph<'a> {
    pub fn new<T>(text: T) -> Self
    where
        T: Into<Text<'a>>,
    {
        Self {
            para: RefCell::new(ratatui_widgets::paragraph::Paragraph::new(text)),
            ..Default::default()
        }
    }

    /// Hide focus markings
    pub fn hide_focus(mut self, show: bool) -> Self {
        self.hide_focus = show;
        self
    }

    /// Text
    pub fn text(mut self, text: impl Into<Text<'a>>) -> Self {
        let mut para = ratatui_widgets::paragraph::Paragraph::new(text);
        if let Some(wrap) = self.wrap {
            para = para.wrap(wrap);
        }
        self.para = RefCell::new(para);
        self
    }

    /// Block.
    pub fn block(mut self, block: Block<'a>) -> Self {
        self.block = Some(block);
        self.block = self.block.map(|v| v.style(self.style));
        self
    }

    /// Set both hscroll and vscroll.
    pub fn scroll(mut self, scroll: Scroll<'a>) -> Self {
        self.hscroll = Some(scroll.clone().override_horizontal());
        self.vscroll = Some(scroll.override_vertical());
        self
    }

    /// Set horizontal scroll.
    pub fn hscroll(mut self, scroll: Scroll<'a>) -> Self {
        self.hscroll = Some(scroll.override_horizontal());
        self
    }

    /// Set vertical scroll.
    pub fn vscroll(mut self, scroll: Scroll<'a>) -> Self {
        self.vscroll = Some(scroll.override_vertical());
        self
    }

    /// Styles.
    pub fn styles(mut self, styles: ParagraphStyle) -> Self {
        self.style = styles.style;
        if styles.block.is_some() {
            self.block = styles.block;
        }
        if let Some(hide_focus) = styles.hide_focus {
            self.hide_focus = hide_focus;
        }
        if let Some(border_style) = styles.border_style {
            self.block = self.block.map(|v| v.border_style(border_style));
        }
        if let Some(title_style) = styles.title_style {
            self.block = self.block.map(|v| v.title_style(title_style));
        }
        self.block = self.block.map(|v| v.style(self.style));
        if let Some(styles) = styles.scroll {
            self.hscroll = self.hscroll.map(|v| v.styles(styles.clone()));
            self.vscroll = self.vscroll.map(|v| v.styles(styles));
        }

        if styles.focus.is_some() {
            self.focus_style = styles.focus;
        }

        self
    }

    /// Base style.
    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self.block = self.block.map(|v| v.style(self.style));
        self
    }

    /// Base style.
    pub fn focus_style(mut self, style: Style) -> Self {
        self.focus_style = Some(style);
        self
    }

    /// Word wrap.
    pub fn wrap(mut self, wrap: Wrap) -> Self {
        self.wrap = Some(wrap);

        let mut para = mem::take(self.para.borrow_mut().deref_mut());
        para = para.wrap(wrap);
        self.para = RefCell::new(para);

        self
    }

    /// Text alignment.
    pub fn alignment(mut self, alignment: Alignment) -> Self {
        let mut para = mem::take(self.para.borrow_mut().deref_mut());
        para = para.alignment(alignment);
        self.para = RefCell::new(para);

        self
    }

    /// Text alignment.
    pub fn left_aligned(self) -> Self {
        self.alignment(Alignment::Left)
    }

    /// Text alignment.
    pub fn centered(self) -> Self {
        self.alignment(Alignment::Center)
    }

    /// Text alignment.
    pub fn right_aligned(self) -> Self {
        self.alignment(Alignment::Right)
    }

    /// Line width when not wrapped.
    pub fn line_width(&self) -> usize {
        self.para.borrow().line_width()
    }

    /// Line height for the supposed width.
    pub fn line_height(&self, width: u16) -> usize {
        let sa = ScrollArea::new()
            .block(self.block.as_ref())
            .h_scroll(self.hscroll.as_ref())
            .v_scroll(self.vscroll.as_ref());
        let padding = sa.padding();

        self.para
            .borrow()
            .line_count(width.saturating_sub(padding.left + padding.right))
    }
}

impl<'a> StatefulWidget for &Paragraph<'a> {
    type State = ParagraphState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        render_paragraph(self, area, buf, state);
    }
}

impl StatefulWidget for Paragraph<'_> {
    type State = ParagraphState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        render_paragraph(&self, area, buf, state);
    }
}

fn render_paragraph(
    widget: &Paragraph<'_>,
    area: Rect,
    buf: &mut Buffer,
    state: &mut ParagraphState,
) {
    state.area = area;

    // take paragraph
    let mut para = mem::take(widget.para.borrow_mut().deref_mut());

    let style = widget.style;
    let focus_style = if let Some(focus_style) = widget.focus_style {
        style.patch(focus_style)
    } else {
        revert_style(widget.style)
    };

    // update scroll
    let sa = ScrollArea::new()
        .block(widget.block.as_ref())
        .h_scroll(widget.hscroll.as_ref())
        .v_scroll(widget.vscroll.as_ref())
        .style(style);

    let mut v_state = ScrollState::new();
    v_state.max_offset = 1;
    let mut h_state = ScrollState::new();
    h_state.max_offset = 1;
    let inner = sa.inner(area, Some(&h_state), Some(&v_state));

    let x_max_offset = if !widget.wrap.is_some() {
        para.line_width().saturating_sub(inner.width as usize)
    } else {
        0
    };
    state.hscroll.set_max_offset(x_max_offset);
    state.hscroll.set_page_len(inner.width as usize);
    state.lines = para.line_count(inner.width);
    state
        .vscroll
        .set_max_offset(state.lines.saturating_sub(inner.height as usize));
    state.vscroll.set_page_len(inner.height as usize);

    // now the width is fixed and the actual height can be calculated.
    state.inner = sa.inner(area, Some(&state.hscroll), Some(&state.vscroll));

    let x_max_offset = if !widget.wrap.is_some() {
        para.line_width().saturating_sub(state.inner.width as usize)
    } else {
        0
    };
    state.hscroll.set_max_offset(x_max_offset);
    state.hscroll.set_page_len(state.inner.width as usize);
    state.lines = para.line_count(state.inner.width);
    state
        .vscroll
        .set_max_offset(state.lines.saturating_sub(state.inner.height as usize));
    state.vscroll.set_page_len(state.inner.height as usize);

    sa.render(
        area,
        buf,
        &mut ScrollAreaState::new()
            .h_scroll(&mut state.hscroll)
            .v_scroll(&mut state.vscroll),
    );

    para = para.scroll((state.vscroll.offset() as u16, state.hscroll.offset() as u16));
    (&para).render(state.inner, buf);

    if !widget.hide_focus && state.is_focused() {
        let mut tag = None;
        for x in state.inner.left()..state.inner.right() {
            if let Some(cell) = buf.cell_mut(Position::new(x, state.inner.y)) {
                if tag.is_none() {
                    if cell.symbol() != " " {
                        tag = Some(true);
                    }
                } else {
                    if cell.symbol() == " " {
                        tag = Some(false);
                    }
                }
                if tag == Some(true) || (x - state.inner.x < 3) {
                    cell.set_style(focus_style);
                }
            }
        }

        let y = min(
            state.inner.y as usize + state.vscroll.page_len() * 6 / 10,
            (state.inner.y as usize + state.vscroll.max_offset)
                .saturating_sub(state.vscroll.offset),
        );

        if y as u16 >= state.inner.y {
            buf.set_style(
                Rect::new(state.inner.x, y as u16, 1, 1).intersection(state.inner),
                focus_style,
            );
        }
    }

    *widget.para.borrow_mut().deref_mut() = para;
}

impl HasFocus for ParagraphState {
    fn build(&self, builder: &mut FocusBuilder) {
        builder.leaf_widget(self);
    }

    fn focus(&self) -> FocusFlag {
        self.focus.clone()
    }

    fn area(&self) -> Rect {
        self.area
    }
}

impl HasScreenCursor for ParagraphState {
    fn screen_cursor(&self) -> Option<(u16, u16)> {
        None
    }
}

impl RelocatableState for ParagraphState {
    fn relocate(&mut self, offset: (i16, i16), clip: Rect) {
        self.area = relocate_area(self.area, offset, clip);
        self.inner = relocate_area(self.inner, offset, clip);
        self.hscroll.relocate(offset, clip);
        self.vscroll.relocate(offset, clip);
    }
}

impl Clone for ParagraphState {
    fn clone(&self) -> Self {
        Self {
            area: self.area,
            inner: self.inner,
            lines: self.lines,
            vscroll: self.vscroll.clone(),
            hscroll: self.hscroll.clone(),
            focus: self.focus.new_instance(),
            non_exhaustive: NonExhaustive,
        }
    }
}

impl Default for ParagraphState {
    fn default() -> Self {
        Self {
            area: Default::default(),
            inner: Default::default(),
            focus: Default::default(),
            vscroll: Default::default(),
            hscroll: Default::default(),
            non_exhaustive: NonExhaustive,
            lines: 0,
        }
    }
}

impl ParagraphState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn named(name: &str) -> Self {
        let mut z = Self::default();
        z.focus = z.focus.with_name(name);
        z
    }

    /// Current offset.
    pub fn line_offset(&self) -> usize {
        self.vscroll.offset()
    }

    /// Set limited offset.
    pub fn set_line_offset(&mut self, offset: usize) -> bool {
        self.vscroll.set_offset(offset)
    }

    /// Current offset.
    pub fn col_offset(&self) -> usize {
        self.hscroll.offset()
    }

    /// Set limited offset.
    pub fn set_col_offset(&mut self, offset: usize) -> bool {
        self.hscroll.set_offset(offset)
    }

    /// Scroll left by n.
    pub fn scroll_left(&mut self, n: usize) -> bool {
        self.hscroll.scroll_left(n)
    }

    /// Scroll right by n.
    pub fn scroll_right(&mut self, n: usize) -> bool {
        self.hscroll.scroll_right(n)
    }

    /// Scroll up by n.
    pub fn scroll_up(&mut self, n: usize) -> bool {
        self.vscroll.scroll_up(n)
    }

    /// Scroll down by n.
    pub fn scroll_down(&mut self, n: usize) -> bool {
        self.vscroll.scroll_down(n)
    }
}

impl HandleEvent<Event, Regular, Outcome> for ParagraphState {
    fn handle(&mut self, event: &Event, _qualifier: Regular) -> Outcome {
        event_flow!(
            return if self.is_focused() {
                match event {
                    ct_event!(keycode press Up) => {
                        if self.scroll_up(1) {
                            Outcome::Changed
                        } else {
                            Outcome::Unchanged
                        }
                    }
                    ct_event!(keycode press Down) => {
                        if self.scroll_down(1) {
                            Outcome::Changed
                        } else {
                            Outcome::Unchanged
                        }
                    }
                    ct_event!(keycode press PageUp) => {
                        if self.scroll_up(self.vscroll.page_len() * 6 / 10) {
                            Outcome::Changed
                        } else {
                            Outcome::Unchanged
                        }
                    }
                    ct_event!(keycode press PageDown) => {
                        if self.scroll_down(self.vscroll.page_len() * 6 / 10) {
                            Outcome::Changed
                        } else {
                            Outcome::Unchanged
                        }
                    }
                    ct_event!(keycode press Home) => {
                        if self.set_line_offset(0) {
                            Outcome::Changed
                        } else {
                            Outcome::Unchanged
                        }
                    }
                    ct_event!(keycode press End) => {
                        if self.set_line_offset(self.vscroll.max_offset()) {
                            Outcome::Changed
                        } else {
                            Outcome::Unchanged
                        }
                    }

                    ct_event!(keycode press Left) => {
                        if self.scroll_left(1) {
                            Outcome::Changed
                        } else {
                            Outcome::Unchanged
                        }
                    }
                    ct_event!(keycode press Right) => {
                        if self.scroll_right(1) {
                            Outcome::Changed
                        } else {
                            Outcome::Unchanged
                        }
                    }
                    ct_event!(keycode press ALT-PageUp) => {
                        if self.scroll_left(self.hscroll.page_len() * 6 / 10) {
                            Outcome::Changed
                        } else {
                            Outcome::Unchanged
                        }
                    }
                    ct_event!(keycode press ALT-PageDown) => {
                        if self.scroll_right(self.hscroll.page_len() * 6 / 10) {
                            Outcome::Changed
                        } else {
                            Outcome::Unchanged
                        }
                    }
                    ct_event!(keycode press ALT-Home) => {
                        if self.set_col_offset(0) {
                            Outcome::Changed
                        } else {
                            Outcome::Unchanged
                        }
                    }
                    ct_event!(keycode press ALT-End) => {
                        if self.set_col_offset(self.hscroll.max_offset()) {
                            Outcome::Changed
                        } else {
                            Outcome::Unchanged
                        }
                    }

                    _ => Outcome::Continue,
                }
            } else {
                Outcome::Continue
            }
        );

        self.handle(event, MouseOnly)
    }
}

impl HandleEvent<Event, MouseOnly, Outcome> for ParagraphState {
    fn handle(&mut self, event: &Event, _keymap: MouseOnly) -> Outcome {
        if self.is_obscured() {
            return Outcome::Continue;
        }

        let mut sas = ScrollAreaState::new()
            .area(self.inner)
            .h_scroll(&mut self.hscroll)
            .v_scroll(&mut self.vscroll)
            .focus(&self.focus);
        match sas.handle(event, MouseOnly) {
            ScrollOutcome::Up(v) => {
                if self.scroll_up(v) {
                    Outcome::Changed
                } else {
                    Outcome::Continue
                }
            }
            ScrollOutcome::Down(v) => {
                if self.scroll_down(v) {
                    Outcome::Changed
                } else {
                    Outcome::Continue
                }
            }
            ScrollOutcome::Left(v) => {
                if self.scroll_left(v) {
                    Outcome::Changed
                } else {
                    Outcome::Continue
                }
            }
            ScrollOutcome::Right(v) => {
                if self.scroll_right(v) {
                    Outcome::Changed
                } else {
                    Outcome::Continue
                }
            }
            ScrollOutcome::VPos(v) => {
                if self.set_line_offset(v) {
                    Outcome::Changed
                } else {
                    Outcome::Unchanged
                }
            }
            ScrollOutcome::HPos(v) => {
                if self.set_col_offset(v) {
                    Outcome::Changed
                } else {
                    Outcome::Unchanged
                }
            }
            r => r.into(),
        }
    }
}

/// Handle events for the popup.
/// Call before other handlers to deal with intersections
/// with other widgets.
pub fn handle_events(state: &mut ParagraphState, focus: bool, event: &Event) -> Outcome {
    state.focus.set(focus);
    HandleEvent::handle(state, event, Regular)
}

/// Handle only mouse-events.
pub fn handle_mouse_events(state: &mut ParagraphState, event: &Event) -> Outcome {
    HandleEvent::handle(state, event, MouseOnly)
}
