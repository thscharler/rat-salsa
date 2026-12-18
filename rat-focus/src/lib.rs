#![doc = include_str!("../readme.md")]

pub mod doc {
    #![doc = include_str!("../doc.md")]
}
mod builder;
mod core;
mod flag;
mod focus;

/// Reexport of types used by a macro.
pub mod ratatui {
    pub mod layout {
        pub use ratatui_core::layout::Rect;
    }
}

pub use crate::builder::FocusBuilder;
pub use crate::flag::FocusFlag;
pub use crate::focus::{Focus, handle_focus};

/// Log-level
pub const LOG_FOCUS: u8 = 1;
/// Log-level
pub const LOG_OBSCURED: u8 = 2;
/// Log-level
pub const LOG_BUILDER: u8 = 4;

/// Focus navigation for widgets.
///
/// The effects that hinder focus-change (`Reach*`, `Lock`) only work
/// when navigation changes via next()/prev()/focus_at().
///
/// Programmatic focus changes are always possible.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Navigation {
    /// Widget is not reachable with normal keyboard or mouse navigation.
    ///
    /// __Note__
    ///
    /// This deactivates key and mouse focus, but you can still use `focus()`.
    /// Use this for widgets that need a special trigger to get the focus.
    ///
    /// __Note__
    ///
    /// If you want to deactivate key focus use `Navigation::Mouse`.
    /// If you want to deactivate mouse focus register an empty area.
    None,
    /// Focus is locked to stay with this widget. No mouse or keyboard navigation
    /// can change that. This flag can only be used if the widget already
    /// has the focus.
    ///
    /// __Note__
    ///
    /// This flag is meant as a junction between two separate `Focus` instances.
    /// A widget can be part of an outer focus cycle and create its own
    /// inner focus cycle for reasons. For as long as the inner cycle is active
    /// the widget will return `Navigation::Lock` and deactivate the outer
    /// focus cycle.
    Lock,
    /// Widget is not reachable with keyboard navigation, but can be focused with the mouse.
    ///
    /// __Info__
    ///
    /// For the opposite register an empty area and use `Navigation::Regular`.
    Mouse,
    /// Widget cannot be reached with normal keyboard navigation, but can be left.
    /// (e.g. Tabs, Split-Divider)
    Leave,
    /// Widget can be reached with normal keyboard navigation, but not left.
    /// (e.g. TextArea)
    Reach,
    /// Widget can be reached with normal keyboard navigation, but only be left with
    /// backward navigation.
    ///
    /// __Note__
    ///
    /// A widget can have some internal structure and wants to use Tab to
    /// navigate the structure. Such a widget will switch between
    /// `ReachLeaveFront` and `ReachLeaveBack` dependent on its internal
    /// navigation state.
    ReachLeaveFront,
    /// Widget can be reached with normal keyboard navigation, but only be left with
    /// forward navigation.
    ///
    /// __Note__
    ///
    /// A widget can have some internal structure and wants to use Tab to
    /// navigate the structure. Such a widget will switch between
    /// `ReachLeaveFront` and `ReachLeaveBack` dependent on its internal
    /// navigation state.
    ReachLeaveBack,
    /// Widget can be reached and left with normal keyboard and mouse navigation.
    #[default]
    Regular,
}

