//! This widget will render a menubar and one level of menus.
//!
//! It is not a Widget itself, instead it will [split into](Menubar::into_widgets)
//! a [MenubarLine] and a [MenubarPopup] widget that can be rendered.
//! The MenubarLine can be rendered in its designated area anytime.
//! The MenubarPopup must be rendered at the end of rendering,
//! for it to be able to render above the other widgets.
//!
//! Event handling for the menubar must happen before handling
//! events for the widgets that might be rendered in the background.
//! Otherwise, mouse navigation will not work correctly.
//!
//! The structure of the menubar is defined with the trait
//! [MenuStructure], and there is [StaticMenu](crate::StaticMenu)
//! which can define the structure as static data.
//!
//! [Example](https://github.com/thscharler/rat-salsa/blob/master/rat-widget/examples/menubar1.rs)
//!
#![allow(clippy::uninlined_format_args)]
use crate::_private::NonExhaustive;
use crate::event::MenuOutcome;
use crate::menuline::{MenuLine, MenuLineState};
use crate::popup_menu::{PopupMenu, PopupMenuState};
use crate::{MenuStructure, MenuStyle};
use rat_cursor::HasScreenCursor;
use rat_event::{HandleEvent, MouseOnly, Popup, Regular, event_flow};
use rat_focus::{FocusBuilder, FocusFlag, HasFocus, Navigation};
use rat_popup::Placement;
use rat_reloc::RelocatableState;
use ratatui_core::buffer::Buffer;
use ratatui_core::layout::{Alignment, Rect};
use ratatui_core::style::Style;
use ratatui_core::text::Line;
use ratatui_core::widgets::StatefulWidget;
use ratatui_crossterm::crossterm::event::Event;
use ratatui_widgets::block::Block;
use std::cell::Cell;
use std::fmt::Debug;
use std::rc::Rc;

/// Menubar widget.
///
/// This handles the configuration only, to get the widgets for rendering
/// call [Menubar::into_widgets] and use both results for rendering.
#[derive(Debug, Clone)]
pub struct Menubar<'a> {
    structure: Option<&'a dyn MenuStructure<'a>>,

    menu: MenuLine<'a>,

    popup_alignment: Alignment,
    popup_placement: Placement,
    popup_offset: Option<(i16, i16)>,
    popup: PopupMenu<'a>,
}

/// Menubar line widget.
///
/// This will render the main menu bar.
#[derive(Debug, Clone)]
pub struct MenubarLine<'a> {
    structure: Option<&'a dyn MenuStructure<'a>>,
    menu: MenuLine<'a>,
}

/// Menubar popup widget.
///
/// Separate renderer for the popup part of the menu bar.
#[derive(Debug, Clone)]
pub struct MenubarPopup<'a> {
    structure: Option<&'a dyn MenuStructure<'a>>,
    popup_alignment: Alignment,
    popup_placement: Placement,
    popup_offset: Option<(i16, i16)>,
    popup: PopupMenu<'a>,
}

/// State & event-handling.
#[derive(Debug)]
pub struct MenubarState {
    /// Area for the main-menubar.
    /// __readonly__. renewed for each render.
    pub area: Rect,
    /// State for the menu.
    pub bar: MenuLineState,
    /// State for the last rendered popup menu.
    pub popup: PopupMenuState,
    /// Submenus exist
    pub submenu: Vec<bool>,

    /// Rendering is split into base-widget and menu-popup.
    /// Relocate after rendering the popup.
    relocate_popup: bool,

    pub non_exhaustive: NonExhaustive,
}

impl Default for Menubar<'_> {
    fn default() -> Self {
        Self {
            structure: Default::default(),
            menu: Default::default(),
            popup_alignment: Alignment::Left,
            popup_placement: Placement::AboveOrBelow,
            popup_offset: Default::default(),
            popup: Default::default(),
        }
    }
}

impl<'a> Menubar<'a> {
    #[inline]
    pub fn new(structure: &'a dyn MenuStructure<'a>) -> Self {
        Self {
            structure: Some(structure),
            ..Default::default()
        }
    }

    /// Base style.
    #[inline]
    pub fn style(mut self, style: Style) -> Self {
        self.menu = self.menu.style(style);
        self
    }

    /// Block.
    #[inline]
    pub fn block(mut self, block: Block<'a>) -> Self {
        self.menu = self.menu.block(block);
        self
    }

    /// Title text.
    #[inline]
    pub fn title(mut self, title: impl Into<Line<'a>>) -> Self {
        self.menu = self.menu.title(title);
        self
    }

    /// Menu-title style.
    #[inline]
    pub fn title_style(mut self, style: Style) -> Self {
        self.menu = self.menu.title_style(style);
        self
    }

