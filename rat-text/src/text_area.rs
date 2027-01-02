//!
//! A text-area widget with text-styling abilities.
//! And undo + clipboard support.
//!

use crate::_private::NonExhaustive;
use crate::clipboard::{Clipboard, global_clipboard};
use crate::cursor::{CursorType, cursor_type};
use crate::event::{ReadOnly, TextOutcome};
use crate::glyph2::GlyphIter2;
use crate::text_core::core_op;
use crate::text_core::{TextCore, WrapBounds};
use crate::text_store::TextStore;
use crate::text_store::text_rope::TextRope;
use crate::undo_buffer::{UndoBuffer, UndoEntry, UndoVec};
use crate::{
    HasScreenCursor, MATCH_STYLE, STYLE_SELECT, TextError, TextPosition, TextRange, TextStyle,
    ipos_type, upos_type,
};
use rat_event::util::MouseFlags;
use rat_event::{HandleEvent, MouseOnly, Regular, ct_event};
use rat_focus::{FocusBuilder, FocusFlag, HasFocus, Navigation};
use rat_reloc::{RelocatableState, relocate_dark_offset, relocate_pos_tuple};
use rat_scrolled::event::ScrollOutcome;
use rat_scrolled::{Scroll, ScrollArea, ScrollAreaState, ScrollState};
use ratatui_core::buffer::Buffer;
use ratatui_core::layout::{Rect, Size};
use ratatui_core::style::Style;
use ratatui_core::widgets::StatefulWidget;
use ratatui_crossterm::crossterm::event::{Event, KeyModifiers};
use ratatui_widgets::block::Block;
use ropey::Rope;
use std::borrow::Cow;
use std::cell::Cell;
use std::cmp::{max, min};
use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;

pub mod text_area_op;

/// Text area widget.
///
/// [Example](https://github.com/thscharler/rat-salsa/blob/master/rat-text/examples/textarea2.rs)
///
/// Backend used is [ropey](https://docs.rs/ropey/latest/ropey/), so large
/// texts are no problem. Editing time increases with the number of
/// styles applied. Everything below a million styles should be fine.
///
/// For emoji support this uses
/// [unicode_display_width](https://docs.rs/unicode-display-width/latest/unicode_display_width/index.html)
/// which helps with those double-width emojis. Input of emojis
/// strongly depends on the terminal. It may or may not work.
/// And even with display there are sometimes strange glitches
/// that I haven't found yet.
///
/// Keyboard and mouse are implemented for crossterm, but it should be
/// easy to extend to other event-types. Every interaction is available
/// as function on the state.
///
/// Scrolling doesn't depend on the cursor, but the editing and move
/// functions take care that the cursor stays visible.
///
/// Text wrapping is available, hard line-breaks at the right margin,
/// or decent word-wrapping.
///
/// You can directly access the underlying Rope for readonly purposes, and
/// conversion from/to byte/char positions are available. That should probably be
/// enough to write a parser that generates some styling.
///
/// The cursor must set externally on the ratatui Frame as usual.
/// [screen_cursor](TextAreaState::screen_cursor) gives you the correct value.
/// There is the inverse too [set_screen_cursor](TextAreaState::set_screen_cursor)
/// For more interactions you can use [screen_to_pos](TextAreaState::screen_to_pos),
/// and [pos_to_screen](TextAreaState::pos_to_screen). They calculate everything,
/// even in the presence of more complex graphemes and those double-width emojis.
///
/// # Stateful
/// This widget implements [`StatefulWidget`], you can use it with
/// [`TextAreaState`] to handle common actions.
#[derive(Debug, Default, Clone)]
pub struct TextArea<'a> {
    style: Style,
    block: Option<Block<'a>>,
    hscroll: Option<Scroll<'a>>,
    h_max_offset: Option<upos_type>,
    h_overscroll: Option<upos_type>,
    vscroll: Option<Scroll<'a>>,

    focus_style: Option<Style>,
    select_style: Option<Style>,
    cursor_style: Option<Style>,
    text_style: HashMap<usize, Style>,

    text_wrap: Option<TextWrap>,
}

/// State & event handling.
#[derive(Debug)]
pub struct TextAreaState {
    /// The whole area with block.
    /// __read only__ renewed with each render.
    pub area: Rect,
    /// Area inside a possible block.
    /// __read only__ renewed with each render.
    pub inner: Rect,
    /// Rendered dimension.
    /// This may differ from `(inner.width, inner.height)`.
    /// This holds the original rendered dimension before any
    /// relocation/clipping.
    /// __read only__ renewed with each render.
    pub rendered: Size,
    /// Cursor position on the screen.
    /// __read only__ renewed with each render.
    screen_cursor: Option<(u16, u16)>,

    /// Horizontal scroll.
    /// When text-break is active this value is ignored.
    /// __read+write__
    pub hscroll: ScrollState,
    /// Vertical offset.
    /// __read+write__
    pub vscroll: ScrollState,
    /// When text-break is active, this is the grapheme-offset
    /// into the first visible text-row where the display
    /// actually starts.
    /// __read+write__ but it's not advised.
    pub sub_row_offset: upos_type,
    /// Dark offset due to clipping. Set during render.
    /// __read only__ ignore this value.
    pub dark_offset: (u16, u16),
    /// The scroll offset will be adjusted to display
    /// the cursor. This will be the minimal adjustment,
    /// the cursor will stay at the same screen position if
    /// it's already visible or appear at the start/end if it's not.
    /// __read only__ use [scroll_cursor_to_visible](TextAreaState::scroll_cursor_to_visible).
    pub scroll_to_cursor: Rc<Cell<bool>>,

    /// Text edit core
    pub value: TextCore<TextRope>,

    /// Memory-column for up/down movement.
    ///
    /// Up/down movement tries to place the cursor at this column,
    /// but might have to clip it, because the current line is too short.
    ///
    /// This is kept as a relative screen-position. It may be less
    /// than 0, if the widget has been relocated.
    /// __read only__
    pub move_col: Option<i16>,
    /// auto indent active
    /// __read only__
    pub auto_indent: bool,
    /// quote selection active
    /// __read only__
    pub auto_quote: bool,
    /// text breaking
    /// __read only__
    pub text_wrap: TextWrap,
    /// new-line bytes
    /// __read only__
    pub newline: String,
    /// tab-width
    /// __read only__
    pub tab_width: u32,
    /// expand tabs on insert. doesn't change existing ones.
    /// __read only__
    pub expand_tabs: bool,

    /// Current focus state.
    /// __read + write__ But don't write it.
    pub focus: FocusFlag,

    /// Mouse selection in progress.
    /// __read+write__
    pub mouse: MouseFlags,

    pub non_exhaustive: NonExhaustive,
}

impl Clone for TextAreaState {
    fn clone(&self) -> Self {
        Self {
            area: self.area,
            inner: self.inner,
            rendered: self.rendered,
            screen_cursor: self.screen_cursor,
            hscroll: self.hscroll.clone(),
            vscroll: self.vscroll.clone(),
            sub_row_offset: self.sub_row_offset,
            dark_offset: self.dark_offset,
            scroll_to_cursor: Rc::new(Cell::new(self.scroll_to_cursor.get())),
            value: self.value.clone(),
            move_col: None,
            auto_indent: self.auto_indent,
            auto_quote: self.auto_quote,
            text_wrap: self.text_wrap,
            newline: self.newline.clone(),
            tab_width: self.tab_width,
            expand_tabs: self.expand_tabs,
            focus: self.focus.new_instance(),
            mouse: Default::default(),
            non_exhaustive: NonExhaustive,
        }
    }
}

/// Text breaking.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum TextWrap {
    /// Don't break, shift text to the left.
    #[default]
    Shift,
    /// Hard break at the right border.
    Hard,
    /// Wraps the text at word boundaries.
    ///
    /// The parameter sets a right margin area. If a space is encountered
    /// in this area a line-break is inserted. If the last word is starts
    /// before this margin it will be broken at a hyphen, soft-hyphen,
    /// a zero-width space or the space before the start. If this fails
    /// a hard break is inserted.
    ///
    /// A value of 8 gives a good overall layout for most text. There
    /// will be no lines with very short words clinging to a line, that
    /// stand out excessively.
    Word(u16),
}

impl<'a> TextArea<'a> {
    /// New widget.
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the combined style.
    #[inline]
    pub fn styles(mut self, styles: TextStyle) -> Self {
        self.style = styles.style;
        if styles.block.is_some() {
            self.block = styles.block;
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
        if styles.select.is_some() {
            self.select_style = styles.select;
        }
        if styles.cursor.is_some() {
            self.cursor_style = styles.cursor;
        }

        self
    }

    /// Base style.
    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self.block = self.block.map(|v| v.style(style));
        self
    }

    /// Style when focused.
    pub fn focus_style(mut self, style: Style) -> Self {
        self.focus_style = Some(style);
        self.block = self.block.map(|v| v.style(self.style));
        self
    }

    /// Selection style.
    pub fn select_style(mut self, style: Style) -> Self {
        self.select_style = Some(style);
        self
    }

    /// Style for a rendered cursor.
    /// Only used if [cursor_type] is `RenderedCursor`.
    #[inline]
    pub fn cursor_style(mut self, style: impl Into<Style>) -> Self {
        self.cursor_style = Some(style.into());
        self
    }

    /// Indexed text-style.
    ///
    /// Use [add_style](TextAreaState::add_style) to refer a text range to
    /// one of these styles.
    ///
    /// __Note__
    ///
    /// Reserved style indexes: `0x1_0000_0000..=0x1_0000_00FF`.
    pub fn text_style_idx(mut self, idx: usize, style: Style) -> Self {
        self.text_style.insert(idx, style);
        self
    }

    /// List of text-styles.
    ///
    /// Use [add_style](TextAreaState::add_style) to refer a text range to
    /// one of these styles.
    pub fn text_style<T: IntoIterator<Item = Style>>(mut self, styles: T) -> Self {
        for (i, s) in styles.into_iter().enumerate() {
            self.text_style.insert(i, s);
        }
        self
    }

    /// Map of style_id -> text_style.
    ///
    /// Use [add_style](TextAreaState::add_style) to refer a text range to
    /// one of these styles.
    ///
    /// __Note__
    ///
    /// Reserved style indexes: `0x1_0000_0000..=0x1_0000_00FF`.
    pub fn text_style_map<T: Into<Style>>(mut self, styles: HashMap<usize, T>) -> Self {
        for (i, s) in styles.into_iter() {
            self.text_style.insert(i, s.into());
        }
        self
    }

    /// Block.
    #[inline]
    pub fn block(mut self, block: Block<'a>) -> Self {
        self.block = Some(block);
        self
    }

    /// Set both scrollbars.
    pub fn scroll(mut self, scroll: Scroll<'a>) -> Self {
        self.hscroll = Some(scroll.clone().override_horizontal());
        self.vscroll = Some(scroll.override_vertical());
        self
    }

    /// Set the horizontal scrollbar.
    pub fn hscroll(mut self, scroll: Scroll<'a>) -> Self {
        self.hscroll = Some(scroll.override_horizontal());
        self
    }

    /// Set the text wrapping.
    pub fn text_wrap(mut self, wrap: TextWrap) -> Self {
        self.text_wrap = Some(wrap);
        self
    }

    /// Maximum offset the horizontal scrollbar.
    ///
    /// This widget doesn't try to find a correct maximum value
    /// to show with the horizontal scroll bar, but uses this
    /// fixed value instead. This is the maximum offset that can
    /// be reached by using the scrollbar.
    ///
    /// Finding the maximum line length for a text is rather
    /// expensive, so this widget doesn't even try.
    ///
    /// This doesn't limit the column that can be reached with
    /// cursor positioning, just what can be done via the scrollbar.
    ///
    /// See [self.set_horizontal_overscroll]
    ///
    /// Default is 255.
    pub fn set_horizontal_max_offset(mut self, offset: u32) -> Self {
        self.h_max_offset = Some(offset);
        self
    }

    /// Maximum overscroll that can be reached by using the horizontal
    /// scrollbar and dragging beyond the area of the widget.
    ///
    /// See [self.set_horizontal_max_offset]
    ///
    /// Default is 16384.
    pub fn set_horizontal_overscroll(mut self, overscroll: u32) -> Self {
        self.h_overscroll = Some(overscroll);
        self
    }

    /// Set the vertical scrollbar.
    pub fn vscroll(mut self, scroll: Scroll<'a>) -> Self {
        self.vscroll = Some(scroll.override_vertical());
        self
    }

    /// Preferred width: 0
    pub fn width(&self) -> u16 {
        0
    }

    /// Preferred height: 1
    pub fn height(&self) -> u16 {
        1
    }
}

impl<'a> StatefulWidget for &TextArea<'a> {
    type State = TextAreaState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        render_text_area(self, area, buf, state);
    }
}

impl StatefulWidget for TextArea<'_> {
    type State = TextAreaState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        render_text_area(&self, area, buf, state);
    }
}

