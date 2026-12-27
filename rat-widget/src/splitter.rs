//! Vertical or horizontal multiple split.
//!
//! ```
//! # use ratatui_core::buffer::Buffer;
//! # use ratatui_core::layout::{Constraint, Rect};
//! # use ratatui_core::text::Line;
//! # use ratatui_core::widgets::{Widget, StatefulWidget};
//! use rat_widget::splitter::{Split, SplitState, SplitType};
//! # struct State { split: SplitState }
//! # let mut state = State { split: Default::default() };
//! # let area = Rect::default();
//! # let mut buf = Buffer::default();
//! # let buf = &mut buf;
//!
//! let split = Split::horizontal()
//!     .constraints([
//!         Constraint::Length(25),
//!         Constraint::Length(25),
//!         Constraint::Fill(1),
//!     ])
//!     .split_type(SplitType::Scroll)
//!     .into_widget(area, &mut state.split);
//!
//! Line::from("first")
//!     .render(state.split.widget_areas[0], buf);
//!
//! Line::from("second")
//!     .render(state.split.widget_areas[1], buf);
//!
//! Line::from("third")
//!     .render(state.split.widget_areas[2], buf);
//!
//! // render split decorations
//! split.render(area, buf, &mut state.split);
//!
//! ```
use crate::_private::NonExhaustive;
use crate::splitter::layout::layout_split;
use crate::splitter::util::{get_fill_char, get_join_0, get_join_1, get_mark_0, get_mark_1};
use crate::util::{fill_buf_area, revert_style};
use rat_cursor::HasScreenCursor;
use rat_event::util::{MouseFlagsN, item_at};
use rat_event::{HandleEvent, MouseOnly, Outcome, Regular, ct_event, event_flow};
use rat_focus::{FocusBuilder, FocusFlag, HasFocus, Navigation};
use rat_reloc::{RelocatableState, relocate_area, relocate_areas, relocate_positions};
use ratatui_core::buffer::Buffer;
use ratatui_core::layout::{Constraint, Direction, Position, Rect};
use ratatui_core::style::Style;
use ratatui_core::widgets::{StatefulWidget, Widget};
use ratatui_crossterm::crossterm::event::Event;
use ratatui_widgets::block::Block;
use ratatui_widgets::borders::BorderType;
use std::cmp::{max, min};
use std::rc::Rc;
use unicode_segmentation::UnicodeSegmentation;

#[derive(Debug, Clone)]
/// Splits the area in multiple parts and renders a UI that
/// allows changing the sizes.
///
/// * Can hide/show regions.
/// * Resize
///     * neighbours only
///     * all regions
/// * Horizontal / vertical split. Choose one.
///
/// The widget doesn't hold references to the content widgets,
/// instead it gives back the regions where the content can be
/// rendered.
///
/// 1. Construct the Split.
/// 2. Call [Split::into_widgets] to create the actual
///    widget and the layout of the regions.
/// 3. Render the content areas.
/// 4. Render the split widget last. There are options that
///    will render above the widgets and use part of the content
///    area.
///
pub struct Split<'a> {
    // direction
    direction: Direction,
    // start constraints. used when
    // there are no widths in the state.
    constraints: Vec<Constraint>,
    // resize constraints for each area.
    resize_constraints: Vec<ResizeConstraint>,
    // default hidden splits.
    hidden: Vec<bool>,
    // resize options
    resize: SplitResize,

    // split rendering
    split_type: SplitType,
    // joiner left/top
    join_0: Option<BorderType>,
    // joiner right/bottom
    join_1: Option<BorderType>,
    // offset from left/top for the split-mar-k
    mark_offset: u16,
    // mar-k char 1
    mark_0_char: Option<&'a str>,
    // mar-k char 2
    mark_1_char: Option<&'a str>,

    // styling
    style: Style,
    block: Option<Block<'a>>,
    arrow_style: Option<Style>,
    drag_style: Option<Style>,
}

/// Widget for the Layout of the split.
#[derive(Debug, Clone)]
pub struct LayoutWidget<'a> {
    split: Rc<Split<'a>>,
}

/// Primary widget for rendering the Split.
#[derive(Debug, Clone)]
pub struct SplitWidget<'a> {
    split: Rc<Split<'a>>,
}

///
/// Combined styles for the Split.
///
#[derive(Debug, Clone)]
pub struct SplitStyle {
    /// Base style
    pub style: Style,
    /// Block
    pub block: Option<Block<'static>>,
    pub border_style: Option<Style>,
    pub title_style: Option<Style>,
    /// Arrow style.
    pub arrow_style: Option<Style>,
    /// Style while dragging.
    pub drag_style: Option<Style>,

    /// Marker for a horizontal split.
    /// Only the first 2 chars are used.
    pub horizontal_mark: Option<&'static str>,
    /// Marker for a vertical split.
    /// Only the first 2 chars are used.
    pub vertical_mark: Option<&'static str>,

    pub non_exhaustive: NonExhaustive,
}

/// Render variants for the splitter.
#[derive(Debug, Default, Clone, Copy, Eq, PartialEq)]
pub enum SplitType {
    /// Render a full splitter between the widgets. Reduces the area for
    /// each widget. Renders a blank border.
    #[default]
    FullEmpty,
    /// Render a full splitter between the widgets. Reduces the area for
    /// each widget. Renders a plain line border.
    FullPlain,
    /// Render a full splitter between the widgets. Reduces the area for
    /// each widget. Renders a double line border.
    FullDouble,
    /// Render a full splitter between the widgets. Reduces the area for
    /// each widget. Renders a thick line border.
    FullThick,
    /// Render a full splitter between the widgets. Reduces the area for
    /// each widget. Renders a border with a single line on the inside
    /// of a half block.
    FullQuadrantInside,
    /// Render a full splitter between the widgets. Reduces the area for
    /// each widget. Renders a border with a single line on the outside
    /// of a half block.
    FullQuadrantOutside,
    /// Render a minimal splitter, consisting just the two marker chars
    /// rendered over the left/top widget.
    ///
    /// If the left widget has a Scroll in that area this will integrate
    /// nicely. You will have to set `start_margin` with Scroll, then
    /// Scroll can adjust its rendering to leave space for the markers.
    /// And you want to set a `mark_offset` here.
    ///
    /// The widget will get the full area, only the marker is used
    /// for mouse interactions.
    Scroll,
    /// Don't render a splitter, fully manual mode.
    ///
    /// The widget will have the full area, but the event-handling will
    /// use the last column/row of the widget for moving the split.
    /// This can be adjusted if you change `state.split[n]` which provides
    /// the active area.
    Widget,
}

/// Strategy for resizing the split-areas.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum SplitResize {
    /// When changing a split-position limit resizing to the two
    /// adjacent neighbours of the split.
    Neighbours,
    /// When changing a split-position, allow all positions in the
    /// widgets area. Minus the minimum space required to draw the
    /// split itself.
    #[default]
    Full,
}

/// How will one split area be resized when resizing the whole split-widget.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum ResizeConstraint {
    /// The length of the split-area will stay fixed, if possible.
    Fixed,
    /// The length of the split-area will scale with the widget.
    /// Each area will get a proportional part according to its current length.
    #[default]
    ScaleProportional,
    /// The length of the split-area will scale with the widget.
    /// Each area will get the same proportion of the change.
    ///
    /// If you mix this with ScaleProportional this will not work,
    /// because I don't know what you would expect to happen.
    ScaleEqual,
}

const SPLIT_WIDTH: u16 = 1;

