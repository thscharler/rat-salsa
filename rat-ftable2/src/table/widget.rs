use crate::_private::NonExhaustive;
use crate::TableStyle;
use crate::selection::RowSelection;
use crate::table::{RowHeights, TableState};
use crate::util::{fallback_select_style, revert_style, transfer_buffer};
use crate::{LayoutWidth, TableContext, TableSelection};
use rat_scrolled::{Scroll, ScrollArea, ScrollAreaState};
use ratatui_core::buffer::Buffer;
use ratatui_core::layout::{Constraint, Flex, Layout, Rect};
use ratatui_core::style::Style;
use ratatui_core::text::Text;
use ratatui_core::widgets::{StatefulWidget, Widget};
use ratatui_widgets::block::Block;
use std::cmp::max;
use std::marker::PhantomData;
use std::mem;
use std::rc::Rc;

/// Table widget that renders data from an Iterator.
///
/// This will do minimal rendering of the visible rows/cells
/// of the table.
///
/// ```rust, ignore
/// Table::default()
///         .data(state.table_data.iter())
///         .widths([
///             Constraint::Length(6),
///             Constraint::Length(20),
///             Constraint::Length(15),
///             Constraint::Length(15),
///             Constraint::Length(3),
///         ])
///         .render_cell(0, |_v, area, buf, ctx| {
///             format!("{:>5}", ctx.row).render(area, buf)
///         })
///         .render_cell(1, |v, area, buf, _ctx| {
///             v.text.render(area, buf)
///         })
///         .render_cell(2, |v, area, buf, _ctx| {
///             format!("{:5.2}", v.num1).render(area, buf)
///         })
///         .render_cell(3, |v, area, buf, _ctx| {
///             format!("{:5.2}", v.num2).render(area, buf)
///         })
///         .render_cell(4, |v, area, buf, _ctx| {
///             let cc = if v.check { "\u{2622}" } else { "\u{2623}" };
///             cc.render(area, buf);
///         })
///         .column_spacing(1)
///         .header(vec!["Nr", "Text", "Val1", "Val2", "State"])
///         .footer(vec!["a", "b", "c", "d", "e"])
///         .block(
///             Block::bordered()
///                 .border_type(BorderType::Rounded)
///                 .title("tabledata-iter (no row-count)"),
///         )
///         .vscroll(Scroll::new())
///         .styles(table(&ctx.theme))
///         .render(l0[0], buf, &mut state.table);
/// ```
pub struct Table<'a, T: Copy, Selection = RowSelection> {
    param: RenderParam<'a>,
    data: DataParam<'a, T>,
    _phantom: PhantomData<Selection>,
}

// half of the widget-data that is dependent on T
struct DataParam<'a, T: Copy> {
    data: Option<Box<dyn Iterator<Item = T> + 'a>>,
    row_height_fn: Option<Box<dyn FnMut(T, &TableContext) -> u8 + 'a>>,
    render_row_fn: Option<Box<dyn FnMut(T, Rect, &mut Buffer, &TableContext) -> bool + 'a>>,
    render_cell_fn: Vec<Option<Box<dyn FnMut(T, Rect, &mut Buffer, &TableContext) + 'a>>>,
}

// widget data independent of T
struct RenderParam<'a> {
    header: Vec<Text<'a>>,
    footer: Vec<Text<'a>>,

    widths: Vec<Constraint>,
    varying_heights: bool,
    flex: Flex,
    column_spacing: u16,
    layout_width: LayoutWidth,

    style: Style,
    block: Option<Block<'a>>,
    hscroll: Option<Scroll<'a>>,
    vscroll: Option<Scroll<'a>>,
    header_style: Option<Style>,
    footer_style: Option<Style>,
    focus_style: Option<Style>,

    select_row_style: Option<Style>,
    show_row_focus: bool,
    select_column_style: Option<Style>,
    show_column_focus: bool,
    select_cell_style: Option<Style>,
    show_cell_focus: bool,
    select_header_style: Option<Style>,
    show_header_focus: bool,
    select_footer_style: Option<Style>,
    show_footer_focus: bool,
}

// Internal trait that hides T
trait TableData<'a> {
    fn row_estimate(&self) -> usize;
    fn has_data(&self) -> bool;
    fn nth(&mut self, n: usize) -> bool;
    fn next(&mut self) -> bool;

    fn row_height(&mut self, ctx: &TableContext) -> u16;
    fn render_row(&mut self, row_area: Rect, buf: &mut Buffer, ctx: &TableContext) -> bool;
    fn render_cell(&mut self, col: usize, row_area: Rect, buf: &mut Buffer, ctx: &TableContext);
}

