//!
//! Toolbar with Buttons, Checkbox and Choices.
//!
//! ```
//! # use rat_event::Regular;
//! # use rat_theme4::{StyleName, WidgetStyle};
//! # use rat_theme4::theme::SalsaTheme;
//! # use rat_widget::event::{HandleEvent, Outcome, event_flow};
//! # use rat_widget::focus::{FocusBuilder, FocusFlag, HasFocus};
//! # use rat_widget::toolbar::{Toolbar, ToolbarOutcome, ToolbarState};
//! # use ratatui_core::buffer::Buffer;
//! # use ratatui_core::layout::{Constraint, Layout, Rect};
//! # use ratatui_core::style::Style;
//! # use ratatui_core::widgets::StatefulWidget;
//! # use ratatui_crossterm::crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
//!
//! # let mut buf = Buffer::default();
//! # let buf = &mut buf;
//! # let mut theme = SalsaTheme::default();
//! # let mut tools = ToolbarState::default();
//! # let mut l0 = [Rect::default()];
//!
//!     let mut v1 = true;
//!     let mut v2 = true;
//!     let mut v3 = 0;
//!
//!     let (w, p) = Toolbar::new()
//!         .text("ABC")
//!         .button("F1", "Function")
//!         .hotkey(KeyEvent::new(KeyCode::F(1), KeyModifiers::NONE))
//!         .button("F2", "Function")
//!         .hotkey(KeyEvent::new(KeyCode::F(2), KeyModifiers::NONE))
//!         .checkbox("A", "nticipate", v1)
//!         .hotkey(KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE))
//!         .button("F3", "Function")
//!         .hotkey(KeyEvent::new(KeyCode::F(3), KeyModifiers::NONE))
//!         .checkbox("B", "eatification", v2)
//!         .hotkey(KeyEvent::new(KeyCode::Char('b'), KeyModifiers::NONE))
//!         .choice("F7", ["Choose 1", "Choose 2", "Choose 3"], v3)
//!         .hotkey(KeyEvent::new(KeyCode::F(7), KeyModifiers::NONE))
//!         .styles(theme.style(WidgetStyle::TOOLBAR))
//!         .into_widgets(l0[0], &mut tools);
//!
//!     w.render(l0[0], buf, &mut tools);
//! ```

use crate::_private::NonExhaustive;
use crate::button::{Button, ButtonState, ButtonStyle};
use crate::checkbox::{Checkbox, CheckboxState, CheckboxStyle};
use crate::choice::{Choice, ChoicePopup, ChoiceState, ChoiceStyle, ChoiceWidget};
use crate::event::{ButtonOutcome, CheckOutcome, ChoiceOutcome};
use crate::paired::{PairSplit, Paired, PairedState, PairedWidget};
use crate::util::block_size;
use rat_event::{ConsumedEvent, HandleEvent, MouseOnly, Outcome, Regular, event_flow};
use rat_focus::{FocusBuilder, FocusFlag, HasFocus, Navigation};
use rat_reloc::RelocatableState;
use rat_scrolled::Scroll;
use ratatui_core::buffer::Buffer;
use ratatui_core::layout::{Constraint, Flex, Layout, Rect, Spacing};
use ratatui_core::style::Style;
use ratatui_core::text::{Line, Span};
use ratatui_core::widgets::{StatefulWidget, Widget};
use ratatui_crossterm::crossterm::event::{Event, KeyEvent, KeyEventKind};
use ratatui_widgets::block::{Block, BlockExt};
use std::borrow::Cow;

#[derive(Debug)]
enum Tool<'a> {
    BasicButton(Cow<'a, str>, Cow<'a, str>, Option<KeyEvent>),
    BasicCheckbox(Cow<'a, str>, Cow<'a, str>, bool, Option<KeyEvent>),
    BasicChoice(Cow<'a, str>, Vec<Line<'a>>, usize, Option<KeyEvent>),
    Text(Line<'a>),
}

