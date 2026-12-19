//!
//! A list widget.
//!
//! Supports all of ratatui's List features and adds
//! * different selection models.
//! * exact navigation for lists with varying row-heights.
//!
//! __Limitations__
//!
//! A single item is limited to 255 rows.
//!

use crate::_private::NonExhaustive;
use crate::event::util::MouseFlags;
use crate::list::selection::{RowSelection, RowSetSelection};
use crate::text::HasScreenCursor;
use crate::util::{fallback_select_style, revert_style};
use rat_event::util::row_at;
use rat_event::{HandleEvent, MouseOnly, Outcome, Regular};
use rat_focus::{FocusBuilder, FocusFlag, HasFocus};
use rat_reloc::{RelocatableState, relocate_areas};
use rat_scrolled::{Scroll, ScrollArea, ScrollAreaState, ScrollState, ScrollStyle};
use ratatui_core::buffer::Buffer;
use ratatui_core::layout::Rect;
use ratatui_core::style::Style;
use ratatui_core::text::{Line, Text};
use ratatui_core::widgets::{StatefulWidget, Widget};
use ratatui_crossterm::crossterm::event::Event;
use ratatui_widgets::block::Block;
use ratatui_widgets::list::ListDirection;
use ratatui_widgets::table::HighlightSpacing;
use std::cmp::min;
use std::collections::HashSet;
use std::marker::PhantomData;
use std::mem;

/// Trait for list-selection.
pub trait ListSelection {
    /// Number of selected rows.
    fn count(&self) -> usize;

    /// Is selected.
    fn is_selected(&self, n: usize) -> bool;

    /// Selection lead.
    fn lead_selection(&self) -> Option<usize>;

    /// Scroll the selection instead of the offset.
    fn scroll_selected(&self) -> bool {
        false
    }

    /// Validate the selected row against the number of rows.
    #[allow(unused_variables)]
    fn validate_rows(&mut self, rows: usize) {}

    /// Correct the selection for added items.
    #[allow(unused_variables)]
    fn items_added(&mut self, pos: usize, n: usize) {}

    /// Correct the selection for removed items.
    #[allow(unused_variables)]
    fn items_removed(&mut self, pos: usize, n: usize, rows: usize) {}
}

#[derive(Debug, Clone)]
enum ListData<'a> {
    Empty,
    RowHeights(Vec<u8>),
    Plain(usize, u8),
    Data(Vec<ListItem<'a>>),
}

/// List widget.
///
/// Fully compatible with ratatui List.
/// Adds Scroll, selection models, and event-handling.
#[derive(Debug, Default, Clone)]
pub struct List<'a, Selection = RowSelection> {
    items: ListData<'a>,

    style: Style,
    block: Option<Block<'a>>,
    scroll: Option<Scroll<'a>>,
    scroll_padding: usize,
    varying_heights: bool,

    select_style: Option<Style>,
    focus_style: Option<Style>,
    direction: ListDirection,
    highlight_spacing: HighlightSpacing,
    highlight_symbol: Option<Line<'a>>,
    repeat_highlight_symbol: bool,
    highlight_style: Option<Style>,

    _phantom: PhantomData<Selection>,
}

#[derive(Debug, Default, Clone, Eq, PartialEq, Hash)]
pub struct ListItem<'a> {
    pub(crate) content: Text<'a>,
    pub(crate) style: Style,
}

/// Collected styles.
#[derive(Debug, Clone)]
pub struct ListStyle {
    /// Style
    pub style: Style,
    /// List Block
    pub block: Option<Block<'static>>,
    /// Border
    pub border_style: Option<Style>,
    /// Title
    pub title_style: Option<Style>,
    /// Scroll
    pub scroll: Option<ScrollStyle>,

    /// Always show some items above and below the selection.
    pub scroll_padding: Option<usize>,

    /// Style for selection
    pub select: Option<Style>,
    /// Style for selection when focused.
    pub focus: Option<Style>,

    /// Selection marker.
    pub highlight_spacing: Option<HighlightSpacing>,
    /// Selection marker.
    pub highlight_symbol: Option<&'static str>,
    /// Selection marker.
    pub repeat_highlight_symbol: Option<bool>,
    /// Selection marker.
    pub highlight_style: Option<Style>,

    pub non_exhaustive: NonExhaustive,
}

/// Stores row-heights in the state.
#[derive(Debug, Clone)]
pub enum RowHeights {
    /// One row-height for all the list-items.
    Uniform(u8),
    /// Each list-item has its own row-height.
    Varying(Vec<u8>),
}

impl Default for RowHeights {
    fn default() -> Self {
        RowHeights::Uniform(1)
    }
}

impl RowHeights {
    pub(crate) fn clear(&mut self) {
        match self {
            RowHeights::Uniform(_) => {}
            RowHeights::Varying(h) => h.clear(),
        }
    }

    pub(crate) fn push(&mut self, row_height: u8, varying: bool) {
        if varying {
            match self {
                RowHeights::Uniform(_) => {
                    *self = RowHeights::Varying(vec![row_height]);
                }
                RowHeights::Varying(h) => h.push(row_height),
            }
        } else {
            *self = RowHeights::Uniform(row_height);
        }
    }

    pub(crate) fn items_added(&mut self, pos: usize, n: usize) {
        match self {
            RowHeights::Uniform(_) => {}
            RowHeights::Varying(h) => {
                if pos <= h.len() {
                    for _ in 0..n {
                        h.insert(pos, 1);
                    }
                }
            }
        }
    }

    pub(crate) fn items_added_with_heights(&mut self, pos: usize, height: &[u8]) {
        match self {
            RowHeights::Uniform(_) => {}
            RowHeights::Varying(h) => {
                if pos <= h.len() {
                    h.splice(pos..pos, height.iter().copied());
                }
            }
        }
    }

    pub(crate) fn items_removed(&mut self, pos: usize, n: usize) {
        match self {
            RowHeights::Uniform(_) => {}
            RowHeights::Varying(h) => {
                if pos < h.len() {
                    if pos + n < h.len() {
                        h.drain(pos..pos + n);
                    } else {
                        h.drain(pos..);
                    }
                }
            }
        }
    }
}

/// State & event handling.
#[derive(Debug)]
pub struct ListState<Selection = RowSelection> {
    /// Total area
    /// __readonly__. renewed for each render.
    pub area: Rect,
    /// Area inside the block.
    /// __readonly__. renewed for each render.
    pub inner: Rect,
    /// Areas for the rows, including highlight markers.
    /// __readonly__. renewed for each render.
    pub row_areas: Vec<Rect>,
    /// Areas for the rendered data, excluding highlight markers.
    /// __readonly__. renewed for each render.
    pub widget_areas: Vec<Rect>,
    /// Row heights for all list rows.
    /// __readonly__. renewed for each render.
    pub row_heights: RowHeights,
    /// Scroll padding.
    /// __readonly__. renewed for each render.
    pub scroll_padding: usize,
    /// Widget direction.
    /// __readonly__. renewed for each render.
    pub direction: ListDirection,

    /// Length in items.
    /// __mostly readonly__. renewed for each render.
    pub rows: usize,
    /// Offset etc.
    /// __read+write__
    pub scroll: ScrollState,

    /// Focus
    /// __read+write__
    pub focus: FocusFlag,
    /// Selection model
    /// __read+write__
    pub selection: Selection,

    /// Helper for mouse events.
    /// __used for mouse interaction__
    pub mouse: MouseFlags,

    pub non_exhaustive: NonExhaustive,
}

impl Default for ListData<'_> {
    fn default() -> Self {
        Self::Empty
    }
}

impl<'a> ListData<'a> {
    fn into_iter(self) -> ListDataIter<'a> {
        ListDataIter { n: 0, data: self }
    }

    fn rev_iter(&'a self) -> RevListDataIter<'a> {
        RevListDataIter {
            n: match self {
                ListData::Empty => 0,
                ListData::RowHeights(v) => v.len(),
                ListData::Plain(n, _) => *n,
                ListData::Data(v) => v.len(),
            },
            data: self,
        }
    }
}

struct ListDataIter<'a> {
    n: usize,
    data: ListData<'a>,
}

impl<'a> Iterator for ListDataIter<'a> {
    type Item = (Option<ListItem<'a>>, u8);

    fn next(&mut self) -> Option<Self::Item> {
        let (r, n) = match &mut self.data {
            ListData::Empty => (None, self.n),
            ListData::RowHeights(v) => {
                if let Some(a) = v.get(self.n) {
                    (Some((None, *a)), self.n + 1)
                } else {
                    (None, self.n)
                }
            }
            ListData::Plain(n, row_height) => {
                if self.n < *n {
                    (Some((None, *row_height)), self.n + 1)
                } else {
                    (None, self.n)
                }
            }
            ListData::Data(v) => {
                if let Some(a) = v.get_mut(self.n) {
                    let a = mem::take(a);
                    let h = u8::try_from(a.height()).unwrap_or(u8::MAX);
                    (Some((Some(a), h)), self.n + 1)
                } else {
                    (None, self.n)
                }
            }
        };
        self.n = n;
        r
    }
}

struct RevListDataIter<'a> {
    n: usize,
    data: &'a ListData<'a>,
}