// runtime data dependent on T
struct DataCore<'a, T: Copy> {
    value: Option<T>,
    data: Option<Box<dyn Iterator<Item = T> + 'a>>,
    row_height_fn: Option<Box<dyn FnMut(T, &TableContext) -> u8 + 'a>>,
    render_row_fn: Option<Box<dyn FnMut(T, Rect, &mut Buffer, &TableContext) -> bool + 'a>>,
    render_cell_fn: Vec<Option<Box<dyn FnMut(T, Rect, &mut Buffer, &TableContext) + 'a>>>,
}

impl<'a, T: Copy> DataCore<'a, T> {
    pub fn new(param: DataParam<'a, T>) -> Self {
        Self {
            value: None,
            data: param.data,
            row_height_fn: param.row_height_fn,
            render_row_fn: param.render_row_fn,
            render_cell_fn: param.render_cell_fn,
        }
    }
}

impl<'a, T: Copy> TableData<'a> for DataCore<'a, T> {
    fn row_estimate(&self) -> usize {
        if let Some(it) = self.data.as_ref() {
            it.size_hint().0
        } else {
            0
        }
    }

    fn has_data(&self) -> bool {
        self.data.is_some()
    }

    fn nth(&mut self, n: usize) -> bool {
        let Some(data) = &mut self.data else {
            unreachable!("invalid state");
        };
        self.value = data.nth(n);
        self.value.is_some()
    }

    fn next(&mut self) -> bool {
        let Some(data) = &mut self.data else {
            unreachable!("invalid state");
        };
        self.value = data.next();
        self.value.is_some()
    }

    fn row_height(&mut self, ctx: &TableContext) -> u16 {
        let Some(value) = self.value else {
            unreachable!("invalid state");
        };
        if let Some(row_height_fn) = self.row_height_fn.as_mut() {
            row_height_fn(value, ctx) as u16
        } else {
            1u16
        }
    }

    fn render_row(&mut self, row_area: Rect, buf: &mut Buffer, ctx: &TableContext) -> bool {
        let Some(value) = self.value else {
            unreachable!("invalid state");
        };
        if let Some(render_row_fn) = self.render_row_fn.as_mut() {
            render_row_fn(value, row_area, buf, ctx)
        } else {
            true
        }
    }

    fn render_cell(&mut self, col: usize, cell_area: Rect, buf: &mut Buffer, ctx: &TableContext) {
        let Some(value) = self.value else {
            unreachable!("invalid state");
        };
        if let Some(Some(render_cell)) = self.render_cell_fn.get_mut(col) {
            render_cell(value, cell_area, buf, ctx);
        }
    }
}

impl<'a, T: Copy> Default for DataParam<'a, T> {
    fn default() -> Self {
        Self {
            data: Default::default(),
            row_height_fn: Default::default(),
            render_row_fn: Default::default(),
            render_cell_fn: Default::default(),
        }
    }
}

impl<'a> Default for RenderParam<'a> {
    fn default() -> Self {
        Self {
            header: Default::default(),
            footer: Default::default(),
            widths: Default::default(),
            varying_heights: Default::default(),
            flex: Default::default(),
            column_spacing: Default::default(),
            layout_width: Default::default(),
            style: Default::default(),
            block: Default::default(),
            hscroll: Default::default(),
            vscroll: Default::default(),
            header_style: Default::default(),
            footer_style: Default::default(),
            focus_style: Default::default(),
            select_row_style: Default::default(),
            show_row_focus: true,
            select_column_style: Default::default(),
            show_column_focus: Default::default(),
            select_cell_style: Default::default(),
            show_cell_focus: Default::default(),
            select_header_style: Default::default(),
            show_header_focus: Default::default(),
            select_footer_style: Default::default(),
            show_footer_focus: Default::default(),
        }
    }
}

impl<'a, T: Copy, Selection> Default for Table<'a, T, Selection> {
    fn default() -> Self {
        Self {
            param: Default::default(),
            data: Default::default(),
            _phantom: Default::default(),
        }
    }
}

impl<'a, T: Copy, Selection> Table<'a, T, Selection> {
    /// New, empty Table.
    pub fn new() -> Self
    where
        Selection: Default,
    {
        Self::default()
    }

    /// Set the table-data as an iterator over the row-values.
    #[inline]
    pub fn data(mut self, data: impl IntoIterator<Item = T> + 'a) -> Self {
        self.data.data = Some(Box::new(data.into_iter()));
        self
    }

    /// A closure that calculates the row-height for a given row-value.
    #[inline]
    pub fn row_height(mut self, row_height_fn: impl FnMut(T, &TableContext) -> u8 + 'a) -> Self {
        self.data.row_height_fn = Some(Box::new(row_height_fn));
        self
    }

