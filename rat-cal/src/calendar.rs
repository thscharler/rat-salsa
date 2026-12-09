use crate::_private::NonExhaustive;
use crate::event::CalOutcome;
use crate::selection::{NoSelection, RangeSelection, SingleSelection};
use crate::{CalendarSelection, CalendarStyle, Month, MonthState};
use chrono::{Datelike, Days, Local, Months, NaiveDate, Weekday};
use rat_cursor::HasScreenCursor;
use rat_event::ConsumedEvent;
use rat_focus::{FocusBuilder, FocusFlag, HasFocus, Navigation};
use rat_reloc::RelocatableState;
use ratatui_core::buffer::Buffer;
use ratatui_core::layout::{Alignment, Direction, Layout, Rect};
use ratatui_core::style::Style;
use ratatui_core::widgets::StatefulWidget;
use ratatui_widgets::block::Block;
use std::cell::RefCell;
use std::cmp::min;
use std::collections::HashMap;
use std::ops::RangeInclusive;
use std::rc::Rc;
use std::{array, mem};

/// How should `move_to_today()` behave.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TodayPolicy {
    /// Set the current date at the given month index and fill
    /// out the rest accordingly.
    Index(usize),
    /// Behave like a yearly calendar. Sets the calendar to the
    /// current year and focuses on the month of the current date.
    ///
    /// __Note__
    ///
    /// Only works satisfyingly if you show all 12 months.
    Year,
}

impl Default for TodayPolicy {
    fn default() -> Self {
        Self::Index(0)
    }
}

/// Renders a calendar widget with N months.
///
/// It's quite flexible in the layout of the calendar.
/// * Define the grid with 2 [Layouts](ratatui_core::layout::Layout)
/// * Just stack the months tightly in a MxN grid with some spacing.
/// * Give it a list with the areas.
///
/// The Direction says whether the grid is filled horizontally
/// or vertically with Month widgets.
///
/// All Month parameters can be set and will be passed through
/// to each Month.
///
/// ```
/// # use ratatui_core::buffer::Buffer;
/// # use ratatui_core::layout::{Alignment, Constraint, Direction, Layout, Rect};
/// # use ratatui_core::style::Style;
/// # use ratatui_core::text::Line;
/// # use ratatui_core::widgets::{StatefulWidget, Widget};
/// # use ratatui_crossterm::crossterm::event::Event;
/// # use ratatui_widgets::block::Block;
/// # use ratatui_widgets::borders::Borders;
///
///  let mut state_calendar = CalendarState::<12>::default();
///
///   Calendar::new()
///         .stack((4, 3), (1, 0))
///         .direction(Direction::Vertical)
///         .step(12)
///         .today_policy(TodayPolicy::Year)
///         .locale(Locale::de_AT_euro)
///         .styles(ctx.theme.style(WidgetStyle::MONTH))
///         .day_styles(&date_styles)
///         .month_block(Block::bordered().borders(Borders::TOP))
///         .render(l1[1][3], buf, &mut state_calendar);
/// ```
/// Creates a 4x3 grid and fills it vertically (Jan-Mar are the first column).
/// When navigating it will always jump by a full year. Add some basic
/// styling and localized month names. Then add some special dates with
/// their own style. And give each Month a nice line on top.
///
#[derive(Debug)]
pub struct Calendar<'a, const N: usize, Selection> {
    home: Option<TodayPolicy>,
    step: Option<usize>,
    direction: Direction,

    areas: Option<[Rect; N]>,
    grid: Option<(Layout, Layout)>,
    stack: Option<((usize, usize), (u16, u16))>,

    months: [Month<'a, Selection>; N],

    start: Option<NaiveDate>,

    block: Option<Block<'a>>,
    style: Style,
}

/// A struct that contains an array of MonthState to get true calendar
/// behaviour.
///
/// * Seamlessly move and select over multiple months.
/// * Acts as a unit in regard to focus-handling instead of
///   a list of Month widgets.
///
/// ## Key navigation
///
/// * Arrow and page keys work.
/// * Ctrl+Home centers the calendar on today.
///
/// __RangeSelection__
///
/// With RangeSelection there is an extra navigation axis.
///
/// With Alt+Up/Alt+Down you can move week-wise and have the full
/// week selected. Shift+Alt+Up/Shift+Alt+Down selects on a
/// weekly basis.
///
/// On the same logic Shift+PageUp/Shift+PageDown selects full
/// months.
///
/// __Panic__
///
/// Doesn't work with 0 months and panics on construction.
///
#[derive(Debug, Clone)]
pub struct CalendarState<const N: usize, Selection> {
    /// Complete area
    /// __read only__. renewed for each render, but
    /// only set by the rendering widget.
    pub area: Rect,
    /// Area inside the block.
    /// __read only__. renewed for each render, but
    /// only set by the rendering widget.
    pub inner: Rect,
    /// Area inside the block.
    /// __read only__. renewed for each render.
    #[deprecated(since = "2.3.0", note = "use inner instead")]
    pub widget_area: Rect,
    /// Step-size when navigating outside the displayed
    /// calendar.
    ///
    /// You can do a rolling calendar which goes back 1 month
    /// or a yearly calendar which goes back 12 months.
    /// Or any other value you like.
    ///
    /// If you set step to 0 this kind of navigation is
    /// deactivated.
    ///
    /// Default is 1.
    step: usize,

