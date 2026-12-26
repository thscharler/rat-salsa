use crate::mini_salsa::{MiniSalsaState, fill_buf_area, run_ui, setup_logging};
use crate::text_samples::{
    add_range_styles, sample_bosworth_1, sample_irish, sample_long, sample_lorem_ipsum,
    sample_medium, sample_rust, sample_scott_1,
};
use log::debug;
use rat_theme4::palette::Colors;
use rat_theme4::{StyleName, WidgetStyle};
use rat_vim2::vi_status::VIStatus;
use rat_vim2::{STYLE_FIND, STYLE_MATCHES, VI};
use rat_widget::event::{HandleEvent, Outcome, Regular, ct_event, event_flow};
use rat_widget::focus::FocusBuilder;
use rat_widget::line_number::{LineNumberState, LineNumbers};
use rat_widget::list::{List, ListState, ListStyle};
use rat_widget::scrolled::{Scroll, ScrollbarPolicy};
use rat_widget::text::{HasScreenCursor, TextPosition, upos_type};
use rat_widget::textarea::{TextArea, TextAreaState, TextWrap};
use rat_widget::util::revert_style;
use ratatui_core::buffer::Buffer;
use ratatui_core::layout::{Constraint, Layout, Rect};
use ratatui_core::style::Style;
use ratatui_core::widgets::{StatefulWidget, Widget};
use ratatui_crossterm::crossterm::ExecutableCommand;
use ratatui_crossterm::crossterm::cursor::SetCursorStyle;
use ratatui_crossterm::crossterm::event::Event;
use ratatui_widgets::block::{Block, Padding};
use ratatui_widgets::paragraph::Paragraph;
use ropey::Rope;
use std::fs::File;
use std::io::{BufReader, stdout};
use std::time::{Duration, SystemTime};

mod mini_salsa;
mod text_samples;

fn main() -> Result<(), anyhow::Error> {
    setup_logging()?;

    let mut state = State {
        line_nr: true,
        relative_line_nr: false,
        textarea_vim: Default::default(),
        textarea: Default::default(),
        line_numbers: Default::default(),
        list: Default::default(),
        render_dur: Default::default(),
        event_dur: Default::default(),
        help: false,
    };
    state.textarea.focus.set(true);
    state.textarea.set_auto_indent(false);
    state.textarea.set_text_wrap(TextWrap::Word(2));
    state.textarea.clear();

    run_ui(
        "vi core",
        |ctx, _| {
            stdout().execute(SetCursorStyle::BlinkingBlock)?;
            ctx.hide_timing = true;
            Ok(())
        },
        event,
        render,
        &mut state,
    )
}

struct State {
    pub line_nr: bool,
    pub relative_line_nr: bool,
    pub textarea_vim: VI,
    pub textarea: TextAreaState,
    pub line_numbers: LineNumberState,

    pub list: ListState,

    pub render_dur: Duration,
    pub event_dur: Duration,

    pub help: bool,
}

