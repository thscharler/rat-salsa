use crate::_private::NonExhaustive;
use crate::CalendarSelection;
use crate::event::CalOutcome;
use crate::selection::{NoSelection, RangeSelection, SingleSelection};
use crate::style::CalendarStyle;
use crate::util::{block_size, revert_style};
use chrono::{Datelike, Days, Local, Months, NaiveDate, Weekday};
use rat_cursor::HasScreenCursor;
use rat_event::util::MouseFlagsN;
use rat_focus::{FocusBuilder, FocusFlag, HasFocus};
use rat_reloc::RelocatableState;
use ratatui_core::buffer::Buffer;
use ratatui_core::layout::{Alignment, Rect};
use ratatui_core::style::{Style, Styled};
use ratatui_core::text::{Line, Span};
use ratatui_core::widgets::{StatefulWidget, Widget};
use ratatui_widgets::block::Block;
use std::cell::RefCell;
use std::collections::HashMap;
use std::marker::PhantomData;
use std::rc::Rc;

/// Month widget.
///
/// Renders one month of a calendar.
///
/// There is movement and selection support within the month,
/// but no scrolling. Use a Calendar for full calendar features.
///
/// ```rust ignore
/// Month::new()
///     .locale(Locale::de_AT_euro)
///     .styles(THEME.month_style())
///     .title_align(Alignment::Left)
///     .day_styles(&date_styles)
///     .show_weekdays()
///     .block(Block::bordered().borders(Borders::TOP))
///     .render(l2[2], frame.buffer_mut(), &mut state.month1);
/// ```
///
/// ```rust ignore
/// match state.month1.handle(event, Regular) {
///     CalOutcome::Selected => {
///         // doit
///         Outcome::Changed
///     }
///     r => r.into()
/// }
/// ```
///
#[derive(Debug, Clone)]
pub struct Month<'a, Selection> {
    /// Start date of the month.
    start_date: Option<NaiveDate>,

    /// Base style.
    style: Style,
    /// Block
    block: Option<Block<'a>>,
    /// Title style.
    title_style: Option<Style>,
    /// Title align.
    title_align: Alignment,
    /// Week number style.
    weeknum_style: Option<Style>,
    /// Week day style.
    weekday_style: Option<Style>,
    /// Default day style.
    day_style: Option<Style>,
    /// Styling for a single date.
    day_styles: Option<&'a HashMap<NaiveDate, Style>>,
    /// Selection
    select_style: Option<Style>,
    /// Focus
    focus_style: Option<Style>,

    /// Show year in title.
    hide_year: bool,
    /// Show month name
    hide_month: bool,
    /// Show week days above
    hide_weekdays: bool,
    /// Show week numbers left
    hide_week_numbers: bool,

    /// Locale
    loc: chrono::Locale,

    phantom: PhantomData<Selection>,
}

/// State & event-handling.
#[derive(Debug)]
pub struct MonthState<Selection = SingleSelection> {
    /// Total area.
    /// __readonly__. renewed for each render.
    pub area: Rect,
    /// Area inside the border.
    /// __readonly__. renewed for each render.
    pub inner: Rect,
    /// Area of the main calendar.
    /// __readonly__. renewed for each render.
    pub area_cal: Rect,
    /// Area for the days of the month.
    /// __readonly__. renewed for each render.
    pub area_days: [Rect; 31],
    /// Area for all the week numbers.
    /// __readonly__. renewed for each render.
    pub area_weeknum: Rect,
    /// Area for the week numbers.
    /// __readonly__. renewed for each render.
    pub area_weeks: [Rect; 6],

    /// Startdate
    start_date: NaiveDate,

    /// Selection model.
    /// The selection model can be shared with other Month widgets.
    pub selection: Rc<RefCell<Selection>>,

    /// Set to the container-focus if part of a container.
    /// __read+write__
    pub container: Option<FocusFlag>,

    /// Focus
    /// __read+write__
    pub focus: FocusFlag,
    /// Mouse flags
    /// __read+write__
    pub mouse: MouseFlagsN,

    pub non_exhaustive: NonExhaustive,
}