#[allow(clippy::large_enum_variant)]
/// States for the different toolbar-widgets.
#[derive(Debug)]
pub enum ToolState {
    None,
    BasicButton(ButtonState, Option<KeyEvent>),
    BasicCheckbox(CheckboxState, Option<KeyEvent>),
    BasicChoice(ChoiceState<usize>, Option<KeyEvent>),
    Text,
}

/// A toolbar with Buttons, Checkboxes and Choices.
#[derive(Debug, Default)]
pub struct Toolbar<'a> {
    tools: Vec<Tool<'a>>,
    style: Style,
    block: Option<Block<'a>>,
    spacing: Spacing,
    horizontal_margin: u16,
    flex: Flex,
    key_style: Option<Style>,
    button_style: ButtonStyle,
    checkbox_style: CheckboxStyle,
    choice_style: ChoiceStyle,
}

/// Widget for the toolbar.
#[derive(Debug)]
pub struct ToolbarWidget<'a> {
    tools: Vec<ToolWidget1<'a>>,
    style: Style,
    block: Option<Block<'a>>,
}

/// Widget for any popups.
#[derive(Debug)]
pub struct ToolbarPopup<'a> {
    tools: Vec<ToolWidget2<'a>>,
}

/// Comprehensive styles.
#[derive(Debug, Clone)]
pub struct ToolbarStyle {
    pub style: Style,
    pub spacing: Option<Spacing>,
    pub horizontal_margin: Option<u16>,
    pub flex: Option<Flex>,
    pub block: Option<Block<'static>>,
    pub border_style: Option<Style>,
    pub title_style: Option<Style>,

    pub key_style: Option<Style>,

    pub button: Option<ButtonStyle>,
    pub checkbox: Option<CheckboxStyle>,
    pub choice: Option<ChoiceStyle>,

    pub non_exhaustive: NonExhaustive,
}

/// State
#[derive(Debug)]
pub struct ToolbarState {
    /// Full area.
    /// __read only__
    pub area: Rect,
    /// Area inside the block.
    /// __read only__
    pub inner: Rect,
    /// Tool state. Will be created during rendering.
    ///
    /// __Note__
    ///
    /// If there is a mismatch between tool and tool-state
    /// it will be overwritten. If the len doesn't match
    /// the number of tools it will be truncated.
    ///
    /// __read write__
    pub tools: Vec<ToolState>,
    /// Choices can get the focus. This is to flip back to the
    /// focus before.
    /// __read only__
    pub focus_before: Option<FocusFlag>,

    /// Container focus flag.
    pub container: FocusFlag,

    pub non_exhaustive: NonExhaustive,
}

impl Default for ToolbarStyle {
    fn default() -> Self {
        Self {
            style: Default::default(),
            spacing: Default::default(),
            horizontal_margin: Default::default(),
            flex: Default::default(),
            block: Default::default(),
            border_style: Default::default(),
            title_style: Default::default(),
            key_style: Default::default(),
            button: Default::default(),
            checkbox: Default::default(),
            choice: Default::default(),
            non_exhaustive: NonExhaustive,
        }
    }
}

impl<'a> Toolbar<'a> {
    pub fn new() -> Self {
        Self::default()
    }

    /// Spacing between tools.
    pub fn spacing(mut self, sp: impl Into<Spacing>) -> Self {
        self.spacing = sp.into();
        self
    }

    /// Horizontal margin for the layout.
    pub fn horizontal_margin(mut self, margin: u16) -> Self {
        self.horizontal_margin = margin;
        self
    }

    /// Flex for the tool layout.
    pub fn flex(mut self, flex: Flex) -> Self {
        self.flex = flex;
        self
    }

    /// Add a button.
    /// * key - Hotkey text
    /// * text - Button text
    ///
    /// To set the actual hotkey call [hotkey](Toolbar::hotkey) next.
    pub fn button(mut self, key: impl Into<Cow<'a, str>>, text: impl Into<Cow<'a, str>>) -> Self {
        self.tools
            .push(Tool::BasicButton(key.into(), text.into(), None));
        self
    }