fn render_text_area(
    widget: &TextArea<'_>,
    area: Rect,
    buf: &mut Buffer,
    state: &mut TextAreaState,
) {
    state.area = area;
    if let Some(text_wrap) = widget.text_wrap {
        state.text_wrap = text_wrap;
    }

    let focused = state.is_focused();
    let cursor_type = cursor_type();
    let style = widget.style;
    let focus_style = if let Some(focus_style) = widget.focus_style {
        focus_style
    } else {
        style
    };
    let select_style = if let Some(select_style) = widget.select_style {
        select_style
    } else {
        Style::default().black().on_yellow()
    };
    let (style, select_style) = if focused {
        (
            style.patch(focus_style),
            style.patch(focus_style).patch(select_style),
        )
    } else {
        (style, style.patch(select_style))
    };
    let cursor_style = if cursor_type == CursorType::RenderedCursor {
        widget
            .cursor_style
            .unwrap_or_else(|| Style::default().white().on_red())
    } else {
        Style::default()
    };

    // sync scroll and cursor
    state.area = area;
    state.screen_cursor = None;
    state.inner = ScrollArea::new()
        .block(widget.block.as_ref())
        .h_scroll(widget.hscroll.as_ref())
        .v_scroll(widget.vscroll.as_ref())
        .inner(area, Some(&state.hscroll), Some(&state.vscroll));
    state.rendered = state.inner.as_size();

    if let TextWrap::Hard | TextWrap::Word(_) = state.text_wrap {
        state.hscroll.set_max_offset(0);
        state.hscroll.set_overscroll_by(None);
    } else {
        if let Some(h_max_offset) = widget.h_max_offset {
            state.hscroll.set_max_offset(h_max_offset as usize);
        }
        if let Some(h_overscroll) = widget.h_overscroll {
            state.hscroll.set_overscroll_by(Some(h_overscroll as usize));
        }
    }
    state.hscroll.set_page_len(state.inner.width as usize);

    if let TextWrap::Hard | TextWrap::Word(_) = state.text_wrap {
        state
            .vscroll
            .set_max_offset(state.len_lines().saturating_sub(1) as usize);
    } else {
        state.vscroll.set_max_offset(
            state
                .len_lines()
                .saturating_sub(state.inner.height as upos_type) as usize,
        );
    }
    state.vscroll.set_page_len(state.inner.height as usize);

    if state.scroll_to_cursor.get() {
        state.scroll_to_pos(state.cursor());
    }

    // scroll + background
    ScrollArea::new()
        .block(widget.block.as_ref())
        .h_scroll(widget.hscroll.as_ref())
        .v_scroll(widget.vscroll.as_ref())
        .style(style)
        .render(
            area,
            buf,
            &mut ScrollAreaState::new()
                .h_scroll(&mut state.hscroll)
                .v_scroll(&mut state.vscroll),
        );

    if state.inner.width == 0 || state.inner.height == 0 {
        // noop
        return;
    }
    if state.vscroll.offset() > state.value.len_lines() as usize {
        // noop
        return;
    }

    let offset = state.clean_offset();
    let page_rows = offset.y
        ..min(
            offset.y + state.inner.height as upos_type,
            state.value.len_lines(),
        );
    let page_bytes = state
        .try_bytes_at_range(TextRange::new(
            (offset.sub_row_offset, page_rows.start),
            (0, page_rows.end),
        ))
        .expect("valid_rows");
    let selection = state.selection();
    let cursor = state.cursor();
    let mut styles = Vec::new();

    let mut screen_pos = (0, 0);
    let glyphs = state
        .glyphs2(offset.shift_left, offset.sub_row_offset, page_rows)
        .expect("valid_offset");
    for g in glyphs {
        // relative screen-pos of the glyph
        screen_pos = g.screen_pos();

        if screen_pos.1 >= state.inner.height {
            break;
        }

        if g.screen_width() > 0 {
            let mut style = style;
            // text-styles
            state
                .value
                .styles_at_page(g.text_bytes().start, page_bytes.clone(), &mut styles);
            for style_nr in &styles {
                if *style_nr == STYLE_SELECT {
                    style = select_style;
                } else if let Some(s) = widget.text_style.get(style_nr) {
                    style = style.patch(*s);
                }
            }
            if cursor_type == CursorType::RenderedCursor {
                if focused && selection.is_empty() && g.pos() == cursor {
                    style = cursor_style;
                }
            }
            // selection
            if selection.contains_pos(g.pos()) {
                style = style.patch(select_style);
            };

            // render glyph
            if let Some(cell) =
                buf.cell_mut((state.inner.x + screen_pos.0, state.inner.y + screen_pos.1))
            {
                cell.set_symbol(g.glyph());
                cell.set_style(style);
            }
            // clear the reset of the cells to avoid interferences.
            for d in 1..g.screen_width() {
                if let Some(cell) = buf.cell_mut((
                    state.inner.x + screen_pos.0 + d,
                    state.inner.y + screen_pos.1,
                )) {
                    cell.reset();
                    cell.set_style(style);
                }
            }
        } else {
            if cursor_type == CursorType::RenderedCursor {
                if focused && selection.is_empty() && g.line_break() && g.pos() == cursor {
                    if let Some(cell) =
                        buf.cell_mut((state.inner.x + screen_pos.0, state.inner.y + screen_pos.1))
                    {
                        cell.set_symbol(" ");
                        cell.set_style(cursor_style);
                    }
                }
            }
        }
    }

    if cursor_type == CursorType::RenderedCursor {
        if focused
            && selection.is_empty()
            && cursor == TextPosition::new(0, state.len_lines().saturating_sub(1))
        {
            let yy = if state.is_empty() { 0 } else { 1 };
            if let Some(cell) = buf.cell_mut((state.inner.x, state.inner.y + screen_pos.1 + yy)) {
                cell.set_style(cursor_style);
            }
        }
    } else if cursor_type == CursorType::TerminalCursor {
        state.screen_cursor = state.pos_to_screen(state.cursor());
    } else {
        state.screen_cursor = None;
    }
}

impl Default for TextAreaState {
    fn default() -> Self {
        #[cfg(windows)]
        const LINE_ENDING: &str = "\r\n";

        #[cfg(not(windows))]
        const LINE_ENDING: &str = "\n";

        let mut s = Self {
            area: Default::default(),
            inner: Default::default(),
            rendered: Default::default(),
            screen_cursor: Default::default(),
            hscroll: Default::default(),
            vscroll: Default::default(),
            sub_row_offset: 0,
            dark_offset: Default::default(),
            scroll_to_cursor: Default::default(),
            value: TextCore::new(Some(Box::new(UndoVec::new(99))), Some(global_clipboard())),
            move_col: Default::default(),
            auto_indent: true,
            auto_quote: true,
            text_wrap: TextWrap::Shift,
            newline: LINE_ENDING.to_string(),
            tab_width: 8,
            expand_tabs: true,
            focus: Default::default(),
            mouse: Default::default(),
            non_exhaustive: NonExhaustive,
        };
        s.hscroll.set_max_offset(255);
        s.hscroll.set_overscroll_by(Some(16384));
        s
    }
}

impl HasFocus for TextAreaState {
    fn build(&self, builder: &mut FocusBuilder) {
        builder.leaf_widget(self);
    }

    fn focus(&self) -> FocusFlag {
        self.focus.clone()
    }

    fn area(&self) -> Rect {
        self.area
    }

    fn navigable(&self) -> Navigation {
        Navigation::Reach
    }
}

impl TextAreaState {
    /// New State.
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// New state with a focus name.
    #[inline]
    pub fn named(name: &str) -> Self {
        Self {
            focus: FocusFlag::new().with_name(name),
            ..Default::default()
        }
    }

    /// Sets the line ending used for insert.
    /// There is no auto-detection or conversion done for set_value().
    ///
    /// __Caution__
    ///
    /// If this doesn't match the line ending used in the value, you
    /// will get a value with mixed line endings.
    #[inline]
    pub fn set_newline(&mut self, br: impl Into<String>) {
        self.newline = br.into();
        self.value.set_newline(&self.newline);
    }

    /// Line ending used for insert.
    #[inline]
    pub fn newline(&self) -> &str {
        &self.newline
    }

    /// Sets auto-indent on new-line.
    #[inline]
    pub fn set_auto_indent(&mut self, indent: bool) {
        self.auto_indent = indent;
    }

    /// Activates 'add quotes to selection'.
    #[inline]
    pub fn set_auto_quote(&mut self, quote: bool) {
        self.auto_quote = quote;
    }

    /// Set tab-width.
    #[inline]
    pub fn set_tab_width(&mut self, tabs: u32) {
        self.tab_width = tabs;
        self.value.cache().validate_byte_pos(Some(0));
    }

    /// Tab-width
    #[inline]
    pub fn tab_width(&self) -> u32 {
        self.tab_width
    }

    /// Expand tabs to spaces for new inserts.
    /// Doesn't change existing ones.
    #[inline]
    pub fn set_expand_tabs(&mut self, expand: bool) {
        self.expand_tabs = expand;
    }

    /// Expand tabs to spaces for new inserts.
    /// Doesn't change existing ones.
    #[inline]
    pub fn expand_tabs(&self) -> bool {
        self.expand_tabs
    }

    /// Show glyphs for control characters.
    #[inline]
    pub fn set_show_ctrl(&mut self, show_ctrl: bool) {
        self.value.set_glyph_ctrl(show_ctrl);
    }

    /// Show glyphs for control characters.
    pub fn show_ctrl(&self) -> bool {
        self.value.glyph_ctrl()
    }

    /// Show glyphs for text-wrapping.
    /// Shows inserted line-breaks, zero-width space (U+200B) or the soft hyphen (U+00AD).
    #[inline]
    pub fn set_wrap_ctrl(&mut self, wrap_ctrl: bool) {
        self.value.set_wrap_ctrl(wrap_ctrl);
    }

    /// Show glyphs for text-wrapping.
    /// Shows inserted line-breaks, zero-width space (U+200B) or the soft hyphen (U+00AD).
    pub fn wrap_ctrl(&self) -> bool {
        self.value.wrap_ctrl()
    }

    /// Text wrapping mode.
    ///
    /// * TextWrap::Shift means no wrapping.
    /// * TextWrap::Hard hard-wraps at the right border.
    /// * TextWrap::Word(n) does word wrapping.
    ///   n gives the size of the break-region close to the right border.
    ///   The first space that falls in this region is taken as a break.
    ///   If that is not possible this will break at the last space before.
    ///   If there is no space it will hard-wrap the word.
    ///
    ///   Space is used as word separator. Hyphen will be used to break
    ///   a word, and soft-hyphen and zero-width-space will be recognized too.
    pub fn set_text_wrap(&mut self, text_wrap: TextWrap) {
        self.text_wrap = text_wrap;
    }

    /// Text wrapping.
    pub fn text_wrap(&self) -> TextWrap {
        self.text_wrap
    }

    /// Extra column information for cursor movement.
    ///
    /// The cursor position is capped to the current line length, so if you
    /// move up one row, you might end at a position left of the current column.
    /// If you move up once more you want to return to the original position.
    /// That's what is stored here.
    ///
    /// This stores the relative screen-column, it may be less than 0
    /// if the widget has been relocated.
    #[inline]
    pub fn set_move_col(&mut self, col: Option<i16>) {
        self.move_col = col;
    }

    /// Extra column information for cursor movement.
    #[inline]
    pub fn move_col(&mut self) -> Option<i16> {
        self.move_col
    }
}

impl TextAreaState {
    /// Clipboard used.
    /// Default is to use the global_clipboard().
    #[inline]
    pub fn set_clipboard(&mut self, clip: Option<impl Clipboard + 'static>) {
        match clip {
            None => self.value.set_clipboard(None),
            Some(v) => self.value.set_clipboard(Some(Box::new(v))),
        }
    }

    /// Clipboard used.
    /// Default is to use the global_clipboard().
    #[inline]
    pub fn clipboard(&self) -> Option<&dyn Clipboard> {
        self.value.clipboard()
    }

    /// Copy selection to clipboard.
    #[inline]
    pub fn copy_to_clip(&mut self) -> bool {
        text_area_op::copy_to_clip(self)
    }

    /// Cut selection to clipboard.
    #[inline]
    pub fn cut_to_clip(&mut self) -> bool {
        text_area_op::cut_to_clip(self)
    }

    /// Paste from clipboard.
    #[inline]
    pub fn paste_from_clip(&mut self) -> bool {
        text_area_op::paste_from_clip(self)
    }
}

impl TextAreaState {
    /// Set the undo buffer.
    ///
    /// Default is an undo-buffer with 99 undoes.
    ///
    /// Adjacent edits will be merged automatically into a single undo.
    /// (Type multiple characters, they will be undone in one go.)
    #[inline]
    pub fn set_undo_buffer(&mut self, undo: Option<impl UndoBuffer + 'static>) {
        match undo {
            None => self.value.set_undo_buffer(None),
            Some(v) => self.value.set_undo_buffer(Some(Box::new(v))),
        }
    }

