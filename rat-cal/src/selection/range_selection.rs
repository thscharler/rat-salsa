use crate::calendar::CalendarState;
use crate::event::CalOutcome;
use crate::util::{
    first_day_of_month, is_first_day_of_month, is_last_day_of_month, is_same_month, is_same_week,
    last_day_of_month,
};
use crate::{CalendarSelection, MonthState};
use chrono::{Datelike, Days, Months, NaiveDate, Weekday};
use rat_event::util::item_at;
use rat_event::{ConsumedEvent, event_flow};
use rat_event::{HandleEvent, MouseOnly, Regular, ct_event};
use rat_focus::HasFocus;
use ratatui_core::layout::{Position, Rect};
use ratatui_crossterm::crossterm::event::Event;
use std::ops::RangeInclusive;

/// Can select a date range.
///
/// - Movement with the arrow-keys and PageUp/PageDown.
/// - Ctrl+Home moves to today.
///
/// - Ctrl+A selects the current month.
/// - Shift+Arrow extends the selection.
/// - Shift+PageUp/PageDown extends the selection by a whole month.
/// - Alt+Shift+Up/Down extends the selection by a whole week.
///
#[derive(Debug, Default, Clone)]
pub struct RangeSelection {
    anchor: Option<NaiveDate>,
    lead: Option<NaiveDate>,
}

impl CalendarSelection for RangeSelection {
    /// Length of the selection.
    fn count(&self) -> usize {
        if let Some(anchor) = self.anchor {
            if let Some(lead) = self.lead {
                (lead - anchor).num_days().unsigned_abs() as usize + 1
            } else {
                unreachable!()
            }
        } else {
            0
        }
    }

    fn is_selected(&self, date: NaiveDate) -> bool {
        if let Some(lead) = self.lead {
            if let Some(anchor) = self.anchor {
                if lead > anchor {
                    date >= anchor && date <= lead
                } else {
                    date >= lead && date <= anchor
                }
            } else {
                unreachable!()
            }
        } else {
            false
        }
    }

    fn lead_selection(&self) -> Option<NaiveDate> {
        self.lead
    }

    fn set_lead(&mut self, date: NaiveDate) -> bool {
        self.select((date, date))
    }
}

impl RangeSelection {
    pub fn anchor_selection(&self) -> Option<NaiveDate> {
        self.anchor
    }

    /// Clear the selection.
    pub fn clear(&mut self) {
        self.anchor = None;
        self.lead = None;
    }

    /// Select the week of the given date.
    ///
    /// If extend is used, this will extend the selection to include
    /// the new week. If the current selection doesn't cover full weeks
    /// it will be buffed up to do so afterwards.
    ///
    pub fn select_month(&mut self, date: NaiveDate, extend: bool) -> bool {
        let old = (self.anchor, self.lead);

        let new_start = first_day_of_month(date);
        let new_end = last_day_of_month(date);

        if extend {
            if let Some(mut lead) = self.lead {
                let Some(mut anchor) = self.anchor else {
                    unreachable!();
                };

                // fill out week
                if lead <= anchor {
                    if !is_first_day_of_month(lead) || !is_last_day_of_month(anchor) {
                        lead = first_day_of_month(lead);
                        anchor = last_day_of_month(anchor);
                        self.lead = Some(lead);
                        self.anchor = Some(anchor);
                    }
                } else {
                    if !is_last_day_of_month(lead) || !is_first_day_of_month(anchor) {
                        lead = last_day_of_month(lead);
                        anchor = first_day_of_month(anchor);
                        self.lead = Some(lead);
                        self.anchor = Some(anchor);
                    }
                }

                if is_same_month(lead, anchor) {
                    // A single month can change direction.
                    if lead <= anchor {
                        if new_start < anchor {
                            self.lead = Some(new_start);
                        } else {
                            self.lead = Some(new_end);
                            self.anchor = Some(lead);
                        }
                    } else {
                        if new_start > anchor {
                            self.lead = Some(new_end);
                        } else {
                            self.lead = Some(new_start);
                            self.anchor = Some(lead);
                        }
                    }
                } else {
                    // keep direction and reduce/extend in that direction.
                    if lead < anchor {
                        if new_start <= lead {
                            self.lead = Some(new_start);
                        } else if new_end <= anchor {
                            self.lead = Some(new_start);
                        } else {
                            self.lead = Some(new_end);
                        }
                    } else {
                        if new_end <= lead {
                            self.lead = Some(new_end);
                        } else if new_start >= anchor {
                            self.lead = Some(new_end);
                        } else {
                            self.lead = Some(new_start);
                        }
                    }
                }
            } else {
                self.lead = Some(new_start);
                self.anchor = Some(new_end);
            }
        } else {
            self.lead = Some(new_start);
            self.anchor = Some(new_end);
        }

        old != (self.anchor, self.lead)
    }

