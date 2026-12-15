use ratatui_core::layout::{Position, Rect, Size};
use ratatui_widgets::block::Block;
use std::borrow::Cow;
use std::collections::HashMap;
use std::hash::Hash;

/// Stores labels and areas for a calculated layout,
/// a widget-key is used to access the stored layout.
///
/// * You can keep the layout in some state and
///   only rebuild on [GenericLayout::area_changed].
/// * It can support the concept of a multipage layout.
///     * A widgets y-position divided by the page-height
///       gives a page.
///     * Query widgets based on page.
/// * As an extra Blocks can be added for some visual structure.
///
/// __See__
/// [LayoutForm](crate::layout_form::LayoutForm)
/// [layout_edit](crate::layout_edit::layout_edit())
///
#[derive(Debug, Clone)]
pub struct GenericLayout<W>
where
    W: Eq + Hash + Clone,
{
    /// Area of the layout.
    area: Rect,
    /// Page size.
    page_size: Size,
    /// Pages.
    page_count: usize,

    /// Post fact placement of the full layout.
    /// Shifts every Rect.
    place: Position,

    /// Widget keys.
    widgets: HashMap<W, usize>,
    rwidgets: HashMap<usize, W>,
    /// Widget areas.
    widget_areas: Vec<Rect>,
    /// Widget labels.
    labels: Vec<Option<Cow<'static, str>>>,
    /// Label areas.
    label_areas: Vec<Rect>,

    /// Container areas.
    block_areas: Vec<Rect>,
    /// Container blocks.
    blocks: Vec<Option<Block<'static>>>,
}

impl<W> Default for GenericLayout<W>
where
    W: Eq + Hash + Clone,
{
    fn default() -> Self {
        Self {
            area: Default::default(),
            page_size: Size::new(u16::MAX, u16::MAX),
            page_count: 1,
            place: Default::default(),
            widgets: Default::default(),
            rwidgets: Default::default(),
            widget_areas: Default::default(),
            labels: Default::default(),
            label_areas: Default::default(),
            block_areas: Default::default(),
            blocks: Default::default(),
        }
    }
}

