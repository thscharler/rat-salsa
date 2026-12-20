use rat_cal::Calendar;
use rat_event::{Dialog, Popup};
use rat_ftable::TableStyle;
use rat_ftable::event::TableOutcome;
use rat_menu::MenuStyle;
use rat_menu::event::MenuOutcome;
use rat_menu::menubar::{Menubar, MenubarState};
use rat_menu::menuline::{MenuLine, MenuLineState};
use rat_menu::popup_menu::{PopupMenu, PopupMenuState};
use rat_text::TextStyle;
use rat_text::date_input::{DateInput, DateInputState};
use rat_text::event::TextOutcome;
use rat_text::line_number::{LineNumberState, LineNumberStyle, LineNumbers};
use rat_text::number_input::{NumberInput, NumberInputState};
use rat_text::text_area::{TextArea, TextAreaState};
use rat_text::text_input::{TextInput, TextInputState};
use rat_text::text_input_mask::{MaskedInput, MaskedInputState};
use rat_widget::button::{Button, ButtonState, ButtonStyle};
use rat_widget::calendar::{CalendarState, CalendarStyle, Month, MonthState};
use rat_widget::checkbox::{Checkbox, CheckboxState, CheckboxStyle};
use rat_widget::choice::{Choice, ChoiceState, ChoiceStyle};
use rat_widget::clipper::{Clipper, ClipperBuffer, ClipperState, ClipperStyle};
use rat_widget::combobox::{Combobox, ComboboxState, ComboboxStyle};
use rat_widget::dialog_frame::{DialogFrame, DialogFrameState, DialogFrameStyle, DialogOutcome};
use rat_widget::event::{
    ButtonOutcome, CalOutcome, CheckOutcome, ChoiceOutcome, ComboboxOutcome, FileOutcome,
    FormOutcome, RadioOutcome, SliderOutcome, TabbedOutcome,
};
use rat_widget::event::{ConsumedEvent, HandleEvent, MouseOnly, Outcome, Regular};
use rat_widget::file_dialog::{FileDialog, FileDialogState, FileDialogStyle};
use rat_widget::focus::HasFocus;
use rat_widget::form::{Form, FormBuffer, FormState, FormStyle};
use rat_widget::hover::{Hover, HoverState};
use rat_widget::hyperlink::Hyperlink;
use rat_widget::list::{List, ListState, ListStyle};
use rat_widget::msgdialog::{MsgDialog, MsgDialogState, MsgDialogStyle};
use rat_widget::paired::Paired;
use rat_widget::paragraph::{Paragraph, ParagraphState, ParagraphStyle};
use rat_widget::radio::{Radio, RadioState, RadioStyle};
use rat_widget::reloc::RelocatableState;
use rat_widget::shadow::{Shadow, ShadowStyle};
use rat_widget::slider::{Slider, SliderState, SliderStyle};
use rat_widget::splitter::{Split, SplitState, SplitStyle};
use rat_widget::statusline::{StatusLine, StatusLineState, StatusLineStyle};
use rat_widget::statusline_stacked::StatusLineStacked;
use rat_widget::tabbed::{Tabbed, TabbedState, TabbedStyle};
use rat_widget::text::HasScreenCursor;
use rat_widget::view::{View, ViewBuffer, ViewState, ViewStyle};
use ratatui_core::buffer::Buffer;
use ratatui_core::layout::Rect;
use ratatui_core::style::Style;
use ratatui_core::widgets::StatefulWidget;
use ratatui_crossterm::crossterm::event::Event;
use ratatui_widgets::block::Block;
use std::fmt::Debug;
use std::io;