    /// Add a checkbox.
    /// * key - hotkey
    /// * text - text
    /// * checked
    ///
    /// To set the actual hotkey call [hotkey](Toolbar::hotkey) next.
    pub fn checkbox(
        mut self,
        key: impl Into<Cow<'a, str>>,
        text: impl Into<Cow<'a, str>>,
        checked: bool,
    ) -> Self {
        self.tools
            .push(Tool::BasicCheckbox(key.into(), text.into(), checked, None));
        self
    }

    /// Add a choice.
    ///
    /// To set the actual hotkey call [hotkey](Toolbar::hotkey) next.
    pub fn choice<V: Into<Line<'a>>>(
        mut self,
        key: impl Into<Cow<'a, str>>,
        items: impl IntoIterator<Item = V>,
        selected: usize,
    ) -> Self {
        self.tools.push(Tool::BasicChoice(
            key.into(),
            items.into_iter().map(|v| v.into()).collect(),
            selected,
            None,
        ));
        self
    }

    /// Define the hotkey for the previously added tool.
    pub fn hotkey(mut self, key: KeyEvent) -> Self {
        match self.tools.last_mut() {
            Some(Tool::BasicButton(_, _, k))
            | Some(Tool::BasicCheckbox(_, _, _, k))
            | Some(Tool::BasicChoice(_, _, _, k)) => {
                *k = Some(key);
            }
            Some(Tool::Text(..)) => {}
            None => {}
        }
        self
    }

    /// Add some text to the toolbar.
    pub fn text(mut self, text: impl Into<Line<'a>>) -> Self {
        self.tools.push(Tool::Text(text.into()));
        self
    }

    /// Add a gap filler.
    pub fn gap(mut self, gap_text: impl Into<Cow<'a, str>>) -> Self {
        self.tools.push(Tool::Text(Line::from(gap_text.into())));
        self
    }

    /// Set combined styles.
    pub fn styles(mut self, styles: ToolbarStyle) -> Self {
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

        if let Some(horizontal_margin) = styles.horizontal_margin {
            self.horizontal_margin = horizontal_margin;
        }
        if let Some(spacing) = styles.spacing {
            self.spacing = spacing;
        }
        if let Some(flex) = styles.flex {
            self.flex = flex;
        }

        if styles.key_style.is_some() {
            self.key_style = styles.key_style;
        }
        if let Some(button) = styles.button {
            self.button_style = button;
        }
        if let Some(checkbox) = styles.checkbox {
            self.checkbox_style = checkbox;
        }
        if let Some(choice) = styles.choice {
            self.choice_style = choice;
        }
        self
    }

    /// Base style.
    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self.block = self.block.map(|v| v.style(self.style));
        self
    }

    /// Block for the main widget.
    pub fn block(mut self, block: Block<'a>) -> Self {
        self.block = Some(block);
        self.block = self.block.map(|v| v.style(self.style));
        self
    }

    /// Keyboard short-cut style.
    pub fn key_style(mut self, style: Style) -> Self {
        self.key_style = Some(style);
        self
    }

    /// Button style.
    pub fn button_style(mut self, style: ButtonStyle) -> Self {
        self.button_style = style;
        self
    }

    /// Checkbox style.
    pub fn checkbox_style(mut self, style: CheckboxStyle) -> Self {
        self.checkbox_style = style;
        self
    }

    /// Choice style.
    pub fn choice_style(mut self, style: ChoiceStyle) -> Self {
        self.choice_style = style;
        self
    }

    // no inherent width, at least none that can be calculated easily

    pub fn height(&self) -> u16 {
        block_size(&self.block).height + 1
    }

    /// Create the final widgets for rendering.
    pub fn into_widgets(
        self,
        area: Rect,
        state: &mut ToolbarState,
    ) -> (ToolbarWidget<'a>, ToolbarPopup<'a>) {
        let block = self.block.clone();
        let style = self.style.clone();

        let (t1, t2) = layout(self, area, state);
        (
            ToolbarWidget {
                tools: t1,
                style,
                block,
            },
            ToolbarPopup {
                tools: t2 //
            },
        )
    }
}

