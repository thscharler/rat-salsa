use crate::event::CalOutcome;
use crate::{CalendarSelection, CalendarState, MonthState};
use chrono::NaiveDate;
use rat_event::util::item_at;
use rat_event::{ConsumedEvent, HandleEvent, MouseOnly, Regular, ct_event, event_flow};
use rat_focus::HasFocus;
use ratatui_core::layout::{Position, Rect};
use ratatui_crossterm::crossterm::event::Event;

/// Can select a single date.
///
/// Movement with the arrow keys and PageUp/PageDown.
/// Ctrl+Home moves to today.
///
#[derive(Debug, Default, Clone)]
pub struct SingleSelection {
    selected: Option<NaiveDate>,
}

impl CalendarSelection for SingleSelection {
    fn count(&self) -> usize {
        if self.selected.is_some() { 1 } else { 0 }
    }

    fn is_selected(&self, date: NaiveDate) -> bool {
        self.selected == Some(date)
    }

    fn lead_selection(&self) -> Option<NaiveDate> {
        self.selected
    }

    fn set_lead(&mut self, date: NaiveDate) -> bool {
        self.select(date)
    }
}

impl SingleSelection {
    pub fn clear(&mut self) {
        self.selected = None;
    }

    pub fn select(&mut self, date: NaiveDate) -> bool {
        let old = self.selected;
        self.selected = Some(date);
        old != self.selected
    }

    pub fn selected(&self) -> Option<NaiveDate> {
        self.selected
    }
}

impl HandleEvent<Event, Regular, CalOutcome> for MonthState<SingleSelection> {
    fn handle(&mut self, event: &Event, _qualifier: Regular) -> CalOutcome {
        if self.is_focused() {
            event_flow!(
                return match event {
                    ct_event!(keycode press Home) =>
                        if self.select_day(0) {
                            CalOutcome::Selected
                        } else {
                            CalOutcome::Continue
                        },
                    ct_event!(keycode press End) =>
                        if self.select_last() {
                            CalOutcome::Selected
                        } else {
                            CalOutcome::Continue
                        },
                    ct_event!(keycode press Up) =>
                        if self.prev_day(7) {
                            CalOutcome::Selected
                        } else {
                            CalOutcome::Continue
                        },
                    ct_event!(keycode press Down) =>
                        if self.next_day(7) {
                            CalOutcome::Selected
                        } else {
                            CalOutcome::Continue
                        },
                    ct_event!(keycode press Left) =>
                        if self.prev_day(1) {
                            CalOutcome::Selected
                        } else {
                            CalOutcome::Continue
                        },
                    ct_event!(keycode press Right) =>
                        if self.next_day(1) {
                            CalOutcome::Selected
                        } else {
                            CalOutcome::Continue
                        },
                    _ => CalOutcome::Continue,
                }
            )
        }

        self.handle(event, MouseOnly)
    }
}

impl HandleEvent<Event, MouseOnly, CalOutcome> for MonthState<SingleSelection> {
    fn handle(&mut self, event: &Event, _qualifier: MouseOnly) -> CalOutcome {
        if self.is_obscured() {
            return CalOutcome::Continue;
        }

        match event {
            ct_event!(mouse drag Left for x, y) | ct_event!(mouse down Left for x, y) => {
                let r = if let Some(sel) = item_at(&self.area_days, *x, *y) {
                    self.select_day(sel)
                } else if let Some(sel) = item_at(&self.area_weeks, *x, *y) {
                    self.select_week(sel)
                } else if self.area.contains(Position::new(*x, *y)) {
                    self.select_first()
                } else {
                    false
                };

                if r {
                    CalOutcome::Selected
                } else {
                    CalOutcome::Continue
                }
            }
            _ => CalOutcome::Continue,
        }
    }
}

impl<const N: usize> HandleEvent<Event, Regular, CalOutcome> for CalendarState<N, SingleSelection> {
    fn handle(&mut self, event: &Event, _qualifier: Regular) -> CalOutcome {
        // handle events in bounds of a single month
        let mut r = 'f: {
            for month in &mut self.months {
                let r = month.handle(event, Regular);
                if r.is_consumed() {
                    self.sync_lead();
                    break 'f r;
                }
            }
            CalOutcome::Continue
        };

        // handle events spanning multiple months
        r = r.or_else(|| {
            if self.is_focused() {
                match event {
                    ct_event!(keycode press CONTROL-Home) => {
                        if self.move_to_today() {
                            CalOutcome::Selected
                        } else {
                            CalOutcome::Continue
                        }
                    }
                    ct_event!(keycode press PageUp) => {
                        if self.prev_month(1) {
                            CalOutcome::Selected
                        } else {
                            CalOutcome::Continue
                        }
                    }
                    ct_event!(keycode press PageDown) => {
                        if self.next_month(1) {
                            CalOutcome::Selected
                        } else {
                            CalOutcome::Continue
                        }
                    }
                    ct_event!(keycode press Up) => {
                        if self.prev_day(7) {
                            CalOutcome::Selected
                        } else {
                            CalOutcome::Continue
                        }
                    }
                    ct_event!(keycode press Down) => {
                        if self.next_day(7) {
                            CalOutcome::Selected
                        } else {
                            CalOutcome::Continue
                        }
                    }
                    ct_event!(keycode press Left) => {
                        if self.prev_day(1) {
                            CalOutcome::Selected
                        } else {
                            CalOutcome::Continue
                        }
                    }
                    ct_event!(keycode press Right) => {
                        if self.next_day(1) {
                            CalOutcome::Selected
                        } else {
                            CalOutcome::Continue
                        }
                    }
                    _ => CalOutcome::Continue,
                }
            } else {
                CalOutcome::Continue
            }
        });

        r.or_else(|| self.handle(event, MouseOnly))
    }
}

impl<const N: usize> HandleEvent<Event, MouseOnly, CalOutcome>
    for CalendarState<N, SingleSelection>
{
    fn handle(&mut self, event: &Event, _qualifier: MouseOnly) -> CalOutcome {
        if self.gained_focus() {
            for i in 0..self.months.len() {
                if self.months[i].gained_focus() {
                    self.primary_idx = i;
                    break;
                }
            }
        }

        if self.is_obscured() {
            return CalOutcome::Continue;
        }

        let area = if self.area.is_empty() {
            self.months
                .iter()
                .map(|v| v.area)
                .fold(Option::<Rect>::None, |v, w| {
                    if let Some(v) = v {
                        Some(v.union(w))
                    } else {
                        Some(w)
                    }
                })
                .expect("N>0")
        } else {
            self.area
        };
        match event {
            ct_event!(scroll up for x,y) if area.contains((*x, *y).into()) => {
                if self.scroll_back(self.step()) {
                    CalOutcome::Changed
                } else {
                    CalOutcome::Continue
                }
            }
            ct_event!(scroll down for x,y) if area.contains((*x, *y).into()) => {
                if self.scroll_forward(self.step()) {
                    CalOutcome::Changed
                } else {
                    CalOutcome::Continue
                }
            }
            _ => CalOutcome::Continue,
        }
    }
}