    /// Access the undo buffer.
    #[inline]
    pub fn undo_buffer(&self) -> Option<&dyn UndoBuffer> {
        self.value.undo_buffer()
    }

    /// Access the undo buffer.
    #[inline]
    pub fn undo_buffer_mut(&mut self) -> Option<&mut dyn UndoBuffer> {
        self.value.undo_buffer_mut()
    }

    /// Begin a sequence of changes that should be undone in one go.
    ///
    /// Call begin_undo_seq(), then call any edit-functions. When
    /// you are done call end_undo_seq(). Any changes will be undone
    /// in a single step.
    #[inline]
    pub fn begin_undo_seq(&mut self) {
        self.value.begin_undo_seq()
    }

    /// End a sequence of changes that should be undone in one go.
    #[inline]
    pub fn end_undo_seq(&mut self) {
        self.value.end_undo_seq()
    }

    /// Get all recent replay recordings. This log can be sent
    /// to a second TextAreaState and can be applied with replay_log().
    ///
    /// There are some [caveats](UndoBuffer::enable_replay_log).
    #[inline]
    pub fn recent_replay_log(&mut self) -> Vec<UndoEntry> {
        self.value.recent_replay_log()
    }

    /// Apply the replay recording.
    ///
    /// There are some [caveats](UndoBuffer::enable_replay_log).
    #[inline]
    pub fn replay_log(&mut self, replay: &[UndoEntry]) {
        self.value.replay_log(replay)
    }

    /// Do one undo.
    #[inline]
    pub fn undo(&mut self) -> bool {
        self.value.undo()
    }

    /// Do one redo.
    #[inline]
    pub fn redo(&mut self) -> bool {
        self.value.redo()
    }
}

impl TextAreaState {
    /// Set and replace all styles.
    ///
    /// The ranges are byte-ranges into the text. There is no
    /// verification that the ranges fit the text.
    ///
    /// Each byte-range maps to an index into the styles set
    /// with the widget.
    ///
    /// Any style-idx that don't have a match there are just
    /// ignored. You can use this to store other range based information.
    /// The ranges are corrected during edits, no need to recalculate
    /// everything after each keystroke.
    ///
    /// But this is only a very basic correction based on
    /// insertions and deletes. If you use this for syntax-highlighting
    /// you probably need to rebuild the styles.
    #[inline]
    pub fn set_styles(&mut self, styles: Vec<(Range<usize>, usize)>) {
        self.value.set_styles(styles);
    }

    /// Set and replace all styles.
    ///
    /// The ranges are TextRanges into the text.
    /// Each byte-range maps to an index into the styles set
    /// with the widget.
    ///
    /// Any style-idx that don't have a match there are just
    /// ignored. You can use this to store other range based information.
    /// The ranges are corrected during edits, no need to recalculate
    /// everything after each keystroke.
    #[inline]
    pub fn set_range_styles(&mut self, styles: Vec<(TextRange, usize)>) -> Result<(), TextError> {
        let mut mapped = Vec::with_capacity(styles.len());
        for (r, s) in styles {
            let rr = self.value.bytes_at_range(r)?;
            mapped.push((rr, s));
        }
        self.value.set_styles(mapped);
        Ok(())
    }

    /// Add a style for a byte-range.
    ///
    /// The style-idx refers to one of the styles set with the widget.
    /// Missing styles are just ignored.
    #[inline]
    pub fn add_style(&mut self, range: Range<usize>, style: usize) {
        self.value.add_style(range, style);
    }

    /// Add a style for a [TextRange]. The style-nr refers to one
    /// of the styles set with the widget.
    /// Missing styles are just ignored.
    #[inline]
    pub fn add_range_style(
        &mut self,
        range: impl Into<TextRange>,
        style: usize,
    ) -> Result<(), TextError> {
        let r = self.value.bytes_at_range(range.into())?;
        self.value.add_style(r, style);
        Ok(())
    }

    /// Remove the exact byte-range and style.
    #[inline]
    pub fn remove_style(&mut self, range: Range<usize>, style: usize) {
        self.value.remove_style(range, style);
    }

    /// Remove all ranges for the given style without
    /// possibly adding the fact to undo.
    #[inline]
    pub fn remove_style_fully(&mut self, style: usize) {
        self.value.remove_style_fully(style);
    }

    /// Remove the exact TextRange and style.
    #[inline]
    pub fn remove_range_style(
        &mut self,
        range: impl Into<TextRange>,
        style: usize,
    ) -> Result<(), TextError> {
        let r = self.value.bytes_at_range(range.into())?;
        self.value.remove_style(r, style);
        Ok(())
    }

    /// Find all styles that touch the given range.
    pub fn styles_in(&self, range: Range<usize>, buf: &mut Vec<(Range<usize>, usize)>) {
        self.value.styles_in(range, buf)
    }

    /// Find all styles that touch the given range.
    pub fn styles_in_match(
        &self,
        range: Range<usize>,
        style: usize,
        buf: &mut Vec<(Range<usize>, usize)>,
    ) {
        self.value.styles_in_match(range, style, buf);
    }

    /// All styles active at the given position.
    #[inline]
    pub fn styles_at(&self, byte_pos: usize, buf: &mut Vec<(Range<usize>, usize)>) {
        self.value.styles_at(byte_pos, buf)
    }

    /// Check if the given style applies at the position and
    /// return the complete range for the style.
    #[inline]
    pub fn styles_at_match(&self, byte_pos: usize, style: usize) -> Option<Range<usize>> {
        self.value.styles_at_match(byte_pos, style)
    }

    /// List of all styles.
    #[inline]
    pub fn styles(&self) -> Option<impl Iterator<Item = (Range<usize>, usize)> + '_> {
        self.value.styles()
    }
}

// vmark
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct TextOffset {
    /// x offset from scroll
    shift_left: upos_type,
    /// start x for wrap
    sub_row_offset: upos_type,
    /// y offset from scroll
    y: upos_type,
}

impl TextAreaState {
    /// Current offset for scrolling.
    #[inline]
    pub fn offset(&self) -> (upos_type, upos_type) {
        (
            self.hscroll.offset() as upos_type,
            self.vscroll.offset() as upos_type,
        )
    }

    /// Set the offset for scrolling.
    ///
    /// The offset uses usize, but it shouldn't exceed (u32::MAX, u32::MAX).
    /// This is due to the internal ScrollState that only knows usize.
    #[inline]
    pub fn set_offset(&mut self, offset: (upos_type, upos_type)) -> bool {
        self.scroll_to_cursor.set(false);
        let c = self.hscroll.set_offset(offset.0 as usize);
        let r = self.vscroll.set_offset(offset.1 as usize);
        r || c
    }

    /// Scrolling uses the offset() for the start of the displayed text.
    /// When text-wrapping is active, this is not enough. This gives
    /// an extra offset into the first row where rendering should start.
    ///
    /// You probably don't want to set this value. Use set_cursor()
    /// instead, it will automatically scroll to make the cursor visible.
    ///
    /// __Note__
    ///
    /// If you really want, [pos_to_line_start] can help to find the
    /// start-position of a visual row. The x-value of the returned
    /// TextPosition is a valid value for this function.
    ///
    /// __Note__
    ///
    /// [relative_screen_to_pos] and [pos_to_relative_screen] will
    /// map between rendered positions and a TextPosition, even outside
    /// the currentlly visible widget bounds.
    ///
    pub fn set_sub_row_offset(&mut self, sub_row_offset: upos_type) -> bool {
        self.scroll_to_cursor.set(false);
        let old = self.sub_row_offset;
        self.sub_row_offset = sub_row_offset;
        sub_row_offset != old
    }

    /// Returns the extra offset into the first row where rendering
    /// starts. This is only valid if text-wrapping is active.
    ///
    /// Returns the index of the column.
    pub fn sub_row_offset(&self) -> upos_type {
        self.sub_row_offset
    }

    /// This returns the triple (hscroll.offset, sub_row_offset, vscroll.offset )
    /// all trimmed to upos_type. sub_row_offset will only have a value if
    /// there is some text-wrapping active. hscroll.offset will only have
    /// an offset if there is *no* text-wrapping active.
    fn clean_offset(&self) -> TextOffset {
        let mut offset = TextOffset {
            shift_left: 0,
            sub_row_offset: 0,
            y: 0,
        };

        offset.shift_left = self.hscroll.offset as upos_type;
        offset.y = self.vscroll.offset as upos_type;

        // reset invalid offset
        if offset.y >= self.len_lines() {
            offset.y = 0;
        }

        match self.text_wrap {
            TextWrap::Shift => TextOffset {
                shift_left: offset.shift_left,
                sub_row_offset: 0,
                y: offset.y,
            },
            TextWrap::Hard | TextWrap::Word(_) => {
                // sub_row_offset can be any value. limit somewhat.
                if let Ok(max_col) = self.try_line_width(offset.y) {
                    TextOffset {
                        shift_left: 0,
                        y: offset.y,
                        sub_row_offset: min(self.sub_row_offset, max_col),
                    }
                } else {
                    TextOffset {
                        shift_left: 0,
                        y: offset.y,
                        sub_row_offset: 0,
                    }
                }
            }
        }
    }

    /// Cursor position.
    #[inline]
    pub fn cursor(&self) -> TextPosition {
        self.value.cursor()
    }

    /// Set the cursor position and scroll the cursor to a visible offset.
    #[inline]
    pub fn set_cursor(&mut self, cursor: impl Into<TextPosition>, extend_selection: bool) -> bool {
        self.scroll_cursor_to_visible();
        self.value.set_cursor(cursor.into(), extend_selection)
    }

    /// Selection anchor.
    #[inline]
    pub fn anchor(&self) -> TextPosition {
        self.value.anchor()
    }

    /// Has a selection?
    #[inline]
    pub fn has_selection(&self) -> bool {
        self.value.has_selection()
    }

    /// Current selection.
    #[inline]
    pub fn selection(&self) -> TextRange {
        self.value.selection()
    }

    /// Set the selection, anchor and cursor are capped to a valid value.
    /// Scrolls the cursor to a visible position.
    #[inline]
    pub fn set_selection(
        &mut self,
        anchor: impl Into<TextPosition>,
        cursor: impl Into<TextPosition>,
    ) -> bool {
        self.scroll_cursor_to_visible();
        self.value.set_selection(anchor.into(), cursor.into())
    }

    /// Select all.
    /// Scrolls the cursor to a visible position.
    #[inline]
    pub fn select_all(&mut self) -> bool {
        self.scroll_cursor_to_visible();
        self.value.select_all()
    }

    /// Selected text.
    #[inline]
    pub fn selected_text(&self) -> Cow<'_, str> {
        self.value
            .str_slice(self.value.selection())
            .expect("valid_selection")
    }
}

impl TextAreaState {
    /// Clear everything.
    #[inline]
    pub fn clear(&mut self) -> bool {
        self.value.clear();
        true
    }

    /// Set the text value.
    ///
    /// Clears the undo-buffer and sets the cursor to the default cursor-position.
    #[inline]
    pub fn set_text<S: AsRef<str>>(&mut self, s: S) {
        self.scroll_to_cursor.set(false);
        self.vscroll.set_offset(0);
        self.hscroll.set_offset(0);
        self.set_sub_row_offset(0);
        self.set_move_col(None);

        self.value
            .set_text(TextRope::new_text(s.as_ref(), &self.newline));
    }

    /// Copy of the text-value.
    #[inline]
    pub fn text(&self) -> String {
        self.value.text().string()
    }

    /// Set the text value as a Rope.
    /// Resets all internal state.
    #[inline]
    pub fn set_rope(&mut self, r: Rope) {
        self.scroll_to_cursor.set(false);
        self.vscroll.set_offset(0);
        self.hscroll.set_offset(0);
        self.set_sub_row_offset(0);
        self.set_move_col(None);

        self.value.set_text(TextRope::new_rope(r, &self.newline));
    }

    /// Access the underlying rope.
    #[inline]
    pub fn rope(&self) -> &Rope {
        self.value.text().rope()
    }

    /// Set the text value.
    ///
    /// Clears the undo-buffer and sets the cursor to the default cursor-position.
    #[inline]
    pub fn set_value<S: AsRef<str>>(&mut self, s: S) {
        self.set_text(s);
    }

    /// Copy of the text-value.
    #[inline]
    pub fn value(&self) -> String {
        self.text()
    }