impl<Selection> Default for Month<'_, Selection> {
    fn default() -> Self {
        Self {
            start_date: None,
            style: Default::default(),
            title_style: Default::default(),
            title_align: Default::default(),
            weeknum_style: Default::default(),
            weekday_style: Default::default(),
            day_style: Default::default(),
            day_styles: Default::default(),
            select_style: Default::default(),
            focus_style: Default::default(),
            hide_year: Default::default(),
            hide_month: Default::default(),
            hide_weekdays: Default::default(),
            hide_week_numbers: Default::default(),
            block: Default::default(),
            loc: Default::default(),
            phantom: PhantomData,
        }
    }
}

impl<'a, Selection> Month<'a, Selection> {
    /// New calendar.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the starting date. This can be any date of the month.
    /// If no date is set, the start_date of the state is used.
    ///
    /// __Note__
    ///
    /// This is only useful if you just want to render a calendar
    /// without any interaction.
    #[inline]
    pub fn date(mut self, date: NaiveDate) -> Self {
        self.start_date = Some(date.with_day(1).expect("date"));
        self
    }

    /// Locale for month-names, day-names.
    #[inline]
    pub fn locale(mut self, loc: chrono::Locale) -> Self {
        self.loc = loc;
        self
    }

    /// Show year title
    #[inline]
    pub fn hide_year(mut self) -> Self {
        self.hide_year = true;
        self
    }

    /// Show year in title.
    #[inline]
    pub fn show_year(mut self) -> Self {
        self.hide_year = false;
        self
    }

    /// Show month title
    #[inline]
    pub fn hide_month(mut self) -> Self {
        self.hide_month = true;
        self
    }

    #[inline]
    #[deprecated(since = "2.3.0", note = "typo, use show_month()")]
    pub fn show_show_month(mut self) -> Self {
        self.hide_month = false;
        self
    }

    /// Show month in title.
    #[inline]
    pub fn show_month(mut self) -> Self {
        self.hide_month = false;
        self
    }

    /// Set the title style.
    #[inline]
    pub fn title_style(mut self, s: impl Into<Style>) -> Self {
        self.title_style = Some(s.into());
        self
    }

    /// Set the title alignment.
    #[inline]
    pub fn title_align(mut self, a: Alignment) -> Self {
        self.title_align = a;
        self
    }

    /// Show weekday titles
    #[inline]
    pub fn hide_weekdays(mut self) -> Self {
        self.hide_weekdays = true;
        self
    }

    /// Show weekday titles
    #[inline]
    pub fn show_weekdays(mut self) -> Self {
        self.hide_weekdays = false;
        self
    }

    /// Show week numbers.
    /// Default is show.
    #[inline]
    pub fn show_week_numbers(mut self) -> Self {
        self.hide_week_numbers = false;
        self
    }

    /// Hide week numbers.
    /// Default is show.
    #[inline]
    pub fn hide_week_numbers(mut self) -> Self {
        self.hide_week_numbers = true;
        self
    }

    /// Set the composite style.
    #[inline]
    pub fn styles(mut self, styles: CalendarStyle) -> Self {
        self.style = styles.style;
        if let Some(border_style) = styles.border_style {
            self.block = self.block.map(|v| v.border_style(border_style));
        }
        if let Some(title_style) = styles.title_style {
            self.block = self.block.map(|v| v.title_style(title_style));
        }
        self.block = self.block.map(|v| v.style(self.style));
        if styles.block.is_some() {
            self.block = styles.block;
        }
        if styles.title.is_some() {
            self.title_style = styles.title;
        }
        if styles.weeknum.is_some() {
            self.weeknum_style = styles.weeknum;
        }
        if styles.weekday.is_some() {
            self.weekday_style = styles.weekday;
        }
        if styles.day.is_some() {
            self.day_style = styles.day;
        }
        if styles.select.is_some() {
            self.select_style = styles.select;
        }
        if styles.focus.is_some() {
            self.focus_style = styles.focus;
        }

        self
    }