impl<'a> Iterator for RevListDataIter<'a> {
    type Item = u8;

    fn next(&mut self) -> Option<Self::Item> {
        if self.n == 0 {
            return None;
        }

        self.n -= 1;

        match self.data {
            ListData::Empty => unreachable!(),
            ListData::RowHeights(v) => Some(v[self.n]),
            ListData::Plain(_, row_height) => Some(*row_height),
            ListData::Data(v) => {
                let a = &v[self.n];
                let h = u8::try_from(a.height()).unwrap_or(u8::MAX);
                Some(h)
            }
        }
    }
}

impl Default for ListStyle {
    fn default() -> Self {
        Self {
            style: Default::default(),
            block: Default::default(),
            border_style: Default::default(),
            title_style: Default::default(),
            scroll: Default::default(),
            scroll_padding: Default::default(),
            select: Default::default(),
            focus: Default::default(),
            highlight_spacing: Default::default(),
            highlight_symbol: Default::default(),
            repeat_highlight_symbol: Default::default(),
            highlight_style: Default::default(),
            non_exhaustive: NonExhaustive,
        }
    }
}

impl<'a> ListItem<'a> {
    /// Creates a new [`ListItem`]
    /// The `content` parameter accepts any value that can be converted into [`Text`].
    pub fn new<T>(content: T) -> Self
    where
        T: Into<Text<'a>>,
    {
        Self {
            content: content.into(),
            style: Style::default(),
        }
    }

    /// Sets the item style.
    pub fn style<S: Into<Style>>(mut self, style: S) -> Self {
        self.style = style.into();
        self
    }

    /// Returns the item height.
    pub fn height(&self) -> usize {
        self.content.height()
    }

    /// Returns the max width of all the lines
    pub fn width(&self) -> usize {
        self.content.width()
    }
}

impl<'a, T> From<T> for ListItem<'a>
where
    T: Into<Text<'a>>,
{
    fn from(value: T) -> Self {
        Self::new(value)
    }
}

impl<'a, Selection> List<'a, Selection> {
    /// New list.
    pub fn new<T>(items: T) -> Self
    where
        T: IntoIterator,
        T::Item: Into<ListItem<'a>>,
    {
        let items = items.into_iter().map(|v| v.into()).collect();

        Self {
            block: Default::default(),
            scroll: Default::default(),
            items: ListData::Data(items),
            style: Default::default(),
            select_style: Default::default(),
            focus_style: Default::default(),
            direction: Default::default(),
            highlight_spacing: Default::default(),
            highlight_symbol: Default::default(),
            repeat_highlight_symbol: Default::default(),
            highlight_style: Default::default(),
            scroll_padding: Default::default(),
            varying_heights: Default::default(),
            _phantom: Default::default(),
        }
    }

    /// Set only the number of items for the list, doesn't render
    /// any content. Uses a default row-height 1 for the layout
    /// calculations.
    ///
    /// This overwrites anything set with [items](Self::items) or
    /// [item_heights](Self::items_heights)
    pub fn rows(mut self, n: usize) -> Self {
        self.items = match self.items {
            ListData::Plain(_, row_height) => ListData::Plain(n, row_height),
            _ => ListData::Plain(n, 1),
        };
        self
    }

    /// Sets the row-height for a list defined with [rows](Self::rows).
    ///
    /// This call is ignored for any other variant.
    pub fn row_height(mut self, row_height: u8) -> Self {
        self.items = match self.items {
            ListData::Empty => ListData::Plain(0, row_height),
            ListData::Plain(n, _) => ListData::Plain(n, row_height),
            v => v,
        };
        self
    }

    /// Set only the heights for each individual list-item, doesn't
    /// render any content.
    ///
    /// This overwrites anything set with [items](Self::items) or
    /// [rows](Self::rows)
    pub fn items_heights<T>(mut self, items: T) -> Self
    where
        T: IntoIterator<Item = u8>,
    {
        let items = items.into_iter();
        self.items = ListData::RowHeights(items.collect());
        self
    }

    /// Set items and renders the list-items.
    ///
    /// This overwrites anything set with [item_heights](Self::items_heights) or
    /// [rows](Self::rows)
    pub fn items<T>(mut self, items: T) -> Self
    where
        T: IntoIterator,
        T::Item: Into<ListItem<'a>>,
    {
        let items = items.into_iter().map(|v| v.into()).collect();
        self.items = ListData::Data(items);
        self
    }

    /// Border support.
    #[inline]
    pub fn block(mut self, block: Block<'a>) -> Self {
        self.block = Some(block);
        self.block = self.block.map(|v| v.style(self.style));
        self
    }

    /// Scroll support.
    #[inline]
    pub fn scroll(mut self, scroll: Scroll<'a>) -> Self {
        self.scroll = Some(scroll);
        self
    }

    /// Set all styles.
    #[inline]
    pub fn styles_opt(self, styles: Option<ListStyle>) -> Self {
        if let Some(styles) = styles {
            self.styles(styles)
        } else {
            self
        }
    }

    /// Set all styles.
    #[inline]
    pub fn styles(mut self, styles: ListStyle) -> Self {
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
            self.scroll = self.scroll.map(|v| v.styles(styles));
        }
        if let Some(scroll_padding) = styles.scroll_padding {
            self.scroll_padding = scroll_padding;
        }

        if styles.select.is_some() {
            self.select_style = styles.select;
        }
        if styles.focus.is_some() {
            self.focus_style = styles.focus;
        }
        if let Some(highlight_spacing) = styles.highlight_spacing {
            self.highlight_spacing = highlight_spacing;
        }
        if let Some(highlight_symbol) = styles.highlight_symbol {
            self.highlight_symbol = Some(highlight_symbol.into());
        }
        if let Some(repeat_highlight_symbol) = styles.repeat_highlight_symbol {
            self.repeat_highlight_symbol = repeat_highlight_symbol;
        }
        if let Some(highlight_style) = styles.highlight_style {
            self.highlight_style = Some(highlight_style);
        }
        self
    }

    /// Base style
    #[inline]
    pub fn style<S: Into<Style>>(mut self, style: S) -> Self {
        self.style = style.into();
        self.block = self.block.map(|v| v.style(self.style));
        self
    }

    /// Select style.
    #[inline]
    pub fn select_style<S: Into<Style>>(mut self, select_style: S) -> Self {
        self.select_style = Some(select_style.into());
        self
    }

    /// Focused style.
    #[inline]
    pub fn focus_style<S: Into<Style>>(mut self, focus_style: S) -> Self {
        self.focus_style = Some(focus_style.into());
        self
    }

    /// If your list uses varying row-heights for each row
    /// calculating the correct offset to show a specific
    /// item will fail.
    ///
    /// With this flag the row-height for each row is
    /// stored as part of the state.
    pub fn varying_heights(mut self, varying: bool) -> Self {
        self.varying_heights = varying;
        self
    }

    /// Defines the direction how the items are displayed.
    ///
    /// With bottom to top, the item at offset is rendered at
    /// the bottom of the area and moves up for the next items.
    /// Navigation with the arrow keys will also reverse and
    /// follows the screen directions.
    #[inline]
    pub fn direction(mut self, direction: ListDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Set the symbol to be displayed in front of the selected item.
    /// By default, there are no highlight symbol.
    #[inline]
    pub fn highlight_symbol<L: Into<Line<'a>>>(mut self, highlight_symbol: L) -> Self {
        self.highlight_symbol = Some(highlight_symbol.into());
        self
    }

    /// Separate style for the highlight symbol.
    ///
    /// When no set the symbol uses the list-style and the select-style.
    #[inline]
    pub fn highlight_style<S: Into<Style>>(mut self, style: S) -> Self {
        self.highlight_style = Some(style.into());
        self
    }

    /// Set whether to repeat the highlight symbol and style over
    /// selected multi-line items.
    /// This is false by default.
    #[inline]
    pub fn repeat_highlight_symbol(mut self, repeat: bool) -> Self {
        self.repeat_highlight_symbol = repeat;
        self
    }

    /// Set when to show the highlight spacing
    ///
    /// The highlight spacing is the spacing that is allocated for
    /// the selection symbol (if enabled) and is used to shift the
    /// list when an item is selected. This method allows you to
    /// configure when this spacing is allocated.
    ///
    /// * HighlightSpacing::Always will always allocate the spacing,
    ///   regardless of whether an item is selected or not. This means
    ///   that the table will never change size, regardless of if an
    ///   item is selected or not.
    /// * HighlightSpacing::WhenSelected will only allocate the
    ///   spacing if an item is selected. This means that the table
    ///   will shift when an item is selected. This is the default
    ///   setting for backwards compatibility, but it is recommended
    ///   to use HighlightSpacing::Always for a better user experience.
    /// * HighlightSpacing::Never will never allocate the spacing,
    ///   regardless of whether an item is selected or not. This means
    ///   that the highlight symbol will never be drawn.
    pub fn highlight_spacing(mut self, value: HighlightSpacing) -> Self {
        self.highlight_spacing = value;
        self
    }

    /// Sets the number of *rows* at the start and end of the list
    /// that should be kept visible.
    ///
    /// __Note__
    ///
    /// This differs to ratatui's list which notes this as `items`.
    ///
    pub fn scroll_padding(mut self, padding: usize) -> Self {
        self.scroll_padding = padding;
        self
    }

    /// Number of items.
    #[inline]
    pub fn len(&self) -> usize {
        match &self.items {
            ListData::Empty => 0,
            ListData::RowHeights(v) => v.len(),
            ListData::Plain(n, _) => *n,
            ListData::Data(v) => v.len(),
        }
    }

    /// Empty?
    #[inline]
    pub fn is_empty(&self) -> bool {
        match &self.items {
            ListData::Empty => true,
            ListData::RowHeights(v) => v.is_empty(),
            ListData::Plain(n, _) => *n == 0,
            ListData::Data(v) => v.is_empty(),
        }
    }

    /// Inherent width
    pub fn width(&self) -> u16 {
        let sa = ScrollArea::new()
            .block(self.block.as_ref())
            .h_scroll(None)
            .v_scroll(self.scroll.as_ref());
        let block_padding = sa.padding();

        let is_highlight = match self.highlight_spacing {
            HighlightSpacing::Always => true,
            HighlightSpacing::WhenSelected => true,
            HighlightSpacing::Never => false,
        };
        let highlight_width = if let Some(highlight_symbol) = &self.highlight_symbol
            && is_highlight
        {
            highlight_symbol.width() as u16
        } else {
            0
        };

        let item_width = match &self.items {
            ListData::Empty => 0,
            ListData::RowHeights(_) => 0,
            ListData::Plain(_, _) => 0,
            ListData::Data(v) => {
                u16::try_from(v.iter().map(|v| v.width()).max().unwrap_or(0)).unwrap_or(u16::MAX)
            }
        };

        highlight_width + item_width + block_padding.left + block_padding.right
    }

    /// Inherent height
    pub fn height(&self) -> u16 {
        let sa = ScrollArea::new()
            .block(self.block.as_ref())
            .h_scroll(None)
            .v_scroll(self.scroll.as_ref());
        let block_padding = sa.padding();

        let height = match &self.items {
            ListData::Empty => 0,
            ListData::RowHeights(v) => {
                let s = v.iter().map(|v| (*v) as u32).sum::<u32>();
                u16::try_from(s).unwrap_or(u16::MAX)
            }
            ListData::Plain(n, row_height) => {
                u16::try_from((*n) * (*row_height) as usize).unwrap_or(u16::MAX)
            }
            ListData::Data(v) => {
                let mut height = 0u16;
                for item in v {
                    height = height
                        .saturating_add(u8::try_from(item.height()).unwrap_or(u8::MAX) as u16);
                }
                height
            }
        };

        height + block_padding.top + block_padding.bottom
    }
}

