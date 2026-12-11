//!
//! Date-input widget using [chrono](https://docs.rs/chrono/latest/chrono/)
//!

use crate::_private::NonExhaustive;
use crate::event::{ReadOnly, TextOutcome};
use crate::text_input_mask::mask_token::{EditDirection, Mask, MaskToken};
use crate::text_input_mask::{MaskedInput, MaskedInputState};
use crate::{
    TextFocusGained, TextFocusLost, TextStyle, TextTab, derive_text_widget,
    derive_text_widget_state, upos_type,
};
use chrono::format::{Fixed, Item, Numeric, Pad, Parsed, StrftimeItems};
use chrono::{NaiveDate, format};
use rat_event::{HandleEvent, MouseOnly, Regular};
use ratatui_core::buffer::Buffer;
use ratatui_core::layout::Rect;
use ratatui_core::style::Style;
use ratatui_core::widgets::StatefulWidget;
use ratatui_crossterm::crossterm::event::Event;
use std::fmt;
use unicode_segmentation::UnicodeSegmentation;

/// Widget for dates.
///
/// # Stateful
/// This widget implements [`StatefulWidget`], you can use it with
/// [`DateInputState`] to handle common actions.
#[derive(Debug, Default, Clone)]
pub struct DateInput<'a> {
    widget: MaskedInput<'a>,
}

/// State & event-handling.
/// Use [DateInputState::with_pattern] to set the date pattern.
#[derive(Debug, Clone)]
pub struct DateInputState {
    /// Area of the widget
    /// __read only__ renewed with each render.
    pub area: Rect,
    /// Area inside the block.
    /// __read only__ renewed with each render.
    pub inner: Rect,

    /// Uses MaskedInputState for the actual functionality.
    pub widget: MaskedInputState,

    /// The chrono format pattern.
    pattern: String,
    /// Each part of the format pattern is formatted separately and set as section text.
    pattern_vec: Vec<(u16, &'static str, upos_type)>,
    /// Locale
    locale: chrono::Locale,

    pub non_exhaustive: NonExhaustive,
}

derive_text_widget!(DateInput<'a>);

impl<'a> DateInput<'a> {
    pub fn new() -> Self {
        Self::default()
    }

    /// Show the compact form, if the focus is not with this widget.
    #[inline]
    pub fn compact(mut self, compact: bool) -> Self {
        self.widget = self.widget.compact(compact);
        self
    }

    /// Preferred width.
    pub fn width(&self, state: &DateInputState) -> u16 {
        state.widget.mask.len() as u16 + 1
    }

    /// Preferred width.
    pub fn height(&self) -> u16 {
        1
    }
}

impl<'a> StatefulWidget for &DateInput<'a> {
    type State = DateInputState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        (&self.widget).render(area, buf, &mut state.widget);

        state.area = state.widget.area;
        state.inner = state.widget.inner;
    }
}

impl StatefulWidget for DateInput<'_> {
    type State = DateInputState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        self.widget.render(area, buf, &mut state.widget);

        state.area = state.widget.area;
        state.inner = state.widget.inner;
    }
}

derive_text_widget_state!(DateInputState);

impl Default for DateInputState {
    fn default() -> Self {
        Self {
            area: Default::default(),
            inner: Default::default(),
            widget: Default::default(),
            pattern: Default::default(),
            pattern_vec: Default::default(),
            locale: Default::default(),
            non_exhaustive: NonExhaustive,
        }
    }
}

impl DateInputState {
    /// New state.
    pub fn new() -> Self {
        Self::default()
    }

    pub fn named(name: &str) -> Self {
        let mut z = Self::default();
        z.widget.focus = z.widget.focus.with_name(name);
        z
    }

    /// New state with a chrono date pattern.
    pub fn with_pattern<S: AsRef<str>>(mut self, pattern: S) -> Result<Self, fmt::Error> {
        self.set_format(pattern)?;
        Ok(self)
    }