    /// Behavior of move_to_today.
    home: TodayPolicy,

    /// Primary month.
    /// Only this month will take part in Tab navigation.
    /// The other months will be mouse-reachable only.
    /// You can use arrow-keys to navigate the months though.
    primary_idx: usize,

    /// Months.
    pub months: [MonthState<Selection>; N],

    /// Selection model.
    pub selection: Rc<RefCell<Selection>>,

    /// Calendar focus
    pub focus: FocusFlag,

    pub non_exhaustive: NonExhaustive,
}

impl<'a, const N: usize, Selection> Calendar<'a, N, Selection> {
    pub fn new() -> Self
    where
        Selection: Default,
    {
        Self::default()
    }

    /// Locale for month-names, day-names.
    #[inline]
    pub fn locale(mut self, loc: chrono::Locale) -> Self {
        for month in &mut self.months {
            *month = mem::take(month).locale(loc);
        }
        self
    }

    /// Shows the given date.
    ///
    /// The placement of this date depends on today_policy.
    ///
    /// __Note__
    ///
    /// This is only useful if you only want to render a
    /// calendar but not do any interaction. Set the
    /// initial date on the state instead.
    pub fn show(mut self, date: NaiveDate) -> Self {
        self.start = Some(date);
        self
    }

    /// Which way should the months be put into the grid.
    ///
    /// * Horizontal - Fill one row and start a new line.
    /// * Vertical - Fill one column and start a new one.
    ///
    /// Default is Horizontal.
    pub fn direction(mut self, direction: Direction) -> Self {
        self.direction = direction;
        self
    }

    /// Defines the layout of the calendar, either year-like
    /// always starting in january or rolling with one primary
    /// month.
    ///
    /// Default is Index(0).
    pub fn today_policy(mut self, pol: TodayPolicy) -> Self {
        self.home = Some(pol);
        self
    }

    /// Step size for scrolling the calendar.
    ///
    /// * Use 1 for a rolling calendar.
    /// * Use 12 for a yearly calendar.
    /// * N might also be an option.
    /// * 0 if you want to prevent all scrolling,
    ///   the calendar will be fixed and
    ///   navigation will not change the
    ///   timespan.
    ///
    /// Default is 1.
    pub fn step(mut self, step: usize) -> Self {
        self.step = Some(step);
        self
    }

    /// Give the exact areas for each month.
    ///
    /// Will be clipped to the rendered area.
    pub fn areas(mut self, areas: [Rect; N]) -> Self {
        self.areas = Some(areas);
        self
    }

    /// Layout as a grid.
    ///
    /// Will divide the rendered area using the constraints.
    pub fn grid(mut self, horizontal: Layout, vertical: Layout) -> Self {
        self.grid = Some((horizontal, vertical));
        self
    }

    /// Layout as a grid and stack each Month with the minimum dimensions row-wise.
    /// Will consider show_year, show_month and show_weekdays.
    ///
    /// __Parameter__
    ///
    /// * blocks: width x height for the calendar grid.
    /// * spacing: horizontal and vertical spacing between months.
    pub fn stack(mut self, blocks: (usize, usize), spacing: (u16, u16)) -> Self {
        self.stack = Some((blocks, spacing));
        self
    }

    /// Set a chrono format string for the title.
    /// Uses the first date of the month for formatting.
    ///
    /// [Link](https://docs.rs/chrono/latest/chrono/format/strftime/index.html)
    ///
    /// __Caution__
    ///
    /// This supersedes show_year() and show_month() when set.
    #[inline]
    pub fn title_format(mut self, fmt: &'a str) -> Self {
        for month in &mut self.months {
            *month = mem::take(month).title_format(fmt);
        }
        self
    }

    /// Show year in the title.
    /// Only used when show_month is true.
    ///
    /// Default is show.
    #[inline]
    pub fn show_year(mut self) -> Self {
        for month in &mut self.months {
            *month = mem::take(month).show_year();
        }
        self
    }

    /// Hide year in the title.
    /// Only used when show_month is true.
    ///
    /// Default is show.
    #[inline]
    pub fn hide_year(mut self) -> Self {
        for month in &mut self.months {
            *month = mem::take(month).hide_year();
        }
        self
    }

    /// Show month in title.
    ///
    /// Default is show.
    #[inline]
    pub fn show_month(mut self) -> Self {
        for month in &mut self.months {
            *month = mem::take(month).show_month();
        }
        self
    }

    /// Hide month titles.
    /// Default is show.
    #[inline]
    pub fn hide_month(mut self) -> Self {
        for month in &mut self.months {
            *month = mem::take(month).hide_month();
        }
        self
    }

    /// Set the month title style.
    #[inline]
    pub fn title_style(mut self, s: impl Into<Style>) -> Self {
        let s = s.into();
        for month in &mut self.months {
            *month = mem::take(month).title_style(s);
        }
        self
    }

    /// Set the month title alignment.
    #[inline]
    pub fn title_align(mut self, a: Alignment) -> Self {
        for month in &mut self.months {
            *month = mem::take(month).title_align(a);
        }
        self
    }