    /// Empty.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.value.is_empty()
    }

    /// Text slice as `Cow<str>`. Uses a byte range.
    ///
    /// __Panics__ for an invalid range.
    #[inline]
    pub fn str_slice_byte(&self, range: Range<usize>) -> Cow<'_, str> {
        self.value.str_slice_byte(range).expect("valid_range")
    }

    /// Text slice as `Cow<str>`. Uses a byte range.
    #[inline]
    pub fn try_str_slice_byte(&self, range: Range<usize>) -> Result<Cow<'_, str>, TextError> {
        self.value.str_slice_byte(range)
    }

    /// Text slice as `Cow<str>`
    ///
    /// __Panics__ for an invalid range.
    #[inline]
    pub fn str_slice(&self, range: impl Into<TextRange>) -> Cow<'_, str> {
        self.value.str_slice(range.into()).expect("valid_range")
    }

    /// Text slice as `Cow<str>`
    #[inline]
    pub fn try_str_slice(&self, range: impl Into<TextRange>) -> Result<Cow<'_, str>, TextError> {
        self.value.str_slice(range.into())
    }

    /// Line count.
    #[inline]
    pub fn len_lines(&self) -> upos_type {
        self.value.len_lines()
    }

    /// Length in bytes.
    #[inline]
    pub fn len_bytes(&self) -> usize {
        self.value.len_bytes()
    }

    /// Line width as grapheme count.
    ///
    /// __Panics__ for an invalid row.
    #[inline]
    pub fn line_width(&self, row: upos_type) -> upos_type {
        self.try_line_width(row).expect("valid_row")
    }

    /// Line width as grapheme count.
    #[inline]
    pub fn try_line_width(&self, row: upos_type) -> Result<upos_type, TextError> {
        self.value.line_width(row)
    }

    /// Line as `Cow<str>`.
    /// This contains the \n at the end.
    ///
    /// __Panics__ for an invalid row.
    #[inline]
    pub fn line_at(&self, row: upos_type) -> Cow<'_, str> {
        self.value.line_at(row).expect("valid_row")
    }

    /// Line as `Cow<str>`.
    /// This contains the \n at the end.
    #[inline]
    pub fn try_line_at(&self, row: upos_type) -> Result<Cow<'_, str>, TextError> {
        self.value.line_at(row)
    }

    /// Iterate over text-lines, starting at offset.
    ///
    /// __Panics__ for an invalid row.
    #[inline]
    pub fn lines_at(&self, row: upos_type) -> impl Iterator<Item = Cow<'_, str>> {
        self.value.lines_at(row).expect("valid_row")
    }

    /// Iterate over text-lines, starting at offset.
    #[inline]
    pub fn try_lines_at(
        &self,
        row: upos_type,
    ) -> Result<impl Iterator<Item = Cow<'_, str>>, TextError> {
        self.value.lines_at(row)
    }

    /// Grapheme iterator for a given line.
    /// This contains the \n at the end.
    ///
    /// __Panics__ for an invalid row.
    #[inline]
    pub fn line_graphemes(&self, row: upos_type) -> <TextRope as TextStore>::GraphemeIter<'_> {
        self.value.line_graphemes(row).expect("valid_row")
    }

    /// Grapheme iterator for a given line.
    /// This contains the \n at the end.
    #[inline]
    pub fn try_line_graphemes(
        &self,
        row: upos_type,
    ) -> Result<<TextRope as TextStore>::GraphemeIter<'_>, TextError> {
        self.value.line_graphemes(row)
    }

    /// Get a cursor over all the text with the current position set at pos.
    ///
    /// __Panics__ for an invalid pos.
    #[inline]
    pub fn text_graphemes(
        &self,
        pos: impl Into<TextPosition>,
    ) -> <TextRope as TextStore>::GraphemeIter<'_> {
        self.value.text_graphemes(pos.into()).expect("valid_pos")
    }

    /// Get a cursor over all the text with the current position set at pos.
    #[inline]
    pub fn try_text_graphemes(
        &self,
        pos: impl Into<TextPosition>,
    ) -> Result<<TextRope as TextStore>::GraphemeIter<'_>, TextError> {
        self.value.text_graphemes(pos.into())
    }

    /// Get a cursor over the text-range the current position set at pos.
    ///
    /// __Panics__ for an invalid pos.
    #[inline]
    pub fn graphemes(
        &self,
        range: impl Into<TextRange>,
        pos: impl Into<TextPosition>,
    ) -> <TextRope as TextStore>::GraphemeIter<'_> {
        self.value
            .graphemes(range.into(), pos.into())
            .expect("valid_args")
    }

    /// Get a cursor over the text-range the current position set at pos.
    #[inline]
    pub fn try_graphemes(
        &self,
        range: impl Into<TextRange>,
        pos: impl Into<TextPosition>,
    ) -> Result<<TextRope as TextStore>::GraphemeIter<'_>, TextError> {
        self.value.graphemes(range.into(), pos.into())
    }

    /// Grapheme position to byte position.
    /// This is the (start,end) position of the single grapheme after pos.
    ///
    /// __Panics__ for an invalid pos.
    #[inline]
    pub fn byte_at(&self, pos: impl Into<TextPosition>) -> Range<usize> {
        self.value.byte_at(pos.into()).expect("valid_pos")
    }

    /// Grapheme position to byte position.
    /// This is the (start,end) position of the single grapheme after pos.
    #[inline]
    pub fn try_byte_at(&self, pos: impl Into<TextPosition>) -> Result<Range<usize>, TextError> {
        self.value.byte_at(pos.into())
    }

    /// Grapheme range to byte range.
    ///
    /// __Panics__ for an invalid range.
    #[inline]
    pub fn bytes_at_range(&self, range: impl Into<TextRange>) -> Range<usize> {
        self.value
            .bytes_at_range(range.into())
            .expect("valid_range")
    }

    /// Grapheme range to byte range.
    #[inline]
    pub fn try_bytes_at_range(
        &self,
        range: impl Into<TextRange>,
    ) -> Result<Range<usize>, TextError> {
        self.value.bytes_at_range(range.into())
    }

    /// Byte position to grapheme position.
    /// Returns the position that contains the given byte index.
    ///
    /// __Panics__ for an invalid byte pos.
    #[inline]
    pub fn byte_pos(&self, byte: usize) -> TextPosition {
        self.value.byte_pos(byte).expect("valid_pos")
    }

    /// Byte position to grapheme position.
    /// Returns the position that contains the given byte index.
    #[inline]
    pub fn try_byte_pos(&self, byte: usize) -> Result<TextPosition, TextError> {
        self.value.byte_pos(byte)
    }

    /// Byte range to grapheme range.
    ///
    /// __Panics__ for an invalid range.
    #[inline]
    pub fn byte_range(&self, bytes: Range<usize>) -> TextRange {
        self.value.byte_range(bytes).expect("valid_range")
    }

    /// Byte range to grapheme range.
    #[inline]
    pub fn try_byte_range(&self, bytes: Range<usize>) -> Result<TextRange, TextError> {
        self.value.byte_range(bytes)
    }
}

impl TextAreaState {
    /// Insert a character at the cursor position.
    /// Removes the selection and inserts the char.
    ///
    /// This function can handle '\t' and '\n' well.
    /// They call insert_tab() and insert_newline() respectively.
    #[inline]
    pub fn insert_char(&mut self, c: char) -> bool {
        match c {
            '\n' => text_area_op::insert_newline(self),
            '\t' => text_area_op::insert_tab(self),
            c => text_area_op::insert_char(self, c),
        }
    }

    /// Inserts tab at the current position. This respects the
    /// tab-width set.
    ///
    /// If there is a text-selection the text-rows will be indented instead.
    /// This can be deactivated with auto_indent=false.
    #[inline]
    pub fn insert_tab(&mut self) -> bool {
        text_area_op::insert_tab(self)
    }

    /// Dedent the selected text by tab-width. If there is no
    /// selection this does nothing.
    ///
    /// This can be deactivated with auto_indent=false.
    #[inline]
    pub fn insert_backtab(&mut self) -> bool {
        text_area_op::insert_backtab(self)
    }

    /// Insert text at the cursor position.
    /// Removes the selection and inserts the text.
    #[inline]
    pub fn insert_str(&mut self, t: impl AsRef<str>) -> bool {
        text_area_op::insert_str(self, t.as_ref())
    }

    /// Insert a line break at the cursor position.
    ///
    /// If auto_indent is set the new line starts with the same
    /// indent as the current.
    #[inline]
    pub fn insert_newline(&mut self) -> bool {
        text_area_op::insert_newline(self)
    }

    /// Deletes the given range.
    ///
    /// Panics for an invalid range.
    #[inline]
    pub fn delete_range(&mut self, range: impl Into<TextRange>) -> bool {
        text_area_op::delete_range(self, range.into()).expect("valid_range")
    }

    /// Deletes the given range.
    #[inline]
    pub fn try_delete_range(&mut self, range: impl Into<TextRange>) -> Result<bool, TextError> {
        text_area_op::delete_range(self, range.into())
    }

    /// Duplicates the selection or the current line.
    /// Returns true if there was any real change.
    #[inline]
    pub fn duplicate_text(&mut self) -> bool {
        text_area_op::duplicate_text(self)
    }

    /// Deletes the current line.
    /// Returns true if there was any real change.
    #[inline]
    pub fn delete_line(&mut self) -> bool {
        text_area_op::delete_line(self)
    }

    /// Deletes the next char or the current selection.
    /// Returns true if there was any real change.
    #[inline]
    pub fn delete_next_char(&mut self) -> bool {
        text_area_op::delete_next_char(self)
    }

    /// Deletes the previous char or the selection.
    /// Returns true if there was any real change.
    #[inline]
    pub fn delete_prev_char(&mut self) -> bool {
        text_area_op::delete_prev_char(self)
    }

    /// Find the start of the next word. If the position is at the start
    /// or inside a word, the same position is returned.
    ///
    /// Panics for an invalid pos.
    #[inline]
    pub fn next_word_start(&self, pos: impl Into<TextPosition>) -> TextPosition {
        core_op::next_word_start(&self.value, pos.into()).expect("valid_pos")
    }

    /// Find the start of the next word. If the position is at the start
    /// or inside a word, the same position is returned.
    #[inline]
    pub fn try_next_word_start(
        &self,
        pos: impl Into<TextPosition>,
    ) -> Result<TextPosition, TextError> {
        core_op::next_word_start(&self.value, pos.into())
    }

    /// Find the end of the next word. Skips whitespace first, then goes on
    /// until it finds the next whitespace.
    ///
    /// Panics for an invalid pos.
    #[inline]
    pub fn next_word_end(&self, pos: impl Into<TextPosition>) -> TextPosition {
        core_op::next_word_end(&self.value, pos.into()).expect("valid_pos")
    }

    /// Find the end of the next word. Skips whitespace first, then goes on
    /// until it finds the next whitespace.
    #[inline]
    pub fn try_next_word_end(
        &self,
        pos: impl Into<TextPosition>,
    ) -> Result<TextPosition, TextError> {
        core_op::next_word_end(&self.value, pos.into())
    }

    /// Find the start of the prev word. Skips whitespace first, then goes on
    /// until it finds the next whitespace.
    ///
    /// Attention: start/end are mirrored here compared to next_word_start/next_word_end,
    /// both return start<=end!
    ///
    /// Panics for an invalid range.
    #[inline]
    pub fn prev_word_start(&self, pos: impl Into<TextPosition>) -> TextPosition {
        core_op::prev_word_start(&self.value, pos.into()).expect("valid_pos")
    }

    /// Find the start of the prev word. Skips whitespace first, then goes on
    /// until it finds the next whitespace.
    ///
    /// Attention: start/end are mirrored here compared to next_word_start/next_word_end,
    /// both return start<=end!
    #[inline]
    pub fn try_prev_word_start(
        &self,
        pos: impl Into<TextPosition>,
    ) -> Result<TextPosition, TextError> {
        core_op::prev_word_start(&self.value, pos.into())
    }

    /// Find the end of the previous word. Word is everything that is not whitespace.
    /// Attention: start/end are mirrored here compared to next_word_start/next_word_end,
    /// both return start<=end!
    ///
    /// Panics for an invalid range.
    #[inline]
    pub fn prev_word_end(&self, pos: impl Into<TextPosition>) -> TextPosition {
        core_op::prev_word_end(&self.value, pos.into()).expect("valid_pos")
    }

    /// Find the end of the previous word. Word is everything that is not whitespace.
    /// Attention: start/end are mirrored here compared to next_word_start/next_word_end,
    /// both return start<=end!
    #[inline]
    pub fn try_prev_word_end(
        &self,
        pos: impl Into<TextPosition>,
    ) -> Result<TextPosition, TextError> {
        core_op::prev_word_end(&self.value, pos.into())
    }

    /// Is the position at a word boundary?
    ///
    /// Panics for an invalid range.
    #[inline]
    pub fn is_word_boundary(&self, pos: impl Into<TextPosition>) -> bool {
        core_op::is_word_boundary(&self.value, pos.into()).expect("valid_pos")
    }

    /// Is the position at a word boundary?
    #[inline]
    pub fn try_is_word_boundary(&self, pos: impl Into<TextPosition>) -> Result<bool, TextError> {
        core_op::is_word_boundary(&self.value, pos.into())
    }

    /// Find the start of the word at pos.
    /// Returns pos if the position is not inside a word.
    ///
    /// Panics for an invalid range.
    #[inline]
    pub fn word_start(&self, pos: impl Into<TextPosition>) -> TextPosition {
        core_op::word_start(&self.value, pos.into()).expect("valid_pos")
    }

