#![allow(dead_code)]

use crate::mini_salsa::text_input_mock::{TextInputMock, TextInputMockState, textinput_mock_style};
use crate::mini_salsa::{MiniSalsaState, layout_grid, mock_init, run_ui, setup_logging};
use chrono::{Datelike, Local, Months, NaiveDate};
use pure_rust_locales::Locale;
use rat_cal::selection::SingleSelection;
use rat_cal::{CalendarState, Month, TodayPolicy};
use rat_event::{HandleEvent, Outcome, Regular, try_flow};
use rat_focus::{Focus, FocusBuilder, LOG_OBSCURED};
use rat_theme4::WidgetStyle;
use ratatui_core::buffer::Buffer;
use ratatui_core::layout::{Alignment, Constraint, Layout, Rect};
use ratatui_core::style::Style;
use ratatui_core::text::Line;
use ratatui_core::widgets::{StatefulWidget, Widget};
use ratatui_crossterm::crossterm::event::Event;
use ratatui_widgets::block::Block;
use ratatui_widgets::borders::Borders;
use std::collections::HashMap;

mod mini_salsa;

fn main() -> Result<(), anyhow::Error> {
    setup_logging()?;

    let mut state = State::new();

    run_ui("calendar_single_1", mock_init, event, render, &mut state)
}

struct State {
    calendar: CalendarState<3, SingleSelection>,
    text1: TextInputMockState,
}

impl State {
    fn new() -> Self {
        let mut s = Self {
            calendar: CalendarState::named("calendar"),
            text1: TextInputMockState::named("text1"),
        };

        let today = Local::now().date_naive();
        s.calendar.set_today_policy(TodayPolicy::Index(1));
        s.calendar.set_primary_idx(1);
        s.calendar.set_start_date(today - Months::new(1));
        s.calendar.set_step(1);
        s
    }

    fn start_date(&self) -> NaiveDate {
        self.calendar.start_date()
    }

    fn prev_month(&mut self) {
        self.calendar.scroll_back(1);
    }

    fn next_month(&mut self) {
        self.calendar.scroll_forward(1);
    }
}

fn render(
    buf: &mut Buffer,
    area: Rect,
    ctx: &mut MiniSalsaState,
    state: &mut State,
) -> Result<(), anyhow::Error> {
    let l_v = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1), // title
        Constraint::Length(1),
        Constraint::Length(8), // calendar
        Constraint::Length(1),
        Constraint::Length(1), // mock text
        Constraint::Length(1), // selection
        Constraint::Fill(1),
    ]);
    let l_h = Layout::horizontal([
        Constraint::Length(5),
        Constraint::Fill(1), // month 1
        Constraint::Fill(1), // month 2
        Constraint::Fill(1), // month 3
        Constraint::Length(5),
    ])
    .spacing(1);
    let l1 = layout_grid::<5, 8>(area, l_h, l_v);

    let mut date_styles = HashMap::new();
    date_styles.insert(
        NaiveDate::from_ymd_opt(2024, 9, 1).expect("some"),
        Style::default().red(),
    );
    date_styles.insert(Local::now().date_naive(), ctx.theme.p.redpink(3));

    let title = if state.calendar.months[0].start_date().year()
        != state.calendar.months[2].start_date().year()
    {
        format!(
            "{} / {}",
            state.calendar.months[0]
                .start_date()
                .format("%Y")
                .to_string(),
            state.calendar.months[2]
                .start_date()
                .format("%Y")
                .to_string()
        )
    } else {
        state.calendar.months[0]
            .start_date()
            .format("%Y")
            .to_string()
    };

    Line::from(title)
        .alignment(Alignment::Center)
        .style(ctx.theme.p.limegreen(2))
        .render(l1[2][1], buf);

    Month::new()
        .locale(Locale::de_AT_euro)
        .styles(ctx.theme.style(WidgetStyle::MONTH))
        .title_align(Alignment::Left)
        .day_styles(&date_styles)
        .show_weekdays()
        .block(Block::bordered().borders(Borders::TOP))
        .render(l1[1][3], buf, &mut state.calendar.months[0]);

    Month::new()
        .locale(Locale::de_AT_euro)
        .styles(ctx.theme.style(WidgetStyle::MONTH))
        .title_align(Alignment::Left)
        .day_styles(&date_styles)
        .show_weekdays()
        .block(Block::bordered().borders(Borders::TOP))
        .render(l1[2][3], buf, &mut state.calendar.months[1]);

    Month::new()
        .locale(Locale::de_AT_euro)
        .styles(ctx.theme.style(WidgetStyle::MONTH))
        .title_align(Alignment::Left)
        .day_styles(&date_styles)
        .show_weekdays()
        .block(Block::bordered().borders(Borders::TOP))
        .render(l1[3][3], buf, &mut state.calendar.months[2]);

    state.calendar.area = l1[1][3].union(l1[3][3]);
    state.calendar.inner = l1[1][3].union(l1[3][3]);

    TextInputMock::default()
        .sample("some other widget")
        .styles(textinput_mock_style(&ctx.theme))
        .render(l1[1][5], buf, &mut state.text1);

    if let Some(date) = state.calendar.selected() {
        Line::from(format!("selected {:?}", date)).render(l1[1][6].union(l1[3][6]), buf);
    }

    Ok(())
}

fn focus(state: &State) -> Focus {
    let mut builder = FocusBuilder::default();
    builder.set_log(LOG_OBSCURED);
    builder.widget(&state.calendar);
    builder.widget(&state.text1);
    builder.build()
}

fn event(
    event: &Event,
    ctx: &mut MiniSalsaState,
    state: &mut State,
) -> Result<Outcome, anyhow::Error> {
    let mut focus = focus(state);

    ctx.focus_outcome = focus.handle(event, Regular);

    try_flow!(state.calendar.handle(event, Regular));
    try_flow!(state.text1.handle(event, Regular));

    Ok(Outcome::Continue)
}