    /// Select the week of the given date.
    ///
    /// If extend is used, this will extend the selection to include
    /// the new week. If the current selection doesn't cover full weeks
    /// it will be buffed up to do so afterwards.
    ///
    pub fn select_week(&mut self, date: NaiveDate, extend: bool) -> bool {
        let old = (self.anchor, self.lead);

        let new_start = date.week(Weekday::Mon).first_day();
        let new_end = date.week(Weekday::Mon).last_day();

        if extend {
            if let Some(mut lead) = self.lead {
                let Some(mut anchor) = self.anchor else {
                    unreachable!();
                };

                // fill out week
                if lead <= anchor {
                    if lead.weekday() != Weekday::Mon || anchor.weekday() != Weekday::Sun {
                        lead = lead.week(Weekday::Mon).first_day();
                        anchor = anchor.week(Weekday::Mon).last_day();
                        self.lead = Some(lead);
                        self.anchor = Some(anchor);
                    }
                } else {
                    if lead.weekday() != Weekday::Sun || anchor.weekday() != Weekday::Mon {
                        lead = lead.week(Weekday::Mon).last_day();
                        anchor = anchor.week(Weekday::Mon).first_day();
                        self.lead = Some(lead);
                        self.anchor = Some(anchor);
                    }
                }

                if is_same_week(lead, anchor) {
                    // A single week can change direction.
                    if lead <= anchor {
                        if new_start < anchor {
                            self.lead = Some(new_start);
                        } else {
                            self.lead = Some(new_end);
                            self.anchor = Some(lead);
                        }
                    } else {
                        if new_start > anchor {
                            self.lead = Some(new_end);
                        } else {
                            self.lead = Some(new_start);
                            self.anchor = Some(lead);
                        }
                    }
                } else {
                    // keep direction and reduce/extend in that direction.
                    if lead < anchor {
                        if new_start <= lead {
                            self.lead = Some(new_start);
                        } else if new_end <= anchor {
                            self.lead = Some(new_start);
                        } else {
                            self.lead = Some(new_end);
                        }
                    } else {
                        if new_end <= lead {
                            self.lead = Some(new_end);
                        } else if new_start >= anchor {
                            self.lead = Some(new_end);
                        } else {
                            self.lead = Some(new_start);
                        }
                    }
                }
            } else {
                self.lead = Some(new_start);
                self.anchor = Some(new_end);
            }
        } else {
            self.lead = Some(new_start);
            self.anchor = Some(new_end);
        }

        old != (self.anchor, self.lead)
    }

    /// Select a date.
    pub fn select_day(&mut self, date: NaiveDate, extend: bool) -> bool {
        let old = (self.anchor, self.lead);

        if extend {
            self.lead = Some(date);
            if self.anchor.is_none() {
                self.anchor = Some(date);
            }
        } else {
            self.anchor = Some(date);
            self.lead = Some(date);
        }

        old != (self.anchor, self.lead)
    }