macro_rules! conform_widget {
    (CORE: $widget:ty, $state:ty, $style:ty) => {{
        let v = <$widget>::default();
        _ = v;
    }};
    (BASE: $widget:ty, $state:ty, $style:ty) => {{
        let mut v = <$widget>::default();

        // isa widget
        v = v.block(Block::default());
        v = v.styles(<$style>::default());
        v = v.style(Style::default());

        fn stateful_widget(_: &impl StatefulWidget<State = $state>) {}
        stateful_widget(&v);

        // rendering
        let mut state = <$state>::default();
        let mut buf = Buffer::default();
        <$widget>::default().render(Rect::new(0, 0, 0, 0), &mut buf, &mut state);
        assert_eq!(state.area, Rect::new(0, 0, 0, 0));

        let mut state = <$state>::default();
        let mut buf = Buffer::empty(Rect::new(5, 5, 15, 15));
        <$widget>::default().render(Rect::new(5, 5, 15, 15), &mut buf, &mut state);
        assert_eq!(state.area, Rect::new(5, 5, 15, 15));
    }};
    (BASE_TRAITS: $widget:ty, $state:ty, $style:ty) => {{
        conform_widget!(BASE: $widget, $state, $style);

        // traits
        let v = <$widget>::default();
        fn debug(_: &impl Debug) {}
        debug(&v);
        fn clone(_: &impl Clone) {}
        clone(&v);
    }};
    (WITH_POPUP: $widget:ty, $state:ty, $style:ty) => {{
        let mut v = <$widget>::default();

        // is a widget
        v = v.block(Block::default());
        v = v.styles(<$style>::default());
        v = v.style(Style::default());
        _ = v;

        // fn stateful_widget(_: &impl StatefulWidget<State = $state>) {}
        // stateful_widget(&v);
        //
        // // rendering
        // let mut state = <$state>::default();
        // let mut buf = Buffer::default();
        // <$widget>::default().render(Rect::new(0, 0, 0, 0), &mut buf, &mut state);
        // assert_eq!(state.area, Rect::new(0, 0, 0, 0));
        //
        // let mut state = <$state>::default();
        // let mut buf = Buffer::empty(Rect::new(5, 5, 15, 15));
        // <$widget>::default().render(Rect::new(5, 5, 15, 15), &mut buf, &mut state);
        // assert_eq!(state.area, Rect::new(5, 5, 15, 15));

        // traits
        let v = <$widget>::default();
        fn debug(_: &impl Debug) {}
        debug(&v);
        fn clone(_: &impl Clone) {}
        clone(&v);

        // dual widget
        let v = <$widget>::default();
        let (w1, w2) = v.into_widgets();

        fn widget(_: &impl StatefulWidget<State = $state>) {}
        widget(&w1);
        widget(&w2);
    }};
    (VALUE: $widget:ty, $state:ty, $style:ty) => {{
        conform_widget!(BASE_TRAITS: $widget, $state, $style);

        // width and height
        let _ = <$widget>::width;
        let _ = <$widget>::height;
    }};
    (VALUE_WITH_POPUP: $widget:ty, $state:ty, $style:ty) => {{
        conform_widget!(WITH_POPUP: $widget, $state, $style);

        // dual widget
        let v = <$widget>::default();
        let (w1, w2) = v.into_widgets();

        fn widget(_: &impl StatefulWidget<State = $state>) {}
        widget(&w1);
        widget(&w2);

        // width and height
        let _ = <$widget>::width;
        let _ = <$widget>::height;
    }};
    (FALLIBLE_VALUE: $widget:ty, $state:ty, $style:ty) => {{
        conform_widget!(VALUE: $widget, $state, $style);
    }};
    (INFERRED_VALUE: $widget:ty, $state:ty, $style:ty) => {{
        conform_widget!(VALUE: $widget, $state, $style);
    }};
    (INFERRED_FALLIBLE_VALUE: $widget:ty, $state:ty, $style:ty) => {{
        conform_widget!(VALUE: $widget, $state, $style);
    }};
    (CONTAINER: $widget:ty, $state:ty, $style:ty) => {{
        conform_widget!(BASE_TRAITS: $widget, $state, $style);
    }};
    (MULTI_CONTAINER: $widget:ty, $state:ty, $style:ty) => {{
        conform_widget!(BASE_TRAITS: $widget, $state, $style);
    }};
    (DIALOG: $widget:ty, $state:ty, $style:ty) => {{
        conform_widget!(BASE_TRAITS: $widget, $state, $style);
    }};
    (VIEW: $widget:ty, $state:ty, $style:ty) => {{
        let mut v = <$widget>::default();

        v = v.block(Block::default());
        v = v.styles(<$style>::default());
        v = v.style(Style::default());
        _ = v;

        let _ = <$widget>::layout_size;
        let _ = <$widget>::into_buffer;
    }};
}

