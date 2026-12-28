use crate::VI;
use crate::error::VimError;
use crate::handle::handle_insert::handle_insert;
use crate::handle::handle_mouse::handle_mouse;
use crate::handle::handle_normal::handle_normal;
use crate::handle::handle_visual::handle_visual;
use crate::vim_data::Mode;
use rat_widget::event::{HandleEvent, TextOutcome, ct_event, event_flow};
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

pub(crate) use handle_insert::execute_insert;
pub(crate) use handle_normal::execute_normal;
pub(crate) use handle_visual::execute_visual;

/// Event-Handler for VI style editing with a TextArea.
///
/// This takes a `&mut VI` for all the extra state that is needed.
/// Otherwise, it acts as a regular event-handler.
///
impl HandleEvent<Event, &mut VI, Result<TextOutcome, VimError>> for TextAreaState {
    fn handle(&mut self, event: &Event, vi: &mut VI) -> Result<TextOutcome, VimError> {
        if self.focus.gained() && matches!(event, ct_event!(keycode press Tab)) {
            return Ok(TextOutcome::Unchanged);
        }

        if self.is_focused() {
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
fn fix_text_outcome(r: TextOutcome, vi: &VI) -> TextOutcome {
    match r {
        TextOutcome::Continue => TextOutcome::Continue,
        TextOutcome::Unchanged => TextOutcome::Unchanged,
        TextOutcome::Changed => {
            if vi.cmd_text_change {
                TextOutcome::TextChanged
            } else {
                TextOutcome::Changed
            }
        }
        TextOutcome::TextChanged => TextOutcome::TextChanged,
    }
}
