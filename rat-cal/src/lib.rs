#![doc = include_str!("../readme.md")]

use chrono::NaiveDate;

#[allow(clippy::module_inception)]
mod calendar;
mod calendar3;
mod month;
mod style;
mod util;

pub use calendar::*;
pub use calendar3::*;
pub use month::*;
pub use style::*;

/// Selection model for a calendar.
#[allow(clippy::len_without_is_empty)]
pub trait CalendarSelection {
    /// Select day count.
    fn count(&self) -> usize;

    /// Is the given day selected.
    fn is_selected(&self, date: NaiveDate) -> bool;

    /// Selection lead, or the sole selected day.
    fn lead_selection(&self) -> Option<NaiveDate>;

    /// Change the lead selection. Clears any previous selection.
    fn set_lead(&mut self, date: NaiveDate) -> bool;
}

pub mod selection {
    use crate::CalendarSelection;
    use chrono::NaiveDate;
    use std::cell::RefCell;
    use std::rc::Rc;

    mod no_selection;
    mod range_selection;
    mod single_selection;

    pub use no_selection::*;
    pub use range_selection::*;
    pub use single_selection::*;

    impl<T: CalendarSelection> CalendarSelection for Rc<RefCell<T>> {
        fn count(&self) -> usize {
            self.borrow().count()
        }

        fn is_selected(&self, date: NaiveDate) -> bool {
            self.borrow().is_selected(date)
        }

        fn lead_selection(&self) -> Option<NaiveDate> {
            self.borrow().lead_selection()
        }

        fn set_lead(&mut self, date: NaiveDate) -> bool {
            self.borrow_mut().set_lead(date)
        }
    }
}

pub mod event {
    use rat_event::{ConsumedEvent, Outcome};

    /// Result of event handling.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
    pub enum CalOutcome {
        /// The given event has not been used at all.
        Continue,
        /// The event has been recognized, but there is no state change.
        /// Further processing for this event may stop.
        Unchanged,
        /// The event has been recognized and there is some state change
        /// due to it. Further processing for this event may stop.
        /// Rendering the ui is advised.
        Changed,
        /// The selection has changed.
        Selected,
    }

    impl ConsumedEvent for CalOutcome {
        fn is_consumed(&self) -> bool {
            *self != CalOutcome::Continue
        }
    }

    impl From<Outcome> for CalOutcome {
        fn from(value: Outcome) -> Self {
            match value {
                Outcome::Continue => CalOutcome::Continue,
                Outcome::Unchanged => CalOutcome::Unchanged,
                Outcome::Changed => CalOutcome::Changed,
            }
        }
    }

    impl From<CalOutcome> for Outcome {
        fn from(value: CalOutcome) -> Self {
            match value {
                CalOutcome::Continue => Outcome::Continue,
                CalOutcome::Unchanged => Outcome::Unchanged,
                CalOutcome::Changed => Outcome::Changed,
                CalOutcome::Selected => Outcome::Changed,
            }
        }
    }
}

mod _private {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct NonExhaustive;
}
