use crate::VI;
use crate::error::VimError;
use crate::handle::handle_insert::handle_insert;
use crate::handle::handle_mouse::handle_mouse;
use crate::handle::handle_normal::handle_normal;
use crate::handle::handle_visual::handle_visual;
use crate::vim_data::Mode;
use rat_widget::event::{HandleEvent, ct_event, event_flow};
use rat_widget::focus::HasFocus;
use rat_widget::textarea::TextAreaState;
use ratatui_crossterm::crossterm::event::Event;

mod change_op;
mod common_op;
mod core_op;
mod handle_insert;
mod handle_mouse;
mod handle_normal;
mod handle_visual;
mod mark_op;
mod modes_op;
mod motion_op;
mod move_op;
mod query;
mod scroll_op;
mod search_op;
mod visual_op;

use crate::event::VimOutcome;
pub(crate) use handle_insert::execute_insert;
pub(crate) use handle_normal::execute_normal;
pub(crate) use handle_visual::execute_visual;

/// Event-Handler for VI style editing with a TextArea.
///
/// This takes a `&mut VI` for all the extra state that is needed.
/// Otherwise, it acts as a regular event-handler.
///
impl HandleEvent<Event, &mut VI, Result<VimOutcome, VimError>> for TextAreaState {
    fn handle(&mut self, event: &Event, vi: &mut VI) -> Result<VimOutcome, VimError> {
        if self.focus.gained() && matches!(event, ct_event!(keycode press Tab)) {
            return Ok(VimOutcome::Unchanged);
        }

        vi.meta_change = 0;

        if self.is_focused() {
            if event.is_key_press() || event.is_key_repeat() {
                vi.timers.clear();
            }
            match vi.mode {
                Mode::Normal => event_flow!(handle_normal(event, self, vi)?),
                Mode::Insert => event_flow!(handle_insert(event, self, vi)?),
                Mode::Visual => event_flow!(handle_visual(event, self, vi)?),
            }
        }

        Ok(handle_mouse(event, self, vi)?)
    }
}

/// Mixin cmd_text_change.
fn fix_text_outcome(r: VimOutcome, vi: &VI) -> VimOutcome {
    match r {
        VimOutcome::Continue => VimOutcome::Continue,
        VimOutcome::Unchanged => VimOutcome::Unchanged,
        VimOutcome::Invalid => VimOutcome::Invalid,
        VimOutcome::Incomplete => VimOutcome::Incomplete,
        VimOutcome::Changed => {
            if vi.cmd_text_change {
                VimOutcome::TextChanged
            } else {
                VimOutcome::Changed
            }
        }
        VimOutcome::TextChanged => VimOutcome::TextChanged,
    }
}