    /// A closure for row-level rendering.
    /// The area covers the full row.
    ///
    /// Return
    ///
    /// Returns true if the individual cells should be rendered too.
    ///
    #[inline]
    pub fn render_row(
        mut self,
        render_row_fn: impl FnMut(T, Rect, &mut Buffer, &TableContext) -> bool + 'a,
    ) -> Self {
        self.data.render_row_fn = Some(Box::new(render_row_fn));
        self
    }

    /// A closure for rendering a single column.
    ///
    /// The area covers the exact column. Extra information is
    /// available in the TableContext.
    ///
    /// The given Buffer covers the full row so you could
    /// render something outside the cells bounds. Cells for a
    /// given row are always rendered in ascending order.
    #[inline]
    pub fn render_cell(
        mut self,
        column: usize,
        render_cell_fn: impl FnMut(T, Rect, &mut Buffer, &TableContext) + 'a,
    ) -> Self {
        while self.data.render_cell_fn.len() <= column {
            self.data.render_cell_fn.push(None);
        }
        self.data.render_cell_fn[column] = Some(Box::new(render_cell_fn));
        self
    }

    /// Set the table-header.
    #[inline]
    pub fn header<I>(mut self, header: I) -> Self
    where
        I: IntoIterator,
        I::Item: Into<Text<'a>>,
    {
        self.param.header = header.into_iter().map(|v| v.into()).collect();
        self
    }

    /// Set the table-footer.
    #[inline]
    pub fn footer<I>(mut self, footer: I) -> Self
    where
        I: IntoIterator,
        I::Item: Into<Text<'a>>,
    {
        self.param.footer = footer.into_iter().map(|v| v.into()).collect();
        self
    }

    /// Column widths as Constraints.
    ///
    /// The constraints work in tandem with [Table::layout_width].
    #[inline]
    pub fn widths<I>(mut self, widths: I) -> Self
    where
        I: IntoIterator,
        I::Item: Into<Constraint>,
    {
        self.param.widths = widths.into_iter().map(|v| v.into()).collect();
        self
    }

    /// If your table uses varying row-heights for each row
    /// calculating visible positions and offsets will fail.
    ///
    /// If you set this flag the row-height for each row is
    /// stored in the state and will be used for positioning
    /// and offset.
    #[inline]
    pub fn varying_heights(mut self) -> Self {
        self.param.varying_heights = true;
        self
    }

    /// Flex for the column layout.
    #[inline]
    pub fn flex(mut self, flex: Flex) -> Self {
        self.param.flex = flex;
        self
    }

    /// Spacing between columns.
    #[inline]
    pub fn column_spacing(mut self, spacing: u16) -> Self {
        self.param.column_spacing = spacing;
        self
    }

    /// Set the display width of the table.
    ///
    /// Default
    /// The width of the rendered area is used.
    #[inline]
    pub fn layout_width(mut self, width: LayoutWidth) -> Self {
        self.param.layout_width = width;
        self
    }

    /// Draws a block around the table widget.
    #[inline]
    pub fn block(mut self, block: Block<'a>) -> Self {
        self.param.block = Some(block);
        self.param.block = self.param.block.map(|v| v.style(self.param.style));
        self
    }

    /// Sets the border-style for the Block, if any.
    #[inline]
    pub fn border_style(mut self, style: Style) -> Self {
        self.param.block = self.param.block.map(|v| v.border_style(style));
        self
    }

    /// Sets the title-style for the Block, if any.
    #[inline]
    pub fn title_style(mut self, style: Style) -> Self {
        self.param.block = self.param.block.map(|v| v.title_style(style));
        self
    }

    /// Scrollbars
    #[inline]
    pub fn scroll(mut self, scroll: Scroll<'a>) -> Self {
        self.param.hscroll = Some(scroll.clone().override_horizontal());
        self.param.vscroll = Some(scroll.override_vertical());
        self
    }

    /// Scrollbars
    #[inline]
    pub fn hscroll(mut self, scroll: Scroll<'a>) -> Self {
        self.param.hscroll = Some(scroll.override_horizontal());
        self
    }

    /// Scrollbars
    #[inline]
    pub fn vscroll(mut self, scroll: Scroll<'a>) -> Self {
        self.param.vscroll = Some(scroll.override_vertical());
        self
    }