#[derive(Debug)]
enum ToolWidget1<'a> {
    BasicButton(Rect, Button<'a>),
    BasicCheckbox(Rect, Checkbox<'a>),
    BasicChoice(
        Rect,
        Paired<'a, PairedWidget<'a, Line<'a>>, ChoiceWidget<'a, usize>>,
    ),
    Text(Rect, Line<'a>),
}

#[allow(clippy::large_enum_variant)]
#[derive(Debug)]
enum ToolWidget2<'a> {
    None,
    BasicChoice(ChoicePopup<'a, usize>),
}

#[allow(clippy::large_enum_variant)]
fn layout<'a>(
    widget: Toolbar<'a>,
    area: Rect,
    state: &mut ToolbarState,
) -> (Vec<ToolWidget1<'a>>, Vec<ToolWidget2<'a>>) {
    let inner = widget.block.inner_if_some(area);
    let key_style = widget.key_style.unwrap_or_default();

    state
        .tools
        .resize_with(widget.tools.len(), || ToolState::None);

    for (n, tool) in widget.tools.iter().enumerate() {
        match tool {
            Tool::BasicButton(_, _, hk) => match &mut state.tools[n] {
                ToolState::BasicButton(_, hotkey) => {
                    *hotkey = hk.clone();
                }
                t => *t = ToolState::BasicButton(ButtonState::default(), hk.clone()),
            },
            Tool::BasicCheckbox(_, _, checked, hk) => {
                match &mut state.tools[n] {
                    ToolState::BasicCheckbox(_, hotkey) => {
                        *hotkey = hk.clone();
                    }
                    t => *t = ToolState::BasicCheckbox(CheckboxState::default(), hk.clone()),
                }

                let ToolState::BasicCheckbox(checkbox_state, _) = &mut state.tools[n] else {
                    unreachable!("invalid_state");
                };
                checkbox_state.set_checked(*checked);
            }
            Tool::BasicChoice(_, _, selected, hk) => {
                match &mut state.tools[n] {
                    ToolState::BasicChoice(_, hotkey) => {
                        *hotkey = hk.clone();
                    }
                    t => *t = ToolState::BasicChoice(ChoiceState::default(), hk.clone()),
                }

                let ToolState::BasicChoice(choice_state, _) = &mut state.tools[n] else {
                    unreachable!("invalid_state");
                };
                if !choice_state.is_popup_active() {
                    choice_state.set_value(*selected);
                }
            }
            Tool::Text(_) => match &mut state.tools[n] {
                ToolState::Text => {}
                t => *t = ToolState::Text,
            },
        }
    }

    enum ToolLayout<'a> {
        Button(Button<'a>),
        Checkbox(Checkbox<'a>),
        Choice(Line<'a>, Choice<'a>),
        Text(Line<'a>),
    }

    let mut tools = Vec::with_capacity(widget.tools.len());
    let mut layout = Vec::with_capacity(widget.tools.len());
    for tool in widget.tools {
        match tool {
            Tool::BasicButton(key_txt, button_txt, _) => {
                let button_txt = Line::from_iter([
                    Span::from(key_txt).style(key_style.clone()),
                    Span::from(button_txt),
                ]);
                let button = Button::new(button_txt).styles(widget.button_style.clone());
                let width = button.width();
                tools.push(ToolLayout::Button(button));
                layout.push(Constraint::Length(width));
            }
            Tool::BasicCheckbox(key_txt, checkbox_txt, _, _) => {
                let text = Line::from_iter([
                    Span::from(key_txt).style(key_style.clone()),
                    Span::from(checkbox_txt),
                ]);
                let checkbox = Checkbox::new()
                    .text(text)
                    .styles(widget.checkbox_style.clone());
                let width = checkbox.width();
                tools.push(ToolLayout::Checkbox(checkbox));
                layout.push(Constraint::Length(width));
            }
            Tool::BasicChoice(key_txt, choice_items, _, _) => {
                let key_txt = Line::from(key_txt).style(key_style.clone());
                let choice = Choice::new()
                    .items(choice_items.into_iter().enumerate())
                    .popup_scroll(Scroll::new())
                    .styles(widget.choice_style.clone());
                let width = key_txt.width() as u16 + choice.width();
                tools.push(ToolLayout::Choice(key_txt, choice));
                layout.push(Constraint::Length(width));
            }
            Tool::Text(text) => {
                let width = text.width() as u16;
                tools.push(ToolLayout::Text(text));
                layout.push(Constraint::Length(width));
            }
        }
    }

    let ll = Layout::horizontal(&layout)
        .spacing(widget.spacing)
        .flex(widget.flex)
        .horizontal_margin(widget.horizontal_margin)
        .split(inner);

    let mut widgets1 = Vec::with_capacity(ll.len());
    let mut widgets2 = Vec::with_capacity(ll.len());

    for (n, tool) in tools.into_iter().enumerate() {
        match tool {
            ToolLayout::Button(button) => {
                let area = ll[n];
                widgets1.push(ToolWidget1::BasicButton(area, button));
                widgets2.push(ToolWidget2::None);
            }
            ToolLayout::Checkbox(check) => {
                let area = ll[n];
                widgets1.push(ToolWidget1::BasicCheckbox(area, check));
                widgets2.push(ToolWidget2::None);
            }
            ToolLayout::Choice(key_txt, choice) => {
                let key_len = key_txt.width() as u16;
                let (choice, choice_popup) = choice.into_widgets();
                let area = ll[n];
                widgets1.push(ToolWidget1::BasicChoice(
                    area,
                    Paired::new(PairedWidget::new(key_txt), choice)
                        .spacing(0)
                        .split(PairSplit::Fix1(key_len)),
                ));
                widgets2.push(ToolWidget2::BasicChoice(choice_popup));
            }
            ToolLayout::Text(text) => {
                let area = ll[n];
                widgets1.push(ToolWidget1::Text(area, text));
                widgets2.push(ToolWidget2::None);
            }
        }
    }

    (widgets1, widgets2)
}

impl<'a> StatefulWidget for ToolbarWidget<'a> {
    type State = ToolbarState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        state.area = area;
        state.inner = self.block.inner_if_some(area);

        if self.block.is_some() {
            self.block.render(area, buf);
        } else {
            buf.set_style(area, self.style);
        }

        for (n, w) in self.tools.into_iter().enumerate() {
            match w {
                ToolWidget1::BasicButton(area, widget) => {
                    let ToolState::BasicButton(state, _) = &mut state.tools[n] else {
                        panic!("state doesn't match tool-widget");
                    };
                    widget.render(area, buf, state);
                }
                ToolWidget1::BasicCheckbox(area, widget) => {
                    let ToolState::BasicCheckbox(state, _) = &mut state.tools[n] else {
                        panic!("state doesn't match tool-widget");
                    };
                    widget.render(area, buf, state);
                }
                ToolWidget1::BasicChoice(area, widget) => {
                    let ToolState::BasicChoice(state, _) = &mut state.tools[n] else {
                        panic!("state doesn't match tool-widget");
                    };
                    widget.render(area, buf, &mut PairedState::new(&mut (), state));
                }
                ToolWidget1::Text(area, widget) => {
                    widget.render(area, buf);
                }
            }
        }
    }
}

impl<'a> StatefulWidget for ToolbarPopup<'a> {
    type State = ToolbarState;

    fn render(self, _area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        for (n, w) in self.tools.into_iter().enumerate() {
            match w {
                ToolWidget2::BasicChoice(w) => {
                    let ToolState::BasicChoice(state, _) = &mut state.tools[n] else {
                        panic!("state doesn't match tool-widget");
                    };
                    w.render(Rect::default(), buf, state);
                }
                ToolWidget2::None => {}
            }
        }
    }
}

impl Default for ToolbarState {
    fn default() -> Self {
        Self {
            area: Default::default(),
            inner: Default::default(),
            tools: Default::default(),
            focus_before: Default::default(),
            container: Default::default(),
            non_exhaustive: NonExhaustive,
        }
    }
}

impl HasFocus for ToolbarState {
    fn build(&self, builder: &mut FocusBuilder) {
        let f = builder.start(self);
        for w in &self.tools {
            match w {
                ToolState::BasicButton(w, _) => {
                    builder.widget_navigate(w, Navigation::None);
                }
                ToolState::BasicCheckbox(w, _) => {
                    builder.widget_navigate(w, Navigation::None);
                }
                ToolState::BasicChoice(w, _) => {
                    builder.widget_navigate(w, Navigation::Leave);
                }
                ToolState::None => {}
                ToolState::Text => {}
            }
        }
        builder.end(f);
    }

    fn focus(&self) -> FocusFlag {
        self.container.clone()
    }

    fn area(&self) -> Rect {
        self.area
    }
}

impl RelocatableState for ToolbarState {
    fn relocate(&mut self, shift: (i16, i16), clip: Rect) {
        self.area.relocate(shift, clip);
        self.inner.relocate(shift, clip);
        for w in &mut self.tools {
            match w {
                ToolState::BasicButton(w, _) => {
                    w.relocate(shift, clip);
                }
                ToolState::BasicCheckbox(w, _) => {
                    w.relocate(shift, clip);
                }
                ToolState::BasicChoice(w, _) => {
                    w.relocate_popup(shift, clip);
                }
                ToolState::None => {}
                ToolState::Text => {}
            }
        }
    }

    fn relocate_popup(&mut self, shift: (i16, i16), clip: Rect) {
        for w in &mut self.tools {
            match w {
                ToolState::BasicButton(w, _) => {
                    w.relocate_popup(shift, clip);
                }
                ToolState::BasicCheckbox(w, _) => {
                    w.relocate_popup(shift, clip);
                }
                ToolState::BasicChoice(w, _) => {
                    w.relocate_popup(shift, clip);
                }
                ToolState::None => {}
                ToolState::Text => {}
            }
        }
    }
}

impl ToolbarState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn named(name: &str) -> Self {
        let z = Self::default();
        z.container.set_name(name);
        z
    }
}

impl ToolState {
    pub fn hotkey(&self) -> Option<KeyEvent> {
        match self {
            ToolState::BasicButton(_, hk) => hk.clone(),
            ToolState::BasicCheckbox(_, hk) => hk.clone(),
            ToolState::BasicChoice(_, hk) => hk.clone(),
            ToolState::None => None,
            ToolState::Text => None,
        }
    }
}

/// Result type for event-handling.
///
/// __Note__
///
/// The index given with Pressed, Checked and Selected
/// is counted separate for each tool. In order of addition.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub enum ToolbarOutcome {
    /// The given event was not handled at all.
    #[default]
    Continue,
    /// The event was handled, no repaint necessary.
    Unchanged,
    /// The event was handled, repaint necessary.
    Changed,
    /// Button N has been activated.
    Pressed(usize),
    /// Checkbox N has been checked/unchecked.
    Checked(usize, bool),
    /// Choice N has changed selection.
    /// (N, Selection)
    Selected(usize, usize),
}