/// State & event handling.
#[derive(Debug)]
pub struct SplitState {
    /// Total area.
    /// __readonly__. renewed for each render.
    pub area: Rect,
    /// Area inside the border.
    /// __readonly__. renewed for each render.
    pub inner: Rect,
    /// The widget areas.
    /// Use this after calling layout() to render your widgets.
    /// __readonly__ renewed for each render.
    pub widget_areas: Vec<Rect>,
    /// Area used by the splitter. This is area is used for moving the splitter.
    /// It might overlap with the widget area.
    /// __readonly__ renewed for each render.
    pub splitline_areas: Vec<Rect>,
    /// Start position for drawing the mar-k.
    /// __readonly__ renewed for each render.
    pub splitline_mark_position: Vec<Position>,
    /// Offset of the mar-k from top/left.
    /// __readonly__ renewed for each render.
    pub mark_offset: u16,

    /// Direction of the split.
    /// __readonly__ renewed for each render.
    pub direction: Direction,
    /// __readonly__ renewed for each render.
    pub split_type: SplitType,
    /// __readonly__ renewed for each render.
    pub resize: SplitResize,

    /// Layout-widths for the split-areas.
    ///
    /// This information is used after the initial render to
    /// lay out the splitter.
    area_length: Vec<u16>,
    /// Constraints for the areas. Will be adjusted when
    /// resizing individual areas but not after a resize
    /// of the full widget.
    area_constraint: Vec<Constraint>,
    /// Saved lengths for hidden splits.
    hidden_length: Vec<u16>,

    /// Focus.
    /// __read+write__
    pub focus: FocusFlag,
    /// If the splitter has the focus you can navigate between
    /// the split-markers. This is the currently active split-marker.
    /// __read+write__
    pub focus_marker: Option<usize>,

    /// Mouseflags.
    /// __read+write__
    pub mouse: MouseFlagsN,

    /// Rendering is split into base-widget and menu-popup.
    /// Relocate after rendering the popup.
    relocate_split: bool,

    pub non_exhaustive: NonExhaustive,
}

impl SplitType {
    pub fn is_full(&self) -> bool {
        use SplitType::*;
        match self {
            FullEmpty => true,
            FullPlain => true,
            FullDouble => true,
            FullThick => true,
            FullQuadrantInside => true,
            FullQuadrantOutside => true,
            Scroll => false,
            Widget => false,
        }
    }
}

impl Default for SplitStyle {
    fn default() -> Self {
        Self {
            style: Default::default(),
            block: Default::default(),
            border_style: Default::default(),
            title_style: Default::default(),
            arrow_style: Default::default(),
            drag_style: Default::default(),
            horizontal_mark: Default::default(),
            vertical_mark: Default::default(),
            non_exhaustive: NonExhaustive,
        }
    }
}

impl<'a> Default for Split<'a> {
    fn default() -> Self {
        Self {
            direction: Direction::Horizontal,
            constraints: Default::default(),
            resize_constraints: Default::default(),
            hidden: Default::default(),
            resize: Default::default(),
            split_type: Default::default(),
            join_0: Default::default(),
            join_1: Default::default(),
            mark_offset: Default::default(),
            mark_0_char: Default::default(),
            mark_1_char: Default::default(),
            style: Default::default(),
            block: Default::default(),
            arrow_style: Default::default(),
            drag_style: Default::default(),
        }
    }
}

impl<'a> Split<'a> {
    /// Create a new split.
    ///
    /// To have any split-areas you must set a list of
    /// [constraints](Split::constraints) for both the number
    /// and initial sizes of the areas.
    pub fn new() -> Self {
        Self::default()
    }

    /// Horizontal split.
    pub fn horizontal() -> Self {
        Self {
            direction: Direction::Horizontal,
            ..Default::default()
        }
    }

    /// Vertical split
    pub fn vertical() -> Self {
        Self {
            direction: Direction::Horizontal,
            ..Default::default()
        }
    }

    /// Set constraints for the initial area sizes.
    /// If the window is resized the current widths are used as
    /// constraints for recalculating.
    ///
    /// The number of constraints determines the number of areas.
    pub fn constraints(mut self, constraints: impl IntoIterator<Item = Constraint>) -> Self {
        self.constraints = constraints.into_iter().collect();
        self.resize_constraints
            .resize(self.constraints.len(), ResizeConstraint::ScaleProportional);
        self.hidden.resize(self.constraints.len(), false);
        self
    }

    /// Set the behaviour for each area when resizing the split-widget itself.
    ///
    /// __Panic__
    ///
    /// n must be within the bounds given by [constraints][Self::constraints].
    pub fn resize_constraint(mut self, n: usize, constraint: ResizeConstraint) -> Self {
        self.resize_constraints[n] = constraint;
        self
    }

    /// Set the split to hidden as a default.
    ///
    /// __Panic__
    ///
    /// n must be within the bounds given by [constraints][Self::constraints].
    pub fn hidden(mut self, n: usize) -> Self {
        self.hidden[n] = true;
        self
    }

    /// Layout direction of the widgets.
    /// Direction::Horizontal means the widgets are laid out left to right,
    /// with a vertical split area in between.
    pub fn direction(mut self, direction: Direction) -> Self {
        self.direction = direction;
        self
    }

    /// Controls rendering of the splitter.
    pub fn split_type(mut self, split_type: SplitType) -> Self {
        self.split_type = split_type;
        self
    }

    /// Controls resizing the split areas.
    pub fn resize(mut self, resize: SplitResize) -> Self {
        self.resize = resize;
        self
    }

    /// Draw a join character between the split and the
    /// borders. This sets the border type used for the
    /// surrounding border.
    pub fn join(mut self, border: BorderType) -> Self {
        self.join_0 = Some(border);
        self.join_1 = Some(border);
        self
    }

    /// Draw a join character between the split and the
    /// border on the left/top side. This sets the border type
    /// used for the left/top border.
    pub fn join_0(mut self, border: BorderType) -> Self {
        self.join_0 = Some(border);
        self
    }

    /// Draw a join character between the split and the
    /// border on the right/bottom side. This sets the border type
    /// used for the right/bottom border.
    pub fn join_1(mut self, border: BorderType) -> Self {
        self.join_1 = Some(border);
        self
    }

    /// Outer block.
    pub fn block(mut self, block: Block<'a>) -> Self {
        self.block = Some(block);
        self
    }

    /// Set all styles.
    pub fn styles(mut self, styles: SplitStyle) -> Self {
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

        if styles.drag_style.is_some() {
            self.drag_style = styles.drag_style;
        }
        if styles.arrow_style.is_some() {
            self.arrow_style = styles.arrow_style;
        }
        match self.direction {
            Direction::Horizontal => {
                if let Some(mark) = styles.horizontal_mark {
                    let mut g = mark.graphemes(true);
                    if let Some(g0) = g.next() {
                        self.mark_0_char = Some(g0);
                    }
                    if let Some(g1) = g.next() {
                        self.mark_1_char = Some(g1);
                    }
                }
            }
            Direction::Vertical => {
                if let Some(mark) = styles.vertical_mark {
                    let mut g = mark.graphemes(true);
                    if let Some(g0) = g.next() {
                        self.mark_0_char = Some(g0);
                    }
                    if let Some(g1) = g.next() {
                        self.mark_1_char = Some(g1);
                    }
                }
            }
        }
        self
    }

