use crate::_private::NonExhaustive;
use crate::event::PopupOutcome;
use crate::{Placement, PopupConstraint};
use rat_event::util::MouseFlags;
use rat_event::{HandleEvent, Popup, Regular, ct_event};
use rat_reloc::RelocatableState;
use ratatui_core::buffer::Buffer;
use ratatui_core::layout::{Alignment, Rect};
use ratatui_core::style::Style;
use ratatui_core::widgets::StatefulWidget;
use ratatui_crossterm::crossterm::event::Event;
use std::cell::Cell;
use std::cmp::max;
use std::rc::Rc;

/// Provides the core for popup widgets.
///
/// This widget can calculate the placement of a popup widget
/// using [placement](PopupCore::constraint), [offset](PopupCore::offset)
/// and the outer [boundary](PopupCore::boundary).
///
/// It provides the widget area as [area](PopupCoreState::area).
///
/// After rendering the PopupCore the main widget can render it's
/// content in the calculated [PopupCoreState::area].
///
/// ## Event handling
///
/// Will detect any mouse-clicks outside its area and
/// return [PopupOutcome::Hide]. Actually showing/hiding the popup is
/// the job of the main widget.
///
/// __See__
/// See the examples some variants.
///
#[derive(Debug, Clone)]
pub struct PopupCore {
    /// Constraints for the popup.
    pub constraint: Cell<PopupConstraint>,
    /// Extra offset after calculating the position
    /// with constraint.
    pub offset: (i16, i16),
    /// Outer boundary for the popup-placement.
    /// If not set the buffer-area is used.
    pub boundary_area: Option<Rect>,

    pub non_exhaustive: NonExhaustive,
}

/// Complete styles for the popup.
#[derive(Debug, Clone)]
pub struct PopupStyle {
    /// Extra offset added after applying the constraints.
    pub offset: Option<(i16, i16)>,
    /// Alignment.
    pub alignment: Option<Alignment>,
    /// Placement
    pub placement: Option<Placement>,

    /// non-exhaustive struct.
    pub non_exhaustive: NonExhaustive,
}

/// State for the PopupCore.
#[derive(Debug)]
pub struct PopupCoreState {
    /// Area for the widget.
    /// This is the area given to render(), corrected by the
    /// given constraints.
    /// __read only__. renewed for each render.
    pub area: Rect,
    /// Z-Index for the popup.
    pub area_z: u16,

    /// Active flag for the popup.
    ///
    /// __read+write__
    pub active: Rc<Cell<bool>>,

    /// Mouse flags.
    /// __read+write__
    pub mouse: MouseFlags,

    /// non-exhaustive struct.
    pub non_exhaustive: NonExhaustive,
}

impl Default for PopupCore {
    fn default() -> Self {
        Self {
            constraint: Default::default(),
            offset: Default::default(),
            boundary_area: Default::default(),
            non_exhaustive: NonExhaustive,
        }
    }
}

impl PopupCore {
    /// New.
    pub fn new() -> Self {
        Self::default()
    }

    /// Placement constraints for the popup widget.
    pub fn ref_constraint(&self, constraint: PopupConstraint) -> &Self {
        self.constraint.set(constraint);
        self
    }

    /// Placement constraints for the popup widget.
    pub fn constraint(self, constraint: PopupConstraint) -> Self {
        self.constraint.set(constraint);
        self
    }

    /// Adds an extra offset to the widget area.
    ///
    /// This can be used to
    /// * place the widget under the mouse cursor.
    /// * align the widget not by the outer bounds but by
    ///   the text content.
    pub fn offset(mut self, offset: (i16, i16)) -> Self {
        self.offset = offset;
        self
    }

    /// Sets only the x offset.
    /// See [offset](Self::offset)
    pub fn x_offset(mut self, offset: i16) -> Self {
        self.offset.0 = offset;
        self
    }

    /// Sets only the y offset.
    /// See [offset](Self::offset)
    pub fn y_offset(mut self, offset: i16) -> Self {
        self.offset.1 = offset;
        self
    }