    /// Find the start of the word at pos.
    /// Returns pos if the position is not inside a word.
    #[inline]
    pub fn try_word_start(&self, pos: impl Into<TextPosition>) -> Result<TextPosition, TextError> {
        core_op::word_start(&self.value, pos.into())
    }

    /// Find the end of the word at pos.
    /// Returns pos if the position is not inside a word.
    ///
    /// Panics for an invalid range.
    #[inline]
    pub fn word_end(&self, pos: impl Into<TextPosition>) -> TextPosition {
        core_op::word_end(&self.value, pos.into()).expect("valid_pos")
    }

    /// Find the end of the word at pos.
    /// Returns pos if the position is not inside a word.
    #[inline]
    pub fn try_word_end(&self, pos: impl Into<TextPosition>) -> Result<TextPosition, TextError> {
        core_op::word_end(&self.value, pos.into())
    }

    /// Delete the next word. This alternates deleting the whitespace between words and
    /// the words themselves.
    ///
    /// If there is a selection, removes only the selected text.
    #[inline]
    pub fn delete_next_word(&mut self) -> bool {
        text_area_op::delete_next_word(self)
    }

    /// Deletes the previous word. This alternates deleting the whitespace
    /// between words and the words themselves.
    ///
    /// If there is a selection, removes only the selected text.
    #[inline]
    pub fn delete_prev_word(&mut self) -> bool {
        text_area_op::delete_prev_word(self)
    }

    /// Search for a regex.
    ///
    /// Uses MATCH_STYLE for highlighting the matches.
    /// This doesn't change the cursor/selection, use
    /// [move_to_next_match](TextAreaState::move_to_next_match) or
    /// [move_to_prev_match](TextAreaState::move_to_prev_match) for this.
    ///
    /// Return
    ///
    /// Returns true if the search found anything.
    ///
    pub fn search(&mut self, re: &str) -> Result<bool, TextError> {
        match text_area_op::search(self, re, MATCH_STYLE) {
            Ok(r) => Ok(r),
            Err(_) => Err(TextError::InvalidSearch),
        }
    }

    /// Move to the next match.
    pub fn move_to_next_match(&mut self) -> bool {
        text_area_op::move_to_next_match(self, MATCH_STYLE)
    }

    /// Move to the next match.
    pub fn move_to_prev_match(&mut self) -> bool {
        text_area_op::move_to_prev_match(self, MATCH_STYLE)
    }

    /// Clear the search.
    pub fn clear_search(&mut self) {
        text_area_op::clear_search(self, MATCH_STYLE)
    }

    /// Move the cursor left. Scrolls the cursor to visible.
    /// Returns true if there was any real change.
    #[inline]
    pub fn move_left(&mut self, n: u16, extend_selection: bool) -> bool {
        text_area_op::move_left(self, n, extend_selection)
    }

    /// Move the cursor right. Scrolls the cursor to visible.
    /// Returns true if there was any real change.
    #[inline]
    pub fn move_right(&mut self, n: u16, extend_selection: bool) -> bool {
        text_area_op::move_right(self, n, extend_selection)
    }

    /// Move the cursor up. Scrolls the cursor to visible.
    /// Returns true if there was any real change.
    #[inline]
    pub fn move_up(&mut self, n: u16, extend_selection: bool) -> bool {
        text_area_op::move_up(self, n, extend_selection)
    }

    /// Move the cursor down. Scrolls the cursor to visible.
    /// Returns true if there was any real change.
    #[inline]
    pub fn move_down(&mut self, n: u16, extend_selection: bool) -> bool {
        text_area_op::move_down(self, n, extend_selection)
    }

    /// Move the cursor to the start of the line.
    /// Scrolls the cursor to visible.
    /// Returns true if there was any real change.
    #[inline]
    pub fn move_to_line_start(&mut self, extend_selection: bool) -> bool {
        text_area_op::move_to_line_start(self, extend_selection)
    }

    /// Move the cursor to the end of the line. Scrolls to visible, if
    /// necessary.
    /// Returns true if there was any real change.
    #[inline]
    pub fn move_to_line_end(&mut self, extend_selection: bool) -> bool {
        text_area_op::move_to_line_end(self, extend_selection)
    }

    /// Move the cursor to the document start.
    #[inline]
    pub fn move_to_start(&mut self, extend_selection: bool) -> bool {
        text_area_op::move_to_start(self, extend_selection)
    }

    /// Move the cursor to the document end.
    #[inline]
    pub fn move_to_end(&mut self, extend_selection: bool) -> bool {
        text_area_op::move_to_end(self, extend_selection)
    }

    /// Move the cursor to the start of the visible area.
    #[inline]
    pub fn move_to_screen_start(&mut self, extend_selection: bool) -> bool {
        text_area_op::move_to_screen_start(self, extend_selection)
    }

    /// Move the cursor to the end of the visible area.
    #[inline]
    pub fn move_to_screen_end(&mut self, extend_selection: bool) -> bool {
        text_area_op::move_to_screen_end(self, extend_selection)
    }

    /// Move the cursor to the next word.
    #[inline]
    pub fn move_to_next_word(&mut self, extend_selection: bool) -> bool {
        text_area_op::move_to_next_word(self, extend_selection)
    }

    /// Move the cursor to the previous word.
    #[inline]
    pub fn move_to_prev_word(&mut self, extend_selection: bool) -> bool {
        text_area_op::move_to_prev_word(self, extend_selection)
    }
}

impl HasScreenCursor for TextAreaState {
    /// Cursor position on the screen.
    fn screen_cursor(&self) -> Option<(u16, u16)> {
        if self.is_focused() {
            if self.has_selection() {
                None
            } else {
                let Some(scr_cursor) = self.screen_cursor else {
                    return None;
                };

                if !(scr_cursor.0 >= self.inner.x
                    && scr_cursor.0 <= self.inner.right()
                    && scr_cursor.1 >= self.inner.y
                    && scr_cursor.1 < self.inner.bottom())
                {
                    return None;
                }
                Some(scr_cursor)
            }
        } else {
            None
        }
    }
}

impl RelocatableState for TextAreaState {
    fn relocate(&mut self, shift: (i16, i16), clip: Rect) {
        // clip offset for some corrections.
        self.area.relocate(shift, clip);
        self.dark_offset = relocate_dark_offset(self.inner, shift, clip);
        self.inner.relocate(shift, clip);
        self.hscroll.relocate(shift, clip);
        self.vscroll.relocate(shift, clip);
        if let Some(screen_cursor) = self.screen_cursor {
            self.screen_cursor = relocate_pos_tuple(screen_cursor, shift, clip);
        }
    }
}

impl TextAreaState {
    // validated text-wrap parameters.
    fn wrap_bounds(&self, shift_left: upos_type) -> WrapBounds {
        let width = self.rendered.width as upos_type;
        match self.text_wrap {
            TextWrap::Shift => WrapBounds {
                text_wrap: TextWrap::Shift,
                left_margin: shift_left,
                right_margin: shift_left + width,
                word_margin: shift_left + width,
            },
            TextWrap::Hard => WrapBounds {
                text_wrap: TextWrap::Hard,
                left_margin: 0,
                right_margin: width,
                word_margin: width,
            },
            TextWrap::Word(margin) => WrapBounds {
                text_wrap: TextWrap::Word(0),
                left_margin: 0,
                right_margin: width,
                word_margin: width.saturating_sub(margin as u32),
            },
        }
    }

    // Fill the cache for the given rows.
    // Build up the complete information for the given rows.
    fn fill_cache(&self, sub_row_offset: upos_type, rows: Range<upos_type>) {
        let wrap_bounds = self.wrap_bounds(0);
        self.value
            .glyphs2(
                self.rendered,
                sub_row_offset,
                rows,
                self.tab_width,
                self.wrap_ctrl() | self.show_ctrl(),
                wrap_bounds,
            )
            .expect("valid_rows");
    }

    // glyph iterator
    fn glyphs2(
        &self,
        shift_left: upos_type,
        sub_row_offset: upos_type,
        rows: Range<upos_type>,
    ) -> Result<GlyphIter2<'_, <TextRope as TextStore>::GraphemeIter<'_>>, TextError> {
        let wrap_bounds = self.wrap_bounds(shift_left);
        self.value.glyphs2(
            self.rendered,
            sub_row_offset,
            rows,
            self.tab_width,
            self.wrap_ctrl() | self.show_ctrl(),
            wrap_bounds,
        )
    }

    // screen row for the given position.
    // only if within `scr.2` lines.
    //
    // requires: stc_fill_screen_cache for this `scr` value.
    //
    // * scr: (sub_row_offset, offset_row, page_len)
    fn stc_screen_row(
        &self,
        sub_row_offset: upos_type,
        y: upos_type,
        height: upos_type,
        pos: TextPosition,
    ) -> Option<upos_type> {
        if pos < TextPosition::new(sub_row_offset, y) {
            return None;
        }

        let line_break = self.value.cache().line_break.borrow();
        let start_range = TextPosition::new(sub_row_offset, y);
        let end_range = TextPosition::new(0, y + height);

        let mut start_pos = start_range;
        let mut scr_row = 0;
        for (_key, cache) in line_break.range(start_range..end_range) {
            if pos < cache.start_pos {
                return Some(scr_row);
            }
            scr_row += 1;
            start_pos = cache.start_pos;
        }

        // very last position on the very last row without a \n
        if pos == start_pos {
            return Some(scr_row);
        }

        None
    }

    // start offset for given screen-row.
    // only if within `scr.2` lines.
    //
    // requires: stc_fill_screen_cache for this `scr` value.
    //
    // * scr: (sub_row_offset, offset_row, page_len)
    fn stc_sub_row_offset(
        &self,
        sub_row_offset: upos_type,
        y: upos_type,
        height: upos_type,
        mut scr_row: upos_type,
    ) -> TextPosition {
        let line_break = self.value.cache().line_break.borrow();
        let start_range = TextPosition::new(sub_row_offset, y);
        let end_range = TextPosition::new(0, y + height);

        let mut start_pos = start_range;
        for (_key, cache) in line_break.range(start_range..end_range) {
            if scr_row == 0 {
                return start_pos;
            }
            scr_row -= 1;
            start_pos = TextPosition::new(cache.start_pos.x, cache.start_pos.y);
        }

        // actual data is shorter than expected.
        start_pos
    }
}