    /// Base style.
    #[inline]
    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self.block = self.block.map(|v| v.set_style(style));
        self
    }

    /// Style for the selection
    #[inline]
    pub fn select_style(mut self, style: Style) -> Self {
        self.select_style = Some(style);
        self
    }

    /// Style for the focus.
    #[inline]
    pub fn focus_style(mut self, style: Style) -> Self {
        self.focus_style = Some(style);
        self
    }

    /// Sets the default day-style.
    #[inline]
    pub fn day_style(mut self, s: impl Into<Style>) -> Self {
        self.day_style = Some(s.into());
        self
    }

    /// Set a map date->Style for highlighting some dates.
    #[inline]
    pub fn day_styles(mut self, styles: &'a HashMap<NaiveDate, Style>) -> Self {
        self.day_styles = Some(styles);
        self
    }

    /// Set the week number style.
    #[inline]
    pub fn week_style(mut self, s: impl Into<Style>) -> Self {
        self.weeknum_style = Some(s.into());
        self
    }

    /// Set the week day style.
    #[inline]
    pub fn weekday_style(mut self, s: impl Into<Style>) -> Self {
        self.weekday_style = Some(s.into());
        self
    }

    /// Block
    #[inline]
    pub fn block(mut self, b: Block<'a>) -> Self {
        self.block = Some(b);
        self.block = self.block.map(|v| v.style(self.style));
        self
    }

    /// Inherent width of the widget.
    #[inline]
    pub fn width(&self) -> u16 {
        if self.hide_week_numbers {
            6 * 3 + 2 + block_size(&self.block).width
        } else {
            7 * 3 + 2 + block_size(&self.block).width
        }
    }

    /// Inherent height for the widget, reserves enough
    /// space to be able to show any month.
    #[inline]
    pub fn height_all(&self) -> u16 {
        let mut block = if let Some(block) = self.block.clone() {
            block
        } else {
            Block::new()
        };
        if !self.hide_month || !self.hide_year {
            block = block.title("...");
        }

        let weeks_in_month = 6;
        let week_day_title = if self.hide_weekdays { 0 } else { 1 };
        let block_size = block_size(&Some(block)).height;

        weeks_in_month + week_day_title + block_size
    }

    /// Inherent height for the widget.
    /// This is not a fixed value, depends on the month.
    #[inline]
    pub fn height(&self, state: &MonthState<Selection>) -> u16 {
        let start_date = if let Some(start_date) = self.start_date {
            start_date
        } else {
            state.start_date
        };

        let mut block = if let Some(block) = self.block.clone() {
            block
        } else {
            Block::new()
        };
        if !self.hide_month || !self.hide_year {
            block = block.title("...");
        }

        let weeks_in_month = MonthState::<Selection>::count_weeks(start_date) as u16;
        let week_day_title = if self.hide_weekdays { 0 } else { 1 };
        let block_size = block_size(&Some(block)).height;

        weeks_in_month + week_day_title + block_size
    }
}

impl<'a, Selection> StatefulWidget for &Month<'a, Selection>
where
    Selection: CalendarSelection,
{
    type State = MonthState<Selection>;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        render_ref(self, area, buf, state);
    }
}

impl<Selection> StatefulWidget for Month<'_, Selection>
where
    Selection: CalendarSelection,
{
    type State = MonthState<Selection>;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        render_ref(&self, area, buf, state);
    }
}