    /// Set all styles as a bundle.
    pub fn styles(mut self, styles: TableStyle) -> Self {
        self.param.style = styles.style;
        if styles.block.is_some() {
            self.param.block = styles.block;
        }
        if let Some(border_style) = styles.border_style {
            self.param.block = self.param.block.map(|v| v.border_style(border_style));
        }
        if let Some(title_style) = styles.title_style {
            self.param.block = self.param.block.map(|v| v.title_style(title_style));
        }
        self.param.block = self.param.block.map(|v| v.style(self.param.style));

        if let Some(styles) = styles.scroll {
            self.param.hscroll = self.param.hscroll.map(|v| v.styles(styles.clone()));
            self.param.vscroll = self.param.vscroll.map(|v| v.styles(styles));
        }
        if styles.header.is_some() {
            self.param.header_style = styles.header;
        }
        if styles.footer.is_some() {
            self.param.footer_style = styles.footer;
        }
        if styles.select_row.is_some() {
            self.param.select_row_style = styles.select_row;
        }
        self.param.show_row_focus = styles.show_row_focus;
        if styles.select_column.is_some() {
            self.param.select_column_style = styles.select_column;
        }
        self.param.show_column_focus = styles.show_column_focus;
        if styles.select_cell.is_some() {
            self.param.select_cell_style = styles.select_cell;
        }
        self.param.show_cell_focus = styles.show_cell_focus;
        if styles.select_header.is_some() {
            self.param.select_header_style = styles.select_header;
        }
        self.param.show_header_focus = styles.show_header_focus;
        if styles.select_footer.is_some() {
            self.param.select_footer_style = styles.select_footer;
        }
        self.param.show_footer_focus = styles.show_footer_focus;
        if styles.focus_style.is_some() {
            self.param.focus_style = styles.focus_style;
        }
        self
    }

    /// Base style for the table.
    #[inline]
    pub fn style(mut self, style: Style) -> Self {
        self.param.style = style;
        self.param.block = self.param.block.map(|v| v.style(self.param.style));
        self
    }

    /// Base style for the table.
    #[inline]
    pub fn header_style(mut self, style: Option<Style>) -> Self {
        self.param.header_style = style;
        self
    }

    /// Base style for the table.
    #[inline]
    pub fn footer_style(mut self, style: Option<Style>) -> Self {
        self.param.footer_style = style;
        self
    }

    /// Style for a selected row. The chosen selection must support
    /// row-selection for this to take effect.
    #[inline]
    pub fn select_row_style(mut self, select_style: Option<Style>) -> Self {
        self.param.select_row_style = select_style;
        self
    }

    /// Add the focus-style to the row-style if the table is focused.
    #[inline]
    pub fn show_row_focus(mut self, show: bool) -> Self {
        self.param.show_row_focus = show;
        self
    }

    /// Style for a selected column. The chosen selection must support
    /// column-selection for this to take effect.
    #[inline]
    pub fn select_column_style(mut self, select_style: Option<Style>) -> Self {
        self.param.select_column_style = select_style;
        self
    }

    /// Add the focus-style to the column-style if the table is focused.
    #[inline]
    pub fn show_column_focus(mut self, show: bool) -> Self {
        self.param.show_column_focus = show;
        self
    }

    /// Style for a selected cell. The chosen selection must support
    /// cell-selection for this to take effect.
    #[inline]
    pub fn select_cell_style(mut self, select_style: Option<Style>) -> Self {
        self.param.select_cell_style = select_style;
        self
    }

    /// Add the focus-style to the cell-style if the table is focused.
    #[inline]
    pub fn show_cell_focus(mut self, show: bool) -> Self {
        self.param.show_cell_focus = show;
        self
    }

    /// Style for a selected header cell. The chosen selection must
    /// support column-selection for this to take effect.
    #[inline]
    pub fn select_header_style(mut self, select_style: Option<Style>) -> Self {
        self.param.select_header_style = select_style;
        self
    }

    /// Add the focus-style to the header-style if the table is focused.
    #[inline]
    pub fn show_header_focus(mut self, show: bool) -> Self {
        self.param.show_header_focus = show;
        self
    }

    /// Style for a selected footer cell. The chosen selection must
    /// support column-selection for this to take effect.
    #[inline]
    pub fn select_footer_style(mut self, select_style: Option<Style>) -> Self {
        self.param.select_footer_style = select_style;
        self
    }

    /// Add the footer-style to the table-style if the table is focused.
    #[inline]
    pub fn show_footer_focus(mut self, show: bool) -> Self {
        self.param.show_footer_focus = show;
        self
    }

    /// This style will be patched onto the selection to indicate that
    /// the widget has the input focus.
    ///
    /// The selection must support some kind of selection for this to
    /// be effective.
    #[inline]
    pub fn focus_style(mut self, focus_style: Option<Style>) -> Self {
        self.param.focus_style = focus_style;
        self
    }

    /// Inherent width.
    #[inline]
    pub fn width(&self) -> u16 {
        let sa = ScrollArea::new()
            .style(self.param.style)
            .block(self.param.block.as_ref())
            .h_scroll(self.param.hscroll.as_ref())
            .v_scroll(self.param.vscroll.as_ref());
        let padding = sa.padding();
        let width = total_width(&self.param, 0);

        width + padding.left + padding.right
    }