    /// Selection + Focus
    #[inline]
    pub fn focus_style(mut self, style: Style) -> Self {
        self.menu = self.menu.focus_style(style);
        self
    }

    /// Selection + Focus
    #[inline]
    pub fn right_style(mut self, style: Style) -> Self {
        self.menu = self.menu.right_style(style);
        self
    }

    /// Fixed width for the menu.
    /// If not set it uses 1.5 times the length of the longest item.
    #[inline]
    pub fn popup_width(mut self, width: u16) -> Self {
        self.popup = self.popup.menu_width(width);
        self
    }

    /// Placement relative to the render-area.
    #[inline]
    pub fn popup_alignment(mut self, alignment: Alignment) -> Self {
        self.popup_alignment = alignment;
        self
    }

    /// Placement relative to the render-area.
    #[inline]
    pub fn popup_offset(mut self, offset: (i16, i16)) -> Self {
        self.popup_offset = Some(offset);
        self
    }

    /// Placement relative to the render-area.
    #[inline]
    pub fn popup_placement(mut self, placement: Placement) -> Self {
        self.popup_placement = placement;
        self
    }

    /// Outer boundary for the popup.
    /// If not set uses the Buffer area.
    #[inline]
    pub fn popup_boundary(mut self, area: Rect) -> Self {
        self.popup = self.popup.boundary(area);
        self
    }

    /// Base style for the popup-menu.
    #[inline]
    pub fn popup_style(mut self, style: Style) -> Self {
        self.popup = self.popup.style(style);
        self
    }

    /// Block for the popup-menu.
    #[inline]
    pub fn popup_block(mut self, block: Block<'a>) -> Self {
        self.popup = self.popup.block(block);
        self
    }

    /// Selection + Focus for the popup-menu.
    #[inline]
    pub fn popup_focus_style(mut self, style: Style) -> Self {
        self.popup = self.popup.focus_style(style);
        self
    }

    /// Hotkey for the popup-menu.
    #[inline]
    pub fn popup_right_style(mut self, style: Style) -> Self {
        self.popup = self.popup.right_style(style);
        self
    }

    /// Combined style.
    #[inline]
    pub fn styles(mut self, styles: MenuStyle) -> Self {
        self.menu = self.menu.styles(styles.clone());
        self.popup = self.popup.styles(styles.clone());

        if let Some(alignment) = styles.popup.alignment {
            self.popup_alignment = alignment;
        }
        if let Some(placement) = styles.popup.placement {
            self.popup_placement = placement;
        }
        if let Some(offset) = styles.popup.offset {
            self.popup_offset = Some(offset);
        }
        self
    }

    /// Create the widgets for the Menubar. This returns a widget
    /// for the menu-line and for the menu-popup.
    ///
    /// The menu-popup should be rendered after all widgets
    /// that might be below the popup have been rendered.
    #[inline]
    pub fn into_widgets(self) -> (MenubarLine<'a>, MenubarPopup<'a>) {
        (
            MenubarLine {
                structure: self.structure,
                menu: self.menu,
            },
            MenubarPopup {
                structure: self.structure,
                popup_alignment: self.popup_alignment,
                popup_placement: self.popup_placement,
                popup_offset: self.popup_offset,
                popup: self.popup,
            },
        )
    }
}

impl<'a> StatefulWidget for Menubar<'a> {
    type State = MenubarState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        let (menu, popup) = self.into_widgets();

        menu.render(area, buf, state);
        popup.render(Rect::default(), buf, state);

        // direct rendering of menubar + popup.
        // relocate() will be called, not relocate_popup()
        state.relocate_popup = false;
    }
}

impl StatefulWidget for MenubarLine<'_> {
    type State = MenubarState;

    fn render(mut self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        if let Some(structure) = &self.structure {
            structure.menus(&mut self.menu.menu);

            state.submenu.resize(self.menu.menu.items.len(), false);
            for i in 0..self.menu.menu.items.len() {
                state.submenu[i] = structure.has_submenu(i);
            }
        } else {
            state.submenu.resize(0, false);
        }

        self.menu.render(area, buf, &mut state.bar);

        // Area of the main bar.
        state.area = state.bar.area;
        state.relocate_popup = true;
    }
}

impl StatefulWidget for MenubarPopup<'_> {
    type State = MenubarState;

    fn render(mut self, _area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        let Some(selected) = state.bar.selected() else {
            return;
        };
        let Some(structure) = self.structure else {
            return;
        };

        if state.popup.is_active() {
            let item = state.bar.item_areas[selected];

            let popup_padding = self.popup.get_block_padding();
            let sub_offset = if let Some(offset) = self.popup_offset {
                offset
            } else {
                (-(popup_padding.left as i16 + 1), 0)
            };

            self.popup = self
                .popup
                .constraint(
                    self.popup_placement
                        .into_constraint(self.popup_alignment, item),
                )
                .offset(sub_offset);
            structure.submenu(selected, &mut self.popup.menu);

            if !self.popup.menu.items.is_empty() {
                let area = state.bar.item_areas[selected];
                self.popup.render(area, buf, &mut state.popup);
            }
        } else {
            state.popup.clear_areas();
        }
    }
}