    /// Sets outer boundaries for the popup widget.
    ///
    /// This will be used to ensure that the popup widget is fully visible.
    /// First it tries to move the popup in a way that is fully inside
    /// this area. If this is not enought the popup area will be clipped.
    ///
    /// If this is not set, [Buffer::area] will be used instead.
    pub fn boundary(mut self, boundary: Rect) -> Self {
        self.boundary_area = Some(boundary);
        self
    }

    /// Set styles
    pub fn styles(mut self, styles: PopupStyle) -> Self {
        if let Some(offset) = styles.offset {
            self.offset = offset;
        }

        self
    }

    /// Run the layout to calculate the popup area before rendering.
    pub fn layout(&self, area: Rect, buf: &Buffer) -> Rect {
        self._layout(area, self.boundary_area.unwrap_or(buf.area))
    }
}

impl StatefulWidget for &PopupCore {
    type State = PopupCoreState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        render_popup(self, area, buf, state);
    }
}

impl StatefulWidget for PopupCore {
    type State = PopupCoreState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        render_popup(&self, area, buf, state);
    }
}

fn render_popup(widget: &PopupCore, area: Rect, buf: &mut Buffer, state: &mut PopupCoreState) {
    if !state.active.get() {
        state.clear_areas();
        return;
    }

    state.area = widget._layout(area, widget.boundary_area.unwrap_or(buf.area));

    reset_buf_area(state.area, buf);
}

/// Fallback for popup style.
pub fn fallback_popup_style(style: Style) -> Style {
    if style.fg.is_some() || style.bg.is_some() {
        style
    } else {
        style.black().on_gray()
    }
}

/// Reset an area of the buffer.
pub fn reset_buf_area(area: Rect, buf: &mut Buffer) {
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            if let Some(cell) = buf.cell_mut((x, y)) {
                cell.reset();
            }
        }
    }
}

// helper fn
#[inline]
fn center(popup_len: u16, widget_start: u16, widget_len: u16) -> i32 {
    widget_start as i32 + (widget_len as i32 - popup_len as i32) / 2
}

#[inline]
fn middle(popup_len: u16, widget_start: u16, widget_len: u16) -> i32 {
    center(popup_len, widget_start, widget_len)
}

#[inline]
fn right(popup_len: u16, widget_start: u16, widget_len: u16) -> i32 {
    widget_start as i32 + (widget_len as i32 - popup_len as i32)
}

#[inline]
fn bottom(popup_len: u16, widget_start: u16, widget_len: u16) -> i32 {
    right(popup_len, widget_start, widget_len)
}

#[inline]
fn constrain_left(
    area: Rect,
    relative: Rect,
    align: Alignment,
    offset: (i32, i32),
) -> (i32, i32, i32, i32) {
    let x = relative.x as i32 - area.width as i32;
    let y = match align {
        Alignment::Left => relative.y as i32,
        Alignment::Center => middle(area.height, relative.y, relative.height),
        Alignment::Right => bottom(area.height, relative.y, relative.height),
    };
    (
        x + offset.0,
        y + offset.1,
        area.width as i32,
        area.height as i32,
    )
}

#[inline]
fn constrain_right(
    area: Rect,
    relative: Rect,
    align: Alignment,
    offset: (i32, i32),
) -> (i32, i32, i32, i32) {
    let x = relative.x as i32 + relative.width as i32;
    let y = match align {
        Alignment::Left => relative.y as i32,
        Alignment::Center => middle(area.height, relative.y, relative.height),
        Alignment::Right => bottom(area.height, relative.y, relative.height),
    };
    (
        x + offset.0,
        y + offset.1,
        area.width as i32,
        area.height as i32,
    )
}

#[inline]
fn constrain_above(
    area: Rect,
    relative: Rect,
    align: Alignment,
    offset: (i32, i32),
) -> (i32, i32, i32, i32) {
    let x = match align {
        Alignment::Left => relative.x as i32,
        Alignment::Center => center(area.width, relative.x, relative.width),
        Alignment::Right => right(area.width, relative.x, relative.width),
    };
    let y = relative.y as i32 - area.height as i32;
    (
        x + offset.0,
        y + offset.1,
        area.width as i32,
        area.height as i32,
    )
}