/// Trait for a widget that takes part of focus handling.
///
/// It's main concern is building up the focus structure
/// of the application by means of [build](Self::build) or
/// [build_nav](Self::build_nav). Secondary is giving
/// convenient access to part of the FocusFlag's state.
///
/// When used for a simple widget implement
/// - build()
/// - focus()
/// - area()
///
/// and optionally
///
/// - area_z() and navigable()
///
/// ```rust no_run
/// use rat_focus::ratatui::layout::Rect;
/// use rat_focus::{FocusBuilder, FocusFlag, HasFocus};
///
/// struct MyWidgetState { pub focus: FocusFlag, pub area: Rect }
///
/// impl HasFocus for MyWidgetState {
///     fn build(&self, builder: &mut FocusBuilder) {
///         builder.leaf_widget(self);
///     }
///
///     fn focus(&self) -> FocusFlag {
///         self.focus.clone()
///     }
///
///     fn area(&self) -> Rect {
///         self.area
///     }
/// }
/// ```
///
///
/// When used for a container widget implement
/// - build()
/// ```rust no_run
/// use rat_focus::ratatui::layout::Rect;
/// use rat_focus::{FocusBuilder, FocusFlag, HasFocus};
///
/// struct MyWidgetState { pub focus: FocusFlag, pub area: Rect }
/// # impl HasFocus for MyWidgetState {
/// #     fn build(&self, builder: &mut FocusBuilder) {
/// #         builder.leaf_widget(self);
/// #     }
/// #
/// #     fn focus(&self) -> FocusFlag {
/// #         self.focus.clone()
/// #     }
/// #
/// #     fn area(&self) -> Rect {
/// #         self.area
/// #     }
/// # }
/// struct SomeWidgetState { pub focus: FocusFlag, pub area: Rect, pub component_a: MyWidgetState, pub component_b: MyWidgetState }
///
/// impl HasFocus for SomeWidgetState {
///     fn build(&self, builder: &mut FocusBuilder) {
///         let tag = builder.start(self);
///         builder.widget(&self.component_a);
///         builder.widget(&self.component_b);
///         builder.end(tag);
///     }
///
///     fn focus(&self) -> FocusFlag {
///         self.focus.clone()
///     }
///
///     fn area(&self) -> Rect {
///         self.area
///     }
/// }
/// ```
/// Creates a container with an identity.
///
/// Or
/// ```rust no_run
/// use rat_focus::ratatui::layout::Rect;
/// use rat_focus::{FocusBuilder, FocusFlag, HasFocus};
///
/// struct MyWidgetState { pub focus: FocusFlag, pub area: Rect }
/// # impl HasFocus for MyWidgetState {
/// #     fn build(&self, builder: &mut FocusBuilder) {
/// #         builder.leaf_widget(self);
/// #     }
/// #
/// #     fn focus(&self) -> FocusFlag {
/// #         self.focus.clone()
/// #     }
/// #
/// #     fn area(&self) -> Rect {
/// #         self.area
/// #     }
/// # }
/// struct SomeWidgetState { pub focus: FocusFlag, pub area: Rect, pub component_a: MyWidgetState, pub component_b: MyWidgetState }
///
/// impl HasFocus for SomeWidgetState {
///     fn build(&self, builder: &mut FocusBuilder) {
///         builder.widget(&self.component_a);
///         builder.widget(&self.component_b);
///     }
///
///     fn focus(&self) -> FocusFlag {
///         unimplemented!("not in use")
///     }
///
///     fn area(&self) -> Rect {
///         unimplemented!("not in use")
///     }
/// }
/// ```
/// for an anonymous container.
///
/// focus(), area() and area_z() are only used for the first case.
/// navigable() is ignored for containers, leave it at the default.
///
pub trait HasFocus {
    /// Build the focus-structure for the container/widget.
    fn build(&self, builder: &mut FocusBuilder);

    /// Build the focus-structure for the container/widget.
    ///
    /// By default, this ignores the navigation flag and forwards
    /// to build. Implement this function if your widget
    /// needs to take an overridden navigation-flag into account.
    ///
    /// __Note__
    ///
    /// If you override build_nav() you can leave [build](HasFocus::build)
    /// empty.
    ///
    /// __Return__
    ///
    /// * Returns true, if the default behavior is ok. The default is
    ///   that the navigation will be overridden after this call.
    /// * Returns false, if the overridden flag is handled by the
    ///   widget manually.
    ///
    /// __Default__
    ///
    /// Default behavior is to call build() and return true.
    #[allow(unused_variables)]
    #[inline]
    fn build_nav(&self, navigable: Navigation, builder: &mut FocusBuilder) -> bool {
        self.build(builder);
        true
    }

    /// Access to the focus flag.
    fn focus(&self) -> FocusFlag;

    /// Provide a unique id for the widget.
    fn id(&self) -> usize {
        self.focus().widget_id()
    }

    /// Area for mouse focus.
    ///
    /// Generally, this area shouldn't overlap with other areas.
    /// If it does, you can use `area_z()` to give an extra z-value
    /// for mouse interactions. Default is 0, higher values mean
    /// `above`.
    /// If two areas with the same z overlap, the last one will
    /// be used.
    fn area(&self) -> ratatui::layout::Rect;

    /// Z-value for the area.
    ///
    /// When testing for mouse interactions the z-value is taken into account.
    fn area_z(&self) -> u16 {
        0
    }

    /// Declares how the widget interacts with focus.
    ///
    /// Default is [Navigation::Regular].
    fn navigable(&self) -> Navigation {
        Navigation::Regular
    }

    /// Does this widget have the focus or if the flag is
    /// used for a container, does any of widgets inside
    /// the container have the focus.
    ///
    /// This flag is set by `Focus::handle`.
    ///
    /// See [match_focus!].
    fn is_focused(&self) -> bool {
        self.focus().get()
    }

    /// This widget just lost the focus.
    ///
    /// This flag is set by `Focus::handle` if there is a focus transfer,
    /// and will be reset by the next call to `Focus::handle`.
    ///
    /// See [on_lost!].
    fn lost_focus(&self) -> bool {
        self.focus().lost()
    }

    /// This widget just gained the focus.
    ///
    /// This flag is set by `Focus::handle` if there is a focus transfer,
    /// and will be reset by the next call to `Focus::handle`.
    ///
    /// See [on_gained!].
    fn gained_focus(&self) -> bool {
        self.focus().gained()
    }

    /// This widget is not beneath the mouse-cursor.
    ///
    /// Focus runs a hit-test with the current mouse position
    /// for all the widgets. A widget is not obscured
    /// if the widget area matches and there is no other
    /// matching widget/container with a higher z-index.
    ///
    /// This flag is set when handling a mouse-event.
    ///
    /// __Note__
    ///
    /// Every mouse event runs this, except `Drag` events
    /// which set every widget to not obscured.
    ///
    /// `Drag` is usually only used after a starting `Down` event
    /// and the originating widget needs all of them not just
    /// the ones inside its area.
    ///
    /// __Note__
    ///
    /// This test only for visibility, the navigation flag is ignored.
    fn is_obscured(&self) -> bool {
        self.focus().obscured()
    }
}