impl TextAreaState {
    /// Find the text-position for the widget-relative screen-position.
    pub fn relative_screen_to_pos(&self, scr_pos: (i16, i16)) -> Option<TextPosition> {
        let scr_pos = (
            scr_pos.0 + self.dark_offset.0 as i16,
            scr_pos.1 + self.dark_offset.1 as i16,
        );

        match self.text_wrap {
            TextWrap::Shift => {
                let offset = self.clean_offset();

                if offset.y >= self.len_lines() {
                    return None;
                }

                if scr_pos.1 < 0 {
                    // before the first visible line. fall back to col 0.
                    return Some(TextPosition::new(
                        0,
                        offset.y.saturating_add_signed(scr_pos.1 as ipos_type),
                    ));
                } else if (offset.y + scr_pos.1 as upos_type) > self.len_lines() {
                    // after the last visible line. fall back to col 0.
                    return Some(TextPosition::new(0, self.len_lines()));
                }

                let pos_y = offset.y + scr_pos.1 as upos_type;

                if scr_pos.0 < 0 {
                    Some(TextPosition::new(
                        offset
                            .shift_left
                            .saturating_add_signed(scr_pos.0 as ipos_type),
                        pos_y,
                    ))
                } else if scr_pos.0 as u16 >= self.rendered.width {
                    Some(TextPosition::new(
                        min(
                            offset.shift_left + scr_pos.0 as upos_type,
                            self.line_width(pos_y),
                        ),
                        pos_y,
                    ))
                } else {
                    self.screen_x_to_pos(
                        offset.shift_left,
                        0,
                        pos_y,
                        offset.shift_left,
                        scr_pos.0 as u16,
                    )
                }
            }
            TextWrap::Hard | TextWrap::Word(_) => {
                let offset = self.clean_offset();

                if offset.y >= self.len_lines() {
                    return None;
                }

                if scr_pos.1 < 0 {
                    // Guess a starting position for an alternate screen that
                    // would contain the given screen-position.
                    // By locating our actual offset within that screen we can
                    // calculate the correct screen-position for that alternate
                    // screen. And then find the correct text-position for
                    // that again.

                    // estimate start row
                    let ry = offset.y.saturating_add_signed(scr_pos.1 as ipos_type - 1);
                    self.fill_cache(0, ry..offset.y);

                    let n_start_pos = 'f: {
                        let line_break = self.value.cache().line_break.borrow();
                        let start_range = TextPosition::new(0, ry);
                        let end_range = TextPosition::new(offset.sub_row_offset, offset.y);

                        let mut nrows = scr_pos.1.unsigned_abs();
                        for (_break_pos, cache) in line_break.range(start_range..end_range).rev() {
                            if nrows == 0 {
                                break 'f cache.start_pos;
                            }
                            nrows -= 1;
                        }
                        TextPosition::new(0, ry)
                    };

                    // left oob
                    if scr_pos.0 < 0 {
                        return Some(n_start_pos);
                    }

                    self.screen_x_to_pos(
                        0,
                        n_start_pos.x,
                        n_start_pos.y,
                        n_start_pos.x,
                        scr_pos.0 as u16,
                    )
                } else {
                    let scr_pos = (max(0, scr_pos.0) as upos_type, scr_pos.1 as upos_type);

                    let n_start_pos = 'f: {
                        // start at the offset and find the screen-position.
                        self.fill_cache(
                            offset.sub_row_offset,
                            offset.y..min(offset.y + max(1, scr_pos.1), self.len_lines()),
                        );

                        let line_break = self.value.cache().line_break.borrow();
                        let start_range = TextPosition::new(offset.sub_row_offset, offset.y);
                        let end_range = TextPosition::new(0, self.len_lines());

                        let mut nrows = scr_pos.1;
                        let mut start_pos = TextPosition::new(offset.sub_row_offset, offset.y);
                        for (_break_pos, cache) in line_break.range(start_range..=end_range) {
                            if nrows == 0 {
                                break 'f start_pos;
                            }
                            start_pos = cache.start_pos;
                            nrows -= 1;
                        }
                        start_pos
                    };

                    self.screen_x_to_pos(
                        0,
                        n_start_pos.x,
                        n_start_pos.y,
                        n_start_pos.x,
                        scr_pos.0 as u16,
                    )
                }
            }
        }
    }

    // Find the text position for the screen x.
    //
    // - shift_left, sub_row_offset, pos_y are parameters for glyph2()
    // - start_pos_x is a fallback, either start of the wrapped row or offset.x
    // - scr_pos_x is the target x
    fn screen_x_to_pos(
        &self,
        shift_left: upos_type,
        sub_row_offset: upos_type,
        pos_y: upos_type,
        start_pos_x: upos_type,
        scr_pos_x: u16,
    ) -> Option<TextPosition> {
        let min_row = pos_y;
        let max_row = min(pos_y + 1, self.len_lines());
        let mut next_pos_x = start_pos_x;
        for g in self
            .glyphs2(shift_left, sub_row_offset, min_row..max_row)
            .expect("valid-rows")
        {
            if g.contains_screen_x(scr_pos_x) {
                return Some(g.pos());
            }
            next_pos_x = g.pos().x + 1;
        }
        Some(TextPosition::new(
            min(next_pos_x, self.line_width(pos_y)),
            pos_y,
        ))
    }

    /// Find the text-position for an absolute screen-position.
    pub fn screen_to_pos(&self, scr_pos: (u16, u16)) -> Option<TextPosition> {
        let scr_pos = (
            scr_pos.0 as i16 - self.inner.x as i16,
            scr_pos.1 as i16 - self.inner.y as i16,
        );
        self.relative_screen_to_pos(scr_pos)
    }

    /// Return the screen_position for the given text position
    /// relative to the origin of the widget.
    ///
    /// This may be outside the visible area, if the text-area
    /// has been relocated. It may even be outside the screen,
    /// so this returns an (i16, i16).
    ///
    /// If the text-position is outside the rendered area,
    /// this will return None.
    pub fn pos_to_relative_screen(&self, pos: impl Into<TextPosition>) -> Option<(i16, i16)> {
        let pos = pos.into();
        match self.text_wrap {
            TextWrap::Shift => {
                let offset = self.clean_offset();

                if offset.y > self.len_lines() {
                    return None;
                }
                if pos.y < offset.y {
                    return None;
                }
                if pos.y > self.len_lines() {
                    return None;
                }
                if pos.y - offset.y >= self.rendered.height as u32 {
                    return None;
                }

                let screen_y = (pos.y - offset.y) as u16;
                let screen_x =
                    self.pos_to_screen_x(offset.shift_left, 0, pos.y, offset.shift_left, pos.x);

                assert!(screen_x <= self.rendered.width);

                Some((
                    screen_x as i16 - self.dark_offset.0 as i16,
                    screen_y as i16 - self.dark_offset.1 as i16,
                ))
            }
            TextWrap::Hard | TextWrap::Word(_) => {
                let offset = self.clean_offset();

                if offset.y > self.len_lines() {
                    return None;
                }
                if pos.y < offset.y {
                    return None;
                }
                if pos.y > self.len_lines() {
                    return None;
                }

                let page_height = self.rendered.height as upos_type;
                // let scr = ScreenBounds {
                //     sub_x: offset.sub_x,
                //     y: offset.y,
                //     page_height,
                // };

                self.fill_cache(
                    offset.sub_row_offset,
                    offset.y..min(offset.y + page_height, self.len_lines()),
                );

                let (screen_y, start_pos) = if let Some(pos_row) =
                    self.stc_screen_row(offset.sub_row_offset, offset.y, page_height, pos)
                {
                    if pos_row >= page_height {
                        // beyond page
                        return None;
                    }
                    let start_pos = self.stc_sub_row_offset(
                        offset.sub_row_offset,
                        offset.y,
                        page_height,
                        pos_row,
                    );
                    (pos_row, start_pos)
                } else {
                    // out of bounds
                    return None;
                };

                let screen_x =
                    self.pos_to_screen_x(0, start_pos.x, start_pos.y, start_pos.x, pos.x);

                assert!(screen_x <= self.rendered.width);

                let scr = (
                    screen_x as i16 - self.dark_offset.0 as i16,
                    screen_y as i16 - self.dark_offset.1 as i16,
                );
                Some(scr)
            }
        }
    }

    // Scan all glyphs in one row to find a text-position
    // and return the associated screen-position.
    //
    // - shift_left, sub_row_offset, pos_y are glyphs2() parameters.
    // - start_pos_x is a fallback x-pos. either start of a wrapped row or x-offset.
    // - pos_x target x
    fn pos_to_screen_x(
        &self,
        shift_left: upos_type,
        sub_row_offset: upos_type,
        pos_y: upos_type,
        start_pos_x: upos_type,
        pos_x: upos_type,
    ) -> u16 {
        let mut next_pos_x = start_pos_x;
        let mut next_screen_x = 0;
        for g in self
            .glyphs2(
                shift_left,
                sub_row_offset,
                pos_y..min(pos_y + 1, self.len_lines()),
            )
            .expect("valid-row")
        {
            if g.pos().x == pos_x {
                return g.screen_pos().0;
            } else if g.line_break() {
                return g.screen_pos().0;
            }
            next_pos_x = g.pos().x + 1;
            next_screen_x = g.screen_pos().0 + g.screen_width();
        }
        // catch the very last line without line-break.
        if next_pos_x == pos_x {
            next_screen_x
        } else {
            0
        }
    }

    /// Find the absolute screen-position for a text-position.
    ///
    #[inline]
    pub fn pos_to_screen(&self, pos: impl Into<TextPosition>) -> Option<(u16, u16)> {
        let pos = pos.into();
        let scr_pos = self.pos_to_relative_screen(pos)?;
        if scr_pos.0 + self.inner.x as i16 >= 0 && scr_pos.1 + self.inner.y as i16 >= 0 {
            Some((
                (scr_pos.0 + self.inner.x as i16) as u16,
                (scr_pos.1 + self.inner.y as i16) as u16,
            ))
        } else {
            None
        }
    }

    /// Return the starting position for the visible line containing the given position.
    pub fn pos_to_line_start(&self, pos: impl Into<TextPosition>) -> TextPosition {
        let pos = pos.into();
        match self.text_wrap {
            TextWrap::Shift => {
                //
                TextPosition::new(0, pos.y)
            }
            TextWrap::Hard | TextWrap::Word(_) => {
                self.fill_cache(0, pos.y..min(pos.y + 1, self.len_lines()));

                let line_break = self.value.cache().line_break.borrow();
                let start_range = TextPosition::new(0, pos.y);
                let end_range = TextPosition::new(0, min(pos.y + 1, self.len_lines()));

                let mut start_pos = TextPosition::new(0, pos.y);
                for (break_pos, cache) in line_break.range(start_range..=end_range) {
                    if pos >= start_pos && pos <= *break_pos {
                        break;
                    }
                    start_pos = cache.start_pos;
                }
                start_pos
            }
        }
    }

    /// Return the end position for the visible line containing the given position.
    pub fn pos_to_line_end(&self, pos: impl Into<TextPosition>) -> TextPosition {
        let pos = pos.into();

        self.fill_cache(0, pos.y..min(pos.y + 1, self.len_lines()));

        let line_break = self.value.cache().line_break.borrow();
        let start_range = TextPosition::new(0, pos.y);
        let end_range = TextPosition::new(0, pos.y + 1);

        let mut end_pos = TextPosition::new(0, pos.y);
        for (break_pos, cache) in line_break.range(start_range..=end_range) {
            if pos >= end_pos && pos <= *break_pos {
                end_pos = *break_pos;
                break;
            }
            end_pos = cache.start_pos;
        }

        end_pos
    }

    /// Set the cursor position from screen coordinates.
    ///
    /// The cursor positions are relative to the inner rect.
    /// They may be negative too, this allows setting the cursor
    /// to a position that is currently scrolled away.
    pub fn set_screen_cursor(&mut self, cursor: (i16, i16), extend_selection: bool) -> bool {
        let Some(cursor) = self.relative_screen_to_pos(cursor) else {
            return false;
        };
        if let Some(scr_cursor) = self.pos_to_relative_screen(cursor) {
            self.set_move_col(Some(scr_cursor.0));
        }
        self.set_cursor(cursor, extend_selection)
    }

    /// Set the cursor position from screen coordinates,
    /// rounds the position to the next word start/end.
    ///
    /// The cursor positions are relative to the inner rect.
    /// They may be negative too, this allows setting the cursor
    /// to a position that is currently scrolled away.
    pub fn set_screen_cursor_words(&mut self, cursor: (i16, i16), extend_selection: bool) -> bool {
        let Some(cursor) = self.relative_screen_to_pos(cursor) else {
            return false;
        };

        let anchor = self.anchor();
        let cursor = if cursor < anchor {
            self.word_start(cursor)
        } else {
            self.word_end(cursor)
        };

        // extend anchor
        if !self.is_word_boundary(anchor) {
            if cursor < anchor {
                self.set_cursor(self.word_end(anchor), false);
            } else {
                self.set_cursor(self.word_start(anchor), false);
            }
        }

        self.set_cursor(cursor, extend_selection)
    }
}

impl TextAreaState {
    /// Maximum offset that is accessible with scrolling.
    ///
    /// This is set to `len_lines - page_size` for shift-mode,
    /// and to `len_lines` for any wrapping-mode.
    pub fn vertical_max_offset(&self) -> upos_type {
        self.vscroll.max_offset() as upos_type
    }

    /// Current vertical offset.
    pub fn vertical_offset(&self) -> upos_type {
        self.vscroll.offset() as upos_type
    }

    /// Rendered height of the widget.
    pub fn vertical_page(&self) -> upos_type {
        self.vscroll.page_len() as upos_type
    }

    /// Suggested scroll per scroll-event.
    pub fn vertical_scroll(&self) -> upos_type {
        self.vscroll.scroll_by() as upos_type
    }

    /// Maximum horizontal offset.
    ///
    /// This is set to 0 when text-wrapping is active.
    /// Otherwise, it can be set manually, but is always
    /// ignored by all scroll-functions. This widget
    /// doesn't try to find an overall text-width.
    ///
    /// It __will__ be used to render the scrollbar though.
    pub fn horizontal_max_offset(&self) -> upos_type {
        self.hscroll.max_offset() as upos_type
    }

    /// Current horizontal offset.
    pub fn horizontal_offset(&self) -> upos_type {
        self.hscroll.offset() as upos_type
    }

    /// Rendered width of the text-area.
    pub fn horizontal_page(&self) -> upos_type {
        self.hscroll.page_len() as upos_type
    }

    /// Suggested scroll-by per scroll-event.
    pub fn horizontal_scroll(&self) -> upos_type {
        self.hscroll.scroll_by() as upos_type
    }

    /// Change the vertical offset.
    /// There is no limit to this offset.
    ///
    /// Return
    ///
    /// `true` if the offset changed at all.
    pub fn set_vertical_offset(&mut self, row_offset: upos_type) -> bool {
        let mut r = false;
        self.scroll_to_cursor.set(false);
        r |= self.set_sub_row_offset(0);
        r |= self.vscroll.set_offset(row_offset as usize);
        r
    }

    /// Change the horizontal offset.
    ///
    /// There is no limit to this offset. If there is text-wrapping
    /// this offset will be ignored.
    ///
    /// Return
    ///
    /// `true` if the offset changed at all.
    pub fn set_horizontal_offset(&mut self, col_offset: upos_type) -> bool {
        self.scroll_to_cursor.set(false);
        self.hscroll.set_offset(col_offset as usize)
    }

    /// Scroll that the cursor is visible.
    ///
    /// This positioning happens with the next render.
    ///
    /// All move-fn do this automatically.
    pub fn scroll_cursor_to_visible(&mut self) {
        self.scroll_to_cursor.set(true);
    }