impl MenubarState {
    /// State.
    /// For the specifics use the public fields `menu` and `popup`.
    pub fn new() -> Self {
        Self::default()
    }

    /// New state with a focus name.
    pub fn named(name: &'static str) -> Self {
        let z = Self::default();
        z.bar
            .focus
            .set_name(format!("{}.bar", name).to_string().leak());
        z
    }

    /// Submenu visible/active.
    pub fn popup_active(&self) -> bool {
        self.popup.is_active()
    }

    /// Submenu visible/active.
    pub fn set_popup_active(&mut self, active: bool) {
        self.popup.set_active(active);
    }

    /// Set the z-value for the popup-menu.
    ///
    /// This is the z-index used when adding the menubar to
    /// the focus list.
    pub fn set_popup_z(&mut self, z: u16) {
        self.popup.set_popup_z(z)
    }

    /// The z-index for the popup-menu.
    pub fn popup_z(&self) -> u16 {
        self.popup.popup_z()
    }

    /// Selected as menu/submenu
    pub fn selected(&self) -> (Option<usize>, Option<usize>) {
        (self.bar.selected, self.popup.selected)
    }
}

impl Clone for MenubarState {
    fn clone(&self) -> Self {
        let mut z = Self {
            area: self.area,
            bar: self.bar.clone(),
            popup: self.popup.clone(),
            submenu: self.submenu.clone(),
            relocate_popup: self.relocate_popup,
            non_exhaustive: NonExhaustive,
        };
        let f = focus_cb(z.popup.popup.active.clone(), z.bar.focus.clone());
        z.bar.focus = f.clone();
        z.popup.focus = f;
        z
    }
}

impl Default for MenubarState {
    fn default() -> Self {
        let mut z = Self {
            area: Default::default(),
            bar: Default::default(),
            popup: Default::default(),
            submenu: Default::default(),
            relocate_popup: Default::default(),
            non_exhaustive: NonExhaustive,
        };
        let f = focus_cb(z.popup.popup.active.clone(), z.bar.focus.clone());
        z.bar.focus = f.clone();
        z.popup.focus = f;
        z
    }
}

fn focus_cb(active: Rc<Cell<bool>>, flag: FocusFlag) -> FocusFlag {
    let a = active.clone();
    flag.on_gained(move || {
        a.set(true);
    });
    let a = active.clone();
    flag.on_lost(move || {
        a.set(false);
    });
    flag
}

impl HasFocus for MenubarState {
    fn build(&self, builder: &mut FocusBuilder) {
        builder.leaf_widget(self);
        builder.leaf_with_flags(
            self.focus(),
            self.popup.popup.area,
            self.popup.popup.area_z,
            Navigation::Mouse,
        );
    }

    fn focus(&self) -> FocusFlag {
        self.bar.focus.clone()
    }

    fn area(&self) -> Rect {
        self.area
    }
}

impl HasScreenCursor for MenubarState {
    fn screen_cursor(&self) -> Option<(u16, u16)> {
        None
    }
}

impl RelocatableState for MenubarState {
    fn relocate(&mut self, shift: (i16, i16), clip: Rect) {
        if !self.relocate_popup {
            self.area.relocate(shift, clip);
            self.bar.relocate(shift, clip);
            self.popup.relocate(shift, clip);
            self.popup.relocate_popup(shift, clip);
        }
    }

    fn relocate_popup(&mut self, shift: (i16, i16), clip: Rect) {
        if self.relocate_popup {
            self.relocate_popup = false;
            self.area.relocate(shift, clip);
            self.bar.relocate(shift, clip);
            self.popup.relocate(shift, clip);
            self.popup.relocate_popup(shift, clip);
        }
    }
}

// impl HandleEvent<Event, AltKeys, MenuOutcome> for MenubarState {
//     fn handle(&mut self, event: &Event, _qualifier: AltKeys) -> MenuOutcome {
//         // if let Event::Key(KeyEvent {
//         //     code: KeyCode::Char(c),
//         //     modifiers: KeyModifiers::ALT,
//         //     kind: KeyEventKind::Press,
//         //     ..
//         // }) = event
//         // {
//         //     self.bar
//         // } else {
//         //     handle_menubar(self, event, Regular, Regular)
//         // }
//         todo!()
//     }
// }

impl HandleEvent<Event, Popup, MenuOutcome> for MenubarState {
    fn handle(&mut self, event: &Event, _qualifier: Popup) -> MenuOutcome {
        self.handle(event, Regular)
    }
}

