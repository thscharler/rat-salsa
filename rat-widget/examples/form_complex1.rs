#![allow(dead_code)]

use crate::mini_salsa::endless_scroll::{EndlessScroll, EndlessScrollState};
use crate::mini_salsa::{MiniSalsaState, mock_init, run_ui, setup_logging};
use log::debug;
use rat_event::{HandleEvent, Regular, ct_event, event_flow};
use rat_focus::{Focus, FocusBuilder, FocusFlag, HasFocus};
use rat_menu::event::MenuOutcome;
use rat_menu::menuline::{MenuLine, MenuLineState};
use rat_theme4::WidgetStyle;
use rat_widget::event::{FormOutcome, Outcome};
use rat_widget::form::{Form, FormState};
use rat_widget::layout::{FormLabel, FormWidget, LayoutForm};
use rat_widget::splitter::{ResizeConstraint, Split, SplitState, SplitType};
use rat_widget::tabbed::{Tabbed, TabbedState};
use ratatui_core::buffer::Buffer;
use ratatui_core::layout::{Constraint, Flex, Layout, Rect};
use ratatui_core::style::Style;
use ratatui_core::widgets::StatefulWidget;
use ratatui_crossterm::crossterm::event::Event;
use ratatui_widgets::block::{Block, Padding};
use ratatui_widgets::borders::BorderType;

mod mini_salsa;

fn main() -> Result<(), anyhow::Error> {
    setup_logging()?;

    let mut state = State {
        flex: Default::default(),
        columns: 1,
        line_spacing: 1,
        form: FormState::default(),
        tab: Default::default(),
        tab_0: Default::default(),
        tab_1: Default::default(),
        tab_2: Default::default(),
        split: Default::default(),
        split_0: Default::default(),
        split_1: Default::default(),
        split_2: Default::default(),
        menu: Default::default(),
    };
    state.menu.focus.set(true);

    run_ui("form_complex", mock_init, event, render, &mut state)
}

struct Data {}

struct State {
    flex: Flex,
    columns: u8,
    line_spacing: u16,

    form: FormState<FocusFlag>,

    tab: TabbedState,
    tab_0: EndlessScrollState,
    tab_1: EndlessScrollState,
    tab_2: EndlessScrollState,

    split: SplitState,
    split_0: EndlessScrollState,
    split_1: EndlessScrollState,
    split_2: EndlessScrollState,

    menu: MenuLineState,
}

fn render(
    buf: &mut Buffer,
    area: Rect,
    ctx: &mut MiniSalsaState,
    state: &mut State,
) -> Result<(), anyhow::Error> {
    let l1 = Layout::vertical([
        Constraint::Length(1),
        Constraint::Fill(1),
        Constraint::Length(1),
        Constraint::Length(1),
    ])
    .split(area);

    let l2 = Layout::horizontal([
        Constraint::Length(3),
        Constraint::Fill(1),
        Constraint::Length(3),
    ])
    .split(l1[1]);

    // set up pager
    let form = Form::new() //
        .styles(ctx.theme.style(WidgetStyle::FORM));

    // maybe rebuild layout
    let layout_size = form.layout_size(l2[1]);

    if !state.form.valid_layout(layout_size) {
        let mut form = LayoutForm::new() //
            .padding(Padding::new(2, 2, 1, 1))
            .line_spacing(state.line_spacing)
            .columns(state.columns)
            .flex(Flex::Legacy);

        form.widget(
            state.tab.focus.clone(),
            FormLabel::Str("Tabs"),
            FormWidget::FillXStretchY(10),
        );
        form.widget(
            state.split.focus.clone(),
            FormLabel::Str("Split"),
            FormWidget::WideFillXStretchY(10),
        );

        state.form.set_layout(form.build_paged(layout_size));
    }

    // set current layout and prepare rendering.
    let mut form = form.into_buffer(l2[1], buf, &mut state.form);

    form.render_with_content(
        state.tab.focus(),
        || {
            Tabbed::new()
                .styles(ctx.theme.style(WidgetStyle::TABBED))
                .block(Block::bordered().border_type(BorderType::Rounded))
                .tab("Tab-1")
                .tab("Tab-2")
                .tab("Tab-3")
        },
        |_area, buf, tab_state| {
            match tab_state.selected() {
                Some(0) => {
                    EndlessScroll::new().min(0).render(
                        tab_state.widget_area,
                        buf,
                        &mut state.tab_0,
                    );
                }
                Some(1) => {
                    EndlessScroll::new().min(100).render(
                        tab_state.widget_area,
                        buf,
                        &mut state.tab_1,
                    );
                }
                Some(2) => {
                    EndlessScroll::new().min(200).render(
                        tab_state.widget_area,
                        buf,
                        &mut state.tab_2,
                    );
                }
                _ => {}
            }
            [&mut state.tab_0, &mut state.tab_1, &mut state.tab_2]
        },
        &mut state.tab,
    );

    let split_overlay = form.render_with_content2(
        state.split.focus(),
        || {
            Split::horizontal()
                .split_type(SplitType::Scroll)
                .styles(ctx.theme.style(WidgetStyle::SPLIT))
                .block(Block::bordered().border_type(BorderType::Rounded))
                .constraints([
                    Constraint::Max(15),
                    Constraint::Fill(1),
                    Constraint::Length(15),
                ])
                .resize_constraint(0, ResizeConstraint::Fixed)
                .resize_constraint(2, ResizeConstraint::Fixed)
                .into_widgets()
        },
        |_area, buf, split_state| {
            EndlessScroll::new().min(0).render(
                split_state.widget_areas[0],
                buf,
                &mut state.split_0,
            );
            EndlessScroll::new().min(100).render(
                split_state.widget_areas[1],
                buf,
                &mut state.split_1,
            );
            EndlessScroll::new().min(200).render(
                split_state.widget_areas[2],
                buf,
                &mut state.split_2,
            );

            [&mut state.split_0, &mut state.split_1, &mut state.split_2]
        },
        &mut state.split,
    );

    form.render_popup(state.split.focus(), || split_overlay, &mut state.split);

    MenuLine::new()
        .title("#.#")
        .item_parsed("_Flex|F2")
        .item_parsed("_Spacing|F3")
        .item_parsed("_Columns|F4")
        .item_parsed("_Quit")
        .styles(ctx.theme.style(WidgetStyle::MENU))
        .render(l1[3], buf, &mut state.menu);

    Ok(())
}