#[allow(dead_code)]
fn render(
    buf: &mut Buffer,
    area: Rect,
    ctx: &mut MiniSalsaState,
    state: &mut State,
) -> Result<(), anyhow::Error> {
    let l_vert = Layout::vertical([
        Constraint::Length(1),
        Constraint::Fill(1),
        Constraint::Length(1),
    ])
    .split(area);

    let line_number_width = if state.line_nr {
        LineNumbers::width_for(state.textarea.vertical_offset(), 0, (0, 1), 0)
    } else {
        1
    };

    let l_hori = Layout::horizontal([
        Constraint::Length(0),
        Constraint::Length(line_number_width),
        Constraint::Fill(1),
        Constraint::Length(35),
    ])
    .split(l_vert[1]);

    let textarea = TextArea::new()
        .vscroll(Scroll::new().scroll_by(1).policy(ScrollbarPolicy::Always))
        .hscroll(Scroll::new().policy(ScrollbarPolicy::Collapse))
        .style(ctx.theme.style_style(Style::DOCUMENT_BASE))
        .set_horizontal_max_offset(256)
        .text_style([
            Style::new().red(),
            Style::new().underlined(),
            Style::new().green(),
            Style::new().on_yellow(),
        ])
        .text_style_idx(
            STYLE_MATCHES,
            ctx.theme
                .p
                .normal_contrast(ctx.theme.p.color(Colors::BlueGreen, 1)),
        )
        .text_style_idx(
            STYLE_FIND,
            ctx.theme
                .p
                .normal_contrast(ctx.theme.p.color(Colors::Green, 1)),
        );
    let t = SystemTime::now();
    textarea.render(l_hori[2], buf, &mut state.textarea);
    state.render_dur = t.elapsed().expect("timinig");

    let mut status_area = l_hori[1].union(l_hori[2]);
    status_area.y = l_vert[2].y;
    status_area.height = l_vert[2].height;

    let normal_style = ctx
        .theme
        .p
        .high_contrast(ctx.theme.p.color(Colors::LimeGreen, 1));
    let insert_style = ctx
        .theme
        .p
        .high_contrast(ctx.theme.p.color(Colors::Orange, 2));
    let visual_style = ctx
        .theme
        .p
        .high_contrast(ctx.theme.p.color(Colors::Yellow, 2));

    VIStatus::new()
        .style(ctx.theme.style(Style::STATUS_BASE))
        .normal_style(normal_style)
        .insert_style(insert_style)
        .visual_style(visual_style)
        .render(
            status_area,
            buf,
            &mut (&mut state.textarea, &mut state.textarea_vim),
        );

    if state.line_nr {
        let mut l_line = l_hori[1];
        // no autocorrection for hidden scrollbar.
        if state.textarea.hscroll.is_showing() {
            l_line.height -= 1;
        }
        LineNumbers::new()
            .margin((0, 1))
            .style(ctx.theme.style(Style::CONTAINER_BASE))
            .with_textarea(&state.textarea)
            .relative(state.relative_line_nr)
            .render(l_line, buf, &mut state.line_numbers);
    }

    let mut list_style: ListStyle = ctx.theme.style(WidgetStyle::LIST);
    list_style.style = revert_style(list_style.style);

    List::new([
        format!("mode     {:?}", state.textarea_vim.mode),
        format!("cmd      {:?}", state.textarea_vim.cmd_str),
        format!("cmd.stt  {:?}", state.textarea_vim.cmd_state),
        format!("exec     {:#?}", state.textarea_vim.exec_cmd),
        format!("rpt      {:#?}", state.textarea_vim.repeat_cmd),
        format!("rpt.tx   {:?}", state.textarea_vim.repeat_insert_text),
        format!("fnd.term {:#?}", state.textarea_vim.finds.term),
        format!("fnd.row  {:#?}", state.textarea_vim.finds.row),
        format!("fnd.dir  {:#?}", state.textarea_vim.finds.dir),
        format!("fnd.till {:#?}", state.textarea_vim.finds.till),
        format!("fnd.ix   {:#?}", state.textarea_vim.finds.idx),
        format!(
            "fnd.ls   {:#?}",
            state
                .textarea_vim
                .finds
                .list
                .iter()
                .map(|v| v.0.clone())
                .take(10)
                .collect::<Vec<_>>()
        ),
        format!("fnd.sync {:#?}", state.textarea_vim.finds.sync),
        format!(".*.term  {:#?}", state.textarea_vim.matches.term),
        format!(".*.dir   {:#?}", state.textarea_vim.matches.dir),
        format!(".*.tmp   {:#?}", state.textarea_vim.matches.tmp),
        format!(".*.ix    {:#?}", state.textarea_vim.matches.idx),
        format!(
            ".*.ls    {:#?}",
            state
                .textarea_vim
                .matches
                .list
                .iter()
                .map(|v| v.0.clone())
                .take(10)
                .collect::<Vec<_>>()
        ),
        format!(".*.sync  {:#?}", state.textarea_vim.matches.sync),
        format!("mk.marks {:#?}", state.textarea_vim.marks.list),
        format!("mk.ins   {:#?}", state.textarea_vim.marks.insert),
        format!("mk.anch  {:#?}", state.textarea_vim.marks.visual_anchor),
        format!("mk.lead  {:#?}", state.textarea_vim.marks.visual_lead),
        format!(
            "mk.chg   {:#?}",
            state
                .textarea_vim
                .marks
                .change
                .iter()
                .rev()
                .take(10)
                .collect::<Vec<_>>()
        ),
        format!("mk.c_ix  {:#?}", state.textarea_vim.marks.change_idx),
        format!(
            "mk.jmp   {:#?}",
            state
                .textarea_vim
                .marks
                .jump
                .iter()
                .rev()
                .take(10)
                .collect::<Vec<_>>()
        ),
        format!("mk.j_ix  {:#?}", state.textarea_vim.marks.jump_idx),
        format!("mk.sync  {:#?}", state.textarea_vim.marks.sync),
        format!("vi.blk   {:#?}", state.textarea_vim.visual.block),
        format!("vi.anch  {:#?}", state.textarea_vim.visual.anchor),
        format!("vi.lead  {:#?}", state.textarea_vim.visual.lead),
        format!(
            "vi.ls    {:#?}",
            state
                .textarea_vim
                .visual
                .list
                .iter()
                .map(|v| v.0.clone())
                .take(10)
                .collect::<Vec<_>>()
        ),
        format!("vi.sync  {:#?}", state.textarea_vim.visual.sync),
        format!("ynk.file {:#?}", state.textarea_vim.yank.file),
        format!("ynk.name {:#?}", state.textarea_vim.yank.named),
        format!("ynk.numb {:#?}", state.textarea_vim.yank.numbered),
        format!("tmp      {:#?}", state.textarea_vim.tmp),
    ])
    .varying_heights(true)
    .block(Block::new().padding(Padding::new(1, 0, 0, 0)))
    .scroll(Scroll::new())
    .styles(list_style)
    .render(l_hori[3], buf, &mut state.list);

    fill_buf_area(
        buf,
        l_vert[0],
        " ",
        ctx.theme
            .p
            .normal_contrast(ctx.theme.p.color(Colors::Blue, 7)),
    );
    format!(
        "F1 toggle help | Ctrl+Q quit | R{} | R{:.0?} | E{:.0?}",
        ctx.frame, state.render_dur, state.event_dur
    )
    .to_string()
    .render(l_vert[0], buf);

    let screen_cursor = if !state.help {
        state
            .textarea_vim
            .screen_cursor()
            .or(state.textarea.screen_cursor())
    } else {
        None
    };
    if let Some((cx, cy)) = screen_cursor {
        ctx.cursor = Some((cx, cy));
    }

    if state.help {
        fill_buf_area(
            buf,
            l_hori[2],
            " ",
            ctx.theme
                .p
                .normal_contrast(ctx.theme.p.color(Colors::BlueGreen, 0)),
        );
        Paragraph::new(
            r#"
    ** HELP **            
            
    ALT-1..8 Sample text
    ALT-l    open 'log.log'
    ALT-q    no wrap
    ALT-w    word wrap
    ALT-e    hard wrap
    ALT-c    show ctrl
    ALT-x    show breaks
    ALT-d    dump cache (to log)
    Alt-n    toggle line nr
    Alt-m    toggle absolute/relative line nr
"#,
        )
        .style(
            ctx.theme
                .p
                .normal_contrast(ctx.theme.p.color(Colors::BlueGreen, 0)),
        )
        .render(l_hori[2], buf);
    }

    ctx.status[0] = format!("wrap {:?}", state.textarea.text_wrap());

    Ok(())
}