    /// New state with a localized chrono date pattern.
    #[inline]
    pub fn with_loc_pattern<S: AsRef<str>>(
        mut self,
        pattern: S,
        locale: chrono::Locale,
    ) -> Result<Self, fmt::Error> {
        self.set_format_loc(pattern, locale)?;
        Ok(self)
    }

    /// chrono format string.
    #[inline]
    pub fn format(&self) -> &str {
        self.pattern.as_str()
    }

    /// chrono locale.
    #[inline]
    pub fn locale(&self) -> chrono::Locale {
        self.locale
    }

    /// chrono format string.
    ///
    /// A limited subset is accepted:
    /// * %Y, %C, %y, %m, %d, %e, %b, %B, %a, %A
    /// * %F - ISO8601 date
    /// * %D - m/d/y
    /// * %x - localized format
    /// * any filler characters are fine.
    ///
    /// Uses the POSIX locale.
    #[inline]
    pub fn set_format<S: AsRef<str>>(&mut self, pattern: S) -> Result<(), fmt::Error> {
        self.set_format_loc(pattern, chrono::Locale::default())
    }

    /// chrono format string.
    ///
    /// A limited subset is accepted:
    /// * %Y, %C, %y, %m, %d, %e, %b, %B, %a, %A
    /// * %F - ISO8601 date
    /// * %D - m/d/y
    /// * %x - localized format
    /// * any filler characters are fine.
    #[inline]
    pub fn set_format_loc<S: AsRef<str>>(
        &mut self,
        pattern: S,
        locale: chrono::Locale,
    ) -> Result<(), fmt::Error> {
        let mut mask = Vec::new();
        let mut pattern_vec = Vec::new();

        let items = StrftimeItems::new_with_locale(pattern.as_ref(), locale)
            .parse()
            .map_err(|_| fmt::Error)?;

        let mut sec_id = 0u16;
        let mut sub_id = 0u16;
        for t in &items {
            match t {
                Item::Literal(s) => {
                    for c in s.graphemes(true) {
                        mask.push(MaskToken::new(
                            sec_id,
                            sub_id,
                            Mask::Separator(Box::from(c)),
                        ));
                    }
                    sec_id += 1;
                    sub_id += 1;
                }
                Item::OwnedLiteral(s) => {
                    for c in s.graphemes(true) {
                        mask.push(MaskToken::new(
                            sec_id,
                            sub_id,
                            Mask::Separator(Box::from(c)),
                        ));
                    }
                    sec_id += 1;
                    sub_id += 1;
                }
                Item::Space(s) => {
                    for c in s.graphemes(true) {
                        mask.push(MaskToken::new(
                            sec_id,
                            sub_id,
                            Mask::Separator(Box::from(c)),
                        ));
                    }
                    sec_id += 1;
                    sub_id += 1;
                }
                Item::OwnedSpace(s) => {
                    for c in s.graphemes(true) {
                        mask.push(MaskToken::new(
                            sec_id,
                            sub_id,
                            Mask::Separator(Box::from(c)),
                        ));
                    }
                    sec_id += 1;
                    sub_id += 1;
                }
                Item::Numeric(Numeric::Year, Pad::None | Pad::Space) => {
                    for _ in 0..4 {
                        mask.push(MaskToken::new(
                            sec_id,
                            sub_id,
                            Mask::Digit(EditDirection::Rtol),
                        ));
                    }
                    pattern_vec.push((sec_id, "%_Y", 4));
                    sec_id += 1;
                    sub_id += 1;
                }
                Item::Numeric(Numeric::Year, Pad::Zero) => {
                    for _ in 0..4 {
                        mask.push(MaskToken::new(
                            sec_id,
                            sub_id,
                            Mask::Digit0(EditDirection::Rtol),
                        ));
                    }
                    pattern_vec.push((sec_id, "%Y", 4));
                    sec_id += 1;
                    sub_id += 1;
                }
                Item::Numeric(Numeric::YearDiv100, Pad::None | Pad::Space) => {
                    for _ in 0..2 {
                        mask.push(MaskToken::new(
                            sec_id,
                            sub_id,
                            Mask::Digit(EditDirection::Rtol),
                        ));
                    }
                    pattern_vec.push((sec_id, "%_C", 2));
                    sec_id += 1;
                    sub_id += 1;
                }
                Item::Numeric(Numeric::YearDiv100, Pad::Zero) => {
                    for _ in 0..2 {
                        mask.push(MaskToken::new(
                            sec_id,
                            sub_id,
                            Mask::Digit0(EditDirection::Rtol),
                        ));
                    }
                    pattern_vec.push((sec_id, "%C", 2));
                    sec_id += 1;
                    sub_id += 1;
                }
                Item::Numeric(Numeric::YearMod100, Pad::None | Pad::Space) => {
                    for _ in 0..2 {
                        mask.push(MaskToken::new(
                            sec_id,
                            sub_id,
                            Mask::Digit(EditDirection::Rtol),
                        ));
                    }
                    pattern_vec.push((sec_id, "%_y", 2));
                    sec_id += 1;
                    sub_id += 1;
                }
                Item::Numeric(Numeric::YearMod100, Pad::Zero) => {
                    for _ in 0..2 {
                        mask.push(MaskToken::new(
                            sec_id,
                            sub_id,
                            Mask::Digit0(EditDirection::Rtol),
                        ));
                    }
                    pattern_vec.push((sec_id, "%y", 2));
                    sec_id += 1;
                    sub_id += 1;
                }
                Item::Numeric(Numeric::Month, Pad::None | Pad::Space) => {
                    for _ in 0..2 {
                        mask.push(MaskToken::new(
                            sec_id,
                            sub_id,
                            Mask::Digit(EditDirection::Rtol),
                        ));
                    }
                    pattern_vec.push((sec_id, "%_m", 2));
                    sec_id += 1;
                    sub_id += 1;
                }
                Item::Numeric(Numeric::Month, Pad::Zero) => {
                    for _ in 0..2 {
                        mask.push(MaskToken::new(
                            sec_id,
                            sub_id,
                            Mask::Digit0(EditDirection::Rtol),
                        ));
                    }
                    pattern_vec.push((sec_id, "%m", 2));
                    sec_id += 1;
                    sub_id += 1;
                }
                Item::Fixed(Fixed::LongMonthName) => {
                    // 9 is enough. a bit of querying says so.
                    for _ in 0..9 {
                        mask.push(MaskToken::new(sec_id, sub_id, Mask::AnyChar));
                    }
                    pattern_vec.push((sec_id, "%B", 9));
                    sec_id += 1;
                    sub_id += 1;
                }
                Item::Fixed(Fixed::ShortMonthName) => {
                    for _ in 0..3 {
                        mask.push(MaskToken::new(sec_id, sub_id, Mask::AnyChar));
                    }
                    pattern_vec.push((sec_id, "%b", 3));
                    sec_id += 1;
                    sub_id += 1;
                }
                Item::Numeric(Numeric::Day, Pad::None | Pad::Space) => {
                    for _ in 0..2 {
                        mask.push(MaskToken::new(
                            sec_id,
                            sub_id,
                            Mask::Digit(EditDirection::Rtol),
                        ));
                    }
                    pattern_vec.push((sec_id, "%_d", 2));
                    sec_id += 1;
                    sub_id += 1;
                }
                Item::Numeric(Numeric::Day, Pad::Zero) => {
                    for _ in 0..2 {
                        mask.push(MaskToken::new(
                            sec_id,
                            sub_id,
                            Mask::Digit0(EditDirection::Rtol),
                        ));
                    }
                    pattern_vec.push((sec_id, "%d", 2));
                    sec_id += 1;
                    sub_id += 1;
                }
                Item::Fixed(Fixed::LongWeekdayName) => {
                    // 13 is enough. a bit of querying says so.
                    for _ in 0..13 {
                        mask.push(MaskToken::new(sec_id, sub_id, Mask::AnyChar));
                    }
                    pattern_vec.push((sec_id, "%A", 13));
                    sec_id += 1;
                    sub_id += 1;
                }
                Item::Fixed(Fixed::ShortWeekdayName) => {
                    for _ in 0..3 {
                        mask.push(MaskToken::new(sec_id, sub_id, Mask::AnyChar));
                    }
                    pattern_vec.push((sec_id, "%a", 3));
                    sec_id += 1;
                    sub_id += 1;
                }
                _ => return Err(fmt::Error),
            }
        }

        self.locale = locale;
        self.pattern = pattern.as_ref().to_string();
        self.pattern_vec = pattern_vec;
        self.widget.set_mask_vec(MaskToken::build_mask(mask));

        Ok(())
    }
}

