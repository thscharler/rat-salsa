use crate::mini_salsa::{MiniSalsaState, mock_init, run_ui, setup_logging};
use rat_event::{ct_event, event_flow};
use rat_widget::event::Outcome;
use rat_widget::hover::{Hover, HoverState};
use ratatui_core::buffer::Buffer;
use ratatui_core::layout::Rect;
use ratatui_core::style::Style;
use ratatui_core::widgets::StatefulWidget;
use ratatui_crossterm::crossterm::event::Event;

mod mini_salsa;

fn main() -> Result<(), anyhow::Error> {
    setup_logging()?;

    let mut state = State {
        hover: Default::default(),
    };

    run_ui("link1", mock_init, event, render, &mut state)
}

struct State {
    hover: HoverState,
}

fn render(
    buf: &mut Buffer,
    area: Rect,
    ctx: &mut MiniSalsaState,
    state: &mut State,
) -> Result<(), anyhow::Error> {
    deep_down_in_render(buf, area, ctx, state)?;

    // finally render hover. clip to area.
    Hover::new().render(area, buf, &mut state.hover);

    Ok(())
}

fn deep_down_in_render(
    _buf: &mut Buffer,
    _area: Rect,
    _ctx: &mut MiniSalsaState,
    state: &mut State,
) -> Result<(), anyhow::Error> {
    // just do something ...
    if let Some(hover_buf) = &mut state.hover.hover_buf {
        hover_buf.set_style(hover_buf.area, Style::new().on_red());
    }
    Ok(())
}

fn event(
    event: &Event,
    _ctx: &mut MiniSalsaState,
    state: &mut State,
) -> Result<Outcome, anyhow::Error> {
    match event {
        ct_event!(mouse moved for x,y) => event_flow!({
            state.hover.buffer_mut(Rect::new(*x, *y, 10, 5));
            Outcome::Changed
        }),
        _ => {}
    }
    Ok(Outcome::Continue)
}
