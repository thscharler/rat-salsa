use crate::mini_salsa::{MiniSalsaState, layout_grid, mock_init, run_ui, setup_logging};
use log::warn;
use pure_rust_locales::Locale;
use rat_event::{HandleEvent, Regular, event_flow};
use rat_event::{Outcome, ct_event};
use rat_focus::{FocusBuilder, HasFocus};
use rat_text::HasScreenCursor;
use rat_text::number_input::{NumberInput, NumberInputState};
use rat_theme4::StyleName;
use ratatui_core::buffer::Buffer;
use ratatui_core::layout::{Constraint, Layout, Rect};
use ratatui_core::style::{Style, Stylize};
use ratatui_core::text::Line;
use ratatui_core::widgets::{StatefulWidget, Widget};
use ratatui_crossterm::crossterm::event::Event;
use ratatui_widgets::block::Block;
use ratatui_widgets::paragraph::Paragraph;
use std::fmt;

mod mini_salsa;

fn main() -> Result<(), anyhow::Error> {
    setup_logging()?;

    let mut state = State {
        info: true,
        mask_idx: 0,
        number: Default::default(),
        loc_idx: 0,
    };

    run_ui("textmask1", mock_init, event, render, &mut state)
}

struct State {
    pub(crate) info: bool,
    pub(crate) number: NumberInputState,
    pub(crate) loc_idx: usize,
    pub(crate) mask_idx: usize,
}

fn render(
    buf: &mut Buffer,
    area: Rect,
    ctx: &mut MiniSalsaState,
    state: &mut State,
) -> Result<(), anyhow::Error> {
    let ll: [[Rect; 6]; 4] = layout_grid(
        area,
        Layout::horizontal([
            Constraint::Length(30),
            Constraint::Length(30),
            Constraint::Length(1),
            Constraint::Length(30),
        ]),
        Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(3),
            Constraint::Fill(1),
            Constraint::Length(1),
            Constraint::Length(1),
        ]),
    );

    NumberInput::new()
        .block(Block::bordered().style(ctx.theme.style_style(Style::INPUT)))
        .style(ctx.theme.style_style(Style::INPUT))
        .focus_style(ctx.theme.style_style(Style::INPUT_FOCUS))
        .select_style(ctx.theme.style_style(Style::INPUT_SELECT))
        .render(ll[1][2], buf, &mut state.number);

    if let Some((cx, cy)) = state.number.screen_cursor() {
        ctx.cursor = Some((cx, cy));
    }

    let info_area = Rect::new(ll[0][1].x + 1, ll[0][1].y + 1, ll[0][1].width - 2, 1);
    let info = Line::from("F2 next mask").black().on_cyan();
    info.render(info_area, buf);

    let mask_area = Rect::new(ll[0][2].x + 1, ll[0][2].y + 2, ll[0][2].width - 2, 1);
    let mask = Line::from(state.number.widget.mask()).black().on_cyan();
    mask.render(mask_area, buf);

    if state.info {
        use fmt::Write;
        let mut stats = String::new();
        _ = writeln!(&mut stats);
        _ = writeln!(&mut stats, "cursor: {:?}", state.number.cursor(),);
        _ = writeln!(&mut stats, "anchor: {:?}", state.number.anchor());

        _ = writeln!(&mut stats, "navig: {:?}", state.number.navigable());

        let sel = state.number.selection();
        _ = writeln!(&mut stats, "selection: {:?}", sel.clone());
        _ = writeln!(
            &mut stats,
            "curr-sec: {:?}",
            state.number.widget.section_range(state.number.cursor())
        );
        _ = writeln!(
            &mut stats,
            "prev-sec: {:?}",
            state.number.widget.prev_section_range(sel.start)
        );
        _ = writeln!(
            &mut stats,
            "next-sec: {:?}",
            state.number.widget.next_section_range(sel.end)
        );

        _ = writeln!(&mut stats, "fmt: {:?}", state.number.format(),);
        _ = writeln!(&mut stats, "loc: {:?}", state.number.locale());
        _ = writeln!(&mut stats, "mask: {:?}", state.number.widget.mask(),);
        _ = writeln!(&mut stats, "text: {:?}", state.number.widget.text(),);

        let lx = ll[3][1].union(ll[3][2]).union(ll[3][3]).union(ll[3][4]);
        Paragraph::new(stats).render(lx, buf);
    }

    let ccursor = state.number.selection();
    ctx.status[0] = format!("{}-{}", ccursor.start, ccursor.end);

    Ok(())
}

fn event(
    event: &Event,
    ctx: &mut MiniSalsaState,
    state: &mut State,
) -> Result<Outcome, anyhow::Error> {
    let mut focus = {
        let mut fb = FocusBuilder::default();
        fb.widget(&state.number);
        fb.build()
    };
    ctx.focus_outcome = focus.handle(event, Regular);

    event_flow!(state.number.handle(event, Regular));

    match event {
        ct_event!(key press ALT-'0') => event_flow!({
            state.info = !state.info;
            Outcome::Changed
        }),
        ct_event!(keycode press F(2)) => event_flow!(next_mask(state)),
        ct_event!(keycode press SHIFT-F(2)) => event_flow!(prev_mask(state)),
        ct_event!(keycode press F(3)) => event_flow!(next_loc(state)),
        ct_event!(keycode press SHIFT-F(3)) => event_flow!(prev_loc(state)),
        _ => {}
    }

    Ok(Outcome::Continue)
}

static MASKS: [&str; 5] = ["#", "###", "##0", "##0.00", "$ ##0.00"];
static LOCALES: [Locale; 5] = [
    Locale::POSIX,
    Locale::de_AT,
    Locale::en_US,
    Locale::ar_BH,
    Locale::zh_CN,
];

fn next_mask(state: &mut State) -> Outcome {
    state.mask_idx = (state.mask_idx + 1) % MASKS.len();
    match state
        .number
        .set_format_loc(MASKS[state.mask_idx], LOCALES[state.loc_idx])
    {
        Ok(_) => {}
        Err(e) => {
            warn!("{:?}", e)
        }
    };
    Outcome::Changed
}

fn prev_mask(state: &mut State) -> Outcome {
    if state.mask_idx == 0 {
        state.mask_idx = MASKS.len() - 1;
    } else {
        state.mask_idx -= 1;
    }

    match state
        .number
        .set_format_loc(MASKS[state.mask_idx], LOCALES[state.loc_idx])
    {
        Ok(_) => {}
        Err(e) => {
            warn!("{:?}", e)
        }
    };
    Outcome::Changed
}

fn next_loc(state: &mut State) -> Outcome {
    state.loc_idx = (state.loc_idx + 1) % LOCALES.len();
    match state
        .number
        .set_format_loc(MASKS[state.mask_idx], LOCALES[state.loc_idx])
    {
        Ok(_) => {}
        Err(e) => {
            warn!("{:?}", e)
        }
    };
    Outcome::Changed
}

fn prev_loc(state: &mut State) -> Outcome {
    if state.loc_idx == 0 {
        state.loc_idx = LOCALES.len() - 1;
    } else {
        state.loc_idx -= 1;
    }

    match state
        .number
        .set_format_loc(MASKS[state.mask_idx], LOCALES[state.loc_idx])
    {
        Ok(_) => {}
        Err(e) => {
            warn!("{:?}", e)
        }
    };
    Outcome::Changed
}