    /// Inherent height.
    #[inline]
    pub fn height(&self) -> u16 {
        let sa = ScrollArea::new()
            .style(self.param.style)
            .block(self.param.block.as_ref())
            .h_scroll(self.param.hscroll.as_ref())
            .v_scroll(self.param.vscroll.as_ref());
        let padding = sa.padding();
        let header = self
            .param
            .header
            .iter()
            .map(|v| v.height() as u16)
            .max()
            .unwrap_or(0);
        let footer = self
            .param
            .footer
            .iter()
            .map(|v| v.height() as u16)
            .max()
            .unwrap_or(0);

        1 + header + footer + padding.top + padding.bottom
    }
}

fn total_width(param: &RenderParam<'_>, area_width: u16) -> u16 {
    match param.layout_width {
        LayoutWidth::Length(len) => len,
        LayoutWidth::Columns => {
            let mut width = 0;
            for w in param.widths.iter().copied() {
                match w {
                    Constraint::Min(v) => width += v + param.column_spacing,
                    Constraint::Max(v) => width += v + param.column_spacing,
                    Constraint::Length(v) => width += v + param.column_spacing,
                    Constraint::Percentage(p) => {
                        width += (((area_width as u32) * (p as u32)) / 100) as u16;
                    }
                    Constraint::Ratio(n, d) => {
                        width += (((area_width as u32) * n) / d) as u16;
                    }
                    Constraint::Fill(_) => {
                        /* unsupported, use dummy */
                        width += 10;
                    }
                }
            }
            max(width, area_width)
        }
        LayoutWidth::Area => area_width,
    }
}

// Do the column-layout. Fill in missing columns, if necessary.
fn layout_columns(param: &RenderParam<'_>, area_width: u16) -> (u16, Rc<[Rect]>, Rc<[Rect]>) {
    let width = total_width(param, area_width);
    let area = Rect::new(0, 0, width, 0);

    let (layout, spacers) = Layout::horizontal(&param.widths)
        .flex(param.flex)
        .spacing(param.column_spacing)
        .split_with_spacers(area);

    (width, layout, spacers)
}

// Layout header/table/footer
#[inline]
fn layout_areas(param: &RenderParam<'_>, area: Rect) -> Rc<[Rect]> {
    let heights = [
        Constraint::Length(
            param
                .header
                .iter()
                .map(|v| v.height() as u16)
                .max()
                .unwrap_or(0),
        ),
        Constraint::Fill(1),
        Constraint::Length(
            param
                .footer
                .iter()
                .map(|v| v.height() as u16)
                .max()
                .unwrap_or(0),
        ),
    ];

    Layout::vertical(heights).split(area)
}

impl<'a, T: Copy, Selection> StatefulWidget for Table<'a, T, Selection>
where
    T: 'a,
    Selection: TableSelection + Default,
{
    type State = TableState<Selection>;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        let mut data = DataCore::new(self.data);
        render_table(&mut data, &self.param, area, buf, state);
    }
}

#[inline]
fn reserve_n<T>(vec: &mut Vec<T>, n: usize) {
    if vec.capacity() < n {
        vec.reserve(n - vec.capacity());
    }
}