fn render_ref<Selection: CalendarSelection>(
    widget: &Month<'_, Selection>,
    area: Rect,
    buf: &mut Buffer,
    state: &mut MonthState<Selection>,
) {
    state.area = area;
    if let Some(start_date) = widget.start_date {
        state.start_date = start_date;
    }

    let mut day = state.start_date;

    let focus_style = widget.focus_style.unwrap_or(revert_style(widget.style));
    let select_style = if let Some(select_style) = widget.select_style {
        if state.is_container_focused() || state.is_focused() {
            focus_style
        } else {
            select_style
        }
    } else {
        if state.is_container_focused() || state.is_focused() {
            focus_style
        } else {
            revert_style(widget.style)
        }
    };
    let day_style = widget.day_style.unwrap_or(widget.style);
    let week_style = widget.weeknum_style.unwrap_or(widget.style);
    let weekday_style = widget.weekday_style.unwrap_or(widget.style);

    let title_style = if let Some(title_style) = widget.title_style {
        title_style
    } else {
        widget.style
    };
    let title_style = if state.is_focused() {
        title_style.patch(focus_style)
    } else {
        title_style
    };

    let mut block = if let Some(block) = widget.block.clone() {
        block
    } else {
        Block::new().style(widget.style)
    };
    let title_format = if !widget.hide_month {
        if !widget.hide_year { "%B %Y" } else { "%B" }
    } else {
        ""
    };
    if !title_format.is_empty() {
        block = block
            .title(Line::from(
                day.format_localized(title_format, widget.loc).to_string(),
            ))
            .title_style(title_style)
            .title_alignment(widget.title_align)
    }
    state.inner = block.inner(area);
    block.render(area, buf);

    // calendar rendering

    let month = day.month();
    let mut w = 0;
    let mut x = state.inner.x;
    let mut y = state.inner.y;

    // week days
    if !widget.hide_weekdays {
        let mut week_0 = day.week(Weekday::Mon).first_day();

        x += 3;
        buf.set_style(Rect::new(x, y, 3 * 7, 1), weekday_style);
        for _ in 0..7 {
            let area = Rect::new(x, y, 2, 1).intersection(state.inner);

            let day_name = week_0.format_localized("%a", widget.loc).to_string();
            Span::from(format!("{:2} ", day_name)).render(area, buf);

            x += 3;
            week_0 = week_0 + Days::new(1);
        }
        x = state.inner.x;
        y += 1;
    }

    // reset areas
    state.area_days = [Rect::default(); 31];
    state.area_weeks = [Rect::default(); 6];
    state.area_cal = Rect::new(x + 3, y, 7 * 3, state.week_len() as u16);
    state.area_weeknum = Rect::new(x, y, 3, state.week_len() as u16);

    // first line may omit a few days
    if !widget.hide_week_numbers {
        state.area_weeks[w] = Rect::new(x, y, 2, 1).intersection(state.inner);
        Span::from(day.format_localized("%V", widget.loc).to_string())
            .style(week_style)
            .render(state.area_weeks[w], buf);
        x += 3;
    } else {
        state.area_weeks[w] = Rect::new(x, y, 0, 1).intersection(state.inner);
    }

    for wd in [
        Weekday::Mon,
        Weekday::Tue,
        Weekday::Wed,
        Weekday::Thu,
        Weekday::Fri,
        Weekday::Sat,
        Weekday::Sun,
    ] {
        if day.weekday() != wd {
            x += 3;
        } else {
            let day_style = calc_day_style(widget, state, day, day_style, select_style);
            state.area_days[day.day0() as usize] = Rect::new(x, y, 2, 1).intersection(state.inner);

            Span::from(day.format_localized("%e", widget.loc).to_string())
                .style(day_style)
                .render(state.area_days[day.day0() as usize], buf);

            if wd != Weekday::Sun && state.selection.is_selected(day + Days::new(1)) {
                let mut gap_area = state.area_days[day.day0() as usize];
                gap_area.x += 2;
                gap_area.width = 1;
                let gap_area = gap_area.intersection(state.inner);
                Span::from(" ").style(day_style).render(gap_area, buf);
            }

            x += 3;
            day = day + Days::new(1);
        }
    }

    w += 1;
    x = state.inner.x;
    y += 1;

    while month == day.month() {
        if !widget.hide_week_numbers {
            state.area_weeks[w] = Rect::new(x, y, 2, 1).intersection(state.inner);
            Span::from(day.format_localized("%V", widget.loc).to_string())
                .style(week_style)
                .render(state.area_weeks[w], buf);
            x += 3;
        } else {
            state.area_weeks[w] = Rect::new(x, y, 0, 1).intersection(state.inner);
        }

        for wd in [
            Weekday::Mon,
            Weekday::Tue,
            Weekday::Wed,
            Weekday::Thu,
            Weekday::Fri,
            Weekday::Sat,
            Weekday::Sun,
        ] {
            if day.month() == month {
                let day_style = calc_day_style(widget, state, day, day_style, select_style);

                state.area_days[day.day0() as usize] =
                    Rect::new(x, y, 2, 1).intersection(state.inner);

                Span::from(day.format_localized("%e", widget.loc).to_string())
                    .style(day_style)
                    .render(state.area_days[day.day0() as usize], buf);

                if wd != Weekday::Sun && state.selection.is_selected(day + Days::new(1)) {
                    let mut gap_area = state.area_days[day.day0() as usize];
                    gap_area.x += 2;
                    gap_area.width = 1;
                    let gap_area = gap_area.intersection(state.inner);
                    Span::from(" ").style(day_style).render(gap_area, buf);
                }

                x += 3;
                day = day + Days::new(1);
            } else {
                x += 3;
            }
        }

        w += 1;
        x = state.inner.x;
        y += 1;
    }
}