    /// Style for the split area.
    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self.block = self.block.map(|v| v.style(style));
        self
    }

    /// Style for the arrows.
    pub fn arrow_style(mut self, style: Style) -> Self {
        self.arrow_style = Some(style);
        self
    }

    /// Style while dragging the splitter.
    pub fn drag_style(mut self, style: Style) -> Self {
        self.drag_style = Some(style);
        self
    }

    /// Offset for the split marker from the top/left.
    pub fn mark_offset(mut self, offset: u16) -> Self {
        self.mark_offset = offset;
        self
    }

    /// First marker char for the splitter.
    pub fn mark_0(mut self, mark: &'a str) -> Self {
        self.mark_0_char = Some(mark);
        self
    }

    /// Second marker char for the splitter.
    pub fn mark_1(mut self, mark: &'a str) -> Self {
        self.mark_1_char = Some(mark);
        self
    }

    /// Constructs the widget for rendering.
    ///
    /// Returns the SplitWidget that actually renders the split decorations.
    ///
    /// Use [SplitState::widget_areas] to render your contents, and
    /// then render the SplitWidget. This allows it to render some
    /// decorations on top of your widgets.
    ///
    /// __Note__
    ///
    /// If you don't use [SplitType::Scroll] you can just render
    /// the splitter immediately and render your content next.
    pub fn into_widget(self, area: Rect, state: &mut SplitState) -> SplitWidget<'a> {
        layout_split(&self, area, state);
        SplitWidget {
            split: Rc::new(self),
        }
    }

    /// Constructs the widgets for rendering.
    ///
    /// Returns the LayoutWidget that must run first. It
    /// doesn't actually render anything, it just calculates
    /// the layout for the split regions.
    ///
    /// Use the layout in [SplitState::widget_areas] to render
    /// your widgets.
    ///
    /// The SplitWidget actually renders the split itself.
    /// Render it after you finished with the content.
    ///
    /// __Note__
    ///
    /// Use this if you need to render the splitter inside a Clipper
    /// or Form. The result fits in with
    /// [ClipperBuffer::render2](crate::clipper::ClipperBuffer::render2).
    ///
    pub fn into_widgets(self) -> (LayoutWidget<'a>, SplitWidget<'a>) {
        let split = Rc::new(self);
        (
            LayoutWidget {
                split: split.clone(), //
            },
            SplitWidget {
                split, //
            },
        )
    }
}

impl<'a> StatefulWidget for &Split<'a> {
    type State = SplitState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        layout_split(self, area, state);
        render_split(self, buf, state);
        state.relocate_split = false;
    }
}

impl<'a> StatefulWidget for Split<'a> {
    type State = SplitState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        layout_split(&self, area, state);
        render_split(&self, buf, state);
        state.relocate_split = false;
    }
}

impl<'a> StatefulWidget for &LayoutWidget<'a> {
    type State = SplitState;

    fn render(self, area: Rect, _buf: &mut Buffer, state: &mut Self::State) {
        // just run the layout here. SplitWidget renders the rest.
        layout_split(&self.split, area, state);
    }
}

impl<'a> StatefulWidget for LayoutWidget<'a> {
    type State = SplitState;

    fn render(self, area: Rect, _buf: &mut Buffer, state: &mut Self::State) {
        // just run the layout here. SplitWidget renders the rest.
        layout_split(&self.split, area, state);
    }
}

impl<'a> StatefulWidget for &SplitWidget<'a> {
    type State = SplitState;

    fn render(self, _area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        render_split(&self.split, buf, state);
    }
}

impl StatefulWidget for SplitWidget<'_> {
    type State = SplitState;

    fn render(self, _area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        render_split(&self.split, buf, state);
    }
}

fn render_split(split: &Split<'_>, buf: &mut Buffer, state: &mut SplitState) {
    let area = state.area;
    if state.is_focused() {
        if state.focus_marker.is_none() {
            state.focus_marker = Some(0);
        }
    } else {
        state.focus_marker = None;
    }

    split.block.clone().render(area, buf);

    for (n, split_area) in state.splitline_areas.iter().enumerate() {
        // skip 0 width/height
        if split.direction == Direction::Horizontal {
            if split_area.width == 0 {
                continue;
            }
        } else {
            if split_area.height == 0 {
                continue;
            }
        }

        let (style, arrow_style) = if Some(n) == state.mouse.drag.get()
            || Some(n) == state.focus_marker
            || Some(n) == state.mouse.hover.get()
        {
            if let Some(drag) = split.drag_style {
                (drag, drag)
            } else {
                (revert_style(split.style), revert_style(split.style))
            }
        } else {
            if let Some(arrow) = split.arrow_style {
                (split.style, arrow)
            } else {
                (split.style, split.style)
            }
        };

        if let Some(fill) = get_fill_char(split) {
            fill_buf_area(buf, *split_area, fill, style);
        }

        let mark = state.splitline_mark_position[n];
        if split.direction == Direction::Horizontal {
            if buf.area.contains((mark.x, mark.y).into()) {
                if let Some(cell) = buf.cell_mut((mark.x, mark.y)) {
                    cell.set_style(arrow_style);
                    cell.set_symbol(get_mark_0(split));
                }
            }
            if buf.area.contains((mark.x, mark.y + 1).into()) {
                if let Some(cell) = buf.cell_mut((mark.x, mark.y + 1)) {
                    cell.set_style(arrow_style);
                    cell.set_symbol(get_mark_1(split));
                }
            }
        } else {
            if let Some(cell) = buf.cell_mut((mark.x, mark.y)) {
                cell.set_style(arrow_style);
                cell.set_symbol(get_mark_0(split));
            }
            if let Some(cell) = buf.cell_mut((mark.x + 1, mark.y)) {
                cell.set_style(arrow_style);
                cell.set_symbol(get_mark_1(split));
            }
        }

        if let Some((pos_0, c_0)) = get_join_0(split, *split_area, state) {
            if let Some(cell) = buf.cell_mut((pos_0.x, pos_0.y)) {
                cell.set_symbol(c_0);
            }
        }
        if let Some((pos_1, c_1)) = get_join_1(split, *split_area, state) {
            if let Some(cell) = buf.cell_mut((pos_1.x, pos_1.y)) {
                cell.set_symbol(c_1);
            }
        }
    }
}

mod layout {
    use crate::splitter::{ResizeConstraint, SPLIT_WIDTH, Split, SplitState, SplitType};
    use ratatui_core::layout::{Constraint, Direction, Flex, Layout, Position, Rect};
    use ratatui_widgets::block::BlockExt;