impl HandleEvent<Event, Regular, MenuOutcome> for MenubarState {
    fn handle(&mut self, event: &Event, _qualifier: Regular) -> MenuOutcome {
        if !self.is_focused() {
            self.set_popup_active(false);
        } else {
            self.set_popup_active(true);
        }

        if self.bar.is_focused() {
            if let Some(n) = self.bar.selected()
                && self.popup_active()
            {
                match self.popup.handle(event, Regular) {
                    MenuOutcome::Hide => event_flow!(return MenuOutcome::Continue), // only hide on focus lost. ignore this one.
                    MenuOutcome::Selected(m) => event_flow!(return MenuOutcome::MenuSelected(n, m)),
                    MenuOutcome::Activated(m) => {
                        event_flow!(return MenuOutcome::MenuActivated(n, m))
                    }
                    r => event_flow!(return r),
                }
            }

            let old_selected = self.bar.selected();
            match self.bar.handle(event, Regular) {
                MenuOutcome::Selected(n) => event_flow!(
                    return if self.submenu[n] {
                        if old_selected != Some(n) {
                            self.popup.select(Some(0));
                        }
                        self.popup.set_active(true);
                        MenuOutcome::Selected(n)
                    } else {
                        self.popup.set_active(false);
                        MenuOutcome::Selected(n)
                    }
                ),
                MenuOutcome::Activated(n) => event_flow!(
                    return if self.submenu[n] {
                        if old_selected != Some(n) {
                            self.popup.select(Some(0));
                            self.popup.set_active(true);
                            MenuOutcome::Selected(n)
                        } else {
                            self.popup.set_active(false);
                            MenuOutcome::Activated(n)
                        }
                    } else {
                        self.popup.set_active(false);
                        MenuOutcome::Activated(n)
                    }
                ),
                r => event_flow!(return r),
            }
        } else {
            event_flow!(return self.handle(event, MouseOnly));
        }

        MenuOutcome::Continue
    }
}

impl HandleEvent<Event, MouseOnly, MenuOutcome> for MenubarState {
    fn handle(&mut self, event: &Event, _qualifier: MouseOnly) -> MenuOutcome {
        if !self.is_focused() {
            self.set_popup_active(false);
        } else {
            self.set_popup_active(true);
        }

        if let Some(n) = self.bar.selected
            && self.popup_active()
        {
            match self.popup.handle(event, MouseOnly) {
                MenuOutcome::Hide => event_flow!(return { MenuOutcome::Continue }), // only hide on focus lost. ignore this one.
                MenuOutcome::Selected(m) => event_flow!(return MenuOutcome::MenuSelected(n, m)),
                MenuOutcome::Activated(m) => event_flow!(return MenuOutcome::MenuActivated(n, m)),
                r => event_flow!(return r),
            }
        }

        let old_selected = self.bar.selected;
        match self.bar.handle(event, MouseOnly) {
            MenuOutcome::Selected(n) => event_flow!(
                return if self.submenu[n] {
                    if old_selected != Some(n) {
                        self.popup.select(Some(0));
                    }
                    self.popup.set_active(true);
                    MenuOutcome::Selected(n)
                } else {
                    self.popup.set_active(false);
                    MenuOutcome::Selected(n)
                }
            ),
            MenuOutcome::Activated(n) => event_flow!(
                return if self.submenu[n] {
                    if old_selected != Some(n) {
                        self.popup.select(Some(0));
                        self.popup.set_active(true);
                        MenuOutcome::Selected(n)
                    } else {
                        self.popup.set_active(false);
                        MenuOutcome::Activated(n)
                    }
                } else {
                    self.popup.set_active(false);
                    MenuOutcome::Activated(n)
                }
            ),
            r => event_flow!(return r),
        }

        MenuOutcome::Continue
    }
}

/// Handle menu events for the popup-menu.
///
/// This one is separate, as it needs to be called before other event-handlers
/// to cope with overlapping regions.
///
/// focus - is the menubar focused?
pub fn handle_events(state: &mut MenubarState, focus: bool, event: &Event) -> MenuOutcome {
    state.bar.focus.set(focus);
    state.handle(event, Regular)
}

/// Handle menu events for the popup-menu.
///
/// This one is separate, as it needs to be called before other event-handlers
/// to cope with overlapping regions.
///
/// focus - is the menubar focused?
pub fn handle_popup_events(state: &mut MenubarState, focus: bool, event: &Event) -> MenuOutcome {
    state.bar.focus.set(focus);
    state.handle(event, Popup)
}

/// Handle only mouse-events.
pub fn handle_mouse_events(state: &mut MenubarState, event: &Event) -> MenuOutcome {
    state.handle(event, MouseOnly)
}