impl DateInputState {
    /// Reset to empty.
    #[inline]
    pub fn clear(&mut self) {
        self.widget.clear();
    }

    /// Set the date value.
    #[inline]
    pub fn try_set_value(&mut self, date: NaiveDate) -> Result<(), fmt::Error> {
        self.widget.clear();
        for (sec_id, pat, max_len) in &self.pattern_vec {
            let v = date.format_localized(*pat, self.locale).to_string();
            if v.graphemes(true).count() > *max_len as usize {
                return Err(fmt::Error);
            }
            self.widget.set_section_text(*sec_id, v);
        }
        Ok(())
    }

    /// Set the date value.
    ///
    /// __Panic__
    ///
    /// Will panic if parts of the date exceed the max length for its field.
    #[inline]
    pub fn set_value(&mut self, date: NaiveDate) {
        self.widget.clear();
        for (sec_id, pat, max_len) in &self.pattern_vec {
            let v = date.format_localized(*pat, self.locale).to_string();
            if v.graphemes(true).count() > *max_len as usize {
                panic!("invalid_date {:?}", date);
            }
            self.widget.set_section_text(*sec_id, v);
        }
    }

    /// Parses the text according to the given pattern.
    #[inline]
    pub fn value(&self) -> Result<NaiveDate, chrono::ParseError> {
        let mut parsed = Parsed::new();
        let items = StrftimeItems::new_with_locale(self.pattern.as_str(), self.locale);
        format::parse(&mut parsed, self.widget.text(), items)?;
        parsed.to_naive_date()
    }
}

