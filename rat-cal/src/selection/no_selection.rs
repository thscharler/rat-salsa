use crate::event::CalOutcome;
use crate::{CalendarSelection, CalendarState, MonthState};
use chrono::NaiveDate;
use rat_event::{ConsumedEvent, HandleEvent, MouseOnly, Regular, ct_event};
use rat_focus::HasFocus;
use ratatui_core::layout::Rect;
use ratatui_crossterm::crossterm::event::Event;

/// No selection model
///
/// Can scroll the calendar with Up/Down, PageUp/PageDown though.
/// Ctrl+Home moves to today.
///
#[derive(Debug, Default, Clone)]
pub struct NoSelection;

impl CalendarSelection for NoSelection {
    fn count(&self) -> usize {
        0
    }

    fn is_selected(&self, _: NaiveDate) -> bool {
        false
    }

    fn lead_selection(&self) -> Option<NaiveDate> {
        None
    }

    fn set_lead(&mut self, _: NaiveDate) -> bool {
        false
    }
}

impl HandleEvent<Event, Regular, CalOutcome> for MonthState<NoSelection> {
    fn handle(&mut self, event: &Event, _qualifier: Regular) -> CalOutcome {
        self.handle(event, MouseOnly)
    }
}

impl HandleEvent<Event, MouseOnly, CalOutcome> for MonthState<NoSelection> {
    fn handle(&mut self, _event: &Event, _qualifier: MouseOnly) -> CalOutcome {
        CalOutcome::Continue
    }
}

impl<const N: usize> HandleEvent<Event, Regular, CalOutcome> for CalendarState<N, NoSelection> {
    fn handle(&mut self, event: &Event, _qualifier: Regular) -> CalOutcome {
        // handle events in bounds of one month
        let mut r = 'f: {
            for month in &mut self.months {
                let r = month.handle(event, Regular);
                if r == CalOutcome::Selected {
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
                        if self.prev_month(1) {
                            CalOutcome::Selected
                        } else {
                            CalOutcome::Continue
                        }
                    }
                    ct_event!(keycode press Down) => {
                        if self.next_month(1) {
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

impl<const N: usize> HandleEvent<Event, MouseOnly, CalOutcome> for CalendarState<N, NoSelection> {
    fn handle(&mut self, event: &Event, _qualifier: MouseOnly) -> CalOutcome {
        for i in 0..self.months.len() {
            if self.months[i].gained_focus() {
                self.primary_idx = i;
                break;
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