macro_rules! conform_state {
    (CORE: $state:ty, $event:ident) => {{
        let v = <$state>::default();

        fn debug(_: &impl Debug) {}
        debug(&v);
        fn clone(_: &impl Clone) {}
        clone(&v);
        fn focus(_: &impl HasFocus) {}
        focus(&v);

        let _ = <$state>::new;
    }};
    (BASE: $state:ty, $event:ident, $outcome:ty) => {{
        conform_state!(CORE: $state, $event);

        _ = <$state>::new();
        _ = <$state>::named("some");
        let mut v = <$state>::default();
        _ = v.area;
        _ = v.inner;
        _ = v.non_exhaustive;

        fn relocatable(_: &impl RelocatableState) {}
        relocatable(&v);
        fn screen_cursor(_: &impl HasScreenCursor) {}
        screen_cursor(&v);

        fn consumed<T: ConsumedEvent>(_: T) {}
        let r = v.handle(&Event::FocusGained, MouseOnly);
        consumed(r);
        let r = v.handle(&Event::FocusGained, $event);
        consumed(r);

        fn consumed_type<T: ConsumedEvent>() -> T { unreachable!() }
        fn outcome_type<T: Into<Outcome>>() -> T { unreachable!() }
        _ = consumed_type::<$outcome>;
        _ = outcome_type::<$outcome>;
    }};
    (CONTAINER: $state:ty, $event:ident, $outcome:ty) => {{
        conform_state!(CORE: $state, $event);

        _ = <$state>::new();
        _ = <$state>::named("some");
        let mut v = <$state>::default();
        _ = v.area;
         // _ = v.inner;
        _ = v.widget_area; // diff
        _ = v.non_exhaustive;

        fn relocatable(_: &impl RelocatableState) {}
        relocatable(&v);
        fn screen_cursor(_: &impl HasScreenCursor) {}
        screen_cursor(&v);

        fn consumed<T: ConsumedEvent>(_: T) {}
        let r = v.handle(&Event::FocusGained, MouseOnly);
        consumed(r);
        let r = v.handle(&Event::FocusGained, $event);
        consumed(r);

        fn consumed_type<T: ConsumedEvent>() -> T { unreachable!() }
        fn outcome_type<T: Into<Outcome>>() -> T { unreachable!() }
        _ = consumed_type::<$outcome>;
        _ = outcome_type::<$outcome>;

    }};
    (MULTI_CONTAINER: $state:ty, $event:ident, $outcome:ty) => {{
        conform_state!(CORE: $state, $event);

        _ = <$state>::new();
        _ = <$state>::named("some");
        let mut v = <$state>::default();
        _ = v.area;
        _ = v.inner;
        _ = v.widget_areas; // diff
        _ = v.non_exhaustive;

        fn relocatable(_: &impl RelocatableState) {}
        relocatable(&v);
        fn screen_cursor(_: &impl HasScreenCursor) {}
        screen_cursor(&v);

        fn consumed<T: ConsumedEvent>(_: T) {}
        let r = v.handle(&Event::FocusGained, MouseOnly);
        consumed(r);
        let r = v.handle(&Event::FocusGained, $event);
        consumed(r);

        fn consumed_type<T: ConsumedEvent>() -> T { unreachable!() }
        fn outcome_type<T: Into<Outcome>>() -> T { unreachable!() }
        _ = consumed_type::<$outcome>;
        _ = outcome_type::<$outcome>;
    }};
    (DIALOG: $state:ty, $event:ident, $outcome:ty) => {{
        conform_state!(CORE: $state, $event);

        conform_state!(CORE: $state, $event);

        _ = <$state>::new();
        _ = <$state>::named("some");
        let mut v = <$state>::default();
        _ = v.area;
        _ = v.inner;
        _ = v.non_exhaustive;

        fn relocatable(_: &impl RelocatableState) {}
        relocatable(&v);
        fn screen_cursor(_: &impl HasScreenCursor) {}
        screen_cursor(&v);

        fn consumed<T: ConsumedEvent>(_: T) {}
        // let r = v.handle(&Event::FocusGained, MouseOnly);
        // consumed(r);
        let r = v.handle(&Event::FocusGained, $event);
        consumed(r);

        fn consumed_type<T: ConsumedEvent>() -> T { unreachable!() }
        fn outcome_type<T: Into<Outcome>>() -> T { unreachable!() }
        _ = consumed_type::<$outcome>;
        _ = outcome_type::<$outcome>;
    }};
    (POPUP: $state:ty, $event:ident, $outcome:ty) => {{
        conform_state!(CORE: $state, $event);

        _ = <$state>::new();
        _ = <$state>::named("some");
        let mut v = <$state>::default();
        _ = v.area;
        // _ = v.inner;
        _ = v.popup;// diff
        _ = <$state>::is_active;// diff
        _ = <$state>::set_active;// diff
        _ = <$state>::flip_active;// diff
        _ = v.non_exhaustive;

        fn relocatable(_: &impl RelocatableState) {}
        relocatable(&v);
        fn screen_cursor(_: &impl HasScreenCursor) {}
        screen_cursor(&v);

        fn consumed<T: ConsumedEvent>(_: T) {}
        let r = v.handle(&Event::FocusGained, MouseOnly);
        consumed(r);
        let r = v.handle(&Event::FocusGained, $event);
        consumed(r);

        fn consumed_type<T: ConsumedEvent>() -> T { unreachable!() }
        fn outcome_type<T: Into<Outcome>>() -> T { unreachable!() }
        _ = consumed_type::<$outcome>;
        _ = outcome_type::<$outcome>;
    }};
    (WITH_POPUP: $state:ty, $event:ident, $outcome:ty) => {{
        conform_state!(BASE: $state, $event, $outcome);
    }};
    (VALUE: $state:ty, $event:ident, $outcome:ty) => {{
        conform_state!(BASE: $state, $event, $outcome);

        // value
        let mut v = <$state>::default();

        let val = v.value();
        _ = v.set_value(val);
        v.clear();

        let _ = v.inner;
    }};
    (VALUE_WITH_POPUP: $state:ty, $event:ident, $outcome:ty) => {{
        conform_state!(BASE: $state, $event, $outcome);

        let mut v = <$state>::default();

        let val = v.value();
        _ = v.set_value(val);
        v.clear();

        let _ = v.inner;
    }};
    (FALLIBLE_VALUE: $state:ty, $event:ident, $outcome:ty) => {{
        conform_state!(BASE: $state, $event, $outcome);

        let mut v = <$state>::default();

        let val = v.value().unwrap_or_default();
        _ = v.set_value(val);
        v.clear();

        let _ = v.inner;
    }};
    (INFERRED_VALUE: $state:ty, $value_type:ty, $outcome:ty, $event:ident) => {{
        conform_state!(BASE: $state, $event, $outcome);

        let mut v = <$state>::default();

        let val: $value_type = v.value();
        _ = v.set_value(val);
        v.clear();

        let _ = v.inner;
    }};
    (INFERRED_FALLIBLE_VALUE: $state:ty, $value_type:ty, $outcome:ty, $event:ident) => {{
        conform_state!(BASE: $state, $event, $outcome);

        let mut v = <$state>::default();

        let val: $value_type = v.value().unwrap_or_default();
        _ = v.set_value(val);
        v.clear();

        let _ = v.inner;
    }};
}