impl<W> GenericLayout<W>
where
    W: Eq + Hash + Clone,
{
    pub fn new() -> Self {
        Self::default()
    }

    /// Initialize with a certain capacity.
    pub fn with_capacity(num_widgets: usize, num_blocks: usize) -> Self {
        Self {
            area: Default::default(),
            page_size: Size::new(u16::MAX, u16::MAX),
            page_count: Default::default(),
            place: Default::default(),
            widgets: HashMap::with_capacity(num_widgets),
            rwidgets: HashMap::with_capacity(num_widgets),
            widget_areas: Vec::with_capacity(num_widgets),
            labels: Vec::with_capacity(num_widgets),
            label_areas: Vec::with_capacity(num_widgets),
            block_areas: Vec::with_capacity(num_blocks),
            blocks: Vec::with_capacity(num_blocks),
        }
    }

    /// Clear all data.
    pub fn clear(&mut self) {
        self.area = Rect::default();
        self.page_size = Size::default();
        self.page_count = 0;
        self.place = Position::default();
        self.widgets.clear();
        self.rwidgets.clear();
        self.widget_areas.clear();
        self.labels.clear();
        self.label_areas.clear();
        self.block_areas.clear();
        self.blocks.clear();
    }

    /// Set an area that was used to build the layout.
    /// This doesn't limit the layout, its sole use is to
    /// invalidate the layout.
    pub fn set_area(&mut self, area: Rect) {
        self.area = area;
    }

    /// The area used to build this layout.
    /// This doesn't limit the layout, its sole use is to
    /// invalidate the layout.
    pub fn area(&self) -> Rect {
        self.area
    }

    /// Area differs from stored area?
    pub fn area_changed(&self, area: Rect) -> bool {
        self.area != area
    }

    /// Set the page-size for this layout.
    ///
    /// Defaults to (u16::MAX, u16::MAX).
    pub fn set_page_size(&mut self, size: Size) {
        self.page_size = size;
    }

    /// Get the page-size for this layout.
    pub fn page_size(&self) -> Size {
        self.page_size
    }

    /// Page-size changed.
    pub fn size_changed(&self, size: Size) -> bool {
        self.page_size != size
    }

    /// Number of pages.
    pub fn set_page_count(&mut self, page_count: usize) {
        self.page_count = page_count;
    }

    /// Number of pages.
    pub fn page_count(&self) -> usize {
        self.page_count
    }

    /// Add widget + label areas.
    ///
    /// __Note__
    ///
    /// Will overwrite the values for key if it already exists.
    pub fn add(
        &mut self, //
        key: W,
        area: Rect,
        label: Option<Cow<'static, str>>,
        label_area: Rect,
    ) {
        if let Some(idx) = self.widgets.get(&key).copied() {
            self.widget_areas[idx] = area;
            self.labels[idx] = label;
            self.label_areas[idx] = label_area;
        } else {
            let idx = self.widget_areas.len();
            self.widgets.insert(key.clone(), idx);
            self.rwidgets.insert(idx, key);
            self.widget_areas.push(area);
            self.labels.push(label);
            self.label_areas.push(label_area);
        }
    }

    /// Add a block.
    pub fn add_block(
        &mut self, //
        area: Rect,
        block: Option<Block<'static>>,
    ) {
        self.block_areas.push(area);
        self.blocks.push(block);
    }

    /// Places the layout at the given position.
    /// This shifts all areas by the given offset.
    ///
    /// Most layout functions create a layout that starts at (0,0).
    /// That is OK, as the widgets __using__ such a layout
    /// associate their top/left position with (0,0) and start
    /// from there.
    ///
    /// If you want to use the layout without such a widget,
    /// this one is nice.
    ///
    /// __Caution__
    /// Calling this twice doesn't accumulate the shifts,
    /// the new place replaces the old one.
    #[inline]
    pub fn place(mut self, place: Position) -> Self {
        self.place = place;
        self
    }

    /// First widget on the given page.
    pub fn first(&self, page: usize) -> Option<W> {
        if self.page_size.height == 0 && page != 0 {
            return None;
        }
        if self.page_size.height == 0 {
            return self.rwidgets.get(&0).cloned();
        }
        for (idx, area) in self.widget_areas.iter().enumerate() {
            let test = (area.y / self.page_size.height) as usize;
            if page == test {
                return self.rwidgets.get(&idx).cloned();
            }
        }
        None
    }

    /// Calculates the page of the widget.
    #[allow(clippy::question_mark)]
    pub fn page_of(&self, widget: W) -> Option<usize> {
        let Some(idx) = self.try_index_of(widget) else {
            return None;
        };
        if self.page_size.height == 0 {
            return Some(0);
        }

        Some((self.widget_areas[idx].y / self.page_size.height) as usize)
    }

    /// Any widgets/blocks?
    pub fn is_empty(&self) -> bool {
        self.widget_areas.is_empty() && self.block_areas.is_empty()
    }

    /// Is this as layout with height = u16::MAX?
    pub fn is_endless(&self) -> bool {
        self.area.height == u16::MAX
    }

    /// Number of widgets/labels.
    #[inline]
    pub fn widget_len(&self) -> usize {
        self.widgets.len()
    }

    /// Returns the index for this widget.
    pub fn try_index_of(&self, widget: W) -> Option<usize> {
        self.widgets.get(&widget).copied()
    }

    /// Returns the index for this widget.
    ///
    /// __Panic__
    ///
    /// Panics if there is no widget for the key.
    pub fn index_of(&self, widget: W) -> usize {
        self.widgets.get(&widget).copied().expect("widget")
    }

    /// Access widget key.
    ///
    /// __Panic__
    ///
    /// Panics on out of bounds.
    #[inline]
    pub fn widget_key(&self, idx: usize) -> W {
        self.rwidgets.get(&idx).cloned().expect("valid_idx")
    }

    /// Access widget keys
    #[inline]
    pub fn widget_keys(&self) -> impl Iterator<Item = &W> {
        self.widgets.keys()
    }

    /// Access the label area by key.
    ///
    /// __Panic__
    /// Panics on out of bounds.
    /// Panics if the key doesn't exist.
    #[inline]
    pub fn label_for(&self, widget: W) -> Rect {
        place(self.label_areas[self.index_of(widget)], self.place)
    }

    /// Access label area.
    ///
    /// __Panic__
    /// Panics on out of bounds.
    #[inline]
    pub fn label(&self, idx: usize) -> Rect {
        place(self.label_areas[idx], self.place)
    }

    /// Set the label area.
    ///
    /// __Panic__
    /// Panics on out of bounds.
    #[inline]
    pub fn set_label(&mut self, idx: usize, area: Rect) {
        self.label_areas[idx] = area;
    }

    /// Access the widget area by key.
    ///
    /// __Panic__
    /// Panics on out of bounds.
    /// Panics if the key doesn't exist.
    #[inline]
    pub fn widget_for(&self, widget: W) -> Rect {
        place(self.widget_areas[self.index_of(widget)], self.place)
    }

    /// Access widget area.
    ///
    /// __Panic__
    /// Panics on out of bounds.
    #[inline]
    pub fn widget(&self, idx: usize) -> Rect {
        place(self.widget_areas[idx], self.place)
    }

    /// Change the widget area.
    ///
    /// __Panic__
    /// Panics on out of bounds.
    #[inline]
    pub fn set_widget(&mut self, idx: usize, area: Rect) {
        self.widget_areas[idx] = area;
    }

    /// Access the label string by key.
    ///
    /// __Panic__
    /// Panics on out of bounds.
    /// Panics if the key doesn't exist.
    #[inline]
    pub fn try_label_str_for(&self, widget: W) -> &Option<Cow<'static, str>> {
        &self.labels[self.index_of(widget)]
    }

    /// Access label string.
    ///
    /// __Panic__
    /// Panics on out of bounds.
    #[inline]
    pub fn try_label_str(&self, idx: usize) -> &Option<Cow<'static, str>> {
        &self.labels[idx]
    }

    /// Access the label string by key.
    ///
    /// __Panic__
    /// Panics on out of bounds.
    /// Panics if the key doesn't exist.
    #[inline]
    pub fn label_str_for(&self, widget: W) -> &str {
        self.labels[self.index_of(widget)]
            .as_ref()
            .map(|v| v.as_ref())
            .unwrap_or("")
    }

    /// Access label string.
    ///
    /// __Panic__
    /// Panics on out of bounds.
    #[inline]
    pub fn label_str(&self, idx: usize) -> &str {
        self.labels[idx]
            .as_ref() //
            .map(|v| v.as_ref())
            .unwrap_or("")
    }

    /// Set the label string.
    ///
    /// __Panic__
    /// Panics on out of bounds.
    #[inline]
    pub fn set_label_str(&mut self, idx: usize, str: Option<Cow<'static, str>>) {
        self.labels[idx] = str;
    }

    /// Container count.
    #[inline]
    pub fn block_len(&self) -> usize {
        self.blocks.len()
    }

    /// Access block area.
    ///
    /// __Panic__
    /// Panics on out of bounds.
    #[inline]
    pub fn block_area(&self, idx: usize) -> Rect {
        self.block_areas[idx]
    }

    /// Set the block area.
    ///
    /// __Panic__
    /// Panics on out of bounds.
    #[inline]
    pub fn set_block_area(&mut self, idx: usize, area: Rect) {
        self.block_areas[idx] = area;
    }

    /// Iterate block areas.
    #[inline]
    pub fn block_area_iter(&self) -> impl Iterator<Item = &Rect> {
        self.block_areas.iter()
    }

    /// Access container block.
    ///
    /// __Panic__
    /// Panics on out of bounds.
    #[inline]
    pub fn block(&self, idx: usize) -> &Option<Block<'static>> {
        &self.blocks[idx]
    }

    /// Set the container block.
    ///
    /// __Panic__
    /// Panics on out of bounds.
    #[inline]
    pub fn set_block(&mut self, idx: usize, block: Option<Block<'static>>) {
        self.blocks[idx] = block;
    }

    /// Append another layout.
    ///
    /// Shifts the second layout to the given starting position and
    /// adds everything.
    ///
    /// If the given layout uses the same widget-identifiers, they
    /// will simply overwrite existing ones.
    pub fn append(&mut self, pos: Position, mut layout: GenericLayout<W>) {
        for idx in 0..layout.widget_areas.len() {
            let w = layout.rwidgets.remove(&idx).expect("idx");
            self.add(
                w,
                place(layout.widget_areas[idx], pos),
                layout.labels[idx].take(),
                place(layout.label_areas[idx], pos),
            );
        }

        self.block_areas
            .extend(layout.block_areas.into_iter().map(|v| place(v, pos)));
        self.blocks.extend(layout.blocks);
    }
}

#[inline]
fn place(mut area: Rect, pos: Position) -> Rect {
    area.x = area.x.saturating_add(pos.x);
    area.y = area.y.saturating_add(pos.y);
    area
}
