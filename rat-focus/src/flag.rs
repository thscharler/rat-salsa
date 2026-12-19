use crate::core::FocusCore;
use crate::{Focus, FocusBuilder, HasFocus, Navigation, ratatui};
use std::cell::{Cell, RefCell};
use std::fmt::{Debug, Display, Formatter};
use std::hash::{Hash, Hasher};
use std::ptr;
use std::rc::Rc;

/// Holds the state shared between the widget and Focus.
///
/// When implementing a widget, add this to your widget-state
/// and implement [HasFocus] to build the widget structure.
///
/// It contains flags about the current focus-state that
/// Focus builds/changes.
/// * focus, gained, lost are the components for key-focus.
/// * obscured communicates the focus of the mouse-pointer.
///     * it is influenced by dragging, by which the widget
///       communicates the scope of its attention to
///       mouse-events.
/// * and part_of_focus gives the widget access to the
///   complete picture.
///
/// __Note__
///
/// This struct is intended to be cloned and uses a Rc internally
/// to share the state.
///
/// __Note__
///
/// Equality and Hash and the id() function use the memory address of the
/// FocusFlag behind the internal Rc<>.
///
/// __See__
/// [HasFocus], [on_gained!](crate::on_gained!) and
/// [on_lost!](crate::on_lost!).
///
#[derive(Clone, Default)]
pub struct FocusFlag(pub(crate) Rc<FocusFlagCore>);

/// Equality for FocusFlag means pointer equality of the underlying
/// Rc using Rc::ptr_eq.
impl PartialEq for FocusFlag {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for FocusFlag {}

impl Hash for FocusFlag {
    fn hash<H: Hasher>(&self, state: &mut H) {
        ptr::hash(Rc::as_ptr(&self.0), state);
    }
}

impl Display for FocusFlag {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "|{}|", self.name())
    }
}

impl HasFocus for FocusFlag {
    fn build(&self, builder: &mut FocusBuilder) {
        builder.leaf_widget(self);
    }

    fn focus(&self) -> FocusFlag {
        self.clone()
    }

    fn area(&self) -> ratatui::layout::Rect {
        ratatui::layout::Rect::default()
    }

    fn area_z(&self) -> u16 {
        0
    }

    fn navigable(&self) -> Navigation {
        Navigation::Regular
    }
}

#[derive(Default)]
pub(crate) struct FocusFlagCore {
    /// Field name for debugging purposes.
    pub(crate) name: Cell<Option<Box<str>>>,
    /// Does this widget have the focus.
    /// Or, if the flag is used for a container, does any of
    /// widget inside the container have the focus.
    ///
    /// This flag is set by [Focus::handle].
    pub(crate) focus: Cell<bool>,
    /// This widget just gained the focus. This flag is set by [Focus::handle]
    /// if there is a focus transfer, and will be reset by the next
    /// call to [Focus::handle].
    ///
    /// See [on_gained!](crate::on_gained!)
    pub(crate) gained: Cell<bool>,
    /// Callback for set of gained.
    ///
    /// A widget can set this callback and will be notified
    /// by Focus whenever it gains the focus.
    ///
    /// It's a bit crude, as you have set up any widget-state
    /// you want to change as shared state with the callback-closure.
    /// But it's still preferable to relying on the fact that
    /// the `handle` event for a widget will be called while
    /// the gained flag is still set.
    pub(crate) on_gained: Cell<Option<Box<dyn Fn()>>>,
    /// This widget just lost the focus. This flag is set by [Focus::handle]
    /// if there is a focus transfer, and will be reset by the next
    /// call to [Focus::handle].
    ///
    /// See [on_lost!](crate::on_lost!)
    pub(crate) lost: Cell<bool>,
    /// Callback for set of lost.
    ///
    /// A widget can set this callback and will be notified
    /// by Focus whenever it looses the focus.
    ///
    /// It's a bit crude, as you have set up any widget-state
    /// you want to change as shared state with the callback-closure.
    /// But it's still preferable to relying on the fact that
    /// the `handle` event for a widget will be called while
    /// the lost flag is still set.
    pub(crate) on_lost: Cell<Option<Box<dyn Fn()>>>,
    /// Hit-tests all widgets for the given position.
    /// Obscured is set to false if the widget-area is hit
    /// and there are no containers/widgets with a *higher*
    /// z-index.
    ///
    /// This flag is set by [Focus::handle] for every mouse-event.
    ///
    /// The purpose is to disable mouse-event handling where a
    /// popup is covering some widget.
    pub(crate) obscured: Cell<bool>,
    /// The widget can set this flag.
    /// As long as this flag is set the widget will not
    /// be obscured.
    pub(crate) dragging: Cell<bool>,
    /// Holds the active FocusCore.
    pub(crate) focus_core: Cell<Option<Rc<RefCell<FocusCore>>>>,
}