impl<'a, Item, Selection> FromIterator<Item> for List<'a, Selection>
where
    Item: Into<ListItem<'a>>,
{
    fn from_iter<Iter: IntoIterator<Item = Item>>(iter: Iter) -> Self {
        Self::new(iter)
    }
}

impl<Selection: ListSelection> StatefulWidget for List<'_, Selection> {
    type State = ListState<Selection>;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        render_list(self, area, buf, state)
    }
}

fn render_list<Selection: ListSelection>(
    mut widget: List<'_, Selection>,
    area: Rect,
    buf: &mut Buffer,
    state: &mut ListState<Selection>,
) {
    state.rows = match &widget.items {
        ListData::Empty => 0,
        ListData::RowHeights(v) => v.len(),
        ListData::Plain(n, _) => *n,
        ListData::Data(v) => v.len(),
    };
    state.area = area;
    state.selection.validate_rows(state.rows);
    state.scroll_padding = widget.scroll_padding;
    state.direction = widget.direction;

    let sa = ScrollArea::new()
        .style(widget.style)
        .block(widget.block.as_ref())
        .v_scroll(widget.scroll.as_ref());
    state.inner = sa.inner(area, None, Some(&state.scroll));
    sa.render(
        area,
        buf,
        &mut ScrollAreaState::new().v_scroll(&mut state.scroll),
    );

    // max_offset
    let mut n = 0;
    let mut height = 0;
    for h in widget.items.rev_iter() {
        height += h as u16;
        if n > 0 && height > state.inner.height {
            break;
        }
        n += 1;
    }
    state.scroll.set_max_offset(state.rows.saturating_sub(n));

    let (high_layout, item_layout) = layout_columns(&widget, state.inner, state);

    let focus_style = widget.focus_style.unwrap_or(revert_style(widget.style));
    let select_style = widget
        .select_style
        .unwrap_or(fallback_select_style(widget.style));
    let (style, select_style) = if state.is_focused() {
        (widget.style, focus_style)
    } else {
        (widget.style, select_style)
    };

    state.row_areas.clear();
    state.widget_areas.clear();
    state.row_heights.clear();
    state.scroll.page_len = 0;

    // establish fixed height.
    if !widget.varying_heights {
        let row_height = match &widget.items {
            ListData::Empty => Some(1),
            ListData::RowHeights(v) => v.first().copied(),
            ListData::Plain(_, row_height) => Some(*row_height),
            ListData::Data(v) => v
                .first()
                .map(|v| u8::try_from(v.height()).unwrap_or(u8::MAX)),
        };
        if let Some(row_height) = row_height {
            state.row_heights.push(row_height, widget.varying_heights);
        } else {
            state.row_heights.push(1, widget.varying_heights);
        }
    }

    if widget.direction == ListDirection::TopToBottom {
        let mut row_y = state.inner.y;
        let items = mem::replace(&mut widget.items, ListData::Empty);
        for (row, (item, row_height)) in items.into_iter().enumerate() {
            if widget.varying_heights {
                state.row_heights.push(row_height, widget.varying_heights);
            };

            if row < state.offset() || row_y >= state.inner.bottom() {
                continue;
            }

            let row_area = Rect::new(
                state.inner.x, //
                row_y,
                state.inner.width,
                row_height as u16,
            )
            .intersection(state.inner);

            let item_area = Rect::new(
                state.inner.x + item_layout.x,
                row_y,
                item_layout.width,
                row_height as u16,
            )
            .intersection(state.inner);

            state.row_areas.push(row_area);
            state.widget_areas.push(item_area);
            state.scroll.page_len += 1;

            render_highlight(
                &widget,
                Rect::new(
                    state.inner.x + high_layout.x,
                    row_y,
                    high_layout.width,
                    row_height as u16,
                )
                .intersection(state.inner),
                buf,
                state,
                row,
            );

            if let Some(item) = item {
                let style = if state.selection.is_selected(row) {
                    style.patch(select_style).patch(item.style)
                } else {
                    style.patch(item.style)
                };
                buf.set_style(row_area, style);
                buf.set_style(row_area, item.content.style);

                for mut line in item.content.lines.into_iter().take(u8::MAX as usize) {
                    if row_y >= state.inner.bottom() {
                        break;
                    }

                    line.alignment = line.alignment.or(item.content.alignment);
                    line.render(Rect::new(item_area.x, row_y, item_area.width, 1), buf);

                    row_y += 1;
                }
            } else {
                row_y += item_area.height;

                let style = if state.selection.is_selected(row) {
                    style.patch(select_style)
                } else {
                    style
                };
                buf.set_style(item_area, style);
            }
        }
    } else if widget.direction == ListDirection::BottomToTop {
        let mut row_y = state.inner.bottom();
        let items = mem::replace(&mut widget.items, ListData::Empty);
        for (row, (item, row_height)) in items.into_iter().enumerate() {
            if widget.varying_heights {
                state.row_heights.push(row_height, widget.varying_heights);
            };

            if row < state.offset() || row_y <= state.inner.y {
                continue;
            }

            let row_area = Rect::new(
                state.inner.x,
                row_y.saturating_sub(row_height as u16),
                state.inner.width,
                row_height as u16,
            )
            .intersection(state.inner);

            let item_area = Rect::new(
                state.inner.x + item_layout.x,
                row_y.saturating_sub(row_height as u16),
                item_layout.width,
                row_height as u16,
            )
            .intersection(state.inner);

            state.row_areas.push(row_area);
            state.widget_areas.push(item_area);
            state.scroll.page_len += 1;

            render_highlight(
                &widget,
                Rect::new(
                    state.inner.x + high_layout.x,
                    row_y.saturating_sub(row_height as u16),
                    high_layout.width,
                    row_height as u16,
                )
                .intersection(state.inner),
                buf,
                state,
                row,
            );

            if let Some(item) = item {
                let style = if state.selection.is_selected(row) {
                    style.patch(select_style).patch(item.style)
                } else {
                    style.patch(item.style)
                };
                buf.set_style(row_area, style);
                buf.set_style(row_area, item.content.style);

                // render line-wise from bottom to top and clip at the top.
                for mut line in item.content.lines.into_iter().rev().take(u8::MAX as usize) {
                    if row_y <= state.inner.y {
                        break;
                    }
                    row_y -= 1;

                    line.alignment = line.alignment.or(item.content.alignment);
                    line.render(Rect::new(item_area.x, row_y, item_area.width, 1), buf);
                }
            } else {
                row_y -= item_area.height;

                let style = if state.selection.is_selected(row) {
                    style.patch(select_style)
                } else {
                    style
                };
                buf.set_style(item_area, style);
            }
        }
    }
}