    /// Calculates the first layout according to the constraints.
    /// When a resize is detected, the current widths are used as constraints.
    pub(super) fn layout_split<'a>(widget: &Split<'a>, area: Rect, state: &mut SplitState) {
        state.area = area;
        state.inner = widget.block.inner_if_some(area);
        state.relocate_split = true;

        // use only the inner from here on
        let inner = state.inner;

        let initial_layout = state.area_length.len() != widget.constraints.len();
        let meta_change = state.direction != widget.direction
            || state.split_type != widget.split_type
            || state.mark_offset != widget.mark_offset;

        let old_len = |v: &Rect| {
            // must use the old direction to get a correct value.
            if state.direction == Direction::Horizontal {
                v.width
            } else {
                v.height
            }
        };
        let new_len = |v: &Rect| {
            // must use the old direction to get a correct value.
            if widget.direction == Direction::Horizontal {
                v.width
            } else {
                v.height
            }
        };

        let new_split_areas = if initial_layout {
            // initial
            let new_areas = Layout::new(widget.direction, widget.constraints.clone())
                .flex(Flex::Legacy)
                .split(inner);
            Some(new_areas)
        } else {
            let old_length: u16 = state.area_length.iter().sum();
            if meta_change || old_len(&inner) != old_length {
                // use cached constraints. avoids cumulative errors.
                if state.area_constraint.is_empty() {
                    for i in 0..state.area_length.len() {
                        match widget.resize_constraints[i] {
                            ResizeConstraint::Fixed => {
                                state
                                    .area_constraint
                                    .push(Constraint::Length(state.area_length[i]));
                            }
                            ResizeConstraint::ScaleProportional => {
                                if state.is_hidden(i) {
                                    state.area_constraint.push(Constraint::Length(0));
                                } else {
                                    state
                                        .area_constraint
                                        .push(Constraint::Fill(state.area_length[i]));
                                }
                            }
                            ResizeConstraint::ScaleEqual => {
                                if state.is_hidden(i) {
                                    state.area_constraint.push(Constraint::Length(0));
                                } else {
                                    state.area_constraint.push(Constraint::Fill(1));
                                }
                            }
                        }
                    }
                }
                let new_areas =
                    Layout::new(widget.direction, state.area_constraint.clone()).split(inner);
                Some(new_areas)
            } else {
                None
            }
        };

        if let Some(new_split_areas) = new_split_areas {
            state.area_length.clear();
            for v in new_split_areas.iter() {
                state.area_length.push(new_len(v));
            }
            state.hidden_length.resize(state.area_length.len(), 0);

            if initial_layout {
                for idx in 0..state.area_length.len() {
                    if widget.hidden[idx] {
                        state.hidden_length[idx] = state.area_length[idx];
                        state.area_length[idx] = 0;
                    }
                }
            }
        }

        state.direction = widget.direction;
        state.split_type = widget.split_type;
        state.resize = widget.resize;
        state.mark_offset = widget.mark_offset;

        layout_from_widths(widget, state);
    }

    fn layout_from_widths<'a>(widget: &Split<'a>, state: &mut SplitState) {
        // Areas changed, create areas and splits.
        state.widget_areas.clear();
        state.splitline_areas.clear();
        state.splitline_mark_position.clear();

        let inner = state.inner;

        if !state.area_length.is_empty() {
            let mut total = 0;
            for idx in 0..state.area_length.len() - 1 {
                let length = state.area_length[idx];

                let mut area = if widget.direction == Direction::Horizontal {
                    Rect::new(inner.x + total, inner.y, length, inner.height)
                } else {
                    Rect::new(inner.x, inner.y + total, inner.width, length)
                };

                // all remaining splits are hidden?
                let split_width = if state.is_hidden(idx) || state.remaining_all_hidden(idx) {
                    0
                } else {
                    SPLIT_WIDTH
                };
                let mut split = if widget.direction == Direction::Horizontal {
                    Rect::new(
                        inner.x + total + length.saturating_sub(split_width),
                        inner.y,
                        split_width,
                        inner.height,
                    )
                } else {
                    Rect::new(
                        inner.x,
                        inner.y + total + length.saturating_sub(split_width),
                        inner.width,
                        split_width,
                    )
                };
                let mut mark = if widget.direction == Direction::Horizontal {
                    Position::new(
                        inner.x + total + length.saturating_sub(split_width),
                        inner.y + widget.mark_offset,
                    )
                } else {
                    Position::new(
                        inner.x + widget.mark_offset,
                        inner.y + total + length.saturating_sub(split_width),
                    )
                };

                adjust_for_split_type(
                    widget.direction,
                    widget.split_type,
                    &mut area,
                    &mut split,
                    &mut mark,
                );

                state.widget_areas.push(area);
                state.splitline_areas.push(split);
                state.splitline_mark_position.push(mark);

                total += length;
            }

            let length = state.area_length[state.area_length.len() - 1];
            let area = if widget.direction == Direction::Horizontal {
                Rect::new(inner.x + total, inner.y, length, inner.height)
            } else {
                Rect::new(inner.x, inner.y + total, inner.width, length)
            };
            state.widget_areas.push(area);
        }
    }

    /// Adjust area and split according to the split_type.
    fn adjust_for_split_type(
        direction: Direction,
        split_type: SplitType,
        area: &mut Rect,
        split: &mut Rect,
        mark: &mut Position,
    ) {
        use Direction::*;
        use SplitType::*;

        if direction == Horizontal {
            match split_type {
                FullEmpty | FullPlain | FullDouble | FullThick | FullQuadrantInside
                | FullQuadrantOutside => {
                    area.width = area.width.saturating_sub(split.width);
                }
                Scroll => {
                    split.y = mark.y;
                    split.height = 2;
                }
                Widget => {}
            }
        } else {
            match split_type {
                FullEmpty | FullPlain | FullDouble | FullThick | FullQuadrantInside
                | FullQuadrantOutside => {
                    area.height = area.height.saturating_sub(split.height);
                }
                Scroll => {
                    split.x = mark.x;
                    split.width = 2;
                }
                Widget => {}
            }
        }
    }
}

impl Default for SplitState {
    fn default() -> Self {
        Self {
            area: Default::default(),
            inner: Default::default(),
            widget_areas: Default::default(),
            splitline_areas: Default::default(),
            splitline_mark_position: Default::default(),
            mark_offset: Default::default(),
            direction: Default::default(),
            split_type: Default::default(),
            resize: Default::default(),
            area_length: Default::default(),
            area_constraint: Default::default(),
            hidden_length: Default::default(),
            focus: Default::default(),
            focus_marker: Default::default(),
            mouse: Default::default(),
            relocate_split: Default::default(),
            non_exhaustive: NonExhaustive,
        }
    }
}

impl Clone for SplitState {
    fn clone(&self) -> Self {
        Self {
            area: self.area,
            inner: self.inner,
            widget_areas: self.widget_areas.clone(),
            splitline_areas: self.splitline_areas.clone(),
            splitline_mark_position: self.splitline_mark_position.clone(),
            mark_offset: self.mark_offset,
            direction: self.direction,
            split_type: self.split_type,
            resize: self.resize,
            area_length: self.area_length.clone(),
            area_constraint: self.area_constraint.clone(),
            hidden_length: self.hidden_length.clone(),
            focus: self.focus.new_instance(),
            focus_marker: self.focus_marker,
            mouse: Default::default(),
            relocate_split: self.relocate_split,
            non_exhaustive: NonExhaustive,
        }
    }
}

impl HasScreenCursor for SplitState {
    fn screen_cursor(&self) -> Option<(u16, u16)> {
        None
    }
}

impl HasFocus for SplitState {
    fn build(&self, _builder: &mut FocusBuilder) {}

    fn build_nav(&self, navigable: Navigation, builder: &mut FocusBuilder) -> bool {
        let z = if matches!(self.split_type, SplitType::Scroll | SplitType::Widget) {
            // for SplitType::Scroll | Widget: act as a layer above the widgets.
            1
        } else {
            0
        };
        let navigable_base = if matches!(navigable, Navigation::Mouse | Navigation::None) {
            if self.is_focused() {
                Navigation::Leave
            } else {
                navigable
            }
        } else {
            navigable
        };
        let navigable_extra = if navigable == Navigation::Mouse {
            Navigation::Mouse
        } else {
            Navigation::None
        };

        // add each split area.
        for (n, area) in self.splitline_areas.iter().enumerate() {
            if n == 0 {
                builder.leaf_with_flags(self.focus(), *area, z, navigable_base);
            } else {
                builder.leaf_with_flags(self.focus(), *area, z, navigable_extra);
            }
        }

        false
    }

    fn focus(&self) -> FocusFlag {
        self.focus.clone()
    }

    #[allow(clippy::misnamed_getters)]
    fn area(&self) -> Rect {
        self.inner
    }

    fn navigable(&self) -> Navigation {
        Navigation::None
    }
}

impl RelocatableState for SplitState {
    fn relocate(&mut self, shift: (i16, i16), clip: Rect) {
        // relocate after the popup/split itself is rendered.
        if !self.relocate_split {
            self.area = relocate_area(self.area, shift, clip);
            self.inner = relocate_area(self.inner, shift, clip);
            relocate_areas(self.widget_areas.as_mut_slice(), shift, clip);
            relocate_areas(self.splitline_areas.as_mut_slice(), shift, clip);
            relocate_positions(self.splitline_mark_position.as_mut_slice(), shift, clip);
        }
    }