fn focus(state: &mut State, ctx: &mut MiniSalsaState) {
    let mut ff = FocusBuilder::new(ctx.focus.take());
    ff.widget(&state.textarea);
    ff.widget(&state.list);
    ctx.focus = Some(ff.build());
}

fn event(
    event: &Event,
    ctx: &mut MiniSalsaState,
    state: &mut State,
) -> Result<Outcome, anyhow::Error> {
    focus(state, ctx);
    ctx.handle_focus(event);

    match event {
        ct_event!(keycode press F(1) ) => event_flow!({
            state.help = !state.help;
            Outcome::Changed
        }),
        _ => {}
    }

    if state.help {
        return Ok(Outcome::Continue);
    }

    event_flow!(state.list.handle(event, Regular));

    event_flow!({
        let t = SystemTime::now();
        let r = state.textarea.handle(event, &mut state.textarea_vim)?;
        state.event_dur = t.elapsed().expect("timing");
        r
    });

    event_flow!(match event {
        ct_event!(key press ALT-'1') => {
            state.textarea.clear();
            Outcome::Changed
        }
        ct_event!(key press ALT-'2') => {
            let (text, styles) = sample_scott_1();
            state.textarea.set_rope(text);
            add_range_styles(&mut state.textarea, styles);
            Outcome::Changed
        }
        ct_event!(key press ALT-'3') => {
            let (text, styles) = sample_irish();
            state.textarea.set_rope(text);
            add_range_styles(&mut state.textarea, styles);
            Outcome::Changed
        }
        ct_event!(key press ALT-'4') => {
            let (text, styles) = sample_rust();
            state.textarea.set_rope(text);
            add_range_styles(&mut state.textarea, styles);
            Outcome::Changed
        }
        ct_event!(key press ALT-'5') => {
            let (text, styles) = sample_lorem_ipsum();
            state.textarea.set_rope(text);
            add_range_styles(&mut state.textarea, styles);
            Outcome::Changed
        }
        ct_event!(key press ALT-'6') => {
            let (text, styles) = sample_bosworth_1();
            state.textarea.set_rope(text);
            add_range_styles(&mut state.textarea, styles);
            Outcome::Changed
        }
        ct_event!(key press ALT-'7') => {
            let (text, styles) = sample_medium();
            state.textarea.set_rope(text);
            add_range_styles(&mut state.textarea, styles);
            Outcome::Changed
        }
        ct_event!(key press ALT-'8') => {
            let (text, styles) = sample_long();
            state.textarea.set_rope(text);
            add_range_styles(&mut state.textarea, styles);
            Outcome::Changed
        }
        ct_event!(key press ALT-'h') => {
            let hhh = (state.textarea.rendered.height * 8 / 10) as upos_type;
            state.textarea.set_cursor(TextPosition::new(0, hhh), false);
            Outcome::Changed
        }
        ct_event!(key press ALT-'j') => {
            let hhh = (state.textarea.rendered.height * 2 / 10) as upos_type;
            let len = state.textarea.len_lines();
            state
                .textarea
                .set_cursor(TextPosition::new(0, len - hhh), false);
            Outcome::Changed
        }
        ct_event!(key press ALT-'l') => {
            let file = File::open("log.log")?;
            let buf = BufReader::new(file);
            let text = Rope::from_reader(buf)?;
            state.textarea.set_rope(text);
            Outcome::Changed
        }

        ct_event!(key press ALT-'n') => {
            state.line_nr = !state.line_nr;
            Outcome::Changed
        }
        ct_event!(key press ALT-'m') => {
            state.line_nr = true;
            state.relative_line_nr = !state.relative_line_nr;
            Outcome::Changed
        }

        ct_event!(key press ALT-'q') => {
            state.textarea.set_text_wrap(TextWrap::Shift);
            Outcome::Changed
        }
        ct_event!(key press ALT-'w') => {
            state.textarea.set_text_wrap(TextWrap::Word(9));
            Outcome::Changed
        }
        ct_event!(key press ALT-'e') => {
            state.textarea.set_text_wrap(TextWrap::Hard);
            Outcome::Changed
        }
        ct_event!(key press ALT-'c') => {
            state.textarea.set_show_ctrl(!state.textarea.show_ctrl());
            Outcome::Changed
        }
        ct_event!(key press ALT-'x') => {
            state.textarea.set_wrap_ctrl(!state.textarea.wrap_ctrl());
            Outcome::Changed
        }
        ct_event!(key press ALT-'d') => {
            debug!("{:#?}", state.textarea.value.cache());
            Outcome::Changed
        }
        _ => Outcome::Continue,
    });

    Ok(Outcome::Continue)
}