    /// Show weekday titles.
    /// Default is show.
    #[inline]
    pub fn show_weekdays(mut self) -> Self {
        for month in &mut self.months {
            *month = mem::take(month).show_weekdays();
        }
        self
    }

    /// Hide weekday titles.
    /// Default is show.
    #[inline]
    pub fn hide_weekdays(mut self) -> Self {
        for month in &mut self.months {
            *month = mem::take(month).hide_weekdays();
        }
        self
    }

    /// Show week numbers.
    /// Default is show.
    #[inline]
    pub fn show_week_numbers(mut self) -> Self {
        for month in &mut self.months {
            *month = mem::take(month).show_week_numbers();
        }
        self
    }

    /// Hide week numbers.
    /// Default is show.
    #[inline]
    pub fn hide_week_numbers(mut self) -> Self {
        for month in &mut self.months {
            *month = mem::take(month).hide_week_numbers();
        }
        self
    }

    /// Set the composite style.
    #[inline]
    pub fn styles(mut self, s: CalendarStyle) -> Self {
        for month in &mut self.months {
            *month = mem::take(month).styles(s.clone());
        }
        self
    }

    /// Style for the selected tab.
    pub fn select_style(mut self, style: Style) -> Self {
        for month in &mut self.months {
            *month = mem::take(month).select_style(style);
        }
        self
    }

    /// Style for a focused tab.
    pub fn focus_style(mut self, style: Style) -> Self {
        for month in &mut self.months {
            *month = mem::take(month).focus_style(style);
        }
        self
    }

    /// Sets the default day-style.
    #[inline]
    pub fn day_style(mut self, s: impl Into<Style>) -> Self {
        let s = s.into();
        for month in &mut self.months {
            *month = mem::take(month).day_style(s);
        }
        self
    }

    /// Sets all the day-styles.
    #[inline]
    pub fn day_styles(mut self, styles: &'a HashMap<NaiveDate, Style>) -> Self {
        for month in &mut self.months {
            *month = mem::take(month).day_styles(styles);
        }
        self
    }

    /// Set the week number style
    #[inline]
    pub fn week_style(mut self, s: impl Into<Style>) -> Self {
        let s = s.into();
        for month in &mut self.months {
            *month = mem::take(month).week_style(s);
        }
        self
    }

    /// Set the week day style
    #[inline]
    pub fn weekday_style(mut self, s: impl Into<Style>) -> Self {
        let s = s.into();
        for month in &mut self.months {
            *month = mem::take(month).weekday_style(s);
        }
        self
    }

    /// Block
    #[inline]
    pub fn month_block(mut self, b: Block<'a>) -> Self {
        for month in &mut self.months {
            *month = mem::take(month).block(b.clone());
        }
        self
    }

    /// Create the layout for N months.
    pub fn layout(&self, area: Rect) -> [Rect; N] {
        if let Some(defined) = &self.areas {
            let mut areas = [Rect::default(); N];
            for i in 0..N {
                areas[i] = defined[i].intersection(area);
            }
            areas
        } else if let Some((horizontal, vertical)) = &self.grid {
            let hori = horizontal.split(Rect::new(area.x, 0, area.width, 0));
            let vert = vertical.split(Rect::new(0, area.y, 0, area.height));

            let mut areas = [Rect::default(); N];

            if self.direction == Direction::Horizontal {
                let mut y_pos = area.y;
                'l: for y in 0..vert.len() {
                    let mut x_pos = area.x;
                    for x in 0..hori.len() {
                        let idx = y * hori.len() + x;
                        if idx >= N {
                            break 'l;
                        }
                        areas[idx] = Rect::new(x_pos, y_pos, hori[x].width, vert[y].height);
                        x_pos += hori[x].width;
                    }
                    y_pos += vert[y].height;
                }
            } else {
                let mut x_pos = area.x;
                'l: for x in 0..hori.len() {
                    let mut y_pos = area.y;
                    for y in 0..vert.len() {
                        let idx = x * vert.len() + y;
                        if idx >= N {
                            break 'l;
                        }
                        areas[idx] = Rect::new(x_pos, y_pos, hori[x].width, vert[y].height);
                        y_pos += vert[y].height;
                    }
                    x_pos += hori[x].width;
                }
            }
            areas
        } else if let Some(((grid_width, grid_height), (space_x, space_y))) = self.stack {
            let mut areas = [Rect::default(); N];
            let height = self.months[0].height_all();
            let width = self.months[0].width();

            if self.direction == Direction::Horizontal {
                let mut y_pos = area.y;
                'l: for y in 0..grid_height {
                    let mut x_pos = area.x;
                    for x in 0..grid_width {
                        let idx = y * grid_width + x;
                        if idx >= N {
                            break 'l;
                        }
                        areas[idx] = Rect::new(x_pos, y_pos, width, height).intersection(area);
                        x_pos += width + space_x;
                    }
                    y_pos += height + space_y;
                }
            } else {
                let mut x_pos = area.x;
                'l: for x in 0..grid_width {
                    let mut y_pos = area.y;
                    for y in 0..grid_height {
                        let idx = x * grid_height + y;
                        if idx >= N {
                            break 'l;
                        }
                        areas[idx] = Rect::new(x_pos, y_pos, width, height).intersection(area);
                        y_pos += height + space_y;
                    }
                    x_pos += width + space_x;
                }
            }
            areas
        } else {
            [Rect::default(); N]
        }
    }
}

