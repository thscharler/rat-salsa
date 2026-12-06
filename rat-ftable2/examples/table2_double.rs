//!
//! Example for [TableDataIter] used with [StatefulWidget]
//!

use crate::mini_salsa::{MiniSalsaState, run_ui, setup_logging};
use anyhow::Error;
use format_num_pattern::NumberFormat;
use rat_event::{HandleEvent, Regular, event_flow};
use rat_focus::{Focus, FocusBuilder, FocusFlag};
use rat_ftable2::event::Outcome;
use rat_ftable2::{Table, TableState};
use rat_scrolled::{Scroll, ScrollStyle};
use rat_theme4::StyleName;
use rat_theme4::theme::SalsaTheme;
use ratatui_core::buffer::Buffer;
use ratatui_core::layout::{Constraint, Layout, Rect};
use ratatui_core::style::Style;
use ratatui_core::widgets::{StatefulWidget, Widget};
use ratatui_crossterm::crossterm::event::Event;
use ratatui_widgets::block::Block;
use ratatui_widgets::borders::BorderType;
use std::time::SystemTime;

mod data;
mod mini_salsa;
mod widget;

fn main() -> Result<(), Error> {
    setup_logging()?;

    let mut state = State {
        table_data: data::DATA
            .iter()
            .map(|v| Sample {
                text: *v,
                num1: rand::random(),
                num2: rand::random(),
                check: rand::random(),
            })
            .take(100_000)
            .collect(),
        table2_data: data::DATA
            .iter()
            .map(|v| Other {
                text: *v,
                num1: rand::random(),
            })
            .take(100_000)
            .collect(),
        table: Default::default(),
        table2: Default::default(),
    };

    run_ui("iter", init, event, render, &mut state)
}

struct Sample {
    text: &'static str,
    num1: f32,
    num2: f32,
    check: bool,
}

struct Other {
    text: &'static str,
    num1: f32,
}

struct State {
    table_data: Vec<Sample>,
    table2_data: Vec<Other>,
    table: TableState,
    table2: TableState,
}

fn init(_ctx: &mut MiniSalsaState, state: &mut State) -> Result<(), Error> {
    focus(state).focus(&state.table);
    state.table.select(Some(0));
    Ok(())
}

fn render(
    buf: &mut Buffer,
    area: Rect,
    ctx: &mut MiniSalsaState,
    state: &mut State,
) -> Result<(), Error> {
    let l0 = Layout::horizontal([
        Constraint::Percentage(50), //
        Constraint::Percentage(50),
    ])
    .split(area);

    let mut row_fmt = NumberFormat::new("000000").expect("fmt");
    let mut num1_fmt = NumberFormat::new("####0.00").expect("fmt");
    let mut num2_fmt = NumberFormat::new("####0.00").expect("fmt");

    let tt = SystemTime::now();
    Table::default()
        .data(state.table_data.iter())
        .widths([
            Constraint::Length(6),
            Constraint::Length(20),
            Constraint::Length(15),
            Constraint::Length(15),
            Constraint::Length(3),
        ])
        .render_cell(0, |_v, area, buf, ctx| {
            row_fmt.fmt_u_str(ctx.row).render(area, buf)
        })
        .render_cell(1, |v, area, buf, _ctx| {
            v.text.render(area, buf) //
        })
        .render_cell(2, |v, area, buf, _ctx| {
            num1_fmt.fmt_u_str(v.num1).render(area, buf)
        })
        .render_cell(3, |v, area, buf, _ctx| {
            num2_fmt.fmt_u_str(v.num2).render(area, buf)
        })
        .render_cell(4, |v, area, buf, _ctx| {
            let cc = if v.check { "\u{2622}" } else { "\u{2623}" };
            cc.render(area, buf);
        })
        .column_spacing(1)
        .header(vec!["Nr", "Text", "Val1", "Val2", "State"])
        .footer(vec!["a", "b", "c", "d", "e"])
        .block(
            Block::bordered()
                .border_type(BorderType::Rounded)
                .title("tabledata-iter"),
        )
        .vscroll(Scroll::new())
        .styles(table(&ctx.theme))
        .render(l0[0], buf, &mut state.table);
    let t0 = tt.elapsed();

    let tt = SystemTime::now();
    Table::new()
        .data(state.table2_data.iter())
        .widths([Constraint::Length(15), Constraint::Length(8)])
        .render_cell(0, |v, a, b, _c| v.text.render(a, b))
        .render_cell(1, |v, a, b, _c| format!("{}", v.num1).as_str().render(a, b))
        .header(vec!["Nr", "Text"])
        .block(
            Block::bordered()
                .border_type(BorderType::Rounded)
                .title("second table"),
        )
        .vscroll(Scroll::new())
        .styles(table(&ctx.theme))
        .render(l0[1], buf, &mut state.table2);
    let t1 = tt.elapsed();

    ctx.status[0] = format!("{:?} {:?}", t0, t1);

    Ok(())
}

fn table(th: &SalsaTheme) -> rat_ftable2::TableStyle {
    rat_ftable2::TableStyle {
        style: th.style(Style::CONTAINER_BASE),
        select_row: Some(th.style(Style::SELECT)),
        show_row_focus: true,
        focus_style: Some(th.style(Style::FOCUS)),
        border_style: Some(th.style(Style::CONTAINER_BORDER_FG)),
        scroll: Some(scroll(th)),
        header: Some(th.style(Style::HEADER)),
        footer: Some(th.style(Style::FOOTER)),
        ..Default::default()
    }
}

fn scroll(th: &SalsaTheme) -> ScrollStyle {
    ScrollStyle {
        thumb_style: Some(th.style(Style::CONTAINER_BORDER_FG)),
        track_style: Some(th.style(Style::CONTAINER_BORDER_FG)),
        min_style: Some(th.style(Style::CONTAINER_BORDER_FG)),
        begin_style: Some(th.style(Style::CONTAINER_ARROW_FG)),
        end_style: Some(th.style(Style::CONTAINER_ARROW_FG)),
        ..Default::default()
    }
}

fn focus(state: &mut State) -> Focus {
    let mut fb = FocusBuilder::new(None);
    fb.widget(&state.table);
    fb.widget(&state.table2);
    fb.widget(&FocusFlag::new());
    fb.build()
}

fn event(event: &Event, ctx: &mut MiniSalsaState, state: &mut State) -> Result<Outcome, Error> {
    ctx.focus = Some(focus(state));
    ctx.handle_focus(event);

    event_flow!(state.table.handle(event, Regular));
    event_flow!(state.table2.handle(event, Regular));

    Ok(Outcome::Continue)
}