fn render_table<'a, Selection: TableSelection>(
    table: &mut dyn TableData,
    param: &RenderParam<'a>,
    area: Rect,
    buf: &mut Buffer,
    state: &mut TableState<Selection>,
) {
    state.rows = table.row_estimate();
    state.columns = param.widths.len();
    state.area = area;

    let sa = ScrollArea::new()
        .style(param.style)
        .block(param.block.as_ref())
        .h_scroll(param.hscroll.as_ref())
        .v_scroll(param.vscroll.as_ref());
    state.inner = sa.inner(area, Some(&state.hscroll), Some(&state.vscroll));

    let l_rows = layout_areas(param, state.inner);
    state.header_area = l_rows[0];
    state.table_area = l_rows[1];
    state.footer_area = l_rows[2];

    // horizontal layout
    let (width, l_columns, l_spacers) = layout_columns(param, state.table_area.width);
    calculate_column_areas(state.columns, l_columns.as_ref(), l_spacers.as_ref(), state);

    // render block only
    sa.render_block(area, buf);

    // render header & footer
    render_header(
        param,
        state.columns,
        width,
        l_columns.as_ref(),
        l_spacers.as_ref(),
        state.header_area,
        buf,
        state,
    );
    render_footer(
        param,
        state.columns,
        width,
        l_columns.as_ref(),
        l_spacers.as_ref(),
        state.footer_area,
        buf,
        state,
    );

    // render table
    state.row_areas.clear();
    reserve_n(&mut state.row_areas, area.height as usize);
    state.row_heights = if param.varying_heights {
        RowHeights::Varying(Default::default())
    } else {
        RowHeights::Uniform(1)
    };
    state.vscroll.set_page_len(0);
    state.hscroll.set_page_len(area.width as usize);

    let mut ctx = TableContext {
        row: 0,
        col: 0,
        focus: state.focus.get(),
        selected_cell: false,
        selected_row: false,
        selected_column: false,
        style: param.style,
        select_style: None,
        column_layout: &state.column_layout,
        space_area: Default::default(),
        row_area: Default::default(),
        non_exhaustive: NonExhaustive,
    };

    let mut row = None;
    let mut row_heights = mem::take(&mut state.tmp_row_heights);
    reserve_n(&mut row_heights, area.height as usize);
    let mut row_buf = mem::take(&mut state.tmp_row_buf);
    'll: {
        if !table.has_data() {
            break 'll;
        }

        // iterate to offset row.
        let mut row_y = state.table_area.y;
        row_buf.resize(Rect::new(0, 0, width, 1));

        // skip to offset.
        if state.rows != 0 && !param.varying_heights {
            // fast path. iterator knows its len.
            if !table.nth(state.vscroll.offset()) {
                break 'll;
            }
            row = Some(state.vscroll.offset());
        } else {
            // loooop
            loop {
                if !table.next() {
                    break 'll;
                };

                row = row.map_or(Some(0), |v| Some(v + 1));

                if row.expect("row") >= state.vscroll.offset() {
                    break;
                }

                if param.varying_heights {
                    let row_height = table.row_height(&ctx);
                    state.row_heights.push(row_height, true)
                }
            }
        }
        // if !param.varying_heights {
        //     // need to establish a fixed row-height.
        //     // later only this cached value will be used.
        //     let row_height = table.call_row_height(&ctx);
        //     state.row_heights.push(row_height, false);
        // }

        // render-loop
        loop {
            ctx.row = row.expect("row");
            ctx.col = 0;
            ctx.selected_cell = false;
            ctx.selected_row = false;
            ctx.selected_column = false;
            ctx.select_style = None;
            ctx.focus = false;
            ctx.row_area = Rect::default();
            ctx.space_area = Rect::default();

            // Render each row to a temporary buffer.
            let row_height = table.row_height(&ctx);
            state.row_heights.push(row_height, false);
            let render_row_area = Rect::new(0, 0, width, row_height);
            ctx.row_area = render_row_area;
            row_buf.resize(render_row_area);
            row_heights.push(row_height);

            // Target area for the finished row.
            let visible_row_area = Rect::new(
                state.table_area.x,
                row_y,
                state.table_area.width,
                render_row_area.height,
            )
            .intersection(state.table_area);
            state.row_areas.push(visible_row_area);
            state.vscroll.page_len += 1;

            if state.selection.is_selected_row(row.expect("row")) {
                ctx.selected_row = true;
                ctx.select_style = patch_select(
                    param.select_row_style,
                    param.focus_style,
                    state.focus.get(),
                    param.show_row_focus,
                );
            }

            let render_cells = if render_row_area.height > 0 {
                if let Some(row_style) = ctx.select_style {
                    row_buf.set_style(render_row_area, row_style);
                } else {
                    row_buf.set_style(render_row_area, param.style);
                }
                table.render_row(render_row_area, &mut row_buf, &ctx)
            } else {
                true
            };

            // can skip this entirely
            if render_cells && render_row_area.height > 0 {
                let mut col = 0;
                loop {
                    if col >= state.columns {
                        break;
                    }

                    ctx.col = col;
                    ctx.selected_cell = false;
                    ctx.selected_column = false;
                    ctx.select_style = None;

                    let render_cell_area = Rect::new(
                        l_columns[col].x,
                        0,
                        l_columns[col].width,
                        render_row_area.height,
                    );
                    ctx.space_area = Rect::new(
                        l_spacers[col + 1].x,
                        0,
                        l_spacers[col + 1].width,
                        render_row_area.height,
                    );

                    if state.selection.is_selected_column(col) {
                        ctx.selected_column = true;
                        ctx.select_style = patch_select(
                            param.select_column_style,
                            param.focus_style,
                            state.focus.get(),
                            param.show_column_focus,
                        );
                    }

                    if state.selection.is_selected_cell(col, row.expect("row")) {
                        ctx.selected_cell = true;
                        ctx.select_style = patch_select(
                            param.select_cell_style,
                            param.focus_style,
                            state.focus.get(),
                            param.show_cell_focus,
                        );
                    }

                    // at least partially visible?
                    if render_cell_area.right() > state.hscroll.offset as u16
                        || render_cell_area.left() < state.hscroll.offset as u16 + area.width
                    {
                        if let Some(select_style) = ctx.select_style {
                            row_buf.set_style(render_cell_area, select_style);
                            row_buf.set_style(ctx.space_area, select_style);
                        }
                        table.render_cell(col, render_cell_area, &mut row_buf, &ctx);
                    }

                    col += 1;
                }

                // render shifted and clipped row.
                // this moves the cells from row_buf to the screen buf.
                transfer_buffer(
                    &mut row_buf,
                    state.hscroll.offset() as u16,
                    visible_row_area,
                    buf,
                );
            }

            if !table.next() {
                break 'll;
            }

            row = Some(row.expect("row").saturating_add(1));
            row_y += render_row_area.height;

            if visible_row_area.bottom() >= state.table_area.bottom() {
                break;
            }
        }

        if !param.varying_heights {
            // skip to a guess for the last page.
            //
            // the guess uses row-height is 1, which may read a few more lines than
            // absolutely necessary.
            //
            // if the iterator returns 0 rows this will still work and be slower.
            let skip_rows = state
                .rows
                .saturating_sub(row.map_or(0, |v| v + 1))
                .saturating_sub(state.table_area.height as usize);
            // if we can still skip some rows, then the data so far is useless.
            if skip_rows > 0 {
                row_heights.clear();
            }

            if table.nth(skip_rows) {
                row = Some(row.map_or(skip_rows, |row| row + skip_rows + 1));
            } else {
                break 'll;
            }
        }

        let mut sum_height = row_heights.iter().sum::<u16>();
        loop {
            let row_height = table.row_height(&ctx);
            state.row_heights.push(row_height, false);
            row_heights.push(row_height);

            // Keep a rolling sum of the heights and drop unnecessary info.
            // We don't need more info, and there will be a lot more otherwise.
            sum_height += row_height;
            if sum_height.saturating_sub(row_heights.first().copied().unwrap_or_default())
                > state.table_area.height
            {
                let lost_height = row_heights.remove(0);
                sum_height -= lost_height;
            }

            if !table.next() {
                break;
            };

            row = Some(row.expect("row") + 1);
        }
    }

    state.rows = row.map_or(0, |v| v + 1);
    // have we got a page worth of data?
    if let Some(last_page) = calc_last_page(state.table_area.height, &mut row_heights) {
        state.vscroll.set_max_offset(state.rows - last_page);
    } else {
        // we don't have enough data to establish the last page.
        // either there are not enough rows or the given row-count
        // was off. make a guess.
        state
            .vscroll
            .set_max_offset(state.rows.saturating_sub(state.table_area.height as usize));
    }
    state
        .hscroll
        .set_max_offset(width.saturating_sub(state.table_area.width) as usize);
    state.selection.validate_rows(state.rows);
    state.selection.validate_cols(state.columns);

    // render only the scrollbars.
    ScrollArea::new()
        .style(param.style)
        .block(param.block.as_ref())
        .h_scroll(param.hscroll.as_ref())
        .v_scroll(param.vscroll.as_ref())
        .render_scrollbars(
            area,
            buf,
            &mut ScrollAreaState::new()
                .h_scroll(&mut state.hscroll)
                .v_scroll(&mut state.vscroll),
        );

    row_heights.clear();
    state.tmp_row_heights = row_heights;
    state.tmp_row_buf = row_buf;
}