#[inline]
fn constrain_below(
    area: Rect,
    relative: Rect,
    align: Alignment,
    offset: (i32, i32),
) -> (i32, i32, i32, i32) {
    let x = match align {
        Alignment::Left => relative.x as i32,
        Alignment::Center => center(area.width, relative.x, relative.width),
        Alignment::Right => right(area.width, relative.x, relative.width),
    };
    let y = relative.y as i32 + relative.height as i32;
    (
        x + offset.0,
        y + offset.1,
        area.width as i32,
        area.height as i32,
    )
}

#[inline]
fn as_rect(area: (i32, i32, i32, i32)) -> Rect {
    debug_assert!(area.0 >= 0);
    debug_assert!(area.1 >= 0);
    debug_assert!(area.2 >= 0);
    debug_assert!(area.3 >= 0);
    debug_assert!(area.0 <= u16::MAX as i32);
    debug_assert!(area.1 <= u16::MAX as i32);
    debug_assert!(area.2 <= u16::MAX as i32);
    debug_assert!(area.3 <= u16::MAX as i32);

    Rect::new(
        area.0.clamp(0, u16::MAX as i32) as u16,
        area.1.clamp(0, u16::MAX as i32) as u16,
        area.2.clamp(0, u16::MAX as i32) as u16,
        area.3.clamp(0, u16::MAX as i32) as u16,
    )
}

#[inline]
fn shift_inside_bounds(mut area: (i32, i32, i32, i32), bounds: Rect) -> (i32, i32, i32, i32) {
    let bounds = (
        bounds.x as i32,
        bounds.y as i32,
        bounds.width as i32,
        bounds.height as i32,
    );

    if area.0 < bounds.0 {
        area.0 = bounds.0;
    }
    if area.0 + area.2 > bounds.0 + bounds.2 {
        let corr = (area.0 + area.2) - (bounds.0 + bounds.2);
        // prefer left half visible
        area.0 = max(bounds.0, area.0 - corr);
    }
    if area.1 < bounds.1 {
        area.1 = bounds.1;
    }
    if area.1 + area.3 > bounds.1 + bounds.3 {
        let corr = (area.1 + area.3) - (bounds.1 + bounds.3);
        // prefer top half visible
        area.1 = max(bounds.1, area.1 - corr);
    }
    area
}

#[inline]
fn clip_to_bounds(mut area: (i32, i32, i32, i32), bounds: Rect) -> (i32, i32, i32, i32) {
    let bounds = (
        bounds.x as i32,
        bounds.y as i32,
        bounds.width as i32,
        bounds.height as i32,
    );

    if area.0 + area.2 > bounds.0 + bounds.2 {
        let corr = (area.0 + area.2) - (bounds.0 + bounds.2);
        area.2 = area.2 - corr;
    }
    if area.1 + area.3 > bounds.1 + bounds.3 {
        let corr = (area.1 + area.3) - (bounds.1 + bounds.3);
        area.3 = area.3 - corr;
    }
    area
}