    /// Scrolls to make the given position visible.
    ///
    /// __Caveat__
    ///
    /// This function works correctly after the first render.
    pub fn scroll_to_pos(&mut self, pos: impl Into<TextPosition>) -> bool {
        let old_offset = self.clean_offset();

        let goto_pos = pos.into();

        'f: {
            match self.text_wrap {
                TextWrap::Shift => {
                    let offset = old_offset;

                    let height = self.rendered.height as upos_type;
                    let width = self.rendered.width as upos_type;
                    let width = if self.show_ctrl() || self.wrap_ctrl() {
                        width.saturating_sub(1)
                    } else {
                        width
                    };

                    let noy = if goto_pos.y < offset.y.saturating_sub(height) {
                        goto_pos.y.saturating_sub(height * 4 / 10)
                    } else if goto_pos.y < offset.y {
                        goto_pos.y
                    } else if goto_pos.y >= offset.y + 2 * height {
                        goto_pos.y.saturating_sub(height * 6 / 10)
                    } else if goto_pos.y >= offset.y + height {
                        goto_pos.y.saturating_sub(height.saturating_sub(1))
                    } else {
                        offset.y
                    };

                    let nox = if goto_pos.x < offset.shift_left.saturating_sub(width / 10) {
                        goto_pos.x.saturating_sub(width * 2 / 10)
                    } else if goto_pos.x < offset.shift_left {
                        goto_pos.x
                    } else if goto_pos.x >= offset.shift_left.saturating_add((width * 11) / 10) {
                        goto_pos.x.saturating_sub(width * 8 / 10)
                    } else if goto_pos.x >= offset.shift_left.saturating_add(width) {
                        goto_pos.x.saturating_sub(width) + 1
                    } else {
                        offset.shift_left
                    };

                    self.set_offset((nox, noy));
                    self.set_sub_row_offset(0);
                }
                TextWrap::Hard | TextWrap::Word(_) => {
                    let offset = old_offset;
                    let page = self.rendered.height as upos_type;

                    // // on visible or close by
                    // let scr = ScreenBounds {
                    //     sub_x: 0,
                    //     y: offset.y.saturating_sub(page),
                    //     page_height: 3 * page,
                    // };

                    self.fill_cache(
                        0,
                        offset.y.saturating_sub(page)
                            ..min(
                                offset.y.saturating_sub(page).saturating_add(3 * page),
                                self.len_lines(),
                            ),
                    );

                    if let Some(off_row) = self.stc_screen_row(
                        0,
                        offset.y.saturating_sub(page),
                        3 * page,
                        TextPosition::new(offset.sub_row_offset, offset.y),
                    ) {
                        if let Some(goto_pos_row) = self.stc_screen_row(
                            0,
                            offset.y.saturating_sub(page),
                            3 * page,
                            goto_pos,
                        ) {
                            if goto_pos_row < off_row
                                && goto_pos_row >= off_row.saturating_sub(page)
                            {
                                let n_offset_row = goto_pos_row;
                                let n_offset = self.stc_sub_row_offset(
                                    0,
                                    offset.y.saturating_sub(page),
                                    3 * page,
                                    n_offset_row,
                                );
                                self.set_offset((0, n_offset.y));
                                self.set_sub_row_offset(n_offset.x);
                                break 'f;
                            } else if goto_pos_row >= off_row + page
                                && goto_pos_row < off_row + 2 * page
                            {
                                let n_offset_row =
                                    goto_pos_row.saturating_sub(page.saturating_sub(1));
                                let n_offset = self.stc_sub_row_offset(
                                    0,
                                    offset.y.saturating_sub(page),
                                    3 * page,
                                    n_offset_row,
                                );
                                self.set_offset((0, n_offset.y));
                                self.set_sub_row_offset(n_offset.x);
                                break 'f;
                            } else if goto_pos_row >= off_row && goto_pos_row < off_row + page {
                                break 'f;
                            }
                        }
                    }

                    // long jump outside 3 full pages. center position.

                    // let alt_scr = ScreenBounds {
                    //     sub_x: 0,
                    //     y: goto_pos.y.saturating_sub(page),
                    //     page_height: 3 * page,
                    // };

                    self.fill_cache(
                        0,
                        goto_pos.y.saturating_sub(page)
                            ..min(
                                goto_pos.y.saturating_sub(page).saturating_add(3 * page),
                                self.len_lines(),
                            ),
                    );

                    if let Some(alt_goto_pos_row) =
                        self.stc_screen_row(0, goto_pos.y.saturating_sub(page), 3 * page, goto_pos)
                    {
                        let n_offset_row = alt_goto_pos_row.saturating_sub(page * 5 / 10);
                        let n_offset = self.stc_sub_row_offset(
                            0,
                            goto_pos.y.saturating_sub(page),
                            3 * page,
                            n_offset_row,
                        );
                        self.set_offset((0, n_offset.y));
                        self.set_sub_row_offset(n_offset.x);
                    } else {
                        self.set_offset((0, goto_pos.y));
                        self.set_sub_row_offset(0);
                    }
                }
            }
        }

        old_offset != self.clean_offset()
    }

    /// Scrolls to make the given row visible.
    ///
    /// Adjusts the offset just enough to make this happen.
    /// Does nothing if the position is already visible.
    ///
    /// __Return__
    ///
    /// `true` if the offset changed.
    pub fn scroll_to_row(&mut self, pos: upos_type) -> bool {
        self.scroll_to_cursor.set(false);

        match self.text_wrap {
            TextWrap::Shift => self.vscroll.scroll_to_pos(pos as usize),
            TextWrap::Hard | TextWrap::Word(_) => self
                .vscroll
                .set_offset(self.vscroll.limited_offset(pos as usize)),
        }
    }

    /// Scroll to make the given column visible.
    ///
    /// This scroll-offset is ignored if there is any text-wrapping.
    ///
    /// __Return__
    ///
    /// `true` if the offset changed.
    pub fn scroll_to_col(&mut self, pos: upos_type) -> bool {
        self.scroll_to_cursor.set(false);
        self.hscroll.set_offset(pos as usize)
    }

    /// Scroll up by `delta` rows.
    ///
    /// __Return__
    ///
    /// `true` if the offset changes.
    pub fn scroll_up(&mut self, delta: upos_type) -> bool {
        let mut r = false;
        if let Some(pos) = self.relative_screen_to_pos((0, -(delta as i16))) {
            r |= self.set_sub_row_offset(pos.x);
            r |= self.vscroll.set_offset(pos.y as usize);
        }
        r
    }

    /// Scroll down by `delta` rows.
    ///
    /// __Return__
    ///
    /// `true` if the offset changes.
    pub fn scroll_down(&mut self, delta: upos_type) -> bool {
        let mut r = false;
        if let Some(pos) = self.relative_screen_to_pos((0, delta as i16)) {
            r |= self.set_sub_row_offset(pos.x);
            r |= self.vscroll.set_offset(pos.y as usize);
        }
        r
    }

    /// Scroll left by `delta` columns.
    ///
    /// This ignores the max_offset, as that is never correct anyway.
    ///
    /// __Return__
    ///
    /// `true` if the offset changes.
    ///
    /// __Caveat__
    ///
    /// Does nothing if text-wrapping is active.
    pub fn scroll_left(&mut self, delta: upos_type) -> bool {
        if self.text_wrap == TextWrap::Shift {
            self.hscroll
                .set_offset(self.hscroll.offset.saturating_add(delta as usize))
        } else {
            false
        }
    }

    /// Scroll right by `delta` columns.
    ///
    /// This ignores the max_offset, as that is never correct anyway.
    ///
    /// __Return__
    ///
    /// `true`if the offset changes.
    ///
    /// __Caveat__
    ///
    /// Does nothing if text-wrapping is active.
    pub fn scroll_right(&mut self, delta: upos_type) -> bool {
        if self.text_wrap == TextWrap::Shift {
            self.hscroll
                .set_offset(self.hscroll.offset.saturating_sub(delta as usize))
        } else {
            false
        }
    }
}