    fn relocate_popup(&mut self, shift: (i16, i16), clip: Rect) {
        if self.relocate_split {
            self.relocate_split = false;
            self.area = relocate_area(self.area, shift, clip);
            self.inner = relocate_area(self.inner, shift, clip);
            relocate_areas(self.widget_areas.as_mut_slice(), shift, clip);
            relocate_areas(self.splitline_areas.as_mut_slice(), shift, clip);
            relocate_positions(self.splitline_mark_position.as_mut_slice(), shift, clip);
        }
    }
}

#[allow(clippy::len_without_is_empty)]
impl SplitState {
    /// New state.
    pub fn new() -> Self {
        Self::default()
    }

    /// New state with a focus-name.
    pub fn named(name: &str) -> Self {
        let mut z = Self::default();
        z.focus = z.focus.with_name(name);
        z
    }

    /// Move the nth split position.
    /// If delta is greater than the area length it sets the
    /// length to 0.
    pub fn move_split_left(&mut self, n: usize, delta: u16) -> bool {
        let split_pos = self.split_pos(n);
        self.set_split_pos(n, split_pos - delta);

        split_pos != self.split_pos(n)
    }

    /// Move the nth split position.
    /// Does nothing if the change is bigger than the length of the split.
    pub fn move_split_right(&mut self, n: usize, delta: u16) -> bool {
        let split_pos = self.split_pos(n);
        self.set_split_pos(n, split_pos + delta);

        split_pos != self.split_pos(n)
    }

    /// Move the nth split position.
    /// Does nothing if the change is bigger than the length of the split.
    pub fn move_split_up(&mut self, n: usize, delta: u16) -> bool {
        self.move_split_left(n, delta)
    }

    /// Move the nth split position.
    /// Does nothing if the change is bigger than the length of the split.
    pub fn move_split_down(&mut self, n: usize, delta: u16) -> bool {
        self.move_split_right(n, delta)
    }

    /// Select the next splitter for manual adjustment.
    pub fn select_next_split(&mut self) -> bool {
        if self.is_focused() {
            let old_value = self.focus_marker;

            let mut n = old_value.unwrap_or_default();
            loop {
                if n + 1 >= self.area_length.len().saturating_sub(1) {
                    n = 0;
                } else {
                    n += 1;
                }
                if !self.is_hidden(n) {
                    self.focus_marker = Some(n);
                    break;
                }
            }

            self.focus_marker != old_value
        } else {
            false
        }
    }

    /// Select the previous splitter for manual adjustment.
    pub fn select_prev_split(&mut self) -> bool {
        if self.is_focused() {
            let old_value = self.focus_marker;

            let mut n = old_value.unwrap_or_default();
            loop {
                if n == 0 {
                    n = self.area_length.len().saturating_sub(2);
                } else {
                    n -= 1;
                }
                if !self.is_hidden(n) {
                    self.focus_marker = Some(n);
                    break;
                }
            }

            self.focus_marker != old_value
        } else {
            false
        }
    }

    /// Number of split-areas
    pub fn len(&self) -> usize {
        self.area_length.len()
    }

    /// Get the maximum area length.
    /// Depends on the direction.
    fn max_area_length(&self) -> u16 {
        if self.direction == Direction::Horizontal {
            self.inner.width
        } else {
            self.inner.height
        }
    }

    /// Get the area lengths.
    ///
    /// __Note__
    ///
    /// Use this if you want to persist the split-state.
    /// And persist hidden_lengths() too.
    pub fn area_lengths(&self) -> &[u16] {
        &self.area_length
    }

    /// Get the hidden lengths.
    ///
    /// __Note__
    ///
    /// Use this if you want to persist the split-state.
    /// And persist area_lengths() too.
    pub fn hidden_lengths(&self) -> &[u16] {
        &self.hidden_length
    }

    /// Set all area lengths and hidden lengths.
    ///
    /// This will also change the inner Rect to match
    /// the total size of all splits. This will probably
    /// re-layout the widget with the next render.
    ///
    /// __Parameter__
    ///
    /// * direction - This function needs the direction of
    ///   the split when storing the area-lengths.
    ///
    /// __Info__
    ///
    /// Use this to restore a persisted split-state.
    ///
    /// __Note__
    ///
    /// If the *number* of areas doesn't match the split
    /// it will rebuild its layout from scratch.
    pub fn restore_lengths(
        &mut self,
        area_lengths: &[u16],
        hidden_lengths: &[u16],
        direction: Direction,
    ) {
        self.direction = direction;
        self.area_length = area_lengths.into();
        self.hidden_length = hidden_lengths.into();
        self.hidden_length.resize(self.area_length.len(), 0);
        self.area_constraint.clear();

        if self.area_length.is_empty() {
            return;
        }

        // fit in areas
        let sum = self.total_area_len();
        if direction == Direction::Horizontal {
            self.inner.width = sum;
        } else {
            self.inner.height = sum;
        }
    }

    /// Set all area lengths.
    ///
    /// __Caution__
    ///
    /// If the sum of the lengths doesn't match the display-width
    /// this will trigger a layout and will use the given lengths
    /// as Constraint::Fill().
    ///
    /// __Caution__
    ///
    /// If a length is 0 it will not display the split at all.
    pub fn set_area_lengths(&mut self, area_lengths: Vec<u16>) {
        self.area_length = area_lengths;
        self.hidden_length.resize(self.area_length.len(), 0);
        self.area_constraint.clear();
    }

    /// Set all hidden lengths.
    ///
    /// A hidden length 0 indicates that the split is visible.
    pub fn set_hidden_lengths(&mut self, hidden_lengths: Vec<u16>) {
        self.hidden_length = hidden_lengths;
        self.hidden_length.resize(self.area_length.len(), 0);
        self.area_constraint.clear();
    }

    /// Length of the nth split.
    ///
    /// __Caution__
    ///
    /// This length **includes** the width of the split itself.
    /// Which may or may not take some space. Except for the last.
    /// So it will be better to use `widget_areas` for anything
    /// rendering related.
    ///
    /// __Caution__
    ///
    /// Before the first render this will return 0.
    pub fn area_len(&self, n: usize) -> u16 {
        if n >= self.area_length.len() {
            return 0;
        }
        self.area_length[n]
    }

    /// Sum of all area lengths.
    pub fn total_area_len(&self) -> u16 {
        self.area_length.iter().sum()
    }

    /// Set the length of the nth split. This resets any hidden
    /// state of the nth split.
    ///
    /// This will first adjust areas to the right and then
    /// areas to the left of the area. Finally, it will reduce the
    /// given length to fit.
    ///
    /// __Info__
    ///
    /// Alternatively use [set_split_pos](Self::set_split_pos) or
    /// [set_screen_split_pos](Self::set_screen_split_pos)
    ///
    /// __Caution__
    ///
    /// Before the first render this will do nothing.
    /// Use [set_area_lengths](SplitState::set_area_lengths) and
    /// [set_hidden_lengths](SplitState::set_hidden_lengths) to
    /// restore an initial state.
    pub fn set_area_len(&mut self, n: usize, len: u16) -> bool {
        if n >= self.area_length.len() {
            return false;
        }

        self.hidden_length[n] = 0;
        self.adjust_length(n, len, self.max_area_length())
    }

    /// Returns the position of the nth split as a value 0..area.width.
    ///
    /// __Caution__
    ///
    /// The numbering for the splitters goes from `0` to `len-1` __exclusive__.
    /// Split `n` marks the gap between area `n` and `n+1`.
    ///
    /// __Info__
    ///
    /// This returns the position of the gap between two adjacent
    /// split-areas. Use `splitline_areas` for anything rendering related.
    ///
    /// __Caution__
    ///
    /// Before the first render this will return 0.
    pub fn split_pos(&self, n: usize) -> u16 {
        if n + 1 >= self.area_length.len() {
            return self.area_length.iter().sum();
        }
        self.area_length[..n + 1].iter().sum()
    }