impl PopupCore {
    fn _layout(&self, area: Rect, boundary_area: Rect) -> Rect {
        // offsets may change
        let offset = (self.offset.0 as i32, self.offset.1 as i32);

        let mut area = match self.constraint.get() {
            PopupConstraint::None => (
                area.x as i32,
                area.y as i32,
                area.width as i32,
                area.height as i32,
            ),

            PopupConstraint::Position(x, y) => {
                (x as i32, y as i32, area.width as i32, area.height as i32)
            }

            PopupConstraint::Left(align, relative) => constrain_left(area, relative, align, offset),
            PopupConstraint::Right(align, relative) => {
                constrain_right(area, relative, align, offset)
            }
            PopupConstraint::LeftOrRight(align, relative) => {
                let left = constrain_left(area, relative, align, (offset.0, offset.1));
                let right = constrain_right(area, relative, align, (-offset.0, offset.1));

                // fits left or doesn't fit right
                if left.0 >= boundary_area.x as i32
                    || right.0 + right.2 > (boundary_area.x + boundary_area.width) as i32
                {
                    left
                } else {
                    right
                }
            }
            PopupConstraint::RightOrLeft(align, relative) => {
                let left = constrain_left(area, relative, align, (-offset.0, offset.1));
                let right = constrain_right(area, relative, align, (offset.0, offset.1));

                // fits right or doesn't fit left
                if right.0 + right.2 <= (boundary_area.x + boundary_area.width) as i32
                    || left.0 < boundary_area.x as i32
                {
                    right
                } else {
                    left
                }
            }

            PopupConstraint::Above(align, relative) => {
                constrain_above(area, relative, align, offset)
            }
            PopupConstraint::Below(align, relative) => {
                constrain_below(area, relative, align, offset)
            }
            PopupConstraint::AboveOrBelow(align, relative) => {
                let above = constrain_above(area, relative, align, (offset.0, offset.1));
                let below = constrain_below(area, relative, align, (offset.0, -offset.1));

                // fits above or doesn't fit below
                if above.1 >= boundary_area.y as i32
                    || below.1 + below.3 > (boundary_area.y + boundary_area.height) as i32
                {
                    above
                } else {
                    below
                }
            }
            PopupConstraint::BelowOrAbove(align, relative) => {
                let above = constrain_above(area, relative, align, (offset.0, -offset.1));
                let below = constrain_below(area, relative, align, (offset.0, offset.1));

                // fits below or doesn't fit above
                if below.1 + below.3 <= (boundary_area.y + boundary_area.height) as i32
                    || above.1 < boundary_area.y as i32
                {
                    below
                } else {
                    above
                }
            }
        };

        // keep inside bounds
        area = shift_inside_bounds(area, boundary_area);
        area = clip_to_bounds(area, boundary_area);

        as_rect(area)
    }
}

impl Default for PopupStyle {
    fn default() -> Self {
        Self {
            offset: None,
            alignment: None,
            placement: None,
            non_exhaustive: NonExhaustive,
        }
    }
}

impl Clone for PopupCoreState {
    fn clone(&self) -> Self {
        Self {
            area: self.area,
            area_z: self.area_z,
            active: Rc::new(Cell::new(self.active.get())),
            mouse: Default::default(),
            non_exhaustive: NonExhaustive,
        }
    }
}

impl Default for PopupCoreState {
    fn default() -> Self {
        Self {
            area: Default::default(),
            area_z: 1,
            active: Default::default(),
            mouse: Default::default(),
            non_exhaustive: NonExhaustive,
        }
    }
}

impl RelocatableState for PopupCoreState {
    fn relocate(&mut self, _shift: (i16, i16), _clip: Rect) {}

    fn relocate_popup(&mut self, shift: (i16, i16), clip: Rect) {
        self.area.relocate(shift, clip);
    }
}

impl PopupCoreState {
    /// New
    #[inline]
    pub fn new() -> Self {
        Default::default()
    }

    /// Is the popup active/visible.
    pub fn is_active(&self) -> bool {
        self.active.get()
    }

    /// Flip visibility of the popup.
    pub fn flip_active(&mut self) {
        self.set_active(!self.is_active());
    }

    /// Show the popup.
    /// This will set gained/lost flags according to the change.
    /// If the popup is hidden this will clear all flags.
    pub fn set_active(&mut self, active: bool) -> bool {
        let old_value = self.is_active();
        self.active.set(active);
        old_value != self.is_active()
    }

    /// Clear all stored areas.
    pub fn clear_areas(&mut self) {
        self.area = Default::default();
    }
}

impl HandleEvent<Event, Popup, PopupOutcome> for PopupCoreState {
    fn handle(&mut self, event: &Event, _qualifier: Popup) -> PopupOutcome {
        self.handle(event, Regular)
    }
}

impl HandleEvent<Event, Regular, PopupOutcome> for PopupCoreState {
    fn handle(&mut self, event: &Event, _qualifier: Regular) -> PopupOutcome {
        if self.is_active() {
            match event {
                ct_event!(mouse down Left for x,y)
                | ct_event!(mouse down Right for x,y)
                | ct_event!(mouse down Middle for x,y)
                    if !self.area.contains((*x, *y).into()) =>
                {
                    PopupOutcome::Hide
                }
                _ => PopupOutcome::Continue,
            }
        } else {
            PopupOutcome::Continue
        }
    }
}
