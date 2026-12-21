//!
//! A stack of modal dialog windows.
//!

use crate::Control;
use rat_event::HandleEvent;
use ratatui_core::buffer::Buffer;
use ratatui_core::layout::Rect;
use std::any::{Any, TypeId};
use std::cell::{Ref, RefCell, RefMut};
use std::fmt::{Debug, Formatter};
use std::mem;
use std::rc::Rc;
use try_as_traits::TryAsRef;

#[cfg(feature = "dialog_widgets")]
pub mod file_dialog;
#[cfg(feature = "dialog_widgets")]
pub mod msgdialog;

/// Hold a stack of dialog-widgets, renders and does event handling.
///
/// You can get the dialog-stack with
/// [SalsaContext::dialogs()](crate::SalsaContext::dialogs). All
/// you have to do is to integrate it in your applications rendering
/// and event handling.
///
/// Call [DialogStack::render] at the end of rendering and
/// [DialogStack::handle] close to the start of event-handling.
///
/// If there are any dialog windows open, the event-handler will
/// consume all crossterm-events at the end and block the rest of your
/// application. So if you want any global hot-keys regardless
/// of dialog status, handle them before. It will pass through
/// any application events.
///
pub struct DialogStack<Event, Context, Error> {
    core: Rc<DialogStackCore<Event, Context, Error>>,
}

struct DialogStackCore<Event, Context, Error> {
    render: RefCell<Vec<Box<dyn Fn(Rect, &mut Buffer, &mut dyn Any, &mut Context) + 'static>>>,
    event: RefCell<
        Vec<
            Box<
                dyn Fn(&Event, &mut dyn Any, &mut Context) -> Result<Control<Event>, Error>
                    + 'static,
            >,
        >,
    >,
    type_id: RefCell<Vec<TypeId>>,
    state: RefCell<Vec<Option<Box<dyn Any>>>>,
}

impl<Event, Context, Error> Clone for DialogStack<Event, Context, Error> {
    fn clone(&self) -> Self {
        Self {
            core: self.core.clone(),
        }
    }
}

impl<Event, Context, Error> Default for DialogStack<Event, Context, Error> {
    fn default() -> Self {
        Self {
            core: Rc::new(DialogStackCore {
                render: Default::default(),
                event: Default::default(),
                type_id: Default::default(),
                state: Default::default(),
            }),
        }
    }
}

impl<Event, Context, Error> Debug for DialogStack<Event, Context, Error> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let state = self.core.state.borrow();
        let is_proxy = state.iter().map(|v| v.is_none()).collect::<Vec<_>>();
        let type_id = self.core.type_id.borrow();

        f.debug_struct("DialogStackCore")
            .field("type_id", &type_id)
            .field("is_proxy", &is_proxy)
            .finish()
    }
}

impl<Event, Context, Error> DialogStack<Event, Context, Error> {
    pub fn render(self, area: Rect, buf: &mut Buffer, ctx: &mut Context) {
        let len = self.len();
        for n in 0..len {
            let Some(mut state) = self.core.state.borrow_mut()[n].take() else {
                panic!("state is gone");
            };
            let render_fn = mem::replace(
                &mut self.core.render.borrow_mut()[n],
                Box::new(|_, _, _, _| {}),
            );

            render_fn(area, buf, state.as_mut(), ctx);

            self.core.render.borrow_mut()[n] = render_fn;
            self.core.state.borrow_mut()[n] = Some(state);
        }
    }
}

impl<Event, Context, Error> DialogStack<Event, Context, Error> {
    pub fn new() -> Self {
        Self::default()
    }