fn render_highlight<Selection: ListSelection>(
    widget: &List<'_, Selection>,
    area: Rect,
    buf: &mut Buffer,
    state: &mut ListState<Selection>,
    row: usize,
) {
    if state.selection.is_selected(row) && area.width > 0 {
        let high_style = if let Some(highlight_style) = widget.highlight_style {
            widget.style.patch(highlight_style)
        } else {
            widget.style
        };
        let high_sym = if let Some(high_sym) = &widget.highlight_symbol {
            high_sym
        } else {
            &Line::default()
        };

        buf.set_style(area, high_style);

        if widget.repeat_highlight_symbol {
            for yy in area.y..area.bottom() {
                let high_row = Rect::new(area.x, yy, area.width, 1);
                high_sym.render(high_row, buf);
            }
        } else {
            high_sym.render(area, buf);
        }
    }
}

fn layout_columns<Selection: ListSelection>(
    widget: &List<'_, Selection>,
    area: Rect,
    state: &ListState<Selection>,
) -> (Rect, Rect) {
    let is_highlight = match widget.highlight_spacing {
        HighlightSpacing::Always => true,
        HighlightSpacing::WhenSelected => state.selection.lead_selection().is_some(),
        HighlightSpacing::Never => false,
    };

    let highlight_area = if let Some(highlight_symbol) = &widget.highlight_symbol
        && is_highlight
    {
        Rect::new(0, 0, highlight_symbol.width() as u16, 0)
    } else {
        Rect::new(0, 0, 0, 0)
    };

    let item_area = Rect::new(
        highlight_area.right(),
        0,
        area.width.saturating_sub(highlight_area.right()),
        0,
    );

    (highlight_area, item_area)
}

impl<Selection> HasFocus for ListState<Selection> {
    fn build(&self, builder: &mut FocusBuilder) {
        builder.leaf_widget(self);
    }

    #[inline]
    fn focus(&self) -> FocusFlag {
        self.focus.clone()
    }

    #[inline]
    fn area(&self) -> Rect {
        self.area
    }
}

impl<Selection> HasScreenCursor for ListState<Selection> {
    fn screen_cursor(&self) -> Option<(u16, u16)> {
        None
    }
}

impl<Selection: Default> Default for ListState<Selection> {
    fn default() -> Self {
        Self {
            area: Default::default(),
            inner: Default::default(),
            row_areas: Default::default(),
            widget_areas: Default::default(),
            row_heights: Default::default(),
            scroll_padding: Default::default(),
            direction: Default::default(),
            rows: Default::default(),
            scroll: Default::default(),
            focus: Default::default(),
            selection: Default::default(),
            mouse: Default::default(),
            non_exhaustive: NonExhaustive,
        }
    }
}

impl<Selection: Clone> Clone for ListState<Selection> {
    fn clone(&self) -> Self {
        Self {
            area: self.area,
            inner: self.inner,
            row_areas: self.row_areas.clone(),
            widget_areas: self.widget_areas.clone(),
            row_heights: self.row_heights.clone(),
            scroll_padding: self.scroll_padding,
            direction: self.direction,
            rows: self.rows,
            scroll: self.scroll.clone(),
            focus: self.focus.new_instance(),
            selection: self.selection.clone(),
            mouse: Default::default(),
            non_exhaustive: NonExhaustive,
        }
    }
}

impl<Selection> RelocatableState for ListState<Selection> {
    fn relocate(&mut self, shift: (i16, i16), clip: Rect) {
        self.area.relocate(shift, clip);
        self.inner.relocate(shift, clip);
        relocate_areas(self.row_areas.as_mut_slice(), shift, clip);
        relocate_areas(self.widget_areas.as_mut_slice(), shift, clip);
        self.scroll.relocate(shift, clip);
    }
}

impl<Selection: ListSelection> ListState<Selection> {
    /// New initial state.
    pub fn new() -> Self
    where
        Selection: Default,
    {
        Default::default()
    }

    /// New state with a focus name
    pub fn named(name: &str) -> Self
    where
        Selection: Default,
    {
        let mut z = Self::default();
        z.focus = z.focus.with_name(name);
        z
    }

    #[inline]
    pub fn rows(&self) -> usize {
        self.rows
    }

    /// Update the state to match adding items.
    ///
    /// This corrects the number of rows, offset and selection.
    pub fn items_added(&mut self, pos: usize, n: usize) {
        self.rows = self.rows.saturating_add(n);
        self.scroll.items_added(pos, n);
        self.row_heights.items_added(pos, n);
        self.selection.items_added(pos, n);
    }

    /// Update the state to match adding items.
    /// Use this function if you have varying row-heights.
    ///
    /// This corrects the number of rows, offset and selection.
    /// This also corrects the stored row-heights with the
    /// given heights.
    pub fn items_added_with_heights(&mut self, pos: usize, height: &[u8]) {
        self.rows = self.rows.saturating_add(height.len());
        self.scroll.items_added(pos, height.len());
        self.row_heights.items_added_with_heights(pos, height);
        self.selection.items_added(pos, height.len());
    }

    /// Update the state to match removing items.
    ///
    /// This corrects the number of rows, offset and selection.
    pub fn items_removed(&mut self, pos: usize, n: usize) {
        self.rows = self.rows.saturating_sub(n);
        self.scroll.items_removed(pos, n);
        self.row_heights.items_removed(pos, n);
        self.selection.items_removed(pos, n, self.rows);
    }

    /// Update the number of rows.
    /// This corrects the number of rows *during* event-handling.
    /// A number of functions depend on the number of rows,
    /// but this value is only updated during render.
    ///
    /// If you encounter such a case, manually changing the number of rows
    /// will fix it.
    ///
    /// This corrects the number of rows, offset and selection.
    pub fn rows_changed(&mut self, rows: usize) {
        self.selection.validate_rows(rows);
        self.scroll.rows_changed(rows);
        self.row_heights.clear();
        self.rows = rows;
    }

    #[inline]
    pub fn clear_offset(&mut self) {
        self.scroll.set_offset(0);
    }

    #[inline]
    pub fn max_offset(&self) -> usize {
        self.scroll.max_offset()
    }

    #[inline]
    pub fn set_max_offset(&mut self, max: usize) {
        self.scroll.set_max_offset(max);
    }

    #[inline]
    pub fn offset(&self) -> usize {
        self.scroll.offset()
    }

    #[inline]
    pub fn set_offset(&mut self, offset: usize) -> bool {
        self.scroll.set_offset(offset)
    }

    #[inline]
    pub fn page_len(&self) -> usize {
        self.scroll.page_len()
    }

    pub fn scroll_by(&self) -> usize {
        self.scroll.scroll_by()
    }

    /// Scroll to selected.
    #[inline]
    pub fn scroll_to_selected(&mut self) -> bool {
        if let Some(selected) = self.selection.lead_selection() {
            self.scroll_to(selected)
        } else {
            false
        }
    }

    #[inline]
    pub fn scroll_to(&mut self, pos: usize) -> bool {
        if pos >= self.rows {
            false
        } else if self.inner.is_empty() {
            // area is empty before first render too.
            self.set_offset(pos)
        } else {
            if !self.have_valid_height(self.offset()) {
                return self.set_offset(self.min_padded_offset(pos));
            }

            if pos >= self.offset() {
                let scroll_padding = self.limited_padding();
                let mut in_start_padding = false;
                let mut in_screen = false;
                let mut in_end_padding = false;

                let mut height = 0u16;
                for o in self.offset().. {
                    if !self.have_valid_height(o) {
                        break;
                    }

                    let h = self.height_at(o);

                    if o == pos {
                        if height + h >= self.inner.height - scroll_padding {
                            in_end_padding = true;
                        }
                        if height < scroll_padding {
                            in_start_padding = true;
                        }
                        in_screen = true;
                    }
                    if o >= pos {
                        break;
                    }

                    height += h;
                    if height >= self.inner.height {
                        break;
                    }
                }

                if in_start_padding {
                    self.set_offset(self.min_padded_offset(pos))
                } else if in_end_padding {
                    self.set_offset(self.max_padded_offset(pos))
                } else if in_screen {
                    // fine
                    false
                } else {
                    // no change
                    self.set_offset(self.max_padded_offset(pos))
                }
            } else {
                self.set_offset(self.min_padded_offset(pos))
            }
        }
    }

    #[inline]
    fn limited_padding(&self) -> u16 {
        // at least 1 non-padding row
        min(
            self.inner.height.saturating_sub(1) / 2,
            self.scroll_padding as u16,
        )
    }

    #[inline]
    fn have_valid_height(&self, pos: usize) -> bool {
        match &self.row_heights {
            RowHeights::Uniform(h) => *h > 0,
            RowHeights::Varying(h) => pos < h.len(),
        }
    }

    #[inline]
    fn height_at(&self, pos: usize) -> u16 {
        match &self.row_heights {
            RowHeights::Uniform(h) => (*h) as u16,
            RowHeights::Varying(h) => h[pos] as u16,
        }
    }