impl<'a, const N: usize, Selection> Default for Calendar<'a, N, Selection> {
    fn default() -> Self {
        Self {
            areas: Default::default(),
            grid: Default::default(),
            stack: Default::default(),
            months: array::from_fn(|_| Month::<'a, Selection>::default().hide_year()),
            start: Default::default(),
            block: Default::default(),
            home: Default::default(),
            step: Default::default(),
            direction: Direction::Horizontal,
            style: Default::default(),
        }
    }
}

impl<'a, const N: usize, Selection> StatefulWidget for Calendar<'a, N, Selection>
where
    Selection: CalendarSelection,
{
    type State = CalendarState<N, Selection>;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        state.area = area;
        state.inner = area;
        if let Some(today) = self.home {
            state.set_today_policy(today);
        }
        if let Some(step) = self.step {
            state.set_step(step);
        }
        if let Some(start) = self.start {
            state.move_to(start);
        }

        let layout = self.layout(area);
        for (idx, month) in self.months.into_iter().enumerate() {
            month.render(layout[idx], buf, &mut state.months[idx]);
        }
    }
}

impl<const N: usize, Selection> Default for CalendarState<N, Selection>
where
    Selection: Default,
{
    #[allow(deprecated)]
    fn default() -> Self {
        assert!(N > 0);

        let selection = Rc::new(RefCell::new(Selection::default()));
        let focus = FocusFlag::new();

        Self {
            area: Default::default(),
            inner: Default::default(),
            widget_area: Default::default(),
            step: 1,
            months: array::from_fn(|_| {
                let mut state = MonthState::new();
                state.selection = selection.clone();
                state.container = Some(focus.clone());
                state
            }),
            selection,
            primary_idx: Default::default(),
            focus,
            home: Default::default(),
            non_exhaustive: NonExhaustive,
        }
    }
}

impl<const N: usize, Selection> HasFocus for CalendarState<N, Selection> {
    fn build(&self, builder: &mut FocusBuilder) {
        let tag = builder.start(self);
        for (i, v) in self.months.iter().enumerate() {
            if i == self.primary_idx {
                builder.widget(v); // regular widget
            } else {
                builder.widget_navigate(v, Navigation::Mouse);
            }
        }
        builder.end(tag);
    }

    fn focus(&self) -> FocusFlag {
        self.focus.clone()
    }

    fn area(&self) -> Rect {
        self.area
    }
}

impl<const N: usize, Selection> HasScreenCursor for CalendarState<N, Selection> {
    fn screen_cursor(&self) -> Option<(u16, u16)> {
        None
    }
}

impl<const N: usize, Selection> RelocatableState for CalendarState<N, Selection> {
    #[allow(deprecated)]
    fn relocate(&mut self, shift: (i16, i16), clip: Rect) {
        self.area.relocate(shift, clip);
        self.inner.relocate(shift, clip);
        self.widget_area.relocate(shift, clip);

        for w in &mut self.months {
            w.relocate(shift, clip);
        }
    }
}