impl HandleEvent<Event, Regular, TextOutcome> for TextAreaState {
    fn handle(&mut self, event: &Event, _keymap: Regular) -> TextOutcome {
        let mut r = if self.is_focused() {
            match event {
                ct_event!(key press c)
                | ct_event!(key press SHIFT-c)
                | ct_event!(key press CONTROL_ALT-c) => {
                    if self.insert_char(*c) {
                        TextOutcome::TextChanged
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(keycode press Tab) => {
                    // ignore tab from focus
                    if !self.focus.gained() && self.insert_tab() {
                        TextOutcome::TextChanged
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(keycode press SHIFT-BackTab) => {
                    // ignore tab from focus
                    if !self.focus.gained() && self.insert_backtab() {
                        TextOutcome::TextChanged
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(keycode press Enter) => {
                    if self.insert_newline() {
                        TextOutcome::TextChanged
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(keycode press Backspace) | ct_event!(keycode press SHIFT-Backspace) => {
                    if self.delete_prev_char() {
                        TextOutcome::TextChanged
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(keycode press Delete) | ct_event!(keycode press SHIFT-Delete) => {
                    if self.delete_next_char() {
                        TextOutcome::TextChanged
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(keycode press CONTROL-Backspace)
                | ct_event!(keycode press ALT-Backspace) => {
                    if self.delete_prev_word() {
                        TextOutcome::TextChanged
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(keycode press CONTROL-Delete) | ct_event!(keycode press ALT-Delete) => {
                    if self.delete_next_word() {
                        TextOutcome::TextChanged
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(key press CONTROL-'x') => {
                    if self.cut_to_clip() {
                        TextOutcome::TextChanged
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(key press CONTROL-'v') => {
                    if self.paste_from_clip() {
                        TextOutcome::TextChanged
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(paste v) => {
                    if !v.is_empty() && self.insert_str(v) {
                        TextOutcome::TextChanged
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(key press CONTROL-'d') => {
                    if self.duplicate_text() {
                        TextOutcome::TextChanged
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(key press CONTROL-'y') => {
                    if self.delete_line() {
                        TextOutcome::TextChanged
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(key press CONTROL-'z') => {
                    if self.undo() {
                        TextOutcome::TextChanged
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(key press CONTROL_SHIFT-'Z') => {
                    if self.redo() {
                        TextOutcome::TextChanged
                    } else {
                        TextOutcome::Unchanged
                    }
                }

                ct_event!(key release _)
                | ct_event!(key release SHIFT-_)
                | ct_event!(key release CONTROL_ALT-_)
                | ct_event!(keycode release Tab)
                | ct_event!(keycode release Enter)
                | ct_event!(keycode release Backspace)
                | ct_event!(keycode release Delete)
                | ct_event!(keycode release CONTROL-Backspace)
                | ct_event!(keycode release ALT-Backspace)
                | ct_event!(keycode release CONTROL-Delete)
                | ct_event!(key release CONTROL-'x')
                | ct_event!(key release CONTROL-'v')
                | ct_event!(key release CONTROL-'d')
                | ct_event!(key release CONTROL-'y')
                | ct_event!(key release CONTROL-'z')
                | ct_event!(key release CONTROL_SHIFT-'Z') => TextOutcome::Unchanged,
                _ => TextOutcome::Continue,
            }
        } else {
            TextOutcome::Continue
        };
        if r == TextOutcome::Continue {
            r = self.handle(event, ReadOnly);
        }
        r
    }
}

impl HandleEvent<Event, ReadOnly, TextOutcome> for TextAreaState {
    fn handle(&mut self, event: &Event, _keymap: ReadOnly) -> TextOutcome {
        let mut r = if self.is_focused() {
            match event {
                ct_event!(keycode press Left) => {
                    if self.move_left(1, false) {
                        TextOutcome::Changed
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(keycode press Right) => {
                    if self.move_right(1, false) {
                        TextOutcome::Changed
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(keycode press Up) => {
                    if self.move_up(1, false) {
                        TextOutcome::Changed
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(keycode press Down) => {
                    if self.move_down(1, false) {
                        TextOutcome::Changed
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(keycode press PageUp) => {
                    if self.move_up(self.vertical_page() as u16, false) {
                        TextOutcome::Changed
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(keycode press PageDown) => {
                    if self.move_down(self.vertical_page() as u16, false) {
                        TextOutcome::Changed
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(keycode press Home) => {
                    if self.move_to_line_start(false) {
                        TextOutcome::Changed
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(keycode press End) => {
                    if self.move_to_line_end(false) {
                        TextOutcome::Changed
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(keycode press CONTROL-Left) => {
                    if self.move_to_prev_word(false) {
                        TextOutcome::Changed
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(keycode press CONTROL-Right) => {
                    if self.move_to_next_word(false) {
                        TextOutcome::Changed
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(keycode press CONTROL-Up) => TextOutcome::Unchanged,
                ct_event!(keycode press CONTROL-Down) => TextOutcome::Unchanged,
                ct_event!(keycode press CONTROL-PageUp) => {
                    if self.move_to_screen_start(false) {
                        TextOutcome::Changed
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(keycode press CONTROL-PageDown) => {
                    if self.move_to_screen_end(false) {
                        TextOutcome::Changed
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(keycode press CONTROL-Home) => {
                    if self.move_to_start(false) {
                        TextOutcome::Changed
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(keycode press CONTROL-End) => {
                    if self.move_to_end(false) {
                        TextOutcome::Changed
                    } else {
                        TextOutcome::Unchanged
                    }
                }

                ct_event!(keycode press ALT-Left) => {
                    if self.scroll_left(1) {
                        TextOutcome::Changed
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(keycode press ALT-Right) => {
                    if self.scroll_right(1) {
                        TextOutcome::Changed
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(keycode press ALT-Up) => {
                    if self.scroll_up(1) {
                        TextOutcome::Changed
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(keycode press ALT-Down) => {
                    if self.scroll_down(1) {
                        TextOutcome::Changed
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(keycode press ALT-PageUp) => {
                    if self.scroll_up(max(self.vertical_page() / 2, 1)) {
                        TextOutcome::Changed
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(keycode press ALT-PageDown) => {
                    if self.scroll_down(max(self.vertical_page() / 2, 1)) {
                        TextOutcome::Changed
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(keycode press ALT_SHIFT-PageUp) => {
                    if self.scroll_left(max(self.horizontal_page() / 5, 1)) {
                        TextOutcome::Changed
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(keycode press ALT_SHIFT-PageDown) => {
                    if self.scroll_right(max(self.horizontal_page() / 5, 1)) {
                        TextOutcome::Changed
                    } else {
                        TextOutcome::Unchanged
                    }
                }

                ct_event!(keycode press SHIFT-Left) => {
                    if self.move_left(1, true) {
                        TextOutcome::Changed
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(keycode press SHIFT-Right) => {
                    if self.move_right(1, true) {
                        TextOutcome::Changed
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(keycode press SHIFT-Up) => {
                    if self.move_up(1, true) {
                        TextOutcome::Changed
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(keycode press SHIFT-Down) => {
                    if self.move_down(1, true) {
                        TextOutcome::Changed
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(keycode press SHIFT-PageUp) => {
                    if self.move_up(self.vertical_page() as u16, true) {
                        TextOutcome::Changed
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(keycode press SHIFT-PageDown) => {
                    if self.move_down(self.vertical_page() as u16, true) {
                        TextOutcome::Changed
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(keycode press SHIFT-Home) => {
                    if self.move_to_line_start(true) {
                        TextOutcome::Changed
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(keycode press SHIFT-End) => {
                    if self.move_to_line_end(true) {
                        TextOutcome::Changed
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(keycode press CONTROL_SHIFT-Left) => {
                    if self.move_to_prev_word(true) {
                        TextOutcome::Changed
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(keycode press CONTROL_SHIFT-Right) => {
                    if self.move_to_next_word(true) {
                        TextOutcome::Changed
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(keycode press CONTROL_SHIFT-Home) => {
                    if self.move_to_start(true) {
                        TextOutcome::Changed
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(keycode press CONTROL_SHIFT-End) => {
                    if self.move_to_end(true) {
                        TextOutcome::Changed
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(key press CONTROL-'a') => {
                    if self.select_all() {
                        TextOutcome::Changed
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(key press CONTROL-'c') => {
                    if self.copy_to_clip() {
                        TextOutcome::Changed
                    } else {
                        TextOutcome::Unchanged
                    }
                }

                ct_event!(keycode press F(3)) => {
                    if self.move_to_next_match() {
                        TextOutcome::Changed
                    } else {
                        TextOutcome::Unchanged
                    }
                }
                ct_event!(keycode press SHIFT-F(3)) => {
                    if self.move_to_prev_match() {
                        TextOutcome::Changed
                    } else {
                        TextOutcome::Unchanged
                    }
                }

                ct_event!(keycode release Left)
                | ct_event!(keycode release Right)
                | ct_event!(keycode release Up)
                | ct_event!(keycode release Down)
                | ct_event!(keycode release PageUp)
                | ct_event!(keycode release PageDown)
                | ct_event!(keycode release Home)
                | ct_event!(keycode release End)
                | ct_event!(keycode release CONTROL-Left)
                | ct_event!(keycode release CONTROL-Right)
                | ct_event!(keycode release CONTROL-Up)
                | ct_event!(keycode release CONTROL-Down)
                | ct_event!(keycode release CONTROL-PageUp)
                | ct_event!(keycode release CONTROL-PageDown)
                | ct_event!(keycode release CONTROL-Home)
                | ct_event!(keycode release CONTROL-End)
                | ct_event!(keycode release ALT-Left)
                | ct_event!(keycode release ALT-Right)
                | ct_event!(keycode release ALT-Up)
                | ct_event!(keycode release ALT-Down)
                | ct_event!(keycode release ALT-PageUp)
                | ct_event!(keycode release ALT-PageDown)
                | ct_event!(keycode release ALT_SHIFT-PageUp)
                | ct_event!(keycode release ALT_SHIFT-PageDown)
                | ct_event!(keycode release SHIFT-Left)
                | ct_event!(keycode release SHIFT-Right)
                | ct_event!(keycode release SHIFT-Up)
                | ct_event!(keycode release SHIFT-Down)
                | ct_event!(keycode release SHIFT-PageUp)
                | ct_event!(keycode release SHIFT-PageDown)
                | ct_event!(keycode release SHIFT-Home)
                | ct_event!(keycode release SHIFT-End)
                | ct_event!(keycode release CONTROL_SHIFT-Left)
                | ct_event!(keycode release CONTROL_SHIFT-Right)
                | ct_event!(keycode release CONTROL_SHIFT-Home)
                | ct_event!(keycode release CONTROL_SHIFT-End)
                | ct_event!(key release CONTROL-'a')
                | ct_event!(key release CONTROL-'c') => TextOutcome::Unchanged,
                _ => TextOutcome::Continue,
            }
        } else {
            TextOutcome::Continue
        };

        if r == TextOutcome::Continue {
            r = self.handle(event, MouseOnly);
        }
        r
    }
}

impl HandleEvent<Event, MouseOnly, TextOutcome> for TextAreaState {
    fn handle(&mut self, event: &Event, _keymap: MouseOnly) -> TextOutcome {
        if self.is_obscured() {
            return TextOutcome::Continue;
        }

        self.focus.set_dragging(false);

        let r = match event {
            ct_event!(mouse any for m) if self.mouse.drag(self.inner, m) => {
                let cx = m.column as i16 - self.inner.x as i16;
                let cy = m.row as i16 - self.inner.y as i16;
                if self.set_screen_cursor((cx, cy), true) {
                    TextOutcome::Changed
                } else {
                    TextOutcome::Unchanged
                }
            }
            ct_event!(mouse any for m) if self.mouse.drag2(self.inner, m, KeyModifiers::ALT) => {
                let cx = m.column as i16 - self.inner.x as i16;
                let cy = m.row as i16 - self.inner.y as i16;
                if self.set_screen_cursor_words((cx, cy), true) {
                    TextOutcome::Changed
                } else {
                    TextOutcome::Unchanged
                }
            }
            ct_event!(mouse any for m) if self.mouse.doubleclick(self.inner, m) => {
                if let Some(test) = self.screen_to_pos((m.column, m.row)) {
                    let start = self.word_start(test);
                    let end = self.word_end(test);
                    if self.set_selection(start, end) {
                        TextOutcome::Changed
                    } else {
                        TextOutcome::Unchanged
                    }
                } else {
                    TextOutcome::Unchanged
                }
            }
            ct_event!(mouse down Left for column,row) => {
                if self.inner.contains((*column, *row).into()) {
                    let cx = (column - self.inner.x) as i16;
                    let cy = (row - self.inner.y) as i16;
                    if self.set_screen_cursor((cx, cy), false) {
                        TextOutcome::Changed
                    } else {
                        TextOutcome::Unchanged
                    }
                } else {
                    TextOutcome::Continue
                }
            }
            ct_event!(mouse down SHIFT-Left for column,row) => {
                if self.inner.contains((*column, *row).into()) {
                    let cx = (column - self.inner.x) as i16;
                    let cy = (row - self.inner.y) as i16;
                    if self.set_screen_cursor((cx, cy), true) {
                        TextOutcome::Changed
                    } else {
                        TextOutcome::Unchanged
                    }
                } else {
                    TextOutcome::Continue
                }
            }
            ct_event!(mouse down CONTROL-Left for column,row) => {
                if self.inner.contains((*column, *row).into()) {
                    let cx = (column - self.inner.x) as i16;
                    let cy = (row - self.inner.y) as i16;
                    if self.set_screen_cursor((cx, cy), true) {
                        TextOutcome::Changed
                    } else {
                        TextOutcome::Unchanged
                    }
                } else {
                    TextOutcome::Continue
                }
            }
            ct_event!(mouse down ALT-Left for column,row) => {
                if self.inner.contains((*column, *row).into()) {
                    let cx = (column - self.inner.x) as i16;
                    let cy = (row - self.inner.y) as i16;
                    if self.set_screen_cursor_words((cx, cy), true) {
                        TextOutcome::Changed
                    } else {
                        TextOutcome::Unchanged
                    }
                } else {
                    TextOutcome::Continue
                }
            }
            _ => TextOutcome::Continue,
        };

        self.focus.set_dragging(self.mouse.is_drag());

        let mut sas = ScrollAreaState::new()
            .area(self.inner)
            .h_scroll(&mut self.hscroll)
            .v_scroll(&mut self.vscroll)
            .focus(&self.focus);
        let s = match sas.handle(event, MouseOnly) {
            ScrollOutcome::Up(v) => {
                if self.scroll_up(v as upos_type) {
                    TextOutcome::Changed
                } else {
                    TextOutcome::Continue
                }
            }
            ScrollOutcome::Down(v) => {
                if self.scroll_down(v as upos_type) {
                    TextOutcome::Changed
                } else {
                    TextOutcome::Continue
                }
            }
            ScrollOutcome::Left(v) => {
                if self.scroll_left(v as upos_type) {
                    TextOutcome::Changed
                } else {
                    TextOutcome::Continue
                }
            }
            ScrollOutcome::Right(v) => {
                if self.scroll_right(v as upos_type) {
                    TextOutcome::Changed
                } else {
                    TextOutcome::Continue
                }
            }
            ScrollOutcome::VPos(v) => {
                if self.scroll_to_row(v as upos_type) {
                    TextOutcome::Changed
                } else {
                    TextOutcome::Continue
                }
            }
            ScrollOutcome::HPos(v) => {
                if self.scroll_to_col(v as upos_type) {
                    TextOutcome::Changed
                } else {
                    TextOutcome::Continue
                }
            }
            _ => TextOutcome::Continue,
        };

        max(r, s)
    }
}

/// Handle all events.
/// Text events are only processed if focus is true.
/// Mouse events are processed if they are in range.
pub fn handle_events(state: &mut TextAreaState, focus: bool, event: &Event) -> TextOutcome {
    state.focus.set(focus);
    state.handle(event, Regular)
}

/// Handle only navigation events.
/// Text events are only processed if focus is true.
/// Mouse events are processed if they are in range.
pub fn handle_readonly_events(
    state: &mut TextAreaState,
    focus: bool,
    event: &Event,
) -> TextOutcome {
    state.focus.set(focus);
    state.handle(event, ReadOnly)
}

/// Handle only mouse-events.
pub fn handle_mouse_events(state: &mut TextAreaState, event: &Event) -> TextOutcome {
    state.handle(event, MouseOnly)
}

#[cfg(test)]
mod test {
    use crate::text_area::{TextAreaState, TextWrap};
    use crate::{TextPosition, upos_type};
    use ratatui_core::layout::Size;
    use std::cmp::min;

    #[test]
    fn test_glyph1() {
        let mut s = TextAreaState::new();
        s.rendered = Size::new(40, 10);
        s.text_wrap = TextWrap::Shift;

        let offset = s.clean_offset();
        let page_rows = offset.y
            ..min(
                offset.y + s.rendered.height as upos_type,
                s.value.len_lines(),
            );

        let mut it = s
            .glyphs2(offset.shift_left, offset.sub_row_offset, page_rows)
            .expect("valid");
        assert_eq!(it.next(), None);
    }

    #[test]
    fn test_glyph2() {
        let mut s = TextAreaState::new();
        s.set_text(" ");
        s.rendered = Size::new(40, 10);
        s.text_wrap = TextWrap::Shift;

        let offset = s.clean_offset();
        let page_rows = offset.y
            ..min(
                offset.y + s.rendered.height as upos_type,
                s.value.len_lines(),
            );

        assert_eq!(s.len_lines(), 1);

        let mut it = s
            .glyphs2(offset.shift_left, offset.sub_row_offset, page_rows)
            .expect("valid");
        assert_eq!(it.next().expect("glyph").pos(), TextPosition::new(0, 0));
        // assert_eq!(it.next().expect("glyph").pos(), TextPosition::new(1, 0));
        assert_eq!(it.next(), None);
    }
}