fn calc_day_style<Selection: CalendarSelection>(
    widget: &Month<'_, Selection>,
    state: &mut MonthState<Selection>,
    day: NaiveDate,
    day_style: Style,
    select_style: Style,
) -> Style {
    let day_style = if let Some(day_styles) = widget.day_styles {
        if let Some(day_style) = day_styles.get(&day) {
            *day_style
        } else {
            day_style
        }
    } else {
        day_style
    };

    if (state.is_container_focused() || state.is_focused())
        && state.selection.lead_selection() == Some(day)
    {
        day_style.patch(select_style.underlined())
    } else if state.selection.is_selected(day) {
        day_style.patch(select_style)
    } else {
        day_style
    }
}

impl<Selection> HasFocus for MonthState<Selection> {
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

impl<Selection> HasScreenCursor for MonthState<Selection> {
    fn screen_cursor(&self) -> Option<(u16, u16)> {
        None
    }
}

impl<Selection> RelocatableState for MonthState<Selection> {
    fn relocate(&mut self, shift: (i16, i16), clip: Rect) {
        self.area.relocate(shift, clip);
        self.inner.relocate(shift, clip);
        self.area_cal.relocate(shift, clip);
        self.area_weeknum.relocate(shift, clip);
        self.area_days.relocate(shift, clip);
        self.area_weeks.relocate(shift, clip);
    }
}

impl<Selection> Clone for MonthState<Selection>
where
    Selection: Clone,
{
    fn clone(&self) -> Self {
        Self {
            area: self.area,
            inner: self.inner,
            area_cal: self.area_cal.clone(),
            area_days: self.area_days.clone(),
            area_weeknum: self.area_weeknum.clone(),
            area_weeks: self.area_weeks.clone(),
            start_date: self.start_date,
            selection: self.selection.clone(),
            container: self.container.clone(),
            focus: self.focus.new_instance(),
            mouse: Default::default(),
            non_exhaustive: NonExhaustive,
        }
    }
}

impl<Selection> Default for MonthState<Selection>
where
    Selection: Default,
{
    #[allow(deprecated)]
    fn default() -> Self {
        Self {
            area: Default::default(),
            inner: Default::default(),
            area_cal: Default::default(),
            area_days: Default::default(),
            area_weeknum: Default::default(),
            area_weeks: Default::default(),
            start_date: Default::default(),
            selection: Default::default(),
            container: Default::default(),
            focus: Default::default(),
            mouse: Default::default(),
            non_exhaustive: NonExhaustive,
        }
    }
}

impl<Selection> MonthState<Selection> {
    pub fn new() -> Self
    where
        Selection: Default,
    {
        Self::default()
    }

    pub fn named(name: &str) -> Self
    where
        Selection: Default,
    {
        let mut z = Self::default();
        z.focus = z.focus.with_name(name);
        z
    }

    /// Sets the start-date of the calendar. You can set every date, it
    /// will always be changed to the first of the month.
    ///
    /// Setting this will be useless if the date is set with the Month widget.
    pub fn set_start_date(&mut self, date: NaiveDate) -> bool {
        let old_value = self.start_date;
        self.start_date = date.with_day(1).expect("date");
        old_value != self.start_date
    }