impl<const N: usize, Selection> CalendarState<N, Selection> {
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
        let z = Self::default();
        z.focus.set_name(name);
        for idx in 0..z.months.len() {
            z.months[idx]
                .focus
                .set_name(format!("{}.{}", name, idx).as_str())
        }
        z
    }

    /// Step-size when navigating outside the displayed
    /// calendar.
    ///
    /// You can do a rolling calendar which goes back 1 month
    /// or a yearly calendar which goes back 12 months.
    /// Or any other value you like.
    ///
    /// If you set step to 0 this kind of navigation is
    /// deactivated.
    ///
    /// Default is 1.
    pub fn set_step(&mut self, step: usize) {
        self.step = step;
    }

    /// Step-size when navigating outside the displayed
    /// calendar.
    ///
    /// You can do a rolling calendar which goes back 1 month
    /// or a yearly calendar which goes back 12 months.
    /// Or any other value you like.
    ///
    /// If you set step to 0 this kind of navigation is
    /// deactivated.
    ///
    /// Default is 1.
    pub fn step(&self) -> usize {
        self.step
    }

    /// Determines how move_to() and move_to_today() work.
    ///
    /// * Index(n) - ensures the date is visible at the
    /// given month index.
    /// * Year - ensures the correct year is shown and
    /// selects the matching month.
    ///
    /// Default is Index(0).
    pub fn set_today_policy(&mut self, home: TodayPolicy) {
        if let TodayPolicy::Index(idx) = home {
            assert!(idx < self.months.len());
        }
        self.home = home;
    }

    /// Determines how move_to() and move_to_today() work.
    ///
    /// * Index(n) - ensures the date is visible at the
    /// given month index.
    /// * Year - ensures the correct year is shown and
    /// selects the matching month.
    ///
    /// Default is Index(0).
    pub fn today_policy(&mut self) -> TodayPolicy {
        self.home
    }

    /// Set the primary month for the calendar.
    ///
    /// The primary month will be focused with Tab navigation.
    /// That means you can jump over all calendar months with just
    /// one Tab.
    ///
    /// Movement within the calendar is possible with the arrow-keys.
    /// This will change the primary month for future Tab navigation.
    ///
    /// __Panic__
    ///
    /// Panics if primary >= N
    pub fn set_primary_idx(&mut self, primary: usize) {
        assert!(primary < N);
        self.primary_idx = primary;
    }

    /// The primary month for the calendar.
    ///
    /// The primary month will be focused with Tab navigation.
    /// That means you can jump over all calendar months with just
    /// one Tab.
    ///
    /// Movement within the calendar is possible with the arrow-keys.
    /// This will change the primary month for future Tab navigation.
    pub fn primary_idx(&self) -> usize {
        self.primary_idx
    }

    /// Set the start-date for the calendar.
    /// This will set the start-date for each month.
    pub fn set_start_date(&mut self, mut date: NaiveDate) {
        for month in &mut self.months {
            month.set_start_date(date);
            date = date + Months::new(1);
        }
    }

    /// Start-date of the calendar.
    pub fn start_date(&self) -> NaiveDate {
        self.months[0].start_date()
    }

    /// End-date of the calendar.
    pub fn end_date(&self) -> NaiveDate {
        self.months[self.months.len() - 1].end_date()
    }

    /// Changes the start-date for each month.
    /// Doesn't change any selection.
    pub fn scroll_forward(&mut self, n: usize) -> CalOutcome {
        if n == 0 {
            return CalOutcome::Continue;
        }

        // change start dates
        let mut start = self.months[0].start_date() + Months::new(n as u32);

        for i in 0..self.months.len() {
            self.months[i].set_start_date(start);
            start = start + Months::new(1);
        }

        CalOutcome::Changed
    }

    /// Changes the start-date for each month.
    /// Doesn't change any selection.
    pub fn scroll_back(&mut self, n: usize) -> CalOutcome {
        if n == 0 {
            return CalOutcome::Continue;
        }

        // change start dates
        let mut start = self.months[0].start_date() - Months::new(n as u32);

        for i in 0..self.months.len() {
            self.months[i].set_start_date(start);
            start = start + Months::new(1);
        }

        CalOutcome::Changed
    }

    /// Changes the start-date for each month.
    /// Doesn't change any selection.
    pub fn scroll_to(&mut self, date: NaiveDate) -> CalOutcome {
        // change start dates
        let mut start = date - Months::new(self.primary_idx() as u32);

        for i in 0..self.months.len() {
            self.months[i].set_start_date(start);
            start = start + Months::new(1);
        }

        CalOutcome::Changed
    }

    /// Returns None
    pub fn screen_cursor(&self) -> Option<(u16, u16)> {
        None
    }
}

impl<const N: usize, Selection> CalendarState<N, Selection>
where
    Selection: CalendarSelection,
{
    /// Is the date selected?
    pub fn is_selected(&self, date: NaiveDate) -> bool {
        self.selection.is_selected(date)
    }

    /// Lead selection.
    pub fn lead_selection(&self) -> Option<NaiveDate> {
        self.selection.lead_selection()
    }

    /// Move the calendar to show the current date.
    ///
    /// Resets the start-dates according to TodayPolicy.
    /// Focuses the primary index and selects the current day.
    pub fn move_to_today(&mut self) -> CalOutcome {
        self.move_to(Local::now().date_naive())
    }

    /// Move the calendar to show the current date.
    ///
    /// Resets the start-dates according to TodayPolicy.
    /// Focuses the primary index and selects the current day.
    pub fn move_to(&mut self, date: NaiveDate) -> CalOutcome {
        let r = CalOutcome::Changed;
        match self.home {
            TodayPolicy::Index(primary) => {
                self.primary_idx = min(primary, N - 1);
                self.set_start_date(date - Months::new(primary as u32));
                self.selection.borrow_mut().set_lead(date);
                self.sync_n(self.primary_idx);
            }
            TodayPolicy::Year => {
                let month = date.month0();
                self.primary_idx = min(month as usize, N - 1);
                self.set_start_date(date - Months::new(month));
                self.selection.borrow_mut().set_lead(date);
                self.sync_n(self.primary_idx);
            }
        }

        r
    }

    // sets the primary index to the month containing the lead.
    // sync focus-flags for the months.
    pub(super) fn sync_lead(&mut self) -> CalOutcome {
        let Some(lead) = self.selection.lead_selection() else {
            return CalOutcome::Continue;
        };

        let old_primary_idx = self.primary_idx;
        for (i, month) in self.months.iter().enumerate() {
            if lead >= month.start_date() && lead <= month.end_date() {
                self.primary_idx = i;
                month.focus.set(self.is_focused());
            } else {
                month.focus.set(false);
            }
        }

        if self.primary_idx != old_primary_idx {
            CalOutcome::Changed
        } else {
            CalOutcome::Continue
        }
    }

    // sets the primary index to the given value.
    // sync focus-flags for the months.
    pub(super) fn sync_n(&mut self, n: usize) -> CalOutcome {
        assert!(n < N);
        let old_primary_idx = self.primary_idx;

        self.primary_idx = n;
        for (i, month) in self.months.iter().enumerate() {
            if i == self.primary_idx {
                month.focus.set(self.is_focused());
            } else {
                month.focus.set(false);
            }
        }

        if self.primary_idx != old_primary_idx {
            CalOutcome::Changed
        } else {
            CalOutcome::Continue
        }
    }
}

