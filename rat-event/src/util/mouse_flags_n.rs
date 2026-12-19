use crate::_private::NonExhaustive;
use crate::crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use crate::util::{
    Clicks, column_at, column_at_drag, double_click_timeout, item_at, row_at, row_at_drag,
};
use ratatui_core::layout::Rect;
use std::cell::Cell;
use std::time::SystemTime;

/// Some state for mouse interactions with multiple areas.
///
/// This helps with double-click and mouse drag recognition.
/// Add this to your widget state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MouseFlagsN {
    /// Timestamp for double click
    pub time: Cell<Option<SystemTime>>,
    /// Flag for the first down.
    pub click: Cell<Clicks>,
    /// Drag enabled.
    pub drag: Cell<Option<usize>>,
    /// Hover detect.
    pub hover: Cell<Option<usize>>,

    pub non_exhaustive: NonExhaustive,
}

impl Default for MouseFlagsN {
    fn default() -> Self {
        Self {
            time: Default::default(),
            click: Default::default(),
            drag: Default::default(),
            hover: Default::default(),
            non_exhaustive: NonExhaustive,
        }
    }
}

impl MouseFlagsN {
    /// Returns column/row extracted from the Mouse-Event.
    pub fn pos_of(&self, event: &MouseEvent) -> (u16, u16) {
        (event.column, event.row)
    }

    /// Which of the given rects is at the position.
    pub fn item_at(&self, areas: &[Rect], x_pos: u16, y_pos: u16) -> Option<usize> {
        item_at(areas, x_pos, y_pos)
    }

    /// Which row of the given contains the position.
    /// This uses only the vertical components of the given areas.
    ///
    /// You might want to limit calling this functions when the full
    /// position is inside your target rect.
    pub fn row_at(&self, areas: &[Rect], y_pos: u16) -> Option<usize> {
        row_at(areas, y_pos)
    }

    /// Column at given position.
    /// This uses only the horizontal components of the given areas.
    ///
    /// You might want to limit calling this functions when the full
    /// position is inside your target rect.
    pub fn column_at(&self, areas: &[Rect], x_pos: u16) -> Option<usize> {
        column_at(areas, x_pos)
    }

    /// Find a row position when dragging with the mouse. This uses positions
    /// outside the given areas to estimate an invisible row that could be meant
    /// by the mouse position. It uses the heuristic `1 row == 1 item` for simplicity’s
    /// sake.
    ///
    /// Rows outside the bounds are returned as Err(isize), rows inside as Ok(usize).
    pub fn row_at_drag(
        &self,
        encompassing: Rect,
        areas: &[Rect],
        y_pos: u16,
    ) -> Result<usize, isize> {
        row_at_drag(encompassing, areas, y_pos)
    }

    /// Find a column position when dragging with the mouse. This uses positions
    /// outside the given areas to estimate an invisible column that could be meant
    /// by the mouse position. It uses the heuristic `1 column == 1 item` for simplicity’s
    /// sake.
    ///
    /// Columns outside the bounds are returned as Err(isize), rows inside as Ok(usize).
    pub fn column_at_drag(
        &self,
        encompassing: Rect,
        areas: &[Rect],
        x_pos: u16,
    ) -> Result<usize, isize> {
        column_at_drag(encompassing, areas, x_pos)
    }

    /// Hover is active?
    pub fn is_hover(&self) -> bool {
        self.hover.get().is_some()
    }

    /// Which of the areas is being hovered above.
    pub fn hover_n(&self) -> Option<usize> {
        self.hover.get()
    }

    /// Resets the hover flag.
    pub fn clear_hover(&self) -> bool {
        let hover = self.hover.get();
        self.hover.set(None);
        hover.is_some()
    }

    /// Checks if this is a hover event for the widget.
    ///
    /// Returns true if the hover state **changes**.
    pub fn hover(&self, areas: &[Rect], event: &MouseEvent) -> bool {
        match event {
            MouseEvent {
                kind: MouseEventKind::Moved,
                column,
                row,
                modifiers: KeyModifiers::NONE,
            } => {
                let old_hover = self.hover.get();
                if let Some(n) = self.item_at(areas, *column, *row) {
                    self.hover.set(Some(n));
                } else {
                    self.hover.set(None);
                }
                old_hover != self.hover.get()
            }
            _ => false,
        }
    }

    /// Checks if this is a hover event for the widget.
    ///
    /// Returns true as long as the current hover state is true,
    /// and fires once more when it goes to false.
    pub fn hover2(&self, areas: &[Rect], event: &MouseEvent) -> bool {
        match event {
            MouseEvent {
                kind: MouseEventKind::Moved,
                column,
                row,
                modifiers: KeyModifiers::NONE,
            } => {
                let old_hover = self.hover.get();
                if let Some(n) = self.item_at(areas, *column, *row) {
                    self.hover.set(Some(n));
                } else {
                    self.hover.set(None);
                }
                old_hover != self.hover.get() || self.hover.get().is_some()
            }
            _ => false,
        }
    }

    /// Drag is active?
    pub fn is_drag(&self) -> bool {
        self.drag.get().is_some()
    }