#[allow(clippy::too_many_arguments)]
fn render_footer<Selection: TableSelection>(
    param: &RenderParam<'_>,
    columns: usize,
    width: u16,
    l_columns: &[Rect],
    l_spacers: &[Rect],
    area: Rect,
    buf: &mut Buffer,
    state: &mut TableState<Selection>,
) {
    let height = param
        .footer
        .iter()
        .map(|v| v.height() as u16)
        .max()
        .unwrap_or(0);

    if height > 0 {
        let render_row_area = Rect::new(0, 0, width, height);
        let mut row_buf = mem::take(&mut state.tmp_row_buf);
        row_buf.resize(render_row_area);

        row_buf.set_style(render_row_area, param.style);
        if let Some(footer_style) = param.footer_style {
            row_buf.set_style(render_row_area, footer_style);
        }

        for (col, text) in param.footer.iter().enumerate() {
            if col >= columns {
                break;
            }

            let render_cell_area =
                Rect::new(l_columns[col].x, 0, l_columns[col].width, area.height);
            let render_space_area = Rect::new(
                l_spacers[col + 1].x,
                0,
                l_spacers[col + 1].width,
                area.height,
            );

            if state.selection.is_selected_column(col) {
                if let Some(selected_style) = patch_select(
                    param.select_footer_style,
                    param.focus_style,
                    state.focus.get(),
                    param.show_footer_focus,
                ) {
                    row_buf.set_style(render_cell_area, selected_style);
                    row_buf.set_style(render_space_area, selected_style);
                }
            };

            // partially visible?
            if render_cell_area.right() > state.hscroll.offset as u16
                || render_cell_area.left() < state.hscroll.offset as u16 + area.width
            {
                text.render(render_cell_area, &mut row_buf);
            }
        }

        // render shifted and clipped row.
        transfer_buffer(&mut row_buf, state.hscroll.offset() as u16, area, buf);

        state.tmp_row_buf = row_buf;
    }
}