    // starting from pos go back and fill in rows
    // until you fill up to the lower padding area.
    // returns the matching offset.
    fn max_padded_offset(&self, pos: usize) -> usize {
        let mut new_offset = pos;

        if new_offset == 0 {
            return new_offset;
        }
        if !self.have_valid_height(new_offset) {
            return new_offset;
        }

        let inner_height = self.inner.height;
        let scroll_padding = self.limited_padding();

        let mut test_height = 0u16;
        for o in (0..=new_offset).rev() {
            let h = self.height_at(o);
            if test_height + h > inner_height - scroll_padding {
                break;
            }
            test_height += h;
            new_offset = o;
        }

        self.scroll.limited_offset(new_offset)
    }

    // starting from pos go back and fill in rows
    // until you fill the upper padding area.
    // returns the matching offset.
    fn min_padded_offset(&self, pos: usize) -> usize {
        let mut new_offset = pos;

        if new_offset == 0 {
            return new_offset;
        }
        if !self.have_valid_height(new_offset) {
            return new_offset;
        }

        let remainder = self.inner.height.saturating_sub(self.height_at(pos));
        let scroll_padding = min(remainder, self.limited_padding());

        let mut test_height = 0u16;
        for o in (0..new_offset).rev() {
            let h = self.height_at(o);
            if test_height >= scroll_padding {
                break;
            }
            test_height += h;
            if test_height > remainder {
                break;
            }
            new_offset = o;
        }

        self.scroll.limited_offset(new_offset)
    }

    #[inline]
    pub fn scroll_up(&mut self, n: usize) -> bool {
        if self.direction == ListDirection::TopToBottom {
            self.scroll.scroll_up(n)
        } else {
            self.scroll.scroll_down(n)
        }
    }

    #[inline]
    pub fn scroll_down(&mut self, n: usize) -> bool {
        if self.direction == ListDirection::TopToBottom {
            self.scroll.scroll_down(n)
        } else {
            self.scroll.scroll_up(n)
        }
    }
}

impl<Selection: ListSelection> ListState<Selection> {
    /// Returns the row-area for the given row, if it is visible.
    pub fn row_area(&self, row: usize) -> Option<Rect> {
        if row < self.scroll.offset() || row >= self.scroll.offset() + self.scroll.page_len() {
            return None;
        }
        let row = row - self.scroll.offset;
        if row >= self.row_areas.len() {
            None
        } else {
            Some(self.row_areas[row])
        }
    }

    /// Returns the widget-area for the given row, if it is visible.
    pub fn widget_area(&self, row: usize) -> Option<Rect> {
        if row < self.scroll.offset() || row >= self.scroll.offset() + self.scroll.page_len() {
            return None;
        }
        let row = row - self.scroll.offset;
        if row >= self.widget_areas.len() {
            None
        } else {
            Some(self.widget_areas[row])
        }
    }

    #[inline]
    pub fn row_at_clicked(&self, pos: (u16, u16)) -> Option<usize> {
        self.mouse
            .row_at(&self.row_areas, pos.1)
            .map(|v| self.scroll.offset() + v)
    }

    /// Row when dragging. Can go outside the area.
    #[inline]
    pub fn row_at_drag(&self, pos: (u16, u16)) -> usize {
        let y_pos = pos.1;

        let rel_offset = if let Some(row) = row_at(&self.row_areas, y_pos) {
            Ok(row)
        } else {
            if self.direction == ListDirection::TopToBottom {
                if y_pos < self.inner.top() {
                    Err(y_pos as isize - self.inner.top() as isize)
                } else {
                    if let Some(last) = self.row_areas.last() {
                        Err(y_pos as isize - last.bottom() as isize + 1)
                    } else {
                        Err(y_pos as isize - self.inner.top() as isize)
                    }
                }
            } else {
                if y_pos >= self.inner.bottom() {
                    Err(self.inner.bottom().saturating_sub(1) as isize - y_pos as isize)
                } else {
                    if let Some(first) = self.row_areas.last() {
                        Err(first.top() as isize - y_pos as isize)
                    } else {
                        Err(self.inner.top() as isize - y_pos as isize)
                    }
                }
            }
        };

        match rel_offset {
            Ok(v) => self.scroll.offset() + v,
            Err(v) if v <= 0 => self.scroll.offset().saturating_sub((-v) as usize),
            Err(v) => self.scroll.offset() + self.row_areas.len().saturating_sub(1) + v as usize,
        }
    }
}

impl ListState<RowSelection> {
    /// When scrolling the table, change the selection instead of the offset.
    #[inline]
    pub fn set_scroll_selection(&mut self, scroll: bool) {
        self.selection.set_scroll_selected(scroll);
    }

    /// Scroll delivers a value between 0 and max_offset as offset.
    /// This remaps the ratio to the selection with a range 0..row_len.
    ///
    pub(crate) fn remap_offset_selection(&self, offset: usize) -> usize {
        if self.scroll.max_offset() > 0 {
            (self.rows * offset) / self.scroll.max_offset()
        } else {
            0 // ???
        }
    }

    /// Clear the selection.
    #[inline]
    pub fn clear_selection(&mut self) {
        self.selection.clear();
    }

    /// Anything selected?
    #[inline]
    pub fn has_selection(&mut self) -> bool {
        self.selection.has_selection()
    }

    /// Returns the lead selection.
    #[inline]
    pub fn selected(&self) -> Option<usize> {
        self.selection.lead_selection()
    }

    /// Returns the lead selection. Ensures the index is
    /// less than rows.
    #[inline]
    pub fn selected_checked(&self) -> Option<usize> {
        self.selection.lead_selection().filter(|v| *v < self.rows)
    }

    #[inline]
    pub fn select(&mut self, row: Option<usize>) -> bool {
        self.selection.select(row)
    }

    /// Move the selection to the given row. Limits the movement to the row-count.
    /// Ensures the row is visible afterward.
    #[inline]
    pub fn move_to(&mut self, row: usize) -> bool {
        let r = self.selection.move_to(row, self.rows.saturating_sub(1));
        let s = self.scroll_to(self.selection.selected().expect("row"));
        r || s
    }

    /// Move the selection up n rows.
    /// Ensures the row is visible afterward.
    #[inline]
    pub fn move_up(&mut self, n: usize) -> bool {
        let r = if self.direction == ListDirection::TopToBottom {
            self.selection.move_up(n, self.rows.saturating_sub(1))
        } else {
            self.selection.move_down(n, self.rows.saturating_sub(1))
        };
        let s = self.scroll_to(self.selection.selected().expect("row"));
        r || s
    }

    /// Move the selection down n rows.
    /// Ensures the row is visible afterward.
    #[inline]
    pub fn move_down(&mut self, n: usize) -> bool {
        let r = if self.direction == ListDirection::TopToBottom {
            self.selection.move_down(n, self.rows.saturating_sub(1))
        } else {
            self.selection.move_up(n, self.rows.saturating_sub(1))
        };
        let s = self.scroll_to(self.selection.selected().expect("row"));
        r || s
    }
}

impl ListState<RowSetSelection> {
    /// Clear the selection.
    #[inline]
    pub fn clear_selection(&mut self) {
        self.selection.clear();
    }

    /// Anything selected?
    #[inline]
    pub fn has_selection(&mut self) -> bool {
        self.selection.has_selection()
    }

    #[inline]
    pub fn selected(&self) -> HashSet<usize> {
        self.selection.selected()
    }

    /// Change the lead-selection. Limits the value to the number of rows.
    /// If extend is false the current selection is cleared and both lead and
    /// anchor are set to the given value.
    /// If extend is true, the anchor is kept where it is and lead is changed.
    /// Everything in the range `anchor..lead` is selected. It doesn't matter
    /// if anchor < lead.
    #[inline]
    pub fn set_lead(&mut self, row: Option<usize>, extend: bool) -> bool {
        if let Some(row) = row {
            self.selection
                .set_lead(Some(min(row, self.rows.saturating_sub(1))), extend)
        } else {
            self.selection.set_lead(None, extend)
        }
    }

    /// Current lead.
    #[inline]
    pub fn lead(&self) -> Option<usize> {
        self.selection.lead()
    }

    /// Current anchor.
    #[inline]
    pub fn anchor(&self) -> Option<usize> {
        self.selection.anchor()
    }

    /// Set a new lead, at the same time limit the lead to max.
    #[inline]
    pub fn set_lead_clamped(&mut self, lead: usize, max: usize, extend: bool) {
        self.selection.move_to(lead, max, extend);
    }

    /// Retire the current anchor/lead selection to the set of selected rows.
    /// Resets lead and anchor and starts a new selection round.
    #[inline]
    pub fn retire_selection(&mut self) {
        self.selection.retire_selection();
    }

    /// Add to selection.
    #[inline]
    pub fn add_selected(&mut self, idx: usize) {
        self.selection.add(idx);
    }

    /// Remove from selection. Only works for retired selections, not for the
    /// active anchor-lead range.
    #[inline]
    pub fn remove_selected(&mut self, idx: usize) {
        self.selection.remove(idx);
    }

    /// Move the selection to the given row.
    /// Ensures the row is visible afterward.
    #[inline]
    pub fn move_to(&mut self, row: usize, extend: bool) -> bool {
        let r = self
            .selection
            .move_to(row, self.rows.saturating_sub(1), extend);
        let s = self.scroll_to(self.selection.lead().expect("row"));
        r || s
    }