impl<const N: usize> CalendarState<N, NoSelection> {
    /// Move to the previous month. Scrolls the calendar
    /// if necessary.
    pub fn prev_month(&mut self, n: usize) -> CalOutcome {
        let date = self.months[self.primary_idx].start_date();
        let prev = date - Months::new(n as u32);

        let mut r = CalOutcome::Continue;
        loop {
            if prev >= self.start_date() {
                break;
            }
            if self.step > 0 {
                r = r.max(self.scroll_back(self.step));
            } else {
                break;
            }
        }
        for idx in 0..self.months.len() {
            if prev >= self.months[idx].start_date() {
                r = r.max(self.sync_n(idx));
            }
        }
        r
    }

    /// Move to the next month. Scrolls the calendar
    /// if necessary.
    pub fn next_month(&mut self, n: usize) -> CalOutcome {
        let date = self.months[self.primary_idx].start_date();
        let next = date + Months::new(n as u32);

        let mut r = CalOutcome::Continue;
        loop {
            if next <= self.end_date() {
                break;
            }
            if self.step > 0 {
                r = r.max(self.scroll_forward(self.step));
            } else {
                break;
            }
        }
        for idx in 0..self.months.len() {
            if next >= self.months[idx].start_date() {
                r = r.max(self.sync_n(idx));
            }
        }
        r
    }
}

impl<const N: usize> CalendarState<N, SingleSelection> {
    /// Clear the selection.
    pub fn clear_selection(&mut self) {
        self.selection.borrow_mut().clear();
    }

    /// Select by date.
    pub fn select_date(&mut self, d: NaiveDate) -> bool {
        self.selection.borrow_mut().select(d)
    }

    /// Lead selected day
    pub fn selected_date(&self) -> Option<NaiveDate> {
        self.selection.lead_selection()
    }

    /// Select the given date.
    /// Doesn't scroll the calendar.
    pub fn select(&mut self, date: NaiveDate) -> bool {
        self.selection.borrow_mut().select(date)
    }

    /// Selected date.
    pub fn selected(&self) -> Option<NaiveDate> {
        self.selection.borrow().selected()
    }

    /// Select previous day.
    /// Scrolls the calendar if necessary.
    pub fn prev_day(&mut self, n: usize) -> CalOutcome {
        self.prev(Months::new(0), Days::new(n as u64))
    }

    /// Select previous week.
    /// Scrolls the calendar if necessary.
    pub fn next_day(&mut self, n: usize) -> CalOutcome {
        self.next(Months::new(0), Days::new(n as u64))
    }

    /// Select the same day in the previous month.
    ///
    /// This may shift the date a bit if it's out of range of the
    /// new month.
    pub fn prev_month(&mut self, n: usize) -> CalOutcome {
        self.prev(Months::new(n as u32), Days::new(0))
    }

    /// Select the same day in the next month.
    ///
    /// This may shift the date a bit if it's out of range of the
    /// new month.
    pub fn next_month(&mut self, n: usize) -> CalOutcome {
        self.next(Months::new(n as u32), Days::new(0))
    }

    /// impl for prev_day(), prev_month()
    fn prev(&mut self, months: Months, days: Days) -> CalOutcome {
        // if the current selection is visible. change accordingly.
        // otherwise set the selection somewhere in our range.
        let new_date = if let Some(date) = self.selection.lead_selection() {
            if date >= self.start_date() && date <= self.end_date() {
                date - months - days
            } else if date < self.start_date() {
                self.start_date()
            } else {
                self.end_date()
            }
        } else {
            self.end_date()
        };

        let mut r = CalOutcome::Continue;
        loop {
            if new_date >= self.start_date() {
                if self.selection.borrow_mut().select(new_date) {
                    r = CalOutcome::Selected;
                }
                break;
            }
            if self.step > 0 {
                r = r.max(self.scroll_back(self.step));
            } else {
                break;
            }
        }
        if r.is_consumed() {
            self.sync_lead();
        }
        r
    }

    /// impl for next_day(), next_month()
    fn next(&mut self, months: Months, days: Days) -> CalOutcome {
        let new_date = if let Some(date) = self.selection.lead_selection() {
            if date >= self.start_date() && date <= self.end_date() {
                date + months + days
            } else if date < self.start_date() {
                self.start_date()
            } else {
                self.end_date()
            }
        } else {
            self.start_date()
        };

        let mut r = CalOutcome::Continue;
        loop {
            if new_date <= self.end_date() {
                if self.selection.borrow_mut().select(new_date) {
                    r = CalOutcome::Selected;
                }
                break;
            }
            if self.step > 0 {
                r = r.max(self.scroll_forward(self.step));
            } else {
                break;
            }
        }
        if r.is_consumed() {
            self.sync_lead();
        }
        r
    }
}