    /// Sets the position of the nth split as a value from 0..area.width.
    /// Depending on the resize strategy the resulting position may differ.
    ///
    /// __Caution__
    ///
    /// The numbering for the splitters goes from `0` to `len-1` __exclusive__.
    /// Split `n` marks the gap between area `n` and `n+1`.
    ///
    /// __Info__
    ///
    /// This marks the position of the gap between two adjacent
    /// split-areas. If you start from screen-coordinates it might
    /// be easier to use [set_screen_split_pos](Self::set_screen_split_pos)
    ///
    /// __Caution__
    ///
    /// Before the first render this will do nothing.
    /// Use [set_area_lengths](SplitState::set_area_lengths) and
    /// [set_hidden_lengths](SplitState::set_hidden_lengths) to
    /// restore an initial state.
    pub fn set_split_pos(&mut self, n: usize, pos: u16) {
        if n + 1 >= self.area_length.len() {
            return;
        }
        if self.area_length.len() < 2 {
            // no visible split, single area.
            return;
        }

        let mut pos_vec = self.areas2pos();

        let (min_pos, max_pos) = match self.resize {
            SplitResize::Neighbours => self.min_max_split_neighbour(n, &pos_vec),
            SplitResize::Full => self.min_max_split_full(n),
        };

        // limit pos
        pos_vec[n] = min(max(pos, min_pos), max_pos);

        // rebuild split-pos before n.
        let mut p = pos_vec[n];
        for idx in (0..n).rev() {
            if !self.is_hidden(idx) {
                p -= SPLIT_WIDTH;
                if pos_vec[idx] > p {
                    pos_vec[idx] = p;
                }
            }
        }
        // rebuild split-pos after n.
        let mut p = pos_vec[n];
        for idx in n + 1..self.area_length.len() - 1 {
            if !self.is_hidden(idx) && !self.remaining_all_hidden(idx) {
                p += SPLIT_WIDTH;
                if pos_vec[idx] < p {
                    pos_vec[idx] = p;
                }
            }
        }
        // rebuild hidden
        let mut p = 0;
        for idx in 0..self.area_length.len() - 1 {
            if self.is_hidden(idx) {
                pos_vec[idx] = p;
            } else {
                p = pos_vec[idx];
            }
        }

        self.pos2areas(pos_vec);
    }

    // converts the area-lengths to a vec of split-positions.
    // the last entry is not a real split but the total width of all splits.
    fn areas2pos(&self) -> Vec<u16> {
        // create dual
        let mut pos_vec = Vec::new();
        let mut pp = 0;
        for len in &self.area_length {
            pp += *len;
            pos_vec.push(pp);
        }

        pos_vec
    }

    // converts from a vec of split-positions back to area-lengths.
    // opposite to areas2pos().
    fn pos2areas(&mut self, pos_vec: Vec<u16>) {
        // revert dual
        for i in 0..pos_vec.len() {
            if i > 0 {
                self.area_length[i] = pos_vec[i] - pos_vec[i - 1];
            } else {
                self.area_length[i] = pos_vec[i];
            }
        }

        self.area_constraint.clear();
    }

    fn min_max_split_neighbour(&mut self, n: usize, pos_vec: &[u16]) -> (u16, u16) {
        let mut min_pos = SPLIT_WIDTH;
        for idx in (0..n).rev() {
            if !self.is_hidden(idx) {
                min_pos = pos_vec[idx] + 1;
                break;
            }
        }
        let mut max_pos = pos_vec[pos_vec.len() - 1];
        for idx in n + 1..pos_vec.len() {
            if !self.is_hidden(idx) {
                if self.remaining_all_hidden(idx) {
                    max_pos = pos_vec[idx];
                } else {
                    max_pos = pos_vec[idx] - 1;
                }
                break;
            }
        }

        (min_pos, max_pos)
    }

    fn min_max_split_full(&mut self, n: usize) -> (u16, u16) {
        // find minimal allowable position for n.
        let mut min_pos = 0;
        for idx in 0..n {
            if !self.is_hidden(idx) {
                min_pos += SPLIT_WIDTH;
            }
        }
        let min_pos = min_pos + 1;
        // find maximum allowable position for n.
        let mut max_pos = 0;
        // never touch the last split-pos.
        // it's at the area.width and not a real split.
        for idx in n + 1..self.area_length.len() - 1 {
            if !self.is_hidden(idx) && !self.remaining_all_hidden(idx) {
                max_pos += SPLIT_WIDTH;
            }
        }
        let max_pos = self.total_area_len() - max_pos;

        (min_pos, max_pos)
    }

    /// Set the position for the nth splitter from a screen position.
    /// Calls [set_split_pos](SplitState::set_split_pos) with the
    /// converted value.
    ///
    /// __Caution__
    ///
    /// Before the first render this will do nothing.
    pub fn set_screen_split_pos(&mut self, n: usize, pos: (u16, u16)) -> bool {
        if n + 1 >= self.area_length.len() {
            return false;
        }
        if self.is_hidden(n) {
            return false;
        }
        if self.direction == Direction::Horizontal {
            let pos = if pos.0 < self.inner.left() {
                0
            } else if pos.0 < self.inner.right() {
                pos.0 - self.inner.x
            } else {
                self.inner.width
            };

            let old_split_pos = self.split_pos(n);
            self.set_split_pos(n, pos);
            old_split_pos != self.split_pos(n)
        } else {
            let pos = if pos.1 < self.inner.top() {
                0
            } else if pos.1 < self.inner.bottom() {
                pos.1 - self.inner.y
            } else {
                self.inner.height
            };

            let old_split_pos = self.split_pos(n);
            self.set_split_pos(n, pos);
            old_split_pos != self.split_pos(n)
        }
    }

    /// Is the split hidden?
    ///
    /// __Panic__
    ///
    /// Panics if n is out of bounds.
    #[inline]
    pub fn is_hidden(&self, n: usize) -> bool {
        self.hidden_length[n] > 0
    }

    // all areas to the right are hidden.
    fn remaining_all_hidden(&self, n: usize) -> bool {
        // all remaining splits are hidden?
        let mut rest_hidden = true;
        for j in n + 1..self.area_length.len() {
            if !self.is_hidden(j) {
                rest_hidden = false;
                break;
            }
        }
        rest_hidden
    }

    /// Hide the split and adds its area to the following split.
    /// If there is no following split it will go left/up.
    ///
    /// __Info__
    ///
    /// The splitter decoration will stay visible and the
    /// area can still be resized back to visibility.
    ///
    /// __Caution__
    ///
    /// Before the first render this will do nothing.
    /// Use [set_area_lengths](SplitState::set_area_lengths) and
    /// [set_hidden_lengths](SplitState::set_hidden_lengths) to
    /// restore an initial state.
    pub fn hide_split(&mut self, n: usize) -> bool {
        if n >= self.area_length.len() {
            return false;
        }

        if !self.is_hidden(n) {
            let old_length = self.area_length[n];
            let new_length = 0;
            self.hidden_length[n] = old_length;
            self.adjust_length(n, new_length, self.max_area_length())
        } else {
            false
        }
    }