impl ConsumedEvent for ToolbarOutcome {
    fn is_consumed(&self) -> bool {
        !matches!(self, ToolbarOutcome::Continue)
    }
}

impl From<Outcome> for ToolbarOutcome {
    fn from(value: Outcome) -> Self {
        match value {
            Outcome::Continue => ToolbarOutcome::Continue,
            Outcome::Unchanged => ToolbarOutcome::Unchanged,
            Outcome::Changed => ToolbarOutcome::Changed,
        }
    }
}

impl From<ToolbarOutcome> for Outcome {
    fn from(value: ToolbarOutcome) -> Self {
        match value {
            ToolbarOutcome::Continue => Outcome::Continue,
            ToolbarOutcome::Unchanged => Outcome::Unchanged,
            ToolbarOutcome::Changed => Outcome::Changed,
            ToolbarOutcome::Pressed(_) => Outcome::Changed,
            ToolbarOutcome::Selected(_, _) => Outcome::Changed,
            ToolbarOutcome::Checked(_, _) => Outcome::Changed,
        }
    }
}

impl HandleEvent<Event, Regular, ToolbarOutcome> for ToolbarState {
    fn handle(&mut self, event: &Event, _: Regular) -> ToolbarOutcome {
        if let Event::Key(event) = event {
            let mut n_button = 0;
            let mut n_checkbox = 0;
            for tool in self.tools.iter_mut() {
                match tool {
                    ToolState::None => {}
                    ToolState::BasicButton(w, hk) => event_flow!(
                        return {
                            let r = if let Some(hotkey) = hk {
                                if event.code == hotkey.code && event.modifiers == hotkey.modifiers
                                {
                                    match w.pressed(event.kind == KeyEventKind::Press) {
                                        ButtonOutcome::Pressed => ToolbarOutcome::Pressed(n_button),
                                        r => ToolbarOutcome::from(Outcome::from(r)),
                                    }
                                } else {
                                    ToolbarOutcome::Continue
                                }
                            } else {
                                ToolbarOutcome::Continue
                            };

                            n_button += 1;

                            r
                        }
                    ),
                    ToolState::BasicCheckbox(w, hk) => event_flow!(
                        return {
                            let r = if let Some(hotkey) = hk {
                                if event.code == hotkey.code && event.modifiers == hotkey.modifiers
                                {
                                    if event.kind == KeyEventKind::Press {
                                        w.flip_checked();
                                        ToolbarOutcome::Checked(n_checkbox, w.value())
                                    } else {
                                        ToolbarOutcome::Unchanged
                                    }
                                } else {
                                    ToolbarOutcome::Continue
                                }
                            } else {
                                ToolbarOutcome::Continue
                            };
                            n_checkbox += 1;
                            r
                        }
                    ),
                    ToolState::BasicChoice(w, hk) => event_flow!(
                        return {
                            if let Some(hotkey) = hk {
                                if event.code == hotkey.code && event.modifiers == hotkey.modifiers
                                {
                                    if event.kind == KeyEventKind::Press {
                                        if let Some(focus) = self.container.part_of() {
                                            focus.flip_focus(w, &mut self.focus_before);
                                        } else {
                                            self.container.set(true);
                                            w.focus.set(true);
                                        }
                                        ToolbarOutcome::Changed
                                    } else {
                                        ToolbarOutcome::Unchanged
                                    }
                                } else {
                                    ToolbarOutcome::Continue
                                }
                            } else {
                                ToolbarOutcome::Continue
                            }
                        }
                    ),
                    ToolState::Text => {}
                }
            }
        }

        let mut n_button = 0;
        let mut n_checkbox = 0;
        let mut n_choice = 0;
        for w in self.tools.iter_mut() {
            match w {
                ToolState::None => {}
                ToolState::BasicButton(w, _) => event_flow!(
                    return {
                        let r = match w.handle(event, Regular) {
                            ButtonOutcome::Pressed => ToolbarOutcome::Pressed(n_button),
                            r => ToolbarOutcome::from(Outcome::from(r)),
                        };
                        n_button += 1;
                        r
                    }
                ),
                ToolState::BasicCheckbox(w, _) => event_flow!(
                    return {
                        let r = match w.handle(event, Regular) {
                            CheckOutcome::Value => ToolbarOutcome::Checked(n_checkbox, w.value()),
                            r => ToolbarOutcome::from(Outcome::from(r)),
                        };
                        n_checkbox += 1;
                        r
                    }
                ),
                ToolState::BasicChoice(w, _) => event_flow!(
                    return {
                        let r = match w.handle(event, Regular) {
                            ChoiceOutcome::Value | ChoiceOutcome::Changed => {
                                if !w.is_popup_active() {
                                    if let Some(focus) = self.container.part_of() {
                                        if let Some(focus_before) = self.focus_before.as_ref() {
                                            focus.focus(focus_before);
                                        } else {
                                            focus.next();
                                        }
                                    } else {
                                        self.container.set(false);
                                        w.focus.set(false);
                                    }
                                    ToolbarOutcome::Selected(n_choice, w.value())
                                } else {
                                    ToolbarOutcome::Changed
                                }
                            }
                            r => ToolbarOutcome::from(Outcome::from(r)),
                        };
                        n_choice += 1;
                        r
                    }
                ),
                ToolState::Text => {}
            }
        }

        ToolbarOutcome::Continue
    }
}