impl Debug for FocusFlag {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{:?} {}{}{}{}{}{}{}",
            self.name(),
            if self.0.focus.get() { "focused " } else { "" },
            if self.0.lost.get() { "lost " } else { "" },
            if self.0.gained.get() { "gained " } else { "" },
            if self.0.obscured.get() {
                "obscured "
            } else {
                "visible "
            },
            if self.has_on_gained() {
                "->on_gained "
            } else {
                ""
            },
            if self.has_on_lost() { "->on_lost " } else { "" },
            if self.is_part_of_focus() {
                "part_of_focus"
            } else {
                ""
            },
        )
    }
}

impl FocusFlag {
    /// Create a default flag.
    pub fn new() -> Self {
        Self::default()
    }

    /// Create a deep copy of the FocusFlag.
    ///
    /// __Caution__
    ///
    /// It will lose the on_gained() and on_lost() callbacks.
    /// Those can not be replicated/cloned as they
    /// might hold some Rc's to somewhere.
    /// You need to set them anew.
    pub fn new_instance(&self) -> Self {
        Self(Rc::new(self.0.new_instance()))
    }

    /// Return an identity value.
    ///
    /// This uses the memory address of the backing Rc so it will
    /// be unique during the runtime but will be different for each
    /// run.
    pub fn widget_id(&self) -> usize {
        Rc::as_ptr(&self.0) as usize
    }