impl HandleEvent<Event, Regular, TextOutcome> for DateInputState {
    fn handle(&mut self, event: &Event, _keymap: Regular) -> TextOutcome {
        self.widget.handle(event, Regular)
    }
}

impl HandleEvent<Event, ReadOnly, TextOutcome> for DateInputState {
    fn handle(&mut self, event: &Event, _keymap: ReadOnly) -> TextOutcome {
        self.widget.handle(event, ReadOnly)
    }
}

impl HandleEvent<Event, MouseOnly, TextOutcome> for DateInputState {
    fn handle(&mut self, event: &Event, _keymap: MouseOnly) -> TextOutcome {
        self.widget.handle(event, MouseOnly)
    }
}

/// Handle all events.
/// Text events are only processed if focus is true.
/// Mouse events are processed if they are in range.
pub fn handle_events(state: &mut DateInputState, focus: bool, event: &Event) -> TextOutcome {
    state.widget.focus.set(focus);
    HandleEvent::handle(state, event, Regular)
}

/// Handle only navigation events.
/// Text events are only processed if focus is true.
/// Mouse events are processed if they are in range.
pub fn handle_readonly_events(
    state: &mut DateInputState,
    focus: bool,
    event: &Event,
) -> TextOutcome {
    state.widget.focus.set(focus);
    state.handle(event, ReadOnly)
}

/// Handle only mouse-events.
pub fn handle_mouse_events(state: &mut DateInputState, event: &Event) -> TextOutcome {
    HandleEvent::handle(state, event, MouseOnly)
}