impl HandleEvent<Event, MouseOnly, ToolbarOutcome> for ToolbarState {
    fn handle(&mut self, event: &Event, _: MouseOnly) -> ToolbarOutcome {
        let mut n_button = 0;
        let mut n_checkbox = 0;
        let mut n_choice = 0;
        for w in self.tools.iter_mut() {
            match w {
                ToolState::None => {}
                ToolState::BasicButton(w, _) => event_flow!(
                    return {
                        let r = match w.handle(event, MouseOnly) {
                            ButtonOutcome::Pressed => ToolbarOutcome::Pressed(n_button),
                            r => ToolbarOutcome::from(Outcome::from(r)),
                        };
                        n_button += 1;
                        r
                    }
                ),
                ToolState::BasicCheckbox(w, _) => event_flow!(
                    return {
                        let r = match w.handle(event, MouseOnly) {
                            CheckOutcome::Value => ToolbarOutcome::Checked(n_checkbox, w.value()),
                            r => ToolbarOutcome::from(Outcome::from(r)),
                        };
                        n_checkbox += 1;
                        r
                    }
                ),
                ToolState::BasicChoice(w, _) => event_flow!(
                    return {
                        let r = match w.handle(event, MouseOnly) {
                            ChoiceOutcome::Value | ChoiceOutcome::Changed => {
                                if !w.is_popup_active() {
                                    if let Some(focus) = self.container.part_of() {
                                        if let Some(focus_before) = self.focus_before.as_ref() {
                                            focus.focus(focus_before);
                                        } else {
                                            focus.next();
                                        }
                                    } else {
                                        self.container.set(false);
                                        w.focus.set(false);
                                    }
                                    ToolbarOutcome::Selected(n_choice, w.value())
                                } else {
                                    ToolbarOutcome::Changed
                                }
                            }
                            r => ToolbarOutcome::from(Outcome::from(r)),
                        };
                        n_choice += 1;
                        r
                    }
                ),
                ToolState::Text => {}
            }
        }

        ToolbarOutcome::Continue
    }
}

/// Handle all events.
///
/// Key events are only processed if focus is true, but with this one
/// you have to set the focus for the correct *tool* state.
/// Just hotkeys will work regardless of focus.
///
/// Mouse events are processed if they are in range.
pub fn handle_events(state: &mut ToolbarState, event: &Event) -> ToolbarOutcome {
    HandleEvent::handle(state, event, Regular)
}

/// Handle only mouse-events.
pub fn handle_mouse_events(state: &mut ToolbarState, event: &Event) -> ToolbarOutcome {
    HandleEvent::handle(state, event, MouseOnly)
}