    /// Push a dialog-window on the stack.
    ///
    /// __Parameters__
    ///
    /// * render: A closure that renders your dialog window.
    ///   In addition to the usual area, buffer and state it gets the global Context.
    ///   State is just a `dyn Any`, you have to
    ///   `let state = state.downcast_mut::<MyType>().expect("fine");`
    ///   to get your state type.
    ///
    /// Rendering is done in reverse stack order bottom to top, no special concerns.
    ///
    /// * event: Does the event handling.
    ///
    /// It is called with your application event-type, state and context.
    /// It is called in order top to bottom for every dialog window.
    /// If you want to prevent other dialog windows to get events,
    /// return with Control::Unchanged to indicate you consumed every event.
    ///
    /// * state: The state for your dialog window.
    ///
    pub fn push(
        &self,
        render: impl Fn(Rect, &mut Buffer, &mut dyn Any, &'_ mut Context) + 'static,
        event: impl Fn(&Event, &mut dyn Any, &'_ mut Context) -> Result<Control<Event>, Error> + 'static,
        state: impl Any,
    ) {
        let type_id = state.type_id();
        self.core.state.borrow_mut().push(Some(Box::new(state)));
        self.core.type_id.borrow_mut().push(type_id);
        self.core.event.borrow_mut().push(Box::new(event));
        self.core.render.borrow_mut().push(Box::new(render));
    }

    /// Pop the top dialog-window from the stack.
    ///
    /// __Return__
    ///
    /// It will return None if the stack is empty, the state struct
    /// otherwise.
    ///
    /// __Panic__
    ///
    /// This function is partially reentrant. When called during rendering/event-handling
    /// it will panic when trying to pop your current dialog-window.
    ///
    /// Return [Control::Close] instead of calling this function.
    pub fn pop(&self) -> Option<Box<dyn Any>> {
        if self.is_empty() {
            return None;
        }

        let state = self.core.state.borrow_mut().pop();
        let Some(state) = state else {
            return None;
        };
        self.core.type_id.borrow_mut().pop();
        self.core.event.borrow_mut().pop();
        self.core.render.borrow_mut().pop();
        if state.is_none() {
            panic!("state is gone");
        }
        state
    }

    /// Remove some dialog-window.
    ///
    /// __Panic__
    ///
    /// This function is not reentrant. It will panic when called during
    /// rendering or event-handling of any dialog-window.
    /// Return [Control::Close] instead of calling this function.
    ///
    /// Panics when out-of-bounds.
    pub fn remove(&self, n: usize) -> Box<dyn Any> {
        for s in self.core.state.borrow().iter() {
            if s.is_none() {
                panic!("state is gone");
            }
        }

        self.core.type_id.borrow_mut().remove(n);
        _ = self.core.event.borrow_mut().remove(n);
        _ = self.core.render.borrow_mut().remove(n);
        self.core
            .state
            .borrow_mut()
            .remove(n)
            .expect("state exists")
    }

    /// No windows.
    pub fn is_empty(&self) -> bool {
        self.core.type_id.borrow().is_empty()
    }

    /// Number of dialog-windows.
    pub fn len(&self) -> usize {
        self.core.state.borrow().len()
    }

    /// Typecheck the state.
    pub fn state_is<S: 'static>(&self, n: usize) -> bool {
        self.core.type_id.borrow()[n] == TypeId::of::<S>()
    }

    /// Get a mutable reference to the state at index n.
    ///
    /// __Panic__
    ///
    /// Panics when out-of-bounds.
    ///
    /// __Fails__
    ///
    /// Fails when recursively accessing the same state. Accessing a
    /// *different* window-state is fine.
    /// Fails when the types don't match.
    pub fn get_mut<'a, S: 'static>(&'a self, n: usize) -> Option<RefMut<'a, S>> {
        let state = self.core.state.borrow_mut();

        RefMut::filter_map(state, |v| {
            let state = &mut v[n];
            if let Some(state) = state.as_mut() {
                if let Some(state) = state.downcast_mut::<S>() {
                    Some(state)
                } else {
                    None
                }
            } else {
                None
            }
        })
        .ok()
    }

    /// Get a reference to the state at index n.
    ///
    /// __Panic__
    ///
    /// Panics when out-of-bounds.
    ///
    /// __Fails__
    ///
    /// Fails when recursively accessing the same state. Accessing a
    /// *different* window-state is fine.
    /// Fails when the types don't match.
    pub fn get<'a, S: 'static>(&'a self, n: usize) -> Option<Ref<'a, S>> {
        let state = self.core.state.borrow();

        Ref::filter_map(state, |v| {
            let state = &v[n];
            if let Some(state) = state.as_ref() {
                if let Some(state) = state.downcast_ref::<S>() {
                    Some(state)
                } else {
                    None
                }
            } else {
                None
            }
        })
        .ok()
    }
}

/// Handle events from top to bottom of the stack.
///
/// crossterm events will only be passed on to the first
/// dialog window. Other application events will go through
/// all the windows on the stack until they are consumed.
///
/// Panic
///
/// This function is not reentrant, it will panic when called from within it's call-stack.
impl<Event, Context, Error> HandleEvent<Event, &mut Context, Result<Control<Event>, Error>>
    for DialogStack<Event, Context, Error>
where
    Event: TryAsRef<ratatui_crossterm::crossterm::event::Event>,
    Error: 'static,
    Event: 'static,
{
    fn handle(&mut self, event: &Event, ctx: &mut Context) -> Result<Control<Event>, Error> {
        let len = self.len();
        for n in (0..len).rev() {
            let Some(mut state) = self.core.state.borrow_mut()[n].take() else {
                panic!("state is gone");
            };
            let event_fn = mem::replace(
                &mut self.core.event.borrow_mut()[n],
                Box::new(|_, _, _| Ok(Control::Continue)),
            );

            let r = event_fn(event, state.as_mut(), ctx);

            self.core.event.borrow_mut()[n] = event_fn;
            self.core.state.borrow_mut()[n] = Some(state);

            match r {
                Ok(r) => match r {
                    Control::Close(_) => {
                        self.remove(n);
                        return Ok(r);
                    }
                    Control::Event(_) => {
                        return Ok(r);
                    }
                    Control::Unchanged => {
                        return Ok(r);
                    }
                    Control::Changed => {
                        return Ok(r);
                    }
                    Control::Quit => {
                        return Ok(r);
                    }
                    Control::Continue => {
                        // next
                    }
                },
                Err(e) => return Err(e),
            }

            // Block all crossterm events.
            let event: Option<&ratatui_crossterm::crossterm::event::Event> = event.try_as_ref();
            if event.is_some() {
                return Ok(Control::Unchanged);
            }
        }

        Ok(Control::Continue)
    }
}

/// Handle events from top to bottom of the stack.
///
/// Panic
///
/// This function is not reentrant, it will panic when called from within it's call-stack.
pub fn handle_dialog_stack<Event, Context, Error>(
    mut dialog_stack: DialogStack<Event, Context, Error>,
    event: &Event,
    ctx: &mut Context,
) -> Result<Control<Event>, Error>
where
    Event: TryAsRef<ratatui_crossterm::crossterm::event::Event>,
    Error: 'static,
    Event: 'static,
{
    dialog_stack.handle(event, ctx)
}