    /// Create a named flag.
    ///
    /// The name is only used for debugging.
    #[deprecated(
        since = "1.4.0",
        note = "to dangerous, use FocusFlag::new().with_name(..) or FocusFlag::fake_clone(..) for a clone."
    )]
    pub fn named(name: impl AsRef<str>) -> Self {
        Self(Rc::new(FocusFlagCore::default().named(name.as_ref())))
    }

    /// Set a name for a FocusFlag.
    pub fn with_name(self, name: &str) -> Self {
        self.set_name(name);
        self
    }

    /// Has the focus.
    #[inline]
    pub fn get(&self) -> bool {
        self.0.focus.get()
    }

    /// Set the focus.
    #[inline]
    pub fn set(&self, focus: bool) {
        self.0.focus.set(focus);
    }

    /// Get the field-name.
    #[inline]
    pub fn name(&self) -> Box<str> {
        if let Some(name) = self.0.name.take() {
            let r = name.clone();
            self.0.name.set(Some(name));
            r
        } else {
            format!("{:x}", self.widget_id() & 0xFFFFFF).into_boxed_str()
        }
    }

    /// Set the field-name.
    #[inline]
    pub fn set_name(&self, name: &str) {
        self.0.name.set(Some(Box::from(name)));
    }

    /// Just lost the focus.
    #[inline]
    pub fn lost(&self) -> bool {
        self.0.lost.get()
    }

    /// Set the lost-flag.
    ///
    /// This doesn't call the on_lost callback.
    #[inline]
    pub fn set_lost(&self, lost: bool) {
        self.0.lost.set(lost);
    }

    /// Set an on_lost callback. The intention is that widget-creators
    /// can use this to get guaranteed notifications on focus-changes.
    ///
    /// This is not an api for widget *users.
    #[inline]
    pub fn on_lost(&self, on_lost: impl Fn() + 'static) {
        self.0.on_lost.set(Some(Box::new(on_lost)));
    }

    /// Does an on_lost callback exist.
    #[inline]
    pub fn has_on_lost(&self) -> bool {
        let on_lost = self.0.on_lost.take();
        let r = on_lost.is_some();
        self.0.on_lost.set(on_lost);
        r
    }

    /// Notify an on_lost() tragedy.
    #[inline]
    pub fn call_on_lost(&self) -> bool {
        if let Some(f) = self.0.on_lost.take() {
            f();
            self.0.on_lost.set(Some(f));
            true
        } else {
            false
        }
    }

    /// Just gained the focus.
    #[inline]
    pub fn gained(&self) -> bool {
        self.0.gained.get()
    }

    /// Set the gained-flag.
    ///
    /// This doesn't call the on_gained callback.
    #[inline]
    pub fn set_gained(&self, gained: bool) {
        self.0.gained.set(gained);
    }

    /// Set an on_gained callback. The intention is that widget-creators
    /// can use this to get guaranteed notifications on focus-changes.
    ///
    /// This is not an api for widget *users.
    #[inline]
    pub fn on_gained(&self, on_gained: impl Fn() + 'static) {
        self.0.on_gained.set(Some(Box::new(on_gained)));
    }

    /// Does an on_gained callback exist.
    #[inline]
    pub fn has_on_gained(&self) -> bool {
        let on_gained = self.0.on_gained.take();
        let r = on_gained.is_some();
        self.0.on_gained.set(on_gained);
        r
    }

    /// Notify an on_gained() comedy.
    #[inline]
    pub fn call_on_gained(&self) -> bool {
        if let Some(f) = self.0.on_gained.take() {
            f();
            self.0.on_gained.set(Some(f));
            true
        } else {
            false
        }
    }

    /// Set the obscured flag.
    #[inline]
    pub fn set_obscured(&self, mf: bool) {
        self.0.obscured.set(mf);
    }

    /// Is the widget area hit by the current mouse-position
    /// and is there no other widget/container with a
    /// higher z-index. Then this widget is *not* obscured.
    ///
    /// This flag is set when handling a mouse-event.
    ///
    /// See [HasFocus::is_obscured()]
    ///
    /// __Note__
    ///
    /// This test only for visibility, the navigation flag is ignored.
    #[inline]
    pub fn obscured(&self) -> bool {
        self.0.obscured.get()
    }

    /// The widget can set this flag while a drag is active.
    ///
    /// Then the widget will not be marked obscured and
    /// will receive all mouse-events.
    ///
    /// __Note__
    ///
    /// This flag is useful for hover too.
    #[inline]
    pub fn set_dragging(&self, dragging: bool) {
        self.0.dragging.set(dragging);
    }

    /// The widget is currently observing drag events.
    ///
    /// This means the widget will not be marked obscured and
    /// will receive all mouse-events.
    ///
    /// __Note__
    ///
    /// This flag is useful for hover too.
    pub fn dragging(&self) -> bool {
        self.0.dragging.get()
    }

    /// Reset all flags to false.
    #[inline]
    pub fn clear(&self) {
        self.0.focus.set(false);
        self.0.lost.set(false);
        self.0.gained.set(false);
    }

    /// Get access to the [Focus][crate::Focus] that this
    /// widget is part of.
    #[inline]
    pub fn part_of(&self) -> Option<Focus> {
        if let Some(core) = self.0.focus_core.take() {
            let core_clone = Rc::clone(&core);
            self.0.focus_core.set(Some(core));
            Some(Focus {
                last: Default::default(),
                core: core_clone,
            })
        } else {
            None
        }
    }

    /// Is this FocusFlag part of some Focus.
    #[inline]
    pub fn is_part_of_focus(&self) -> bool {
        let focus_core = self.0.focus_core.take();
        let r = focus_core.is_some();
        self.0.focus_core.set(focus_core);
        r
    }

    /// Set the Focus core.
    pub(crate) fn set_focus_core(&self, core: Option<Rc<RefCell<FocusCore>>>) {
        self.0.focus_core.set(core);
    }
}

impl FocusFlagCore {
    #[inline(always)]
    pub(crate) fn named(self, name: &str) -> Self {
        self.name.set(Some(Box::from(name)));
        self
    }

    /// Create a deep clone.
    pub(crate) fn new_instance(&self) -> Self {
        let name = self.name.take();
        let cloned_name = name.clone();
        self.name.set(name);

        Self {
            name: Cell::new(cloned_name),
            focus: Cell::new(self.focus.get()),
            gained: Cell::new(self.gained.get()),
            on_gained: Default::default(),
            lost: Cell::new(self.lost.get()),
            on_lost: Default::default(),
            obscured: Cell::new(self.obscured.get()),
            dragging: Default::default(),
            focus_core: Default::default(),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::flag::FocusFlagCore;

    #[test]
    fn test_size() {
        assert!(size_of::<FocusFlagCore>() <= 64);
    }
}