    /// Start date of this month. Will always be the first.
    pub fn start_date(&self) -> NaiveDate {
        self.start_date
    }

    /// End date of this month.
    pub fn end_date(&self) -> NaiveDate {
        self.start_date.with_day(1).expect("date") + Months::new(1) - Days::new(1)
    }

    fn in_range(&self, date: NaiveDate) -> bool {
        date >= self.start_date() && date <= self.end_date()
    }

    /// Nr of weeks in this month.
    pub fn week_len(&self) -> usize {
        Self::count_weeks(self.start_date)
    }

    /// Nr of weeks for the given month
    pub fn count_weeks(day: NaiveDate) -> usize {
        let mut day = day.with_day0(0).expect("date");
        let month = day.month();

        let mut weeks = 1;
        for weekday in [
            Weekday::Mon,
            Weekday::Tue,
            Weekday::Wed,
            Weekday::Thu,
            Weekday::Fri,
            Weekday::Sat,
            Weekday::Sun,
        ] {
            // run through first week
            if day.weekday() == weekday {
                day = day + Days::new(1);
            }
        }
        // count mondays
        while month == day.month() {
            weeks += 1;
            day = day + Days::new(7);
        }

        weeks
    }

    // is there a container for this month?
    fn is_container_focused(&self) -> bool {
        self.container
            .as_ref()
            .map(|v| v.is_focused())
            .unwrap_or(false)
    }

    /// Returns None.
    pub fn screen_cursor(&self) -> Option<(u16, u16)> {
        None
    }
}

impl<Selection> MonthState<Selection>
where
    Selection: CalendarSelection,
{
    /// Is the date selected?
    pub fn is_selected(&self, date: NaiveDate) -> bool {
        self.selection.is_selected(date)
    }

    /// Lead selection
    pub fn lead_selection(&self) -> Option<NaiveDate> {
        self.selection.lead_selection()
    }
}

impl MonthState<NoSelection> {
    pub fn move_to_today(&mut self) -> CalOutcome {
        self.move_to(Local::now().date_naive())
    }

    pub fn move_to(&mut self, date: NaiveDate) -> CalOutcome {
        let old_start_date = self.start_date;
        self.set_start_date(date);
        if old_start_date != self.start_date {
            CalOutcome::Changed
        } else {
            CalOutcome::Continue
        }
    }
}

impl MonthState<SingleSelection> {
    /// Removes all selection.
    pub fn clear_selection(&mut self) {
        self.selection.borrow_mut().clear();
    }

    /// Select a day by index.
    pub fn select_day(&mut self, n: usize) -> CalOutcome {
        if let Some(date) = self.start_date.with_day0(n as u32) {
            if self.selection.borrow_mut().select(date) {
                CalOutcome::Selected
            } else {
                CalOutcome::Continue
            }
        } else {
            CalOutcome::Continue
        }
    }

    /// Select a week by index.
    pub fn select_week(&mut self, n: usize) -> CalOutcome {
        if n < self.week_len() {
            let date = (self.start_date() + Days::new(7 * n as u64))
                .week(Weekday::Mon)
                .first_day();
            if date < self.start_date() {
                self.selection.borrow_mut().select(self.start_date());
            } else {
                self.selection.borrow_mut().select(date);
            }
            CalOutcome::Selected
        } else {
            CalOutcome::Continue
        }
    }

    /// Select the last day of the month.
    pub fn select_first(&mut self) -> CalOutcome {
        let date = self.start_date();
        if self.selection.borrow_mut().select(date) {
            CalOutcome::Selected
        } else {
            CalOutcome::Continue
        }
    }

    /// Select the last day of the month.
    pub fn select_last(&mut self) -> CalOutcome {
        let date = self.end_date();
        if self.selection.borrow_mut().select(date) {
            CalOutcome::Selected
        } else {
            CalOutcome::Continue
        }
    }

    /// Select by date.
    pub fn select_date(&mut self, d: NaiveDate) -> bool {
        self.selection.borrow_mut().select(d)
    }