    /// Move the selection up n rows.
    /// Ensures the row is visible afterward.
    #[inline]
    pub fn move_up(&mut self, n: usize, extend: bool) -> bool {
        let r = if self.direction == ListDirection::TopToBottom {
            self.selection
                .move_up(n, self.rows.saturating_sub(1), extend)
        } else {
            self.selection
                .move_down(n, self.rows.saturating_sub(1), extend)
        };
        let s = self.scroll_to(self.selection.lead().expect("row"));
        r || s
    }

    /// Move the selection down n rows.
    /// Ensures the row is visible afterward.
    #[inline]
    pub fn move_down(&mut self, n: usize, extend: bool) -> bool {
        let r = if self.direction == ListDirection::TopToBottom {
            self.selection
                .move_down(n, self.rows.saturating_sub(1), extend)
        } else {
            self.selection
                .move_up(n, self.rows.saturating_sub(1), extend)
        };
        let s = self.scroll_to(self.selection.lead().expect("row"));
        r || s
    }
}

pub mod selection {
    //!
    //! Different selection models.
    //!

    use crate::event::{HandleEvent, MouseOnly, Outcome, Regular, ct_event};
    use crate::list::{ListSelection, ListState};
    use rat_event::event_flow;
    use rat_focus::HasFocus;
    use rat_ftable::TableSelection;
    use rat_scrolled::ScrollAreaState;
    use rat_scrolled::event::ScrollOutcome;
    use ratatui_crossterm::crossterm::event::{Event, KeyModifiers};
    use std::cmp::max;

    /// No selection
    pub type NoSelection = rat_ftable::selection::NoSelection;

    impl ListSelection for NoSelection {
        fn count(&self) -> usize {
            0
        }

        #[inline]
        fn is_selected(&self, _n: usize) -> bool {
            false
        }

        #[inline]
        fn lead_selection(&self) -> Option<usize> {
            None
        }

        fn validate_rows(&mut self, _rows: usize) {}

        fn items_added(&mut self, _pos: usize, _n: usize) {}

        fn items_removed(&mut self, _pos: usize, _n: usize, _rows: usize) {}
    }

    impl HandleEvent<Event, Regular, Outcome> for ListState<NoSelection> {
        fn handle(&mut self, event: &Event, _keymap: Regular) -> Outcome {
            let res = if self.is_focused() {
                match event {
                    ct_event!(keycode press Down) => {
                        if self.scroll_down(1) {
                            Outcome::Changed
                        } else {
                            Outcome::Unchanged
                        }
                    }
                    ct_event!(keycode press Up) => {
                        if self.scroll_up(1) {
                            Outcome::Changed
                        } else {
                            Outcome::Unchanged
                        }
                    }
                    ct_event!(keycode press CONTROL-Down) | ct_event!(keycode press End) => {
                        if self.scroll_to(self.max_offset()) {
                            Outcome::Changed
                        } else {
                            Outcome::Unchanged
                        }
                    }
                    ct_event!(keycode press CONTROL-Up) | ct_event!(keycode press Home) => {
                        if self.scroll_to(0) {
                            Outcome::Changed
                        } else {
                            Outcome::Unchanged
                        }
                    }
                    ct_event!(keycode press PageUp) => {
                        if self.scroll_up(self.page_len().saturating_sub(1)) {
                            Outcome::Changed
                        } else {
                            Outcome::Unchanged
                        }
                    }
                    ct_event!(keycode press PageDown) => {
                        if self.scroll_down(self.page_len().saturating_sub(1)) {
                            Outcome::Changed
                        } else {
                            Outcome::Unchanged
                        }
                    }
                    _ => Outcome::Continue,
                }
            } else {
                Outcome::Continue
            };

            if res == Outcome::Continue {
                self.handle(event, MouseOnly)
            } else {
                res
            }
        }
    }

    impl HandleEvent<Event, MouseOnly, Outcome> for ListState<NoSelection> {
        fn handle(&mut self, event: &Event, _keymap: MouseOnly) -> Outcome {
            if self.is_obscured() {
                return Outcome::Continue;
            }

            let mut sas = ScrollAreaState::new()
                .area(self.inner)
                .v_scroll(&mut self.scroll)
                .focus(&self.focus);
            let r = match sas.handle(event, MouseOnly) {
                ScrollOutcome::Up(v) => self.scroll_up(v),
                ScrollOutcome::Down(v) => self.scroll_down(v),
                ScrollOutcome::VPos(v) => self.set_offset(v),
                ScrollOutcome::Left(_) => false,
                ScrollOutcome::Right(_) => false,
                ScrollOutcome::HPos(_) => false,

                ScrollOutcome::Continue => false,
                ScrollOutcome::Unchanged => false,
                ScrollOutcome::Changed => true,
            };
            if r {
                return Outcome::Changed;
            }

            Outcome::Unchanged
        }
    }

    /// Single element selection.
    pub type RowSelection = rat_ftable::selection::RowSelection;

    impl ListSelection for RowSelection {
        fn count(&self) -> usize {
            <Self as TableSelection>::count(self)
        }

        #[inline]
        fn is_selected(&self, n: usize) -> bool {
            <Self as TableSelection>::is_selected_row(self, n)
        }

        #[inline]
        fn lead_selection(&self) -> Option<usize> {
            <Self as TableSelection>::lead_selection(self).map(|(_, y)| y)
        }

        fn scroll_selected(&self) -> bool {
            RowSelection::scroll_selected(self)
        }

        fn validate_rows(&mut self, rows: usize) {
            <Self as TableSelection>::validate_rows(self, rows);
        }

        fn items_added(&mut self, pos: usize, n: usize) {
            <Self as TableSelection>::items_added(self, pos, n);
        }

        fn items_removed(&mut self, pos: usize, n: usize, rows: usize) {
            <Self as TableSelection>::items_removed(self, pos, n, rows);
        }
    }

    impl HandleEvent<Event, Regular, Outcome> for ListState<RowSelection> {
        fn handle(&mut self, event: &Event, _keymap: Regular) -> Outcome {
            let res = if self.is_focused() {
                match event {
                    ct_event!(keycode press Down) => {
                        if self.move_down(1) {
                            Outcome::Changed
                        } else {
                            Outcome::Unchanged
                        }
                    }
                    ct_event!(keycode press Up) => {
                        if self.move_up(1) {
                            Outcome::Changed
                        } else {
                            Outcome::Unchanged
                        }
                    }
                    ct_event!(keycode press CONTROL-Down) | ct_event!(keycode press End) => {
                        if self.move_to(self.rows.saturating_sub(1)) {
                            Outcome::Changed
                        } else {
                            Outcome::Unchanged
                        }
                    }
                    ct_event!(keycode press CONTROL-Up) | ct_event!(keycode press Home) => {
                        if self.move_to(0) {
                            Outcome::Changed
                        } else {
                            Outcome::Unchanged
                        }
                    }
                    ct_event!(keycode press PageUp) => {
                        if self.move_up(max(1, self.page_len().saturating_sub(1))) {
                            Outcome::Changed
                        } else {
                            Outcome::Unchanged
                        }
                    }
                    ct_event!(keycode press PageDown) => {
                        if self.move_down(max(1, self.page_len().saturating_sub(1))) {
                            Outcome::Changed
                        } else {
                            Outcome::Unchanged
                        }
                    }
                    _ => Outcome::Continue,
                }
            } else {
                Outcome::Continue
            };

            if res == Outcome::Continue {
                self.handle(event, MouseOnly)
            } else {
                res
            }
        }
    }

    impl HandleEvent<Event, MouseOnly, Outcome> for ListState<RowSelection> {
        fn handle(&mut self, event: &Event, _keymap: MouseOnly) -> Outcome {
            if self.is_obscured() {
                return Outcome::Continue;
            }

            self.focus.set_dragging(false);

            event_flow!(
                return match event {
                    ct_event!(mouse any for m) if self.mouse.drag(self.inner, m) => {
                        self.focus.set_dragging(true);
                        if self.move_to(self.row_at_drag((m.column, m.row))) {
                            Outcome::Changed
                        } else {
                            Outcome::Unchanged
                        }
                    }
                    ct_event!(mouse down Left for column, row) => {
                        if self.inner.contains((*column, *row).into()) {
                            if let Some(new_row) = self.row_at_clicked((*column, *row)) {
                                if self.move_to(new_row) {
                                    Outcome::Changed
                                } else {
                                    Outcome::Unchanged
                                }
                            } else {
                                Outcome::Continue
                            }
                        } else {
                            Outcome::Continue
                        }
                    }

                    _ => Outcome::Continue,
                }
            );

            let mut sas = ScrollAreaState::new()
                .area(self.inner)
                .v_scroll(&mut self.scroll)
                .focus(&self.focus);
            let r = match sas.handle(event, MouseOnly) {
                ScrollOutcome::Up(v) => {
                    if ListSelection::scroll_selected(&self.selection) {
                        self.move_up(1)
                    } else {
                        self.scroll_up(v)
                    }
                }
                ScrollOutcome::Down(v) => {
                    if ListSelection::scroll_selected(&self.selection) {
                        self.move_down(1)
                    } else {
                        self.scroll_down(v)
                    }
                }
                ScrollOutcome::VPos(v) => {
                    if ListSelection::scroll_selected(&self.selection) {
                        self.move_to(self.remap_offset_selection(v))
                    } else {
                        self.set_offset(v)
                    }
                }
                ScrollOutcome::Left(_) => false,
                ScrollOutcome::Right(_) => false,
                ScrollOutcome::HPos(_) => false,

                ScrollOutcome::Continue => false,
                ScrollOutcome::Unchanged => false,
                ScrollOutcome::Changed => true,
            };
            if r {
                return Outcome::Changed;
            }

            Outcome::Continue
        }
    }