impl<const N: usize> CalendarState<N, RangeSelection> {
    /// Selection anchor
    pub fn anchor_selection(&self) -> Option<NaiveDate> {
        self.selection.borrow().anchor_selection()
    }

    /// Clear the selection.
    pub fn clear_selection(&mut self) {
        self.selection.borrow_mut().clear();
    }

    /// Select the given date.
    /// Can extend the selection to the given date.
    #[deprecated(since = "1.0.0", note = "use select_date")]
    pub fn select_day(&mut self, date: NaiveDate, extend: bool) -> bool {
        self.selection.borrow_mut().select_day(date, extend)
    }

    /// Select the given date.
    /// Can extend the selection to the given date.
    pub fn select_date(&mut self, date: NaiveDate, extend: bool) -> bool {
        self.selection.borrow_mut().select_day(date, extend)
    }

    /// Select the week of the given date. Any date of the week will do.
    /// Can extend the selection to encompass the week.
    /// Any existing selection is buffed up to fill one week.
    #[deprecated(since = "1.0.0", note = "use select_week_by_date")]
    pub fn select_week(&mut self, date: NaiveDate, extend: bool) -> bool {
        self.selection.borrow_mut().select_week(date, extend)
    }

    /// Select the week of the given date. Any date of the week will do.
    /// Can extend the selection to encompass the week.
    /// Any existing selection is buffed up to fill one week.
    pub fn select_week_by_date(&mut self, date: NaiveDate, extend: bool) -> bool {
        self.selection.borrow_mut().select_week(date, extend)
    }

    /// Select the full month of the date. Any date of the month will do.
    /// Can extend the selection to encompass the month.
    /// Any existing selection is buffed up to fill one month.
    #[deprecated(since = "1.0.0", note = "use select_month_by_date")]
    pub fn select_month(&mut self, date: NaiveDate, extend: bool) -> bool {
        self.selection.borrow_mut().select_month(date, extend)
    }

    /// Select the full month of the date. Any date of the month will do.
    /// Can extend the selection to encompass the month.
    /// Any existing selection is buffed up to fill one month.
    pub fn select_month_by_date(&mut self, date: NaiveDate, extend: bool) -> bool {
        self.selection.borrow_mut().select_month(date, extend)
    }

    /// Set the selection as (anchor, lead) pair.
    pub fn select(&mut self, selection: (NaiveDate, NaiveDate)) -> bool {
        self.selection.borrow_mut().select(selection)
    }

    /// Selection as (anchor, lead) pair.
    pub fn selected(&self) -> Option<(NaiveDate, NaiveDate)> {
        self.selection.borrow().selected()
    }

    /// Selection as NaiveDate range.
    pub fn selected_range(&self) -> Option<RangeInclusive<NaiveDate>> {
        self.selection.borrow().selected_range()
    }

    /// Move the lead selection back by months/days.
    /// Clears the current selection and scrolls if necessary.
    pub fn move_to_prev(&mut self, months: Months, days: Days) -> CalOutcome {
        let new_date = if let Some(date) = self.selection.lead_selection() {
            if date >= self.start_date() && date <= self.end_date() {
                date - months - days
            } else if date < self.start_date() {
                self.start_date()
            } else {
                self.end_date()
            }
        } else {
            self.end_date()
        };

        let mut r = CalOutcome::Continue;
        loop {
            if new_date >= self.start_date() {
                if self.selection.borrow_mut().select_day(new_date, false) {
                    r = CalOutcome::Selected;
                }
                break;
            }
            if self.step > 0 {
                r = r.max(self.scroll_back(self.step));
            } else {
                break;
            }
        }
        if r.is_consumed() {
            self.sync_lead();
        }
        r
    }

    /// Move the lead selection forward by months/days.
    /// Clears the current selection and scrolls if necessary.
    pub fn move_to_next(&mut self, months: Months, days: Days) -> CalOutcome {
        let new_date = if let Some(date) = self.selection.lead_selection() {
            if date >= self.start_date() && date <= self.end_date() {
                date + months + days
            } else if date < self.start_date() {
                self.start_date()
            } else {
                self.end_date()
            }
        } else {
            self.start_date()
        };

        let mut r = CalOutcome::Continue;
        loop {
            if new_date <= self.end_date() {
                if self.selection.borrow_mut().select_day(new_date, false) {
                    r = CalOutcome::Selected;
                }
                break;
            }
            if self.step > 0 {
                r = r.max(self.scroll_forward(self.step));
            } else {
                break;
            }
        }
        if r.is_consumed() {
            self.sync_lead();
        }
        r
    }

    /// Select previous day.
    ///
    /// Can extend the selection to include the new date.
    pub fn prev_day(&mut self, n: usize, extend: bool) -> CalOutcome {
        let new_date = if let Some(date) = self.selection.lead_selection() {
            if date >= self.start_date() && date <= self.end_date() || self.step != 0 {
                date - Days::new(n as u64)
            } else if date < self.start_date() {
                self.start_date()
            } else {
                self.end_date()
            }
        } else {
            self.end_date()
        };

        let mut r = CalOutcome::Continue;
        loop {
            if new_date >= self.start_date() {
                if self.selection.borrow_mut().select_day(new_date, extend) {
                    r = CalOutcome::Selected;
                }
                break;
            }
            if self.step > 0 {
                r = r.max(self.scroll_back(self.step));
            } else {
                break;
            }
        }
        if r.is_consumed() {
            self.sync_lead();
        }
        r
    }