    /// Lead selected day
    pub fn selected_date(&self) -> Option<NaiveDate> {
        self.selection.lead_selection()
    }

    /// Select by date.
    /// Returns true if the date is valid for this month.
    /// If false it doesn't change the selection.
    pub fn select(&mut self, d: NaiveDate) -> bool {
        self.selection.borrow_mut().select(d)
    }

    /// Lead selected day
    pub fn selected(&self) -> Option<NaiveDate> {
        self.selection.lead_selection()
    }

    pub fn move_to_today(&mut self) -> CalOutcome {
        self.move_to(Local::now().date_naive())
    }

    pub fn move_to(&mut self, date: NaiveDate) -> CalOutcome {
        let old_start_date = self.start_date;
        self.selection.borrow_mut().select(date);
        self.set_start_date(date);
        if old_start_date != self.start_date {
            CalOutcome::Changed
        } else {
            CalOutcome::Continue
        }
    }

    /// Select previous day.
    pub fn prev_day(&mut self, n: usize) -> CalOutcome {
        let base_start = self.start_date();
        let base_end = self.end_date();

        let date = if let Some(date) = self.selection.lead_selection() {
            if date >= base_start && date <= base_end {
                date - Days::new(n as u64)
            } else if date < base_start {
                self.start_date()
            } else {
                self.end_date()
            }
        } else {
            self.end_date()
        };

        if self.in_range(date) {
            if self.selection.borrow_mut().select(date) {
                CalOutcome::Selected
            } else {
                CalOutcome::Continue
            }
        } else {
            CalOutcome::Continue
        }
    }

    /// Select next day.
    pub fn next_day(&mut self, n: usize) -> CalOutcome {
        let base_start = self.start_date();
        let base_end = self.end_date();

        let date = if let Some(date) = self.selection.lead_selection() {
            if date >= base_start && date <= base_end {
                date + Days::new(n as u64)
            } else if date < base_start {
                self.start_date()
            } else {
                self.end_date()
            }
        } else {
            self.start_date()
        };

        if self.in_range(date) {
            if self.selection.borrow_mut().select(date) {
                CalOutcome::Selected
            } else {
                CalOutcome::Continue
            }
        } else {
            CalOutcome::Continue
        }
    }
}

impl MonthState<RangeSelection> {
    /// Selection anchor
    pub fn anchor_selection(&self) -> Option<NaiveDate> {
        self.selection.borrow().anchor_selection()
    }

    /// Removes all selection.
    pub fn clear_selection(&mut self) {
        self.selection.borrow_mut().clear();
    }

    /// Select a day by index.
    pub fn select_day(&mut self, n: usize, extend: bool) -> CalOutcome {
        if let Some(date) = self.start_date.with_day0(n as u32) {
            if self.selection.borrow_mut().select_day(date, extend) {
                CalOutcome::Selected
            } else {
                CalOutcome::Continue
            }
        } else {
            CalOutcome::Continue
        }
    }

    /// Select a week by index.
    pub fn select_week(&mut self, n: usize, extend: bool) -> CalOutcome {
        if n < self.week_len() {
            let date = self.start_date() + Days::new(7 * n as u64);
            if self.selection.borrow_mut().select_week(date, extend) {
                CalOutcome::Selected
            } else {
                CalOutcome::Continue
            }
        } else {
            CalOutcome::Continue
        }
    }

    /// Select the first day
    pub fn select_first(&mut self, extend: bool) -> CalOutcome {
        let date = self.start_date();
        if self.selection.borrow_mut().select_day(date, extend) {
            CalOutcome::Selected
        } else {
            CalOutcome::Continue
        }
    }

    /// Select the last day
    pub fn select_last(&mut self, extend: bool) -> CalOutcome {
        let date = self.end_date();
        if self.selection.borrow_mut().select_day(date, extend) {
            CalOutcome::Selected
        } else {
            CalOutcome::Continue
        }
    }