    pub type RowSetSelection = rat_ftable::selection::RowSetSelection;

    impl ListSelection for RowSetSelection {
        fn count(&self) -> usize {
            <Self as TableSelection>::count(self)
        }

        fn is_selected(&self, n: usize) -> bool {
            <Self as TableSelection>::is_selected_row(self, n)
        }

        fn lead_selection(&self) -> Option<usize> {
            <Self as TableSelection>::lead_selection(self).map(|(_, y)| y)
        }

        fn validate_rows(&mut self, rows: usize) {
            <Self as TableSelection>::validate_rows(self, rows);
        }

        fn items_added(&mut self, pos: usize, n: usize) {
            <Self as TableSelection>::items_added(self, pos, n);
        }

        fn items_removed(&mut self, pos: usize, n: usize, rows: usize) {
            <Self as TableSelection>::items_removed(self, pos, n, rows);
        }
    }

    impl HandleEvent<Event, Regular, Outcome> for ListState<RowSetSelection> {
        fn handle(&mut self, event: &Event, _: Regular) -> Outcome {
            let res = if self.is_focused() {
                match event {
                    ct_event!(keycode press Down) => {
                        if self.move_down(1, false) {
                            Outcome::Changed
                        } else {
                            Outcome::Unchanged
                        }
                    }
                    ct_event!(keycode press SHIFT-Down) => {
                        if self.move_down(1, true) {
                            Outcome::Changed
                        } else {
                            Outcome::Unchanged
                        }
                    }
                    ct_event!(keycode press Up) => {
                        if self.move_up(1, false) {
                            Outcome::Changed
                        } else {
                            Outcome::Unchanged
                        }
                    }
                    ct_event!(keycode press SHIFT-Up) => {
                        if self.move_up(1, true) {
                            Outcome::Changed
                        } else {
                            Outcome::Unchanged
                        }
                    }
                    ct_event!(keycode press CONTROL-Down) | ct_event!(keycode press End) => {
                        if self.move_to(self.rows.saturating_sub(1), false) {
                            Outcome::Changed
                        } else {
                            Outcome::Unchanged
                        }
                    }
                    ct_event!(keycode press SHIFT-End) => {
                        if self.move_to(self.rows.saturating_sub(1), true) {
                            Outcome::Changed
                        } else {
                            Outcome::Unchanged
                        }
                    }
                    ct_event!(keycode press CONTROL-Up) | ct_event!(keycode press Home) => {
                        if self.move_to(0, false) {
                            Outcome::Changed
                        } else {
                            Outcome::Unchanged
                        }
                    }
                    ct_event!(keycode press SHIFT-Home) => {
                        if self.move_to(0, true) {
                            Outcome::Changed
                        } else {
                            Outcome::Unchanged
                        }
                    }

                    ct_event!(keycode press PageUp) => {
                        if self.move_up(max(1, self.page_len().saturating_sub(1)), false) {
                            Outcome::Changed
                        } else {
                            Outcome::Unchanged
                        }
                    }
                    ct_event!(keycode press SHIFT-PageUp) => {
                        if self.move_up(max(1, self.page_len().saturating_sub(1)), true) {
                            Outcome::Changed
                        } else {
                            Outcome::Unchanged
                        }
                    }
                    ct_event!(keycode press PageDown) => {
                        if self.move_down(max(1, self.page_len().saturating_sub(1)), false) {
                            Outcome::Changed
                        } else {
                            Outcome::Unchanged
                        }
                    }
                    ct_event!(keycode press SHIFT-PageDown) => {
                        if self.move_down(max(1, self.page_len().saturating_sub(1)), true) {
                            Outcome::Changed
                        } else {
                            Outcome::Unchanged
                        }
                    }
                    _ => Outcome::Continue,
                }
            } else {
                Outcome::Continue
            };

            if res == Outcome::Continue {
                self.handle(event, MouseOnly)
            } else {
                res
            }
        }
    }

    impl HandleEvent<Event, MouseOnly, Outcome> for ListState<RowSetSelection> {
        fn handle(&mut self, event: &Event, _: MouseOnly) -> Outcome {
            if self.is_obscured() {
                return Outcome::Continue;
            }

            event_flow!(
                return match event {
                    ct_event!(mouse any for m) | ct_event!(mouse any CONTROL for m)
                        if self.mouse.drag(self.inner, m)
                            || self.mouse.drag2(self.inner, m, KeyModifiers::CONTROL) =>
                    {
                        self.focus.set_dragging(true);
                        if self.move_to(self.row_at_drag((m.column, m.row)), true) {
                            Outcome::Changed
                        } else {
                            Outcome::Unchanged
                        }
                    }
                    ct_event!(mouse down Left for column, row) => {
                        let pos = (*column, *row);
                        if self.inner.contains(pos.into()) {
                            if let Some(new_row) = self.row_at_clicked(pos) {
                                if self.move_to(new_row, false) {
                                    Outcome::Changed
                                } else {
                                    Outcome::Unchanged
                                }
                            } else {
                                Outcome::Continue
                            }
                        } else {
                            Outcome::Continue
                        }
                    }
                    ct_event!(mouse down ALT-Left for column, row) => {
                        let pos = (*column, *row);
                        if self.area.contains(pos.into()) {
                            if let Some(new_row) = self.row_at_clicked(pos) {
                                if self.move_to(new_row, true) {
                                    Outcome::Changed
                                } else {
                                    Outcome::Unchanged
                                }
                            } else {
                                Outcome::Continue
                            }
                        } else {
                            Outcome::Continue
                        }
                    }
                    ct_event!(mouse down CONTROL-Left for column, row) => {
                        let pos = (*column, *row);
                        if self.area.contains(pos.into()) {
                            if let Some(new_row) = self.row_at_clicked(pos) {
                                self.retire_selection();
                                if self.selection.is_selected_row(new_row) {
                                    self.selection.remove(new_row);
                                } else {
                                    self.move_to(new_row, true);
                                }
                                Outcome::Changed
                            } else {
                                Outcome::Continue
                            }
                        } else {
                            Outcome::Continue
                        }
                    }
                    _ => Outcome::Continue,
                }
            );

            let mut sas = ScrollAreaState::new()
                .area(self.inner)
                .v_scroll(&mut self.scroll)
                .focus(&self.focus);
            let r = match sas.handle(event, MouseOnly) {
                ScrollOutcome::Up(v) => self.scroll_up(v),
                ScrollOutcome::Down(v) => self.scroll_down(v),
                ScrollOutcome::VPos(v) => self.set_offset(v),
                ScrollOutcome::Left(_) => false,
                ScrollOutcome::Right(_) => false,
                ScrollOutcome::HPos(_) => false,

                ScrollOutcome::Continue => false,
                ScrollOutcome::Unchanged => false,
                ScrollOutcome::Changed => true,
            };
            if r {
                return Outcome::Changed;
            }

            Outcome::Continue
        }
    }
}

/// Handle events for the popup.
/// Call before other handlers to deal with intersections
/// with other widgets.
pub fn handle_events(state: &mut ListState, focus: bool, event: &Event) -> Outcome {
    state.focus.set(focus);
    HandleEvent::handle(state, event, Regular)
}

/// Handle only mouse-events.
pub fn handle_mouse_events(state: &mut ListState, event: &Event) -> Outcome {
    HandleEvent::handle(state, event, MouseOnly)
}

/// Adds inline editing support for List.
pub mod edit {
    use crate::event::EditOutcome;
    use crate::list::selection::RowSelection;
    use crate::list::{List, ListSelection, ListState};
    use log::warn;
    use rat_event::util::MouseFlags;
    use rat_event::{HandleEvent, MouseOnly, Outcome, Regular, ct_event, event_flow};
    use rat_focus::{FocusBuilder, FocusFlag, HasFocus};
    use rat_reloc::RelocatableState;
    use rat_text::HasScreenCursor;
    use ratatui_core::buffer::Buffer;
    use ratatui_core::layout::Rect;
    use ratatui_core::widgets::StatefulWidget;
    use ratatui_crossterm::crossterm::event::Event;