    /// Show a hidden split.
    /// This will restore the width the split had before hiding.
    ///
    /// It will first try to reduce the areas to the right,
    /// and then the areas to the left to make space.
    /// If there is not enough space some of the original
    /// size will be truncated.
    ///
    /// __Caution__
    ///
    /// Before the first render this will do nothing.
    /// Use [set_area_lengths](SplitState::set_area_lengths) and
    /// [set_hidden_lengths](SplitState::set_hidden_lengths) to
    /// restore an initial state.
    pub fn show_split(&mut self, n: usize) -> bool {
        if n >= self.area_length.len() {
            return false;
        }
        self.hidden_length.resize(self.area_length.len(), 0);

        if self.is_hidden(n) {
            let new_length = self.area_length[n] + self.hidden_length[n];
            self.hidden_length[n] = 0;
            self.adjust_length(n, new_length, self.max_area_length())
        } else {
            false
        }
    }

    fn adjust_length(&mut self, n: usize, len: u16, max: u16) -> bool {
        let diff = len as i16 - self.area_length[n] as i16;

        if diff > 0 {
            let mut diff = diff as u16;
            for idx in n + 1..self.area_length.len() {
                if !self.is_hidden(idx) {
                    // steal as much as we can
                    if self.area_length[idx] > diff + SPLIT_WIDTH {
                        self.area_length[idx] -= diff;
                        diff = 0;
                    } else if idx + 1 == self.area_length.len() {
                        // last area
                        diff -= self.area_length[idx];
                        self.area_length[idx] = 0;
                    } else {
                        diff -= self.area_length[idx] - SPLIT_WIDTH;
                        self.area_length[idx] = SPLIT_WIDTH;
                    }
                    if diff == 0 {
                        break;
                    }
                }
            }
            if diff > 0 {
                for idx in (0..n).rev() {
                    if !self.is_hidden(idx) {
                        if self.area_length[idx] > diff + SPLIT_WIDTH {
                            self.area_length[idx] -= diff;
                            diff = 0;
                        } else if idx + 1 == self.area_length.len() {
                            // last area
                            diff -= self.area_length[idx];
                            self.area_length[idx] = 0;
                        } else {
                            diff -= self.area_length[idx] - SPLIT_WIDTH;
                            self.area_length[idx] = SPLIT_WIDTH;
                        }
                        if diff == 0 {
                            break;
                        }
                    }
                }
            }

            if diff > 0 {
                let mut claimed = 0;
                for idx in 0..self.area_length.len() {
                    if n != idx {
                        claimed += self.area_length[idx];
                    }
                }
                let unclaimed = max.saturating_sub(claimed);
                self.area_length[n] = unclaimed;
            } else {
                self.area_length[n] = len.saturating_sub(diff);
            }
            self.area_constraint.clear();
            true
        } else if diff < 0 {
            let mut diff = diff.unsigned_abs();
            for idx in n + 1..self.area_length.len() {
                if !self.is_hidden(idx) {
                    // give away as much as we can
                    self.area_length[idx] += diff;
                    diff = 0;
                    break;
                }
            }
            if diff > 0 {
                for idx in (0..n).rev() {
                    if !self.is_hidden(idx) {
                        self.area_length[idx] += diff;
                        diff = 0;
                        break;
                    }
                }
            }

            // when we hide the last split we leave some space unclaimed.

            self.area_length[n] = len.saturating_sub(diff);
            self.area_constraint.clear();
            true
        } else {
            false
        }
    }
}

mod util {
    use crate::splitter::{Split, SplitState};
    use ratatui_core::layout::{Direction, Position, Rect};
    use ratatui_widgets::borders::BorderType;

    pub(super) fn get_mark_0<'a>(widget: &Split<'a>) -> &'a str {
        if let Some(mark) = widget.mark_0_char {
            mark
        } else if widget.direction == Direction::Horizontal {
            "<"
        } else {
            "^"
        }
    }

    pub(super) fn get_mark_1<'a>(widget: &Split<'a>) -> &'a str {
        if let Some(mark) = widget.mark_1_char {
            mark
        } else if widget.direction == Direction::Horizontal {
            ">"
        } else {
            "v"
        }
    }

    pub(super) fn get_fill_char<'a>(widget: &Split<'a>) -> Option<&'a str> {
        use super::SplitType::*;
        use Direction::*;

        match (widget.direction, widget.split_type) {
            (Horizontal, FullEmpty) => Some(" "),
            (Vertical, FullEmpty) => Some(" "),
            (Horizontal, FullPlain) => Some("\u{2502}"),
            (Vertical, FullPlain) => Some("\u{2500}"),
            (Horizontal, FullDouble) => Some("\u{2551}"),
            (Vertical, FullDouble) => Some("\u{2550}"),
            (Horizontal, FullThick) => Some("\u{2503}"),
            (Vertical, FullThick) => Some("\u{2501}"),
            (Horizontal, FullQuadrantInside) => Some("\u{258C}"),
            (Vertical, FullQuadrantInside) => Some("\u{2580}"),
            (Horizontal, FullQuadrantOutside) => Some("\u{2590}"),
            (Vertical, FullQuadrantOutside) => Some("\u{2584}"),
            (_, Scroll) => None,
            (_, Widget) => None,
        }
    }

    #[allow(unreachable_patterns)]
    pub(super) fn get_join_0<'a>(
        widget: &Split<'a>,
        split_area: Rect,
        state: &SplitState,
    ) -> Option<(Position, &'a str)> {
        use super::SplitType::*;
        use Direction::*;

        let s: Option<&str> = if let Some(join_0) = widget.join_0 {
            match (widget.direction, join_0, widget.split_type) {
                (
                    Horizontal,
                    BorderType::Plain | BorderType::Rounded,
                    FullPlain | FullQuadrantInside | FullQuadrantOutside | FullEmpty | Scroll,
                ) => Some("\u{252C}"),
                (
                    Vertical,
                    BorderType::Plain | BorderType::Rounded,
                    FullPlain | FullQuadrantInside | FullQuadrantOutside | FullEmpty | Scroll,
                ) => Some("\u{251C}"),
                (
                    Horizontal,
                    BorderType::Plain | BorderType::Rounded | BorderType::Thick,
                    FullDouble,
                ) => Some("\u{2565}"),
                (
                    Vertical,
                    BorderType::Plain | BorderType::Rounded | BorderType::Thick,
                    FullDouble,
                ) => Some("\u{255E}"),
                (Horizontal, BorderType::Plain | BorderType::Rounded, FullThick) => {
                    Some("\u{2530}")
                }
                (Vertical, BorderType::Plain | BorderType::Rounded, FullThick) => Some("\u{251D}"),

                (
                    Horizontal,
                    BorderType::Double,
                    FullPlain | FullThick | FullQuadrantInside | FullQuadrantOutside | FullEmpty
                    | Scroll,
                ) => Some("\u{2564}"),
                (
                    Vertical,
                    BorderType::Double,
                    FullPlain | FullThick | FullQuadrantInside | FullQuadrantOutside | FullEmpty
                    | Scroll,
                ) => Some("\u{255F}"),
                (Horizontal, BorderType::Double, FullDouble) => Some("\u{2566}"),
                (Vertical, BorderType::Double, FullDouble) => Some("\u{2560}"),

                (
                    Horizontal,
                    BorderType::Thick,
                    FullPlain | FullQuadrantInside | FullQuadrantOutside | FullEmpty | Scroll,
                ) => Some("\u{252F}"),
                (
                    Vertical,
                    BorderType::Thick,
                    FullPlain | FullQuadrantInside | FullQuadrantOutside | FullEmpty | Scroll,
                ) => Some("\u{2520}"),
                (Horizontal, BorderType::Thick, FullThick) => Some("\u{2533}"),
                (Vertical, BorderType::Thick, FullThick) => Some("\u{2523}"),

                (Horizontal, BorderType::QuadrantOutside, FullEmpty) => Some("\u{2588}"),
                (Vertical, BorderType::QuadrantOutside, FullEmpty) => Some("\u{2588}"),

                (_, BorderType::QuadrantInside, _) => None,
                (_, BorderType::QuadrantOutside, _) => None,

                (_, _, Widget) => None,
                (_, _, _) => None,
            }
        } else {
            None
        };

        s.map(|s| {
            (
                match widget.direction {
                    Horizontal => Position::new(split_area.x, state.area.y),
                    Vertical => Position::new(state.area.x, split_area.y),
                },
                s,
            )
        })
    }

    #[allow(unreachable_patterns)]
    pub(super) fn get_join_1<'a>(
        widget: &Split<'a>,
        split_area: Rect,
        state: &SplitState,
    ) -> Option<(Position, &'a str)> {
        use super::SplitType::*;
        use Direction::*;

        let s: Option<&str> = if let Some(join_1) = widget.join_1 {
            match (widget.direction, join_1, widget.split_type) {
                (
                    Horizontal,
                    BorderType::Plain | BorderType::Rounded,
                    FullPlain | FullQuadrantInside | FullQuadrantOutside | FullEmpty | Scroll,
                ) => Some("\u{2534}"),
                (
                    Vertical,
                    BorderType::Plain | BorderType::Rounded,
                    FullPlain | FullQuadrantInside | FullQuadrantOutside | FullEmpty | Scroll,
                ) => Some("\u{2524}"),
                (
                    Horizontal,
                    BorderType::Plain | BorderType::Rounded | BorderType::Thick,
                    FullDouble,
                ) => Some("\u{2568}"),
                (
                    Vertical,
                    BorderType::Plain | BorderType::Rounded | BorderType::Thick,
                    FullDouble,
                ) => Some("\u{2561}"),
                (Horizontal, BorderType::Plain | BorderType::Rounded, FullThick) => {
                    Some("\u{2538}")
                }
                (Vertical, BorderType::Plain | BorderType::Rounded, FullThick) => Some("\u{2525}"),

                (
                    Horizontal,
                    BorderType::Double,
                    FullPlain | FullThick | FullQuadrantInside | FullQuadrantOutside | FullEmpty
                    | Scroll,
                ) => Some("\u{2567}"),
                (
                    Vertical,
                    BorderType::Double,
                    FullPlain | FullThick | FullQuadrantInside | FullQuadrantOutside | FullEmpty
                    | Scroll,
                ) => Some("\u{2562}"),
                (Horizontal, BorderType::Double, FullDouble) => Some("\u{2569}"),
                (Vertical, BorderType::Double, FullDouble) => Some("\u{2563}"),

                (
                    Horizontal,
                    BorderType::Thick,
                    FullPlain | FullQuadrantInside | FullQuadrantOutside | FullEmpty | Scroll,
                ) => Some("\u{2537}"),
                (
                    Vertical,
                    BorderType::Thick,
                    FullPlain | FullQuadrantInside | FullQuadrantOutside | FullEmpty | Scroll,
                ) => Some("\u{2528}"),
                (Horizontal, BorderType::Thick, FullThick) => Some("\u{253B}"),
                (Vertical, BorderType::Thick, FullThick) => Some("\u{252B}"),

                (Horizontal, BorderType::QuadrantOutside, FullEmpty) => Some("\u{2588}"),
                (Vertical, BorderType::QuadrantOutside, FullEmpty) => Some("\u{2588}"),

                (_, BorderType::QuadrantInside, _) => None,
                (_, BorderType::QuadrantOutside, _) => None,

                (_, _, Widget) => None,
                (_, _, _) => None,
            }
        } else {
            None
        };

        s.map(|s| {
            (
                match widget.direction {
                    Horizontal => Position::new(split_area.x, state.area.y + state.area.height - 1),
                    Vertical => Position::new(state.area.x + state.area.width - 1, split_area.y),
                },
                s,
            )
        })
    }
}