    /// Select a week by date
    /// Returns true if the date is valid for this month.
    /// If false it doesn't change the selection.
    pub fn select_week_by_date(&mut self, date: NaiveDate, extend: bool) -> bool {
        let base = self.start_date;

        let start = date.week(Weekday::Mon).first_day();
        let end = date.week(Weekday::Mon).last_day();

        if (start.year() == base.year() && start.month() == base.month())
            || (end.year() == base.year() && end.month() == base.month())
        {
            self.selection.borrow_mut().select_week(start, extend)
        } else {
            false
        }
    }

    /// Select by date.
    pub fn select_date(&mut self, d: NaiveDate, extend: bool) -> bool {
        self.selection.borrow_mut().select_day(d, extend)
    }

    /// Lead selected day
    pub fn selected_date(&self) -> Option<NaiveDate> {
        self.selection.lead_selection()
    }

    /// Set the selection as (anchor, lead) pair.
    pub fn select(&mut self, selection: (NaiveDate, NaiveDate)) -> bool {
        self.selection.borrow_mut().select(selection)
    }

    /// Full selection as (anchor, lead)
    pub fn selected(&self) -> Option<(NaiveDate, NaiveDate)> {
        self.selection.borrow().selected()
    }

    /// Select previous day.
    pub fn prev_day(&mut self, n: usize, extend: bool) -> CalOutcome {
        let date = if let Some(date) = self.selection.lead_selection() {
            if date >= self.start_date() && date <= self.end_date() {
                date - Days::new(n as u64)
            } else if date < self.start_date() {
                self.start_date()
            } else {
                self.end_date()
            }
        } else {
            self.end_date()
        };

        if self.in_range(date) {
            if self.selection.borrow_mut().select_day(date, extend) {
                CalOutcome::Selected
            } else {
                CalOutcome::Continue
            }
        } else {
            CalOutcome::Continue
        }
    }

    /// Select previous day.
    pub fn next_day(&mut self, n: usize, extend: bool) -> CalOutcome {
        let date = if let Some(date) = self.selection.lead_selection() {
            if date >= self.start_date() && date <= self.end_date() {
                date + Days::new(n as u64)
            } else if date < self.start_date() {
                self.start_date()
            } else {
                self.end_date()
            }
        } else {
            self.start_date()
        };

        if self.in_range(date) {
            if self.selection.borrow_mut().select_day(date, extend) {
                CalOutcome::Selected
            } else {
                CalOutcome::Continue
            }
        } else {
            CalOutcome::Continue
        }
    }

    /// Select previous week.
    pub fn prev_week(&mut self, n: usize, extend: bool) -> CalOutcome {
        if let Some(date) = self.selection.lead_selection() {
            let new_date = if date >= self.start_date() && date <= self.end_date() {
                date - Days::new(7 * n as u64)
            } else if date < self.start_date() {
                self.start_date()
            } else {
                self.end_date()
            };
            let new_date_end = new_date.week(Weekday::Mon).last_day();
            if new_date_end >= self.start_date() && new_date_end <= self.end_date() {
                if self.selection.borrow_mut().select_week(new_date, extend) {
                    CalOutcome::Selected
                } else {
                    CalOutcome::Continue
                }
            } else {
                CalOutcome::Continue
            }
        } else {
            let new_date = self.end_date();
            if self.selection.borrow_mut().select_week(new_date, extend) {
                CalOutcome::Selected
            } else {
                CalOutcome::Continue
            }
        }
    }

    /// Select previous day.
    pub fn next_week(&mut self, n: usize, extend: bool) -> CalOutcome {
        let new_date = if let Some(date) = self.selection.lead_selection() {
            let date_end = date.week(Weekday::Mon).last_day();
            if date_end >= self.start_date() && date_end <= self.end_date() {
                date + Days::new(7 * n as u64)
            } else if date_end < self.start_date() {
                self.start_date()
            } else {
                self.end_date()
            }
        } else {
            self.start_date()
        };

        if new_date >= self.start_date() && new_date <= self.end_date() {
            if self.selection.borrow_mut().select_week(new_date, extend) {
                CalOutcome::Selected
            } else {
                CalOutcome::Continue
            }
        } else {
            CalOutcome::Continue
        }
    }
}