    /// Which of the areas is being dragged.
    pub fn drag_n(&self) -> Option<usize> {
        self.drag.get()
    }

    /// Resets the drag flag.
    pub fn clear_drag(&self) -> bool {
        let drag = self.drag.get();
        self.drag.set(None);
        drag.is_some()
    }

    /// Checks if this is a drag event for the widget.
    ///
    /// It makes sense to allow drag events outside the given area, if the
    /// drag has been started with a click to the given area.
    ///
    /// This function handles that case.
    pub fn drag(&self, areas: &[Rect], event: &MouseEvent) -> bool {
        self.drag2(areas, event, KeyModifiers::NONE)
    }

    /// Checks if this is a drag event for the widget.
    ///
    /// It makes sense to allow drag events outside the given area, if the
    /// drag has been started with a click to the given area.
    ///
    /// This function handles that case.
    pub fn drag2(&self, areas: &[Rect], event: &MouseEvent, filter: KeyModifiers) -> bool {
        match event {
            MouseEvent {
                kind: MouseEventKind::Down(MouseButton::Left),
                column,
                row,
                modifiers,
            } if *modifiers == filter => {
                self.drag.set(None);
                for (n, area) in areas.iter().enumerate() {
                    if area.contains((*column, *row).into()) {
                        self.drag.set(Some(n));
                        break;
                    }
                }
            }
            MouseEvent {
                kind: MouseEventKind::Drag(MouseButton::Left),
                modifiers,
                ..
            } if *modifiers == filter => {
                if self.drag.get().is_some() {
                    return true;
                }
            }
            MouseEvent {
                kind: MouseEventKind::Up(MouseButton::Left) | MouseEventKind::Moved,
                ..
            } => {
                self.drag.set(None);
            }

            _ => {}
        }

        false
    }

    /// Checks for double-click events.
    ///
    /// This can be integrated in the event-match with a guard:
    ///
    /// ```rust ignore
    /// match event {
    ///         Event::Mouse(m) if state.mouse.doubleclick(state.area, m) => {
    ///             state.flip = !state.flip;
    ///             Outcome::Changed
    ///         }
    /// }
    /// ```
    ///
    pub fn doubleclick(&self, areas: &[Rect], event: &MouseEvent) -> bool {
        self.doubleclick2(areas, event, KeyModifiers::NONE)
    }

    /// Checks for double-click events.
    /// This one can have an extra KeyModifiers.
    ///
    /// This can be integrated in the event-match with a guard:
    ///
    /// ```rust ignore
    /// match event {
    ///         Event::Mouse(m) if state.mouse.doubleclick(state.area, m) => {
    ///             state.flip = !state.flip;
    ///             Outcome::Changed
    ///         }
    /// }
    /// ```
    ///
    #[allow(clippy::collapsible_if)]
    #[allow(clippy::collapsible_match)]
    pub fn doubleclick2(&self, areas: &[Rect], event: &MouseEvent, filter: KeyModifiers) -> bool {
        match event {
            MouseEvent {
                kind: MouseEventKind::Down(MouseButton::Left),
                column,
                row,
                modifiers,
            } if *modifiers == filter => 'f: {
                for (n, area) in areas.iter().enumerate() {
                    if area.contains((*column, *row).into()) {
                        match self.click.get() {
                            Clicks::Up1(v) => {
                                if let Some(time) = self.time.get() {
                                    if time.elapsed().unwrap_or_default().as_millis() as u32
                                        > double_click_timeout()
                                    {
                                        self.time.set(Some(SystemTime::now()));
                                        self.click.set(Clicks::Down1(n));
                                        break 'f false;
                                    } else {
                                        if n == v {
                                            self.click.set(Clicks::Down2(n));
                                            break 'f false;
                                        } else {
                                            self.click.set(Clicks::Down1(n));
                                            break 'f false;
                                        }
                                    }
                                }
                            }
                            _ => {
                                self.time.set(Some(SystemTime::now()));
                                self.click.set(Clicks::Down1(n));
                                break 'f false;
                            }
                        }
                    }
                }
                // for:else
                self.time.set(None);
                self.click.set(Clicks::None);
                break 'f false;
            }
            MouseEvent {
                kind: MouseEventKind::Up(MouseButton::Left),
                column,
                row,
                modifiers,
            } if *modifiers == filter => 'f: {
                for (n, area) in areas.iter().enumerate() {
                    if area.contains((*column, *row).into()) {
                        match self.click.get() {
                            Clicks::Down1(v) => {
                                if n == v {
                                    self.click.set(Clicks::Up1(v));
                                    break 'f false;
                                } else {
                                    self.click.set(Clicks::None);
                                    break 'f false;
                                }
                            }
                            Clicks::Up1(v) | Clicks::Down2(v) => {
                                if n == v {
                                    self.click.set(Clicks::None);
                                    break 'f true;
                                } else {
                                    self.click.set(Clicks::None);
                                    break 'f false;
                                }
                            }
                            _ => {
                                self.click.set(Clicks::None);
                                break 'f false;
                            }
                        }
                    }
                }
                // for:else
                self.click.set(Clicks::None);
                break 'f false;
            }
            _ => false,
        }
    }
}