/// Does a match on the state struct of a widget. If `widget_state.lost_focus()` is true
/// the block is executed. This requires that `widget_state` implements [HasFocus],
/// but that's the basic requirement for this whole crate.
///
/// ```rust ignore
/// use rat_focus::on_lost;
///
/// on_lost!(
///     state.field1 => {
///         // do checks
///     },
///     state.field2 => {
///         // do checks
///     }
/// );
/// ```
#[macro_export]
macro_rules! on_lost {
    ($($field:expr => $validate:expr),*) => {{
        use $crate::HasFocus;
        $(if $field.lost_focus() { _ = $validate })*
    }};
}

/// Does a match on the state struct of a widget. If `widget_state.gained_focus()` is true
/// the block is executed. This requires that `widget_state` implements [HasFocus],
/// but that's the basic requirement for this whole crate.
///
/// ```rust ignore
/// use rat_focus::on_gained;
///
/// on_gained!(
///     state.field1 => {
///         // do prep
///     },
///     state.field2 => {
///         // do prep
///     }
/// );
/// ```
#[macro_export]
macro_rules! on_gained {
    ($($field:expr => $validate:expr),*) => {{
        use $crate::HasFocus;
        $(if $field.gained_focus() { _ = $validate })*
    }};
}

/// Does a match on several fields and can return a result.
/// Does a `widget_state.is_focused()` for each field and returns
/// the first that is true. There is an `else` branch too.
///
/// This requires that `widget_state` implements [HasFocus],
/// but that's the basic requirement for this whole crate.
///
/// ```rust ignore
/// use rat_focus::match_focus;
///
/// let res = match_focus!(
///     state.field1 => {
///         // do this
///         true
///     },
///     state.field2 => {
///         // do that
///         true
///     },
///     else => {
///         false
///     }
/// );
///
/// if res {
///     // react
/// }
/// ```
///
#[macro_export]
macro_rules! match_focus {
    ($($field:expr => $block:expr),* $(, else => $final:expr)?) => {{
        use $crate::HasFocus;
        if false {
            unreachable!();
        }
        $(else if $field.is_focused() { $block })*
        $(else { $final })?
    }};
}

/// Create the implementation of HasFocus for the
/// given list of struct members.
///
/// Create a container with no identity.
/// ```
/// # use rat_focus::{impl_has_focus, FocusFlag};
/// # struct MyState { field1: FocusFlag, field2: FocusFlag, field3: FocusFlag }
/// impl_has_focus!(field1, field2, field3 for MyState);
/// ```
///
/// Create a container with an identity.
/// ```
/// # use rat_focus::{impl_has_focus, FocusFlag};
/// # struct MyState { container: FocusFlag, field1: FocusFlag, field2: FocusFlag, field3: FocusFlag }
/// impl_has_focus!(container: field1, field2, field3 for MyState);
/// ```
///
/// Create a container with an identity and an area that will react to mouse clicks.
/// ```
/// # use rat_focus::ratatui::layout::Rect;
/// # use rat_focus::{impl_has_focus, FocusFlag};
/// # struct MyState { container: FocusFlag, area: Rect, field1: FocusFlag, field2: FocusFlag, field3: FocusFlag }
/// impl_has_focus!(container:area: field1, field2, field3 for MyState);
/// ```
#[macro_export]
macro_rules! impl_has_focus {
    ($cc:ident:$area:ident: $($n:ident),* for $ty:ty) => {
        impl $crate::HasFocus for $ty {
            fn build(&self, builder: &mut $crate::FocusBuilder) {
                let tag = builder.start(self);
                $(builder.widget(&self.$n);)*
                builder.end(tag);
            }

            fn focus(&self) -> $crate::FocusFlag {
                self.$cc.clone()
            }

            fn area(&self) -> $crate::ratatui::layout::Rect {
                self.$area
            }
        }
    };
    ($cc:ident: $($n:ident),* for $ty:ty) => {
        impl $crate::HasFocus for $ty {
            fn build(&self, builder: &mut $crate::FocusBuilder) {
                let tag = builder.start(self);
                $(builder.widget(&self.$n);)*
                builder.end(tag);
            }

            fn focus(&self) -> $crate::FocusFlag {
                self.$cc.clone()
            }

            fn area(&self) -> $crate::ratatui::layout::Rect {
                $crate::ratatui::layout::Rect::default()
            }
        }
    };
    ($($n:ident),* for $ty:ty) => {
        impl $crate::HasFocus for $ty {
            fn build(&self, builder: &mut $crate::FocusBuilder) {
                $(builder.widget(&self.$n);)*
            }

            fn focus(&self) -> $crate::FocusFlag {
                unimplemented!("not defined")
            }

            fn area(&self) -> $crate::ratatui::layout::Rect {
                unimplemented!("not defined")
            }
        }
    };
}