macro_rules! conform_view_buffer {
    (VIEW: $widget:ty, $state:ty, $style:ty) => {{
        let _ = <$widget>::buffer;
    }};
}

macro_rules! conform_event_fn {
    ($module:path : $state:ty, $outcome:ty) => {{
        use $module as tmod;

        let mut v = <$state>::default();
        let _: $outcome = tmod::handle_events(&mut v, true, &Event::FocusGained);
        let _: $outcome = tmod::handle_mouse_events(&mut v, &Event::FocusGained);
    }};
}

macro_rules! conform_dialog_event_fn {
    ($module:path : $state:ty, $outcome:ty) => {{
        use $module as tmod;

        let mut v = <$state>::default();
        let _: $outcome = tmod::handle_events(&mut v, &Event::FocusGained);
    }};
}

macro_rules! conform_style {
    (CORE: $style:ty) => {{
        let v = <$style>::default();
        _ = v.clone();
        _ = v.non_exhaustive;
    }};
    (BLOCK: $style:ty) => {{
        conform_style!(CORE: $style);

        let mut v = <$style>::default();
        v.border_style = Some(Style::default());
        v.title_style = Some(Style::default());
        v.block = Some(Block::default());
    }};
}

#[test]
fn conform() {
    // button
    conform_style!(BLOCK: ButtonStyle);
    conform_state!(BASE: ButtonState, Regular, ButtonOutcome);
    conform_widget!(BASE_TRAITS: Button, ButtonState, ButtonStyle);
    conform_event_fn!(rat_widget::button : ButtonState, ButtonOutcome);

    // calendar
    conform_style!(BLOCK: CalendarStyle);

    // conform_event_fn!(rat_widget::calendar::selection : CalendarState<3, rat_cal::selection::NoSelection>, CalOutcome);
    // conform_event_fn!(rat_widget::calendar::selection : CalendarState<3, rat_cal::selection::SingleSelection>, CalOutcome);
    // conform_event_fn!(rat_widget::calendar::selection : CalendarState<3, rat_cal::selection::RangeSelection>, CalOutcome);

    conform_widget!(BASE_TRAITS: Calendar<3, rat_cal::selection::NoSelection>, CalendarState<3, rat_cal::selection::NoSelection>, CalendarStyle);
    conform_widget!(BASE_TRAITS: Calendar<3, rat_cal::selection::SingleSelection>, CalendarState<3, rat_cal::selection::SingleSelection>, CalendarStyle);
    conform_widget!(BASE_TRAITS: Calendar<3, rat_cal::selection::RangeSelection>, CalendarState<3, rat_cal::selection::RangeSelection>, CalendarStyle);

    conform_state!(BASE: CalendarState <3, rat_cal::selection::NoSelection>, Regular, CalOutcome);
    conform_state!(BASE: CalendarState <3, rat_cal::selection::SingleSelection>, Regular, CalOutcome);
    conform_state!(BASE: CalendarState <3, rat_cal::selection::RangeSelection>, Regular, CalOutcome);

    conform_widget!(BASE_TRAITS: Month<rat_cal::selection::NoSelection>, MonthState<rat_cal::selection::NoSelection>, CalendarStyle);
    conform_widget!(BASE_TRAITS: Month<rat_cal::selection::SingleSelection>, MonthState<rat_cal::selection::SingleSelection>, CalendarStyle);
    conform_widget!(BASE_TRAITS: Month<rat_cal::selection::RangeSelection>, MonthState<rat_cal::selection::RangeSelection>, CalendarStyle);

    // conform_event_fn!(rat_widget::calendar::selection : Month<rat_cal::selection::NoSelection>, CalOutcome);
    // conform_event_fn!(rat_widget::calendar::selection : Month<rat_cal::selection::SingleSelection>, CalOutcome);
    // conform_event_fn!(rat_widget::calendar::selection : Month<rat_cal::selection::RangeSelection>, CalOutcome);

    conform_state!(BASE: MonthState<rat_cal::selection::NoSelection>, Regular, CalOutcome);
    conform_state!(BASE: MonthState<rat_cal::selection::SingleSelection>, Regular, CalOutcome);
    conform_state!(BASE: MonthState<rat_cal::selection::RangeSelection>, Regular, CalOutcome);

    // checkbox
    conform_style!(BLOCK: CheckboxStyle);
    conform_state!(VALUE : CheckboxState, Regular, CheckOutcome);
    conform_event_fn!(rat_widget::checkbox : CheckboxState, CheckOutcome);
    conform_widget!(VALUE : Checkbox, CheckboxState, CheckboxStyle);

    // choice
    conform_style!(BLOCK: ChoiceStyle);
    conform_state!(VALUE_WITH_POPUP : ChoiceState, Popup, ChoiceOutcome);
    conform_event_fn!(rat_widget::choice : ChoiceState, ChoiceOutcome);
    conform_widget!(VALUE_WITH_POPUP : Choice, ChoiceState, ChoiceStyle);

    // clipper
    conform_style!(BLOCK: ClipperStyle);
    conform_state!(CONTAINER: ClipperState, Regular, Outcome);
    conform_event_fn!(rat_widget::clipper : ClipperState, Outcome);
    conform_widget!(VIEW: Clipper, ClipperState, ClipperStyle);
    conform_view_buffer!(VIEW : ClipperBuffer<usize>, ClipperState, ClipperStyle);

    // choice
    conform_style!(CORE: ChoiceStyle);
    conform_state!(VALUE_WITH_POPUP : ChoiceState, Popup, ChoiceOutcome);
    conform_event_fn!(rat_widget::choice : ChoiceState, ChoiceOutcome);
    conform_widget!(VALUE_WITH_POPUP : Choice, ChoiceState, ChoiceStyle);

    // combobox
    conform_style!(CORE: ComboboxStyle);
    conform_state!(VALUE_WITH_POPUP : ComboboxState, Popup, ComboboxOutcome);
    conform_event_fn!(rat_widget::combobox : ComboboxState, ComboboxOutcome);
    conform_widget!(VALUE_WITH_POPUP : Combobox, ComboboxState, ComboboxStyle);

    // date-input
    conform_style!(BLOCK: TextStyle);
    conform_state!(FALLIBLE_VALUE : DateInputState, Regular, TextOutcome);
    conform_event_fn!(rat_widget::date_input : DateInputState, TextOutcome);
    conform_widget!(FALLIBLE_VALUE : DateInput, DateInputState, TextStyle);

    // dialog-frame
    conform_style!(BLOCK: DialogFrameStyle);
    conform_state!(CONTAINER: DialogFrameState, Dialog, DialogOutcome);
    conform_event_fn!(rat_widget::dialog_frame : DialogFrameState, DialogOutcome);
    conform_widget!(CONTAINER: DialogFrame, DialogFrameState, DialogFrameStyle);

    // file-dialog
    conform_style!(BLOCK: FileDialogStyle);
    conform_state!(DIALOG: FileDialogState, Dialog, FileOutcome);
    conform_dialog_event_fn!(rat_widget::file_dialog : FileDialogState, Result<FileOutcome, io::Error>);
    conform_widget!(DIALOG: FileDialog, FileDialogState, FileDialogStyle);

    // form
    conform_style!(BLOCK: FormStyle);
    conform_state!(CONTAINER: FormState, Regular, FormOutcome);
    conform_event_fn!(rat_widget::form : FormState, FormOutcome);
    conform_widget!(VIEW: Form, FormState, FormStyle);
    conform_view_buffer!(VIEW : FormBuffer<usize>, FormState, FormStyle);

    // hover
    conform_state!(CORE : HoverState, Popup);
    conform_widget!(CORE : Hover, FormState, HoverStyle);

    // hyperlink
    conform_widget!(CORE : Hyperlink, FormState, HoverStyle);

    // line-number
    conform_style!(CORE: LineNumberStyle);
    conform_state!(BASE: LineNumberState, Regular, Outcome);
    conform_widget!(BASE: LineNumbers, LineNumberState, LineNumberStyle);

    // list
    conform_style!(BLOCK: ListStyle);
    conform_state!(BASE : ListState, Regular, Outcome);
    conform_event_fn!(rat_widget::list : ListState, Outcome);
    conform_widget!(BASE : List, ListState, ListStyle);

    // menu
    conform_style!(CORE: MenuStyle);
    conform_state!(WITH_POPUP: MenubarState, Regular, MenuOutcome);
    conform_event_fn!(rat_widget::menu::menubar : MenubarState, MenuOutcome);
    conform_widget!(WITH_POPUP: Menubar, MenubarState, MenuStyle);

    conform_state!(BASE: MenuLineState, Regular, MenuOutcome);
    conform_event_fn!(rat_widget::menu::menuline : MenuLineState, MenuOutcome);
    conform_widget!(BASE: MenuLine, MenuLineState, MenuStyle);

    conform_state!(POPUP: PopupMenuState, Regular, MenuOutcome);
    conform_event_fn!(rat_widget::menu::popup_menu : PopupMenuState, MenuOutcome);
    conform_widget!(CORE: PopupMenu, PopupMenuState, MenuStyle);

    // msgdialog
    conform_style!(BLOCK: MsgDialogStyle);
    conform_state!(DIALOG: MsgDialogState, Dialog, Outcome);
    conform_dialog_event_fn!(rat_widget::msgdialog : MsgDialogState, Outcome);
    conform_widget!(DIALOG: MsgDialog, MsgDialogState, MsgDialogStyle);

    // number-input
    conform_style!(BLOCK: TextStyle);
    conform_state!(INFERRED_FALLIBLE_VALUE: NumberInputState, i32, TextOutcome, Regular);
    conform_event_fn!(rat_widget::number_input : NumberInputState, TextOutcome);
    conform_widget!(INFERRED_FALLIBLE_VALUE : NumberInput, NumberInputState, TextStyle);

    // paired - more a utility than a widget ...
    conform_widget!(CORE : Paired<(), ()>, PairedState, ParagraphStyle);

    // paragraph
    conform_style!(BLOCK: ParagraphStyle);
    conform_state!(BASE : ParagraphState, Regular, Outcome);
    conform_event_fn!(rat_widget::paragraph : ParagraphState, Outcome);
    conform_widget!(BASE : Paragraph, ParagraphState, ParagraphStyle);

    // radio
    conform_style!(BLOCK: RadioStyle);
    conform_state!(VALUE : RadioState, Regular, RadioOutcome);
    conform_event_fn!(rat_widget::radio : RadioState, RadioOutcome);
    conform_widget!(VALUE : Radio, RadioState, RadioStyle);

    // shadow
    conform_style!(CORE: ShadowStyle);
    conform_widget!(CORE: Shadow, (), ShadowStyle);

    // slider
    conform_style!(BLOCK: SliderStyle);
    conform_state!(VALUE : SliderState, Regular, SliderOutcome);
    conform_event_fn!(rat_widget::slider : SliderState, SliderOutcome);
    conform_widget!(VALUE : Slider, SliderState, SliderStyle);

    // splitter
    conform_style!(BLOCK: SplitStyle);
    conform_state!(MULTI_CONTAINER : SplitState, Regular, Outcome);
    conform_event_fn!(rat_widget::splitter : SplitState, Outcome);
    conform_widget!(MULTI_CONTAINER : Split, SplitState, SplitStyle);

    // status-line
    conform_style!(CORE: StatusLineStyle);
    conform_state!(CORE: StatusLineState, Regular);
    conform_event_fn!(rat_widget::statusline : StatusLineState, Outcome);
    conform_widget!(CORE: StatusLine, StatusLineState, StatusLineStyle);

    // status-line stacked
    conform_widget!(CORE: StatusLineStacked, (), ());

    // tabbed
    conform_style!(BLOCK: TabbedStyle);
    conform_state!(CONTAINER : TabbedState, Regular, TabbedOutcome);
    conform_event_fn!(rat_widget::tabbed : TabbedState, TabbedOutcome);
    conform_widget!(CONTAINER : Tabbed, TabbedState, TabbedStyle);

    // table
    conform_style!(BLOCK: TableStyle);
    conform_state!(BASE : rat_ftable::TableState, Regular, TableOutcome);
    conform_event_fn!(rat_widget::table::selection::noselection : rat_ftable::TableState<rat_widget::table::selection::NoSelection>, TableOutcome);
    conform_event_fn!(rat_widget::table::selection::rowselection : rat_ftable::TableState<rat_widget::table::selection::RowSelection>, TableOutcome);
    conform_event_fn!(rat_widget::table::selection::rowsetselection : rat_ftable::TableState<rat_widget::table::selection::RowSetSelection>, TableOutcome);
    conform_widget!(BASE : rat_ftable::Table, rat_ftable::TableState, TableStyle);

    // table2
    conform_style!(BLOCK: TableStyle);
    conform_state!(BASE : rat_ftable2::TableState, Regular, TableOutcome);
    conform_event_fn!(rat_widget::table2::selection::noselection : rat_ftable2::TableState<rat_ftable2::selection::NoSelection>, TableOutcome);
    conform_event_fn!(rat_widget::table2::selection::rowselection : rat_ftable2::TableState<rat_ftable2::selection::RowSelection>, TableOutcome);
    conform_event_fn!(rat_widget::table2::selection::rowsetselection : rat_ftable2::TableState<rat_ftable2::selection::RowSetSelection>, TableOutcome);
    conform_widget!(BASE : rat_ftable2::Table<u16, rat_ftable2::selection::NoSelection>, rat_ftable2::TableState<rat_ftable2::selection::NoSelection>, TableStyle);
    conform_widget!(BASE : rat_ftable2::Table<u16, rat_ftable2::selection::RowSelection>, rat_ftable2::TableState<rat_ftable2::selection::RowSelection>, TableStyle);
    conform_widget!(BASE : rat_ftable2::Table<u16, rat_ftable2::selection::RowSetSelection>, rat_ftable2::TableState<rat_ftable2::selection::RowSetSelection>, TableStyle);

    // text-input
    conform_style!(BLOCK: TextStyle);
    conform_state!(INFERRED_VALUE: TextInputState, String, TextOutcome, Regular);
    conform_event_fn!(rat_widget::text_input : TextInputState, TextOutcome);
    conform_widget!(INFERRED_VALUE : TextInput, TextInputState, TextStyle);

    // masked-input
    conform_style!(BLOCK: TextStyle);
    conform_state!(INFERRED_FALLIBLE_VALUE: MaskedInputState, String, TextOutcome, Regular);
    conform_event_fn!(rat_widget::text_input_mask : MaskedInputState, TextOutcome);
    conform_widget!(INFERRED_FALLIBLE_VALUE : MaskedInput, MaskedInputState, TextStyle);

    // text_area
    conform_style!(BLOCK: TextStyle);
    conform_state!(INFERRED_VALUE: TextAreaState, String, TextOutcome, Regular);
    conform_event_fn!(rat_widget::textarea : TextAreaState, TextOutcome);
    conform_widget!(INFERRED_VALUE : TextArea, TextAreaState, TextStyle);

    // view
    conform_style!(BLOCK: ViewStyle);
    conform_state!(CONTAINER : ViewState, Regular, Outcome);
    conform_event_fn!(rat_widget::view : ViewState, Outcome);
    conform_widget!(VIEW: View, ViewState, ViewStyle);
    conform_view_buffer!(VIEW : ViewBuffer, ViewState, ViewStyle);
}
