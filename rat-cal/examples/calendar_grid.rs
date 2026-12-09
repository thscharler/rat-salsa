#![allow(dead_code)]

use crate::mini_salsa::text_input_mock::{TextInputMock, TextInputMockState, textinput_mock_style};
use crate::mini_salsa::{MiniSalsaState, layout_grid, mock_init, run_ui, setup_logging};
use chrono::{Datelike, Local, NaiveDate};
use pure_rust_locales::Locale;
use rat_cal::selection::RangeSelection;
use rat_cal::{Calendar, CalendarState, TodayPolicy};
use rat_event::{HandleEvent, Outcome, Regular, try_flow};
use rat_focus::{Focus, FocusBuilder};
use rat_theme4::WidgetStyle;
use ratatui_core::buffer::Buffer;
use ratatui_core::layout::{Alignment, Constraint, Direction, Flex, Layout, Rect};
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

    run_ui("calendar_grid_1", mock_init, event, render, &mut state)
}

struct State {
    calendar: CalendarState<12, RangeSelection>,
    text1: TextInputMockState,
}

impl State {
    fn new() -> Self {
        let mut s = Self {
            calendar: Default::default(),
            text1: Default::default(),
        };
        s.calendar.set_today_policy(TodayPolicy::Year);
        s.calendar.set_step(12);
        s.calendar.move_to_today();
        s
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
        Constraint::Fill(1), // calendar
        Constraint::Length(1),
        Constraint::Length(1), // mock text
        Constraint::Length(1), // selection
    ]);
    let l_h = Layout::horizontal([
        Constraint::Length(5),
        Constraint::Fill(1), // calendar
        Constraint::Length(5),
    ])
    .spacing(1);
    let l1 = layout_grid::<3, 7>(area, l_h, l_v);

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
        .render(l1[1][1], buf);

    Calendar::new()
        .grid(4, 3)
        .spacing(1, 0)
        .flex(Flex::SpaceEvenly, Flex::SpaceEvenly)
        .margin(0, 0)
        .direction(Direction::Vertical)
        .step(12)
        .today_policy(TodayPolicy::Year)
        .locale(Locale::de_AT_euro)
        .styles(ctx.theme.style(WidgetStyle::MONTH))
        .day_styles(&date_styles)
        .month_block(Block::bordered().borders(Borders::TOP))
        .render(l1[1][3], buf, &mut state.calendar);

    TextInputMock::default()
        .sample("some other widget")
        .styles(textinput_mock_style(&ctx.theme))
        .render(l1[1][5], buf, &mut state.text1);

    if let Some((start, end)) = state.calendar.selected() {
        Line::from(format!("selected {:?} - {:?}", start, end))
            .render(l1[1][6].union(l1[1][6]), buf);
    }

    Ok(())
}

fn focus(state: &State) -> Focus {
    let mut builder = FocusBuilder::default();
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
