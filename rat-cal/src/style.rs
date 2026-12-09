use crate::_private::NonExhaustive;
use ratatui_core::style::Style;
use ratatui_widgets::block::Block;

/// Composite style for the calendar.
#[derive(Debug, Clone)]
pub struct CalendarStyle {
    /// Base style for the Month.
    pub style: Style,
    /// Block for the Month.
    pub block: Option<Block<'static>>,
    /// Border style for a preset Block.
    pub border_style: Option<Style>,
    /// Title style for a preset Block.
    pub title_style: Option<Style>,
    /// Title style for the Month
    pub title: Option<Style>,
    /// Week-number style.
    pub weeknum: Option<Style>,
    /// Weekday style.
    pub weekday: Option<Style>,
    /// Default day style.
    pub day: Option<Style>,
    /// Selection style.
    pub select: Option<Style>,
    /// Focused style.
    pub focus: Option<Style>,

    /// Base style for a Calendar.
    pub calendar_style: Style,
    /// Border style for a preset Block on a Calendar.
    pub calendar_border_style: Option<Style>,

    pub non_exhaustive: NonExhaustive,
}

impl Default for CalendarStyle {
    fn default() -> Self {
        Self {
            style: Default::default(),
            block: Default::default(),
            border_style: Default::default(),
            title_style: Default::default(),
            title: Default::default(),
            weeknum: Default::default(),
            weekday: Default::default(),
            day: Default::default(),
            select: Default::default(),
            focus: Default::default(),
            calendar_style: Default::default(),
            calendar_border_style: Default::default(),
            non_exhaustive: NonExhaustive,
        }
    }
}