fn focus(state: &State) -> Focus {
    let mut fb = FocusBuilder::default();
    fb.widget(&state.menu);
    fb.widget(&state.tab);
    match state.tab.selected() {
        Some(0) => {
            fb.widget(&state.tab_0);
        }
        Some(1) => {
            fb.widget(&state.tab_1);
        }
        Some(2) => {
            fb.widget(&state.tab_2);
        }
        _ => {}
    }
    fb.widget(&state.split);
    fb.widget(&state.split_0);
    fb.widget(&state.split_1);
    fb.widget(&state.split_2);
    fb.build()
}

fn event(
    event: &Event,
    ctx: &mut MiniSalsaState,
    state: &mut State,
) -> Result<Outcome, anyhow::Error> {
    let mut focus = focus(state);
    ctx.focus_outcome = focus.handle(event, Regular);

    event_flow!(match state.form.handle(event, Regular) {
        FormOutcome::Page => {
            state.form.focus_first(&focus);
            Outcome::Changed
        }
        r => {
            state.form.show_focused(&focus);
            r.into()
        }
    });

    event_flow!(match event {
        ct_event!(keycode press F(1)) => {
            debug!("{:#?}", state.form.layout());
            Outcome::Unchanged
        }
        ct_event!(keycode press F(2)) => flip_flex(state),
        ct_event!(keycode press F(3)) => flip_spacing(state),
        ct_event!(keycode press F(4)) => flip_columns(state),
        _ => Outcome::Continue,
    });

    event_flow!(state.tab.handle(event, Regular));
    match state.tab.selected() {
        Some(0) => {
            event_flow!(state.tab_0.handle(event, Regular));
        }
        Some(1) => {
            event_flow!(state.tab_1.handle(event, Regular));
        }
        Some(2) => {
            event_flow!(state.tab_2.handle(event, Regular));
        }
        _ => {}
    }
    event_flow!(state.split.handle(event, Regular));
    event_flow!(state.split_0.handle(event, Regular));
    event_flow!(state.split_1.handle(event, Regular));
    event_flow!(state.split_2.handle(event, Regular));

    event_flow!(match state.menu.handle(event, Regular) {
        MenuOutcome::Activated(0) => flip_flex(state),
        MenuOutcome::Activated(1) => flip_spacing(state),
        MenuOutcome::Activated(2) => flip_columns(state),
        MenuOutcome::Activated(3) => {
            ctx.quit = true;
            Outcome::Changed
        }
        r => r.into(),
    });

    Ok(Outcome::Continue)
}

fn flip_flex(state: &mut State) -> Outcome {
    state.form.clear();
    state.flex = match state.flex {
        Flex::Legacy => Flex::Start,
        Flex::Start => Flex::End,
        Flex::End => Flex::Center,
        Flex::Center => Flex::SpaceBetween,
        Flex::SpaceBetween => Flex::SpaceAround,
        Flex::SpaceAround => Flex::SpaceEvenly,
        Flex::SpaceEvenly => Flex::Legacy,
    };
    Outcome::Changed
}

fn flip_spacing(state: &mut State) -> Outcome {
    state.form.clear();
    state.line_spacing = match state.line_spacing {
        0 => 1,
        1 => 2,
        2 => 3,
        _ => 0,
    };
    Outcome::Changed
}

fn flip_columns(state: &mut State) -> Outcome {
    state.form.clear();
    state.columns = match state.columns {
        1 => 2,
        2 => 3,
        3 => 4,
        4 => 5,
        _ => 1,
    };
    Outcome::Changed
}