#[allow(clippy::too_many_arguments)]
fn render_header<Selection: TableSelection>(
    param: &RenderParam<'_>,
    columns: usize,
    width: u16,
    l_columns: &[Rect],
    l_spacers: &[Rect],
    area: Rect,
    buf: &mut Buffer,
    state: &mut TableState<Selection>,
) {
    let height = param
        .header
        .iter()
        .map(|v| v.height() as u16)
        .max()
        .unwrap_or(0);

    if height > 0 {
        let render_row_area = Rect::new(0, 0, width, height);
        let mut row_buf = mem::take(&mut state.tmp_row_buf);
        row_buf.resize(render_row_area);

        row_buf.set_style(render_row_area, param.style);
        if let Some(header_style) = param.header_style {
            row_buf.set_style(render_row_area, header_style);
        }

        for (col, text) in param.header.iter().enumerate() {
            if col >= columns {
                break;
            }

            let render_cell_area =
                Rect::new(l_columns[col].x, 0, l_columns[col].width, area.height);
            let render_space_area = Rect::new(
                l_spacers[col + 1].x,
                0,
                l_spacers[col + 1].width,
                area.height,
            );

            if state.selection.is_selected_column(col) {
                if let Some(selected_style) = patch_select(
                    param.select_header_style,
                    param.focus_style,
                    state.focus.get(),
                    param.show_header_focus,
                ) {
                    row_buf.set_style(render_cell_area, selected_style);
                    row_buf.set_style(render_space_area, selected_style);
                }
            };

            // partially visible?
            if render_cell_area.right() > state.hscroll.offset as u16
                || render_cell_area.left() < state.hscroll.offset as u16 + area.width
            {
                text.render(render_cell_area, &mut row_buf);
            }
        }

        // render shifted and clipped row.
        transfer_buffer(&mut row_buf, state.hscroll.offset() as u16, area, buf);

        state.tmp_row_buf = row_buf;
    }
}

fn calculate_column_areas<Selection>(
    columns: usize,
    l_columns: &[Rect],
    l_spacers: &[Rect],
    state: &mut TableState<Selection>,
) {
    state.column_areas.clear();
    reserve_n(&mut state.column_areas, l_columns.len());
    state.column_layout.clear();
    reserve_n(&mut state.column_layout, l_columns.len());

    let mut col = 0;
    let shift = state.hscroll.offset() as isize;
    loop {
        if col >= columns {
            break;
        }

        state.column_layout.push(Rect::new(
            l_columns[col].x,
            0,
            l_columns[col].width + l_spacers[col + 1].width,
            0,
        ));

        let cell_x1 = l_columns[col].x as isize;
        let cell_x2 = (l_columns[col].x + l_columns[col].width + l_spacers[col + 1].width) as isize;

        let squish_x1 = cell_x1.saturating_sub(shift);
        let squish_x2 = cell_x2.saturating_sub(shift);

        let abs_x1 = max(0, squish_x1) as u16;
        let abs_x2 = max(0, squish_x2) as u16;

        let v_area = Rect::new(
            state.table_area.x + abs_x1,
            state.table_area.y,
            abs_x2 - abs_x1,
            state.table_area.height,
        );
        state
            .column_areas
            .push(v_area.intersection(state.table_area));

        col += 1;
    }
}

fn patch_select(
    style: Option<Style>,
    focus_style: Option<Style>,
    focus: bool,
    show_focus: bool,
) -> Option<Style> {
    if let Some(style) = style {
        if let Some(focus_style) = focus_style {
            if focus && show_focus {
                Some(style.patch(focus_style))
            } else {
                Some(fallback_select_style(style))
            }
        } else {
            if focus && show_focus {
                Some(revert_style(style))
            } else {
                Some(fallback_select_style(style))
            }
        }
    } else {
        None
    }
}

fn calc_last_page(height: u16, row_heights: &mut Vec<u16>) -> Option<usize> {
    let mut sum_heights = 0;
    let mut n_rows = 0;
    while let Some(h) = row_heights.pop() {
        sum_heights += h;
        n_rows += 1;
        if sum_heights >= height {
            break;
        }
    }

    if sum_heights < height {
        None
    } else {
        Some(n_rows)
    }
}