    /// Select next day.
    ///
    /// Can extend the selection to include the new date.
    pub fn next_day(&mut self, n: usize, extend: bool) -> CalOutcome {
        let new_date = if let Some(date) = self.selection.lead_selection() {
            if date >= self.start_date() && date <= self.end_date() || self.step > 0 {
                date + Days::new(n as u64)
            } else if date < self.start_date() {
                self.start_date()
            } else {
                self.end_date()
            }
        } else {
            self.start_date()
        };

        let mut r = CalOutcome::Continue;
        loop {
            if new_date <= self.end_date() {
                if self.selection.borrow_mut().select_day(new_date, extend) {
                    r = CalOutcome::Selected;
                }
                break;
            }
            if self.step > 0 {
                r = r.max(self.scroll_forward(self.step));
            } else {
                break;
            }
        }
        if r.is_consumed() {
            self.sync_lead();
        }
        r
    }

    /// Select the previous week.
    ///
    /// When extending a selection, the current selection buffs up to fill one week.
    pub fn prev_week(&mut self, n: usize, extend: bool) -> CalOutcome {
        let new_date = if let Some(date) = self.selection.lead_selection() {
            if date >= self.start_date() && date <= self.end_date() || self.step != 0 {
                date - Days::new(7 * n as u64)
            } else if date < self.start_date() {
                self.start_date()
            } else {
                self.end_date()
            }
        } else {
            self.end_date()
        };

        let new_date_end = new_date.week(Weekday::Mon).last_day();

        let mut r = CalOutcome::Continue;
        loop {
            if new_date_end >= self.start_date() {
                if self.selection.borrow_mut().select_week(new_date, extend) {
                    r = CalOutcome::Selected;
                }
                break;
            }
            if self.step > 0 {
                r = r.max(self.scroll_back(self.step));
            } else {
                break;
            }
        }
        if r.is_consumed() {
            self.sync_lead();
        }
        r
    }

    /// Select the next week.
    ///
    /// When extending a selection, the current selection buffs up to fill one week.
    pub fn next_week(&mut self, n: usize, extend: bool) -> CalOutcome {
        let new_date = if let Some(date) = self.selection.lead_selection() {
            let date_end = date.week(Weekday::Mon).last_day();
            if date_end >= self.start_date() && date_end <= self.end_date() || self.step > 0 {
                date + Days::new(7 * n as u64)
            } else if date_end < self.start_date() {
                self.start_date()
            } else {
                self.end_date()
            }
        } else {
            self.start_date()
        };

        let mut r = CalOutcome::Continue;
        loop {
            if new_date <= self.end_date() {
                if self.selection.borrow_mut().select_week(new_date, extend) {
                    r = CalOutcome::Selected;
                }
                break;
            }
            if self.step > 0 {
                r = r.max(self.scroll_forward(self.step));
            } else {
                break;
            }
        }
        if r.is_consumed() {
            self.sync_lead();
        }
        r
    }

    /// Select the previous month.
    ///
    /// When extending a selection, the current selection buffs up to fill one month.
    ///
    pub fn prev_month(&mut self, n: usize, extend: bool) -> CalOutcome {
        let mut r = CalOutcome::Continue;

        let new_date = if let Some(date) = self.selection.lead_selection() {
            if date >= self.start_date() && date <= self.end_date() || self.step != 0 {
                date - Months::new(n as u32)
            } else if date < self.start_date() {
                self.start_date()
            } else {
                self.end_date()
            }
        } else {
            self.end_date()
        };

        loop {
            if new_date >= self.start_date() {
                if self.selection.borrow_mut().select_month(new_date, extend) {
                    r = CalOutcome::Selected;
                }
                break;
            }
            if self.step > 0 {
                r = r.max(self.scroll_back(self.step));
            } else {
                break;
            }
        }
        if r.is_consumed() {
            self.sync_lead();
        }
        r
    }

    /// Select the previous month.
    ///
    /// When extending a selection, the current selection buffs up to fill one month.
    ///
    pub fn next_month(&mut self, n: usize, extend: bool) -> CalOutcome {
        let new_date = if let Some(date) = self.selection.lead_selection() {
            if date >= self.start_date() && date <= self.end_date() || self.step > 0 {
                date + Months::new(n as u32)
            } else if date < self.start_date() {
                self.start_date()
            } else {
                self.end_date()
            }
        } else {
            self.start_date()
        };

        let mut r = CalOutcome::Continue;
        loop {
            if new_date <= self.end_date() {
                if self.selection.borrow_mut().select_month(new_date, extend) {
                    r = CalOutcome::Selected;
                }
                break;
            }
            if self.step > 0 {
                r = r.max(self.scroll_forward(self.step));
            } else {
                break;
            }
        }
        if r.is_consumed() {
            self.sync_lead();
        }
        r
    }
}