impl HandleEvent<Event, Regular, Outcome> for SplitState {
    fn handle(&mut self, event: &Event, _qualifier: Regular) -> Outcome {
        if let Some(n) = self.focus_marker
            && self.is_focused()
        {
            match event {
                ct_event!(keycode press Left) if self.direction == Direction::Horizontal => {
                    event_flow!(
                        return if self.move_split_left(n, 1) {
                            Outcome::Changed
                        } else {
                            Outcome::Unchanged
                        }
                    )
                }
                ct_event!(keycode press Right) if self.direction == Direction::Horizontal => {
                    event_flow!(
                        return if self.move_split_right(n, 1) {
                            Outcome::Changed
                        } else {
                            Outcome::Unchanged
                        }
                    )
                }
                ct_event!(keycode press ALT-Left) if self.direction == Direction::Horizontal => {
                    event_flow!(
                        return if self.select_prev_split() {
                            Outcome::Changed
                        } else {
                            Outcome::Unchanged
                        }
                    )
                }
                ct_event!(keycode press ALT-Right) if self.direction == Direction::Horizontal => {
                    event_flow!(
                        return if self.select_next_split() {
                            Outcome::Changed
                        } else {
                            Outcome::Unchanged
                        }
                    )
                }

                ct_event!(keycode press Up) if self.direction == Direction::Vertical => {
                    event_flow!(
                        return if self.move_split_up(n, 1) {
                            Outcome::Changed
                        } else {
                            Outcome::Unchanged
                        }
                    )
                }
                ct_event!(keycode press Down) if self.direction == Direction::Vertical => {
                    event_flow!(
                        return if self.move_split_down(n, 1) {
                            Outcome::Changed
                        } else {
                            Outcome::Unchanged
                        }
                    )
                }
                ct_event!(keycode press ALT-Up) if self.direction == Direction::Vertical => {
                    event_flow!(
                        return if self.select_prev_split() {
                            Outcome::Changed
                        } else {
                            Outcome::Unchanged
                        }
                    )
                }
                ct_event!(keycode press ALT-Down) if self.direction == Direction::Vertical => {
                    event_flow!(
                        return if self.select_next_split() {
                            Outcome::Changed
                        } else {
                            Outcome::Unchanged
                        }
                    )
                }
                _ => {}
            }
        }

        self.handle(event, MouseOnly)
    }
}

impl HandleEvent<Event, MouseOnly, Outcome> for SplitState {
    fn handle(&mut self, event: &Event, _qualifier: MouseOnly) -> Outcome {
        if self.is_obscured() {
            return Outcome::Continue;
        }

        self.focus.set_dragging(false);

        let mut r = Outcome::Continue;
        if let ct_event!(mouse any for m) = event
            && self.mouse.hover(&self.splitline_areas, m)
        {
            r = Outcome::Changed;
        }
        if let ct_event!(mouse any for m) = event
            && self.mouse.drag(&self.splitline_areas, m)
        {
            if let Some(n) = self.mouse.drag.get() {
                if self.set_screen_split_pos(n, self.mouse.pos_of(m)) {
                    r = Outcome::Changed;
                } else {
                    r = r.max(Outcome::Unchanged);
                }
            }
        }

        self.focus
            .set_dragging(self.mouse.is_hover() || self.mouse.is_drag());

        if self.is_focused() {
            if let ct_event!(mouse down Left for x,y) = event {
                if let Some(idx) = item_at(&self.splitline_areas, *x, *y) {
                    self.focus_marker = Some(idx);
                    r = Outcome::Changed;
                }
            }
        }

        r
    }
}

/// Handle all events.
/// Text events are only processed if focus is true.
/// Mouse events are processed if they are in range.
pub fn handle_events(state: &mut SplitState, focus: bool, event: &Event) -> Outcome {
    state.focus.set(focus);
    HandleEvent::handle(state, event, Regular)
}

/// Handle only mouse-events.
pub fn handle_mouse_events(state: &mut SplitState, event: &Event) -> Outcome {
    HandleEvent::handle(state, event, MouseOnly)
}