    /// Editing mode.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Mode {
        View,
        Edit,
        Insert,
    }

    /// Edit-List widget.
    ///
    /// Contains the base list and the edit-widget.
    #[derive(Debug, Default)]
    pub struct EditList<'a, E>
    where
        E: StatefulWidget + 'a,
    {
        list: List<'a, RowSelection>,
        editor: E,
    }

    /// State & event-handling.
    ///
    /// Contains `mode` to differentiate between edit/non-edit.
    /// This will lock the focus to the input line while editing.
    ///
    #[derive(Debug, Clone)]
    pub struct EditListState<S> {
        /// Editing mode.
        pub mode: Mode,

        /// List state
        pub list: ListState<RowSelection>,
        /// EditorState. Some indicates editing is active.
        pub editor: S,

        /// Flags for mouse interaction.
        pub mouse: MouseFlags,
    }

    impl<'a, E> EditList<'a, E>
    where
        E: StatefulWidget + 'a,
    {
        pub fn new(list: List<'a, RowSelection>, edit: E) -> Self {
            Self { list, editor: edit }
        }
    }

    impl<'a, E> StatefulWidget for EditList<'a, E>
    where
        E: StatefulWidget + 'a,
        E::State: Sized,
    {
        type State = EditListState<E::State>;

        fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
            self.list.render(area, buf, &mut state.list);

            if state.mode == Mode::Insert || state.mode == Mode::Edit {
                if let Some(row) = state.list.selected() {
                    // but it might be out of xview
                    if let Some(row_area) = state.list.row_area(row) {
                        self.editor.render(row_area, buf, &mut state.editor);
                    }
                } else {
                    if cfg!(debug_assertions) {
                        warn!("no row selection, not rendering editor");
                    }
                }
            }
        }
    }

    impl<S> Default for EditListState<S>
    where
        S: Default,
    {
        fn default() -> Self {
            Self {
                mode: Mode::View,
                list: Default::default(),
                editor: S::default(),
                mouse: Default::default(),
            }
        }
    }

    impl<S> HasFocus for EditListState<S>
    where
        S: HasFocus,
    {
        fn build(&self, builder: &mut FocusBuilder) {
            builder.leaf_widget(self);
        }

        fn focus(&self) -> FocusFlag {
            match self.mode {
                Mode::View => self.list.focus(),
                Mode::Edit => self.editor.focus(),
                Mode::Insert => self.editor.focus(),
            }
        }

        fn area(&self) -> Rect {
            self.list.area()
        }
    }

    impl<S> RelocatableState for EditListState<S>
    where
        S: RelocatableState,
    {
        fn relocate(&mut self, shift: (i16, i16), clip: Rect) {
            self.editor.relocate(shift, clip);
            self.list.relocate(shift, clip);
        }
    }

    impl<S> HasScreenCursor for EditListState<S>
    where
        S: HasScreenCursor,
    {
        fn screen_cursor(&self) -> Option<(u16, u16)> {
            match self.mode {
                Mode::View => None,
                Mode::Edit | Mode::Insert => self.editor.screen_cursor(),
            }
        }
    }

    impl<S> EditListState<S> {
        /// New state.
        pub fn new(editor: S) -> Self {
            Self {
                mode: Mode::View,
                list: Default::default(),
                editor,
                mouse: Default::default(),
            }
        }

        /// New state with a named focus.
        pub fn named(name: &str, editor: S) -> Self {
            Self {
                mode: Mode::View,
                list: ListState::named(name),
                editor,
                mouse: Default::default(),
            }
        }
    }

    impl<S> EditListState<S>
    where
        S: HasFocus,
    {
        /// Editing is active?
        pub fn is_editing(&self) -> bool {
            self.mode == Mode::Edit || self.mode == Mode::Insert
        }

        /// Is the current edit an insert?
        pub fn is_insert(&self) -> bool {
            self.mode == Mode::Insert
        }

        /// Remove the item at the selected row.
        ///
        /// This doesn't change the actual list of items, but does
        /// all the bookkeeping with the list-state.
        pub fn remove(&mut self, row: usize) {
            if self.mode != Mode::View {
                return;
            }
            self.list.items_removed(row, 1);
            if !self.list.scroll_to(row) {
                self.list.scroll_to(row.saturating_sub(1));
            }
        }

        /// Edit a new item inserted at the selected row.
        ///
        /// The editor state must be initialized to an appropriate state
        /// beforehand.
        ///
        /// This does all the bookkeeping with the list-state and
        /// switches the mode to Mode::Insert.
        pub fn edit_new(&mut self, row: usize) {
            if self.mode != Mode::View {
                return;
            }
            self._start(row, Mode::Insert);
        }

        /// Edit the item at the selected row.
        ///
        /// The editor state must be initialized to an appropriate state
        /// beforehand.
        ///
        /// This does all the bookkeeping with the list-state and
        /// switches the mode to Mode::Edit.
        pub fn edit(&mut self, row: usize) {
            if self.mode != Mode::View {
                return;
            }
            self._start(row, Mode::Edit);
        }

        fn _start(&mut self, pos: usize, mode: Mode) {
            if self.list.is_focused() {
                self.list.focus().set(false);
                self.editor.focus().set(true);
            }

            self.mode = mode;
            if self.mode == Mode::Insert {
                self.list.items_added(pos, 1);
            }
            self.list.move_to(pos);
        }

        /// Cancel editing.
        ///
        /// This doesn't reset the edit-widget.
        ///
        /// But it does all the bookkeeping with the list-state and
        /// switches the mode back to Mode::View.
        pub fn cancel(&mut self) {
            if self.mode == Mode::View {
                return;
            }
            let Some(row) = self.list.selected() else {
                return;
            };
            if self.mode == Mode::Insert {
                self.list.items_removed(row, 1);
            }
            self._stop();
        }

        /// Commit the changes in the editor.
        ///
        /// This doesn't copy the data back from the editor to the
        /// row-item.
        ///
        /// But it does all the bookkeeping with the list-state and
        /// switches the mode back to Mode::View.
        pub fn commit(&mut self) {
            if self.mode == Mode::View {
                return;
            }
            self._stop();
        }

        fn _stop(&mut self) {
            self.mode = Mode::View;
            if self.editor.is_focused() {
                self.list.focus.set(true);
                self.editor.focus().set(false);
            }
        }
    }

    impl<S, C> HandleEvent<Event, C, EditOutcome> for EditListState<S>
    where
        S: HandleEvent<Event, C, EditOutcome>,
        S: HandleEvent<Event, MouseOnly, EditOutcome>,
        S: HasFocus,
    {
        fn handle(&mut self, event: &Event, ctx: C) -> EditOutcome {
            if self.mode == Mode::Edit || self.mode == Mode::Insert {
                if self.editor.is_focused() {
                    event_flow!(return self.editor.handle(event, ctx));

                    event_flow!(
                        return match event {
                            ct_event!(keycode press Esc) => {
                                EditOutcome::Cancel
                            }
                            ct_event!(keycode press Enter) => {
                                EditOutcome::Commit
                            }
                            ct_event!(keycode press Tab) => {
                                if self.list.selected() < Some(self.list.rows().saturating_sub(1)) {
                                    EditOutcome::CommitAndEdit
                                } else {
                                    EditOutcome::CommitAndAppend
                                }
                            }
                            ct_event!(keycode press Up) => {
                                EditOutcome::Commit
                            }
                            ct_event!(keycode press Down) => {
                                EditOutcome::Commit
                            }
                            _ => EditOutcome::Continue,
                        }
                    );
                } else {
                    event_flow!(return self.editor.handle(event, MouseOnly));
                }
            } else {
                event_flow!(
                    return match event {
                        ct_event!(mouse any for m)
                            if self.mouse.doubleclick(self.list.inner, m) =>
                        {
                            if self.list.row_at_clicked((m.column, m.row)).is_some() {
                                EditOutcome::Edit
                            } else {
                                EditOutcome::Continue
                            }
                        }
                        _ => EditOutcome::Continue,
                    }
                );

                if self.list.is_focused() {
                    event_flow!(
                        return match event {
                            ct_event!(keycode press Insert) => {
                                EditOutcome::Insert
                            }
                            ct_event!(keycode press Delete) => {
                                EditOutcome::Remove
                            }
                            ct_event!(keycode press Enter) | ct_event!(keycode press F(2)) => {
                                EditOutcome::Edit
                            }
                            ct_event!(keycode press Down) => {
                                if let Some(row) = self.list.selection.lead_selection() {
                                    if row == self.list.rows().saturating_sub(1) {
                                        EditOutcome::Append
                                    } else {
                                        EditOutcome::Continue
                                    }
                                } else {
                                    EditOutcome::Continue
                                }
                            }
                            _ => {
                                EditOutcome::Continue
                            }
                        }
                    );
                    event_flow!(
                        return match self.list.handle(event, Regular) {
                            Outcome::Continue => EditOutcome::Continue,
                            Outcome::Unchanged => EditOutcome::Unchanged,
                            Outcome::Changed => EditOutcome::Changed,
                        }
                    );
                }

                event_flow!(return self.list.handle(event, MouseOnly));
            }

            EditOutcome::Continue
        }
    }

    /// Handle extended edit-events.
    ///
    /// List events are only handled if focus is true.
    /// Mouse events are processed if they are in range.
    ///
    /// The qualifier indicates which event-handler for EState will
    /// be called. Or it can be used to pass in some context.
    pub fn handle_edit_events<S, C>(
        state: &mut EditListState<S>,
        focus: bool,
        event: &Event,
        qualifier: C,
    ) -> EditOutcome
    where
        S: HandleEvent<Event, C, EditOutcome>,
        S: HandleEvent<Event, MouseOnly, EditOutcome>,
        S: HasFocus,
    {
        state.list.focus.set(focus);
        state.handle(event, qualifier)
    }
}