    /// Select range as (anchor, lead) pair.
    pub fn select(&mut self, selection: (NaiveDate, NaiveDate)) -> bool {
        let old = (self.anchor, self.lead);

        self.anchor = Some(selection.0);
        self.lead = Some(selection.1);

        old != (self.anchor, self.lead)
    }

    /// Selection as (anchor, lead) pair.
    pub fn selected(&self) -> Option<(NaiveDate, NaiveDate)> {
        if let Some(anchor) = self.anchor {
            if let Some(lead) = self.lead {
                Some((anchor, lead))
            } else {
                unreachable!()
            }
        } else {
            None
        }
    }

    /// Selection as date-range.
    pub fn selected_range(&self) -> Option<RangeInclusive<NaiveDate>> {
        if let Some(anchor) = self.anchor {
            if let Some(lead) = self.lead {
                if lead > anchor {
                    Some(anchor..=lead)
                } else {
                    Some(lead..=anchor)
                }
            } else {
                unreachable!()
            }
        } else {
            None
        }
    }
}

impl HandleEvent<Event, Regular, CalOutcome> for MonthState<RangeSelection> {
    fn handle(&mut self, event: &Event, _qualifier: Regular) -> CalOutcome {
        if self.is_focused() {
            event_flow!(
                return match event {
                    ct_event!(keycode press Home) =>
                        if self.select_day(0, false) {
                            CalOutcome::Selected
                        } else {
                            CalOutcome::Continue
                        },
                    ct_event!(keycode press End) =>
                        if self.select_last(false) {
                            CalOutcome::Selected
                        } else {
                            CalOutcome::Continue
                        },
                    ct_event!(keycode press SHIFT-Home) =>
                        if self.select_day(0, true) {
                            CalOutcome::Selected
                        } else {
                            CalOutcome::Continue
                        },
                    ct_event!(keycode press SHIFT - End) =>
                        if self.select_last(true) {
                            CalOutcome::Selected
                        } else {
                            CalOutcome::Continue
                        },
                    ct_event ! (keycode press Up) =>
                        if self.prev_day(7, false) {
                            CalOutcome::Selected
                        } else {
                            CalOutcome::Continue
                        },
                    ct_event ! (keycode press Down) =>
                        if self.next_day(7, false) {
                            CalOutcome::Selected
                        } else {
                            CalOutcome::Continue
                        },
                    ct_event ! (keycode press Left) =>
                        if self.prev_day(1, false) {
                            CalOutcome::Selected
                        } else {
                            CalOutcome::Continue
                        },
                    ct_event ! (keycode press Right) =>
                        if self.next_day(1, false) {
                            CalOutcome::Selected
                        } else {
                            CalOutcome::Continue
                        },
                    ct_event ! (keycode press SHIFT - Up) =>
                        if self.prev_day(7, true) {
                            CalOutcome::Selected
                        } else {
                            CalOutcome::Continue
                        },
                    ct_event ! (keycode press SHIFT - Down) =>
                        if self.next_day(7, true) {
                            CalOutcome::Selected
                        } else {
                            CalOutcome::Continue
                        },
                    ct_event ! (keycode press SHIFT - Left) =>
                        if self.prev_day(1, true) {
                            CalOutcome::Selected
                        } else {
                            CalOutcome::Continue
                        },
                    ct_event ! (keycode press SHIFT - Right) =>
                        if self.next_day(1, true) {
                            CalOutcome::Selected
                        } else {
                            CalOutcome::Continue
                        },
                    ct_event ! (keycode press ALT - Up) =>
                        if self.prev_week(1, false) {
                            CalOutcome::Selected
                        } else {
                            CalOutcome::Continue
                        },
                    ct_event ! (keycode press ALT - Down) =>
                        if self.next_week(1, false) {
                            CalOutcome::Selected
                        } else {
                            CalOutcome::Continue
                        },
                    ct_event ! (keycode press ALT_SHIFT - Up) =>
                        if self.prev_week(1, true) {
                            CalOutcome::Selected
                        } else {
                            CalOutcome::Continue
                        },
                    ct_event ! (keycode press ALT_SHIFT - Down) =>
                        if self.next_week(1, true) {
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

impl HandleEvent<Event, MouseOnly, CalOutcome> for MonthState<RangeSelection> {
    fn handle(&mut self, event: &Event, _qualifier: MouseOnly) -> CalOutcome {
        if self.is_obscured() {
            return CalOutcome::Continue;
        }

        self.focus.set_dragging(false);

        let mut r = match event {
            ct_event!(mouse any for m)
                if self.mouse.drag(
                    &[self.area_cal, self.area_weeknum], //
                    m,
                ) =>
            {
                self.focus.set_dragging(true);
                let r = if self.mouse.drag.get() == Some(0) {
                    if let Some(sel) = item_at(&self.area_days, m.column, m.row) {
                        self.select_day(sel, true)
                    } else {
                        // When dragged above the month area the selection
                        // is extended to the first of month.
                        //
                        // Checks against the title-area + weekdays and
                        // the part of the first week that has no dates.
                        let above = Rect::new(
                            self.area_cal.x,
                            self.area.y,
                            self.area_cal.width,
                            (self.area_cal.y + 1) - self.area.y,
                        );
                        if above.contains((m.column, m.row).into()) {
                            self.select_day(0, true)
                        } else {
                            // similar but below the Month.
                            // last week area plus 1.
                            let below = Rect::new(
                                self.area_cal.x,
                                self.area_cal.y.saturating_sub(1),
                                self.area_cal.width,
                                2,
                            );
                            if below.contains((m.column, m.row).into()) {
                                self.select_day(self.end_date().day0() as usize, true)
                            } else {
                                false
                            }
                        }
                    }
                } else if self.mouse.drag.get() == Some(1) {
                    // use the full area for a week including the dates.
                    if let Some(sel) = item_at(&self.area_weeks_full, m.column, m.row) {
                        self.select_week(sel, true)
                    } else {
                        false
                    }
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
        };

        r = r.or_else(|| match event {
            ct_event!(mouse down Left for x, y) => {
                let r = if let Some(sel) = item_at(&self.area_weeks, *x, *y) {
                    if self.select_week(sel, false) {
                        if let Some((anchor, lead)) = self.selected()
                            && is_same_week(anchor, lead)
                        {
                            // ensure the lead is within this month's bounds.
                            if lead < self.start_date() || lead > self.end_date() {
                                self.selection.borrow_mut().select((lead, anchor))
                            } else {
                                false
                            }
                        } else {
                            false
                        }
                    } else {
                        false
                    }
                } else if let Some(sel) = item_at(&self.area_days, *x, *y) {
                    self.select_day(sel, false)
                } else if self.area.contains(Position::new(*x, *y)) {
                    self.select_first(false)
                } else {
                    false
                };

                if r {
                    CalOutcome::Selected
                } else {
                    CalOutcome::Continue
                }
            }
            ct_event!(mouse down CONTROL - Left for x, y) => {
                let r = if let Some(sel) = item_at(&self.area_weeks, *x, *y) {
                    self.select_week(sel, true)
                } else if let Some(sel) = item_at(&self.area_days, *x, *y) {
                    self.select_day(sel, true)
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
        });

        r
    }
}

impl<const N: usize> HandleEvent<Event, Regular, CalOutcome> for CalendarState<N, RangeSelection> {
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

        // Enable drag for all months.
        if r.is_consumed() {
            let mut drag = None;
            for m in &self.months {
                if let Some(d) = m.mouse.drag.get() {
                    drag = Some(d);
                    break;
                }
            }
            if drag.is_some() {
                for m in &self.months {
                    // mouse drag in Month only differentiates
                    // between week/date. can be safely propagated
                    // to all months.
                    m.mouse.drag.set(drag);
                }
            }
        }

        // handle events spanning multiple months
        r = r.or_else(|| {
            if self.is_focused() {
                match event {
                    ct_event!(key press CONTROL - 'a') => {
                        if self.select_month_by_date(
                            self.months[self.primary_idx()].start_date(),
                            false,
                        ) {
                            CalOutcome::Selected
                        } else {
                            CalOutcome::Continue
                        }
                    }
                    ct_event!(keycode press CONTROL - Home) => {
                        if self.move_to_today() {
                            CalOutcome::Selected
                        } else {
                            CalOutcome::Continue
                        }
                    }
                    ct_event!(keycode press PageUp) => {
                        if self.move_to_prev(Months::new(1), Days::new(0)) {
                            CalOutcome::Selected
                        } else {
                            CalOutcome::Continue
                        }
                    }
                    ct_event!(keycode press PageDown) => {
                        if self.move_to_next(Months::new(1), Days::new(0)) {
                            CalOutcome::Selected
                        } else {
                            CalOutcome::Continue
                        }
                    }
                    ct_event!(keycode press SHIFT - PageUp) => {
                        if self.prev_month(1, true) {
                            CalOutcome::Selected
                        } else {
                            CalOutcome::Continue
                        }
                    }
                    ct_event!(keycode press SHIFT - PageDown) => {
                        if self.next_month(1, true) {
                            CalOutcome::Selected
                        } else {
                            CalOutcome::Continue
                        }
                    }
                    ct_event!(keycode press Up) => {
                        if self.prev_day(7, false) {
                            CalOutcome::Selected
                        } else {
                            CalOutcome::Continue
                        }
                    }
                    ct_event!(keycode press Down) => {
                        if self.next_day(7, false) {
                            CalOutcome::Selected
                        } else {
                            CalOutcome::Continue
                        }
                    }
                    ct_event!(keycode press Left) => {
                        if self.prev_day(1, false) {
                            CalOutcome::Selected
                        } else {
                            CalOutcome::Continue
                        }
                    }
                    ct_event!(keycode press Right) => {
                        if self.next_day(1, false) {
                            CalOutcome::Selected
                        } else {
                            CalOutcome::Continue
                        }
                    }
                    ct_event!(keycode press SHIFT - Up) => {
                        if self.prev_day(7, true) {
                            CalOutcome::Selected
                        } else {
                            CalOutcome::Continue
                        }
                    }
                    ct_event!(keycode press SHIFT - Down) => {
                        if self.next_day(7, true) {
                            CalOutcome::Selected
                        } else {
                            CalOutcome::Continue
                        }
                    }
                    ct_event!(keycode press SHIFT- Left) => {
                        if self.prev_day(1, true) {
                            CalOutcome::Selected
                        } else {
                            CalOutcome::Continue
                        }
                    }
                    ct_event!(keycode press SHIFT -Right) => {
                        if self.next_day(1, true) {
                            CalOutcome::Selected
                        } else {
                            CalOutcome::Continue
                        }
                    }
                    ct_event!(keycode press ALT - Up) => {
                        if self.prev_week(1, false) {
                            CalOutcome::Selected
                        } else {
                            CalOutcome::Continue
                        }
                    }
                    ct_event!(keycode press ALT - Down) => {
                        if self.next_week(1, false) {
                            CalOutcome::Selected
                        } else {
                            CalOutcome::Continue
                        }
                    }
                    ct_event!(keycode press ALT_SHIFT - Up) => {
                        if self.prev_week(1, true) {
                            CalOutcome::Selected
                        } else {
                            CalOutcome::Continue
                        }
                    }
                    ct_event!(keycode press ALT_SHIFT - Down) => {
                        if self.next_week(1, true) {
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
    for CalendarState<N, RangeSelection>
{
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
            ct_event!(scroll up for x, y) if area.contains((*x, *y).into()) => {
                if self.scroll_back(self.step()) {
                    CalOutcome::Changed
                } else {
                    CalOutcome::Continue
                }
            }
            ct_event!(scroll down for x, y) if area.contains((*x, *y).into()) => {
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
