# 4.2.0-beta

* feat: add LineNumbers2 widget. LineNumbers is irredeemably broken.
* feat: add `Split::hidden(N, true)` to create initially hidden splits.
    - You can still use `SplitState::area_lengths()` and
      `SplitState::hidden_lenghts()` to save settings and
      `SplitState::restore_lengths()` to restore
      them.
* feat: add `StatusLineStacked::start_idx()` and
  `StatusLineStacked::end_idx()`.
    - They give you an index for the item just added. This is the index
      into the `[Rect]` that `StatusLineStacke::layout()` returns.
      Comes in if you need to access any of the areas, since it has no
      state where it would be stored otherwise.

## TextArea

Revisit EOF handling from the ground up. Removed all special casing
but retained the auto-insert of a newline at `(0, len_rows)`.
Most of the work went into rebuilding screen_to_pos and pos_to_screen
and everything that runs with it.

* feat: add a feature 'rendered_cursor' that will switch
  cursor rendering for text-widgets to a rendered one instead of
  the terminal cursor.
  `set_cursor_type()` still works.
* feat: add TextRange::new_ordered(). Will use the given positions and
  reorder them that `start<=end`. Sometimes useful.
* feat: make MATCH_STYLE more prominent.
  Yes there is builtin regex search, but there is no builtin UI for it.
* fix: `0x7F` needs to be treated as a control character. ratatui
  panics if it sees it.
* feat: scroll_to_pos now also does a bigger skip horizontally when the
  x pos is outside a band. This ensures 1) that there is always some
  surrounding text and 2) a bit less scrolling, maybe.
* feat: make TextOffset pub.
* feat: cache bytes_at_range()
* feat: add cache for byte_at() and byte_pos()
* feat: add caching for byte_range too. This completes the ensemble.

* feat: add LineNumbers2 widget to get over the shortcomings of the first
  one. The first one is such a poor and broken thing, I don't see a
  non-breaking path forward.

# 4.1.0

* feat: add StatusLineStacked::layout()

## Scroll

* feat: add Scroll::is_showing() and ScrollState::is_showing()

## TextArea

* feat: Add STYLE_SELECT constant.
  You can set this style for a text-range, and it will be colored
  the same way as a selection. depending on focus state.

* fix: set_tab_width needs to invalidate the cache.
* fix: scrolling with TextWrap enabled doesn't work properly
  => A change of the sub_row_offset needs to indicate a change too.

# 4.0.2

* clippy

# 4.0.1

* fix: Hover doesn't fully clear.

# 4.0.0

Major overhaul, looked at each widget and looked for out-of-bounds,
overflows and underflows and fixed quite a few of these.

An upgrade should be mostly painless, but a few widgets had issues
with a badly designed api and some breaking changes were made.
I tried to keep the breakage minimal.

## Major points

* Focus
  The 'obscured' flag has been added recently, which informs a widget
  that either the mouse-cursor for the current event doesn't hit any of
  its areas or that they are obscured by another widget with a higher
  z-index.

  This is now supplemented with a 'dragging' flag that is set by the widget
  during an active drag or hover. This overrides any area hit-tests and
  lets the widget process all mouse-events during a drag.
  This works out quite nice and lets a widget skip all of its
  event-handling when it's obscured.

  One more recent addition is that FocusFlag now holds a back-reference
  to the Focus it is part of. This gives widgets a few more possibilites
  to interact with the overall focus structure.

* The calendar and layout modules where split off in their own crates
  and are reexported here.
* Calendar widget, renders a calendar in a MxN grid.
* Hyperlink widget.
* List widget. Major design overhaul.
    * scroll_padding changes from N items to N rows,
      this works better for variable height items.
    * List now can be used like a layout that manages
      areas of a defined height, but leaves out the actual
      rendering. It's often easier to render to an area
      of a Buffer instead of building Lines of Text.

## LayoutForm

* feat: Fill in gaps for widget constraints
    * FillX, FillXStretchY, WideFillX and WideFillXStretchY
      now fill the widget to the maximum width available instead of
      the maximum width of all widgets. This only works well with Flex::
      Legacy, the other Flex variants claim that space for themselves.
    * WideStretchY was simply missing.

## Button

* feat: use the new dragging flag for cleaner hover.

## Calendar

Finally, there is a Calendar widget.

* show N months
* layout as NxM grid with the usual Layout constraints.
* fill Months either top to bottom or left to right.

Refactor the whole thing and move it to a separate rat-cal crate.

### Month

* feat: add height_all() that returns a height that fits all months.
* feat: add hide_week_numbers()
* fix: don't render a spacer after the last date in a week. fix
  width() to match.
* refactor: simplified rendering
* feat: the gap between two dates is now treated as belonging to
  the date before. better mouse behaviour.
* feat: add area_weeks_full which covers the week number and all
  days in a week. useful for drag-selecting full weeks.
* feat: custom month title

### Selection

* break: add CalendarSelection::set_lead(), this allows for
  general move_to and move_to_today.

* feat: RangeSelection: add anchor_selection()
* feat: SingleSelection: add mouse behaviour when clicking
  on the weeknumber or anywhere in the widget that is not a date.

### CalendarState

* refactor: rebuild movement such that it still works if n and
  the step-size is not synced nicely.
* fix: panic for N == 0. And document that behaviour.
* feat: fill up the api for each SelectionModel.
* fix: selecting a week-number should focus on the clicked month.
* fix: scrolling should use the calendar area
* fix: use container area for focus and doc its usage
* fix: named() should propagate to each Month

## Choice

* use the new dragging flag for the scrollbar.

## Clipper

* feat: add render_with_content() and render_with_content2() to Clipper,
  Form and View. Necessary to render things like Tabbed and Split which
  need two passes to render the frame and the content.
* feat: use the new dragging flag.

## ComboBox

* feat: use the new dragging flag.
* fix: clear needs to set the default-value to the text-field too.
* fix: select() needs to set the text whenever there is a valid selection.

## Form

* feat: add render_with_content() and render_with_content2() to Clipper,
  Form and View. Necessary to render things like Tabbed and Split which
  need two passes to render the frame and the content.
* feat: use the new dragging flag.
* fix: rendering without navigation should reset the state areas
  for next/prev.
* fix: don't draw the navigation areas out of bounds for small sizes.
* fix: unknown widgets are relocated with relocate_hidden()
  /relocate_popup_hidden() to account for such layout changes.
* fix: rendering without navigation should reset the state areas for
  next/prev.
* fix: form Block should be rendered when set, not just when
  navigation is rendered.
* fix: forward auto_label to FormBuffer.
* fix: changing the Layout should limit the current page.
* fix: prev_page() and next_page() correct an out-of-bounds page.

## Hover

* refactor: use the faster algorithm from clipper to copy to
  output.
* Use the area given to render as outer bounds, only fallback to
  the `Buffer::area` if that one is empty.

## Hyperlink

* feat/break: Don't use a Span for the text, allow
  setting a Style instead.
* feat: do basic sanitation for both strings, mostly strip
  control chars before displaying.

## List

* refactor: rebuild `scroll_to()` from scratch. Did work poorly for
  variable height rows.
    * break: change the definition of scroll_padding from **N items** to
      **N rows**. This gives better results with
      oversized rows. And less flickering with variable row
      heights.
* feat: List gets a rendering path where it doesn't render its
  content itself. It just lays out widget_areas and leaves the
  rendering to the caller, similar to Split and Tabbed.
* feat: uses new dragging flag.
* feat: `width()` and `height()` now consider block+scroll. width
  adds a highlight-width to its minimum.
* fix: the row-height of a list-item is only used if
  varying_row_heights is active. otherwise the height of the
  first row is taken as a measure.
* fix: row_at_drag didn't account for reversed list.
* fix: List::height() calculated the height wrong.
* fix: limit row-height to 255 without panicking.

## menu module

* feat: use the dragging flag.

## MsgDialog

* fix: Center alignment for the message seems to be an error.
* fix: use sensible defaults for markdown header style fallbacks.

## Radio

Layout overhaul. Remove the focus-mark and color the selected
item instead (already did this). If there is no selection, all
items are colored as focused.

* feat: removed my own layout calculation and just use Layout.
    * adds Flex + Spacing
    * old RadioLayout is mapped to Flex::Start and Flex::SpaceBetween.
* fix: use display_width instead of grapheme length for true_str/false_str.
* fix: possible div/0
* fix: use the dragging flag.

## ScrollArea

* feat: add ScrollAreaState::focus(). This lets you set the
  FocusFlag of your widget. ScrollAreaState can then set the
  dragging flag while dragging one of the scrollbars.

## Slider

* feat: the RangeOp trait had too many problems with underflows/overflows
  for
  signed ranges. Replaced with `Slideable`, it concentrates on solving the
  prev/next problem and nothing else.
* feat: uses new FocusFlag::dragging.
* rendering: always scale the value-range to the full length of the track.
  then center the knob around that position as good as possible. Now the
  knob
  is rendered directly under the mouse cursor after a click.

## Splitter

* feat: adopt the new dragging flag.

## StatusLine

* fix: missed to fill StatusLineState::areas.

## StatusLineStacked

* break: Simplified the api, start/center/end are left, end works
  from left to right, not reversed. A bit of
  margin. Changed the layout to an actual Layout.
  Can't imagine anyone actually used that abomination.

## Tabbed

* feat: add Tabbed::tab()
* fix: possible underflows/overflows
* doc: add clarifications.

## text module

* fix/break: Fix issues with ZWJ. This required some api changes,
  especially in TextRange and TextStore.
* fix: The features for unicode_lines and cr_lines are
  now used everywhere they could apply, making the text-widgets use the
  same definition for line as the underlying ropey.

## Toolbar

* fix: hotkeys reported the wrong tool index.
* doc: handle_events() needs special conditions. doc them.

## View

* break: render_popup should take Option<W> instead of W to be in sync with
  the others.

* feat: add render2() like in View and Clipper.
* feat: add render_with_content() and render_with_content2() to Clipper,
  Form and View. Necessary to render things like Tabbed and Split which
  need two passes to render the frame and the content.
* feat: adopt the dragging flag.
* fix: rendering error. fix: render_popup() needs to hide the widget if it
  isn't rendered at all.

# 3.7.0

* refactor: move layout related things to a separate crate.
* fix: Month: some bounds check

## rat-theme4

* fix: parsing bugs

## rat-layout

* new crate, moved layout calculations from rat-widget there.

# 3.6.0

* feat: add RightOrLeft and LeftOrRight constraints to PopupCore.
* feat: rewrite and test the placement-logic of PopupCore.

## Scroll

* fix: wrong mapping in override_vertical() and override_horizontal.
* fix: possible overflow of offset
* fix: items_removed() should shrink the removed area and drag
  the offset to the start.
* feat: expose layout() fn

# 3.5.2

* fix: Choice: Button shouldn't overflow the render area.
* fix: Split: Navigable::None should change to Navigable::Leave
  when the split is focused.
* feat: better logging for rat-focus

# 3.5.1

* fix: panic with no split-areas

# 3.5.0

* feat: Toolbar: gap() text, spacing(),
* break: Split: set_area_len() now adjusts the other areas
  instead of blindly setting a width.
* fix: Split: handling of an overridden focus-navigation was wrong.
* fix: Split: allow mouse focus of individual splits.
* feat: Split: hidden splits are now completely hidden and transparent.
* feat: Split::restore_lengths() allows restoring the split-state
  from stored area lengths and hidden split widths.

# 3.4.1

* fix: Choice: handle_events should use Regular
* feat: Toolbar: add MouseOnly event handler and free functions
  for event-handling.
* feat: Toolbar: add spacing() and a gap-text. Clarify the indexes
  in ToolbarOutcome
* feat: StatusLineStacked: add spacing and a gap-text.
* fix: Remove Popup event handling.
* fix: panic when more than 1 split.

## Focus

* fix: Adding tests showed a number of small bugs.
* feat: More legible debug output.

# 3.4.0

* fix: hover doesn't work with new obscured-flag.
  used by Button, Form, Splitter and Tabbed.
* fix: Tabbed: Navigation didn't yield the correct Outcome.
* fix: Tabbed: rendering tabs looked a bit off.
* fix: Tabbed: use more precise area for Focus.
* fix: Splitter: use more precise areas for Focus.

# 3.3.3

* feat: add Hyperlink widget.
* feat: Choice: add hover functionality independent of the selection.
* feat: Toolbar: Radically simplified.
    * remove collapsing buttons.
    * use Layout for the actual layout with all features exposed.
    * move hotkey definition to the widget.
    * add Scroll for Choice tool
* fix: Tabbed: BREAK: build_nav() gets a bool return value.

## Focus

* minor BREAK: build_nav() gets a bool return value.
  This resolves the entanglement with build().
  The FocusBuilder now *always* calls build_nav() which, by
  default just forwards to build and returns true.
  By returning false here the widget now can veto the
  overridden navigation-flag and do whatever it needs.

* feat: add the ability to access the Focus through FocusFlag.
  This gives widget implementations access to the current Focus it joined.

* fix: flip_focus() should reset the temporary flag.
* fix: a few more functions are deprecated now, proven useless.

## Table2

* fix: implement Debug for States
* fix: some quirks with table-editing.
* fix: row count was wrong if there is less than one page of data.
* fix: for tables with a single row-height don't try
  to find the row-height for every data-row.
* fix: skip rows by iterating over them instead of using nth.
  this gives an exact row-count even for iterators that
  don't provide a size_hint. assume that a size-hint other than
  0 is correct and use the fast path with nth() for this case.
* feat: move a few temporary allocations to the state and reuse them.

# 3.3.2

* fix: highlight style only repeated when repeat_highlight_symbol is set.
* feat: change GenericLayout::place() to do its work lazy. This way placing
  a layout doesn't break the page information.

## Table + Table2

fix: Table::scroll_to_pos used the wrong area for the widget height.

# 3.3.1

* fix: Table: scroll_to_pos used the wrong area.

# 3.3.0

* break: List was quite broken. Replicating the ratatui List
  behavior is not trivial, rebuilt rendering from scratch. *This
  necessitates a copy of ListItem.*
  So your list rendering might fail if you import the ratatui-ListItem.
  Changing the import is good enough, but it breaks.

    * feat: supports highlight markers.
    * feat: supports scroll-padding.
    * feat: navigation with variable row-heights.
    * feat: supports ListDirection.

* fix Splitter and Tabbed focus problems with new 'obscured' feature.

* fix: #34
  ListState::scroll_to_pos() now scrolls to the given
  position if the area is empty. This occurs before the
  first render.

* fix: break from rat-focus.
* fix: focus issues from new 'obscured' feature.

## rat-focus

Adds a new 'obscured' feature that marks widgets as obscured/not obscured.
A widget is not obscured if it succeeds a hit-test with the current
mouse position and there are no widgets/containers with a higher z-index
that are hit first.

Works fine for all popup/dialog like widgets.

## rat-ftable2

* feat: add *rat-ftable2* with a new, easier API.

    * Will keep both until the next major release.

    * Table data is a regular Iterator.
    * Rendering is done with specific closures per Cell
      and for the full row.
    * Remove unused parameters.
    * Merge layout_width and layout_column_widths
    * Better support for varying row-heights.

  It reuses some types and traits from rat-ftable and
  is included as the table2 module.

## rat-ftable

* Adds TableOutcome::Header and TableOutcome::Footer
* Adds TableSelection::clear()

* fix scrolling behavior for scroll_to_pos().

    * If the inner area is empty it uses the given position as offset.
      This helps when setting the offset before the first render.

    * add Table::varying_heights().
      If this is set, then the individual row-heights for all the
      rows are stored as part of the state. If this flag is not used,
      the height of the last rendered row is stored in the state.

  This information is used in scroll_to_row() to ensure that the
  row is made fully visible.

  TableState::items_removed(), items_added() and rows_changed()
  fix the row-height data too.

## rat-reloc

* Fix issues with TextAreas inside of view widgets.

## rat-text

* Fix cloning issues.

# 3.2.1

* fix: Menubar and PopupMenu didn't work correctly with mouse-focus.

# 3.2.0

* feat: Add the concept of `mouse-focus` to focus-handling.
  This will be set for every mouse-event to find the widget-areas
  that pass the hit-test. Handles z-indexes and overlapping areas
  correctly.

  This makes the special event-handling for Choice and ComboBox obsolete.
  They can be used just as any other widget during event-handling now.

  Any widget that is hidden underneath the popup will see that its
  mouse-focus is `false` even if the mouse-position is within its bounds.
  This requires, that _every_ widget needs to check this flag. But
  moving this check from the widget _user_ to the widget _implementor_
  is still a nice win.

* refactor: all widgets use mouse-focus now.

# rat-event

* Popup is now obsolete. There should no longer be a need to differentiate
  between Regular and Popup event-handlers with mouse-focus now.

# 3.1.1

* fix: Media matching with ct_event!
* fix: panic! in View

# 3.1.0

* feat: ListSelection::validate_rows(), items_added() and items_removed()
  validate_rows/cols() is called after rendering and clips the selection
  to the number of rows.
  items_added() and items_removed() is called from the same functions of
  Table
  and allows updating the selection.

# 3.0.3

* feat: add cli-clipboard feature
* feat: Paired: add support for label+widget.

# 3.0.2

update dependencies

# 3.0.1

the real deal ...

# 3.0.0

ratatui 0.30

# 2.11.0

* feat: add Choice::unknown_item() as placeholder for unknown values.
* refactor: move color_input to rat-widget-extra.
* fix: PairedWidget missed Debug impl
* feat: new widget Toolbar
* fix: Tabbed rendering bug.
* feat: Split: add scaling behavior for each split area.

## rat-text

* add support for a rendered cursor.

## rat-ftable

* feat: add Table::show_empty()

# 2.10.0

* break: rename styles_ext() to styles() and the current styles() to
  section_styles(). Then it fits in with the rest.

# 2.9.1

* mention rat-widget-extra

# 2.9.0

* feature: ScrollArea: add render_block() and render_scrollbars() as
  separate functions.
    * break: ScrollArea: remove corresponding flags

# 2.8.0

* break: move ColorInput to rat-widget-extra. Optional widgets are
  a better fit there.
* feature: Tabbed uses FocusBuilder::build_nav() to allow navigation
  to the tabs.
* feature: add a bit of markdown to MsgDialog. Can now set a
  background-color for headers.
* feature: Paragraph: allow hiding the focus marker.

* feature: Focus: add flip_focus() to switch between menubar and
  some selected widget.
* feature: Focus: add HasFocus::build_nav(). This is called when the
  default Navigation is overridden when adding the widget to FocusBuilder.

# 2.7.0

* refactor: Splitter, Choice, Combobox: ignore are given to popup.
  use state-area instead.
* feature: Form: add set_layout()
* feature: FileDialog: Ctrl+A to select all files.
* fix: FileDialog: don't replace manual extension.
* fix: relocation for Split, Choice, Combobox and Tabbed
* fix: relocation for Clipper, Form and View
* fix: reexport of TextTab

* fix: TextInput, TextInputMask: selection was not shown when the invalid
  flag is set.
* feature: add a derive_text_widget! macro to generate most
  of the function forwarding when implementing a specialized text-input.
  can be used wholesale or for groups of functions.
* fix: oob in TextInputMask
* break: make a few fields in ColorInputState private that should only
  be changed by an api call.

* feature: add policy to ScrollStyle
* fix: ScrollArea no longer panics if no scrollbar state is set.
  uses a fallback now.

* refactor: Menubar: when rendering the menu-popup the given area is
  ignored
  and the area is taken from the state.
* fix: Menubar had some problems with relocations.

* feature: Table: add move_deselect(). deselects and resets the offset.
* feature: Table: add width() and height() for a minimum size of the table.
* fix: Table: show some warnings only when activated by a feature flag.
* refactor: Table: EditableTableVecState returns a clone of the Vec now
  instead of moving the Vec.

* feature: Focus: add flip_focus() to switch between menubar and
  some selected widget.

# 2.6.0

* fix: List event-handling.
* feature: GenericLayout add append() function to merge two layouts.
* fix: LayoutForm: maintain 1 space between label and widget for longer.
* fix: Tabbed: underflow
* fix: Clipper: out of bounds

# 2.5.1

* fix: change navigation keys for Split. Cursor not
  moves between splits and Ctrl+Cursor resizes.
*

# 2.5.0

* refactor/fix: All widgets now use the same logic when
  using a Block from some xxxStyle struct. And all xxxStyle structs
  now have the abilitiy to just set the border_style and the
  title_style without defining a full Block.

* refactor: doesn't fit with Form or Clipper. Add LayoutWidget, that
  just does the layout calculation and acts as the main widget.
  The existing SplitWidget is fine.
  deprecate into_widget() and into_widget_layout() and use the
  standard into_widgets() to create the two widgets.

* feature: add layout_dialog() to LayoutOuter

*

# 2.4.0

## Conformance test

* feat: add test_conformance that checks the API of the different widgets.
    * fixes a lot of missing API.
* implement HasScreenCursor for every widget.
* implement RelocatableState for every widget.
    * check the implementations for missing areas.

## Widgets

### Slider

* Slider: Better mouse behaviour.

### Calendar

* Calendar: Home/End now work with SingleSelection.

### Combobox

* Combobox: Enter should flip the popup.

### Choice

* Choice: add select_marker() char.
* Choice: set default type to usize.

### FormLayout

* FormLayout: add gap() to add gaps between widgets.

### Clipper/Form/View

* Clipper: add buffers_uses_view_size(). Normally Clipper
  minimizes it's Buffer, but when rendering Popups this leads to
  strange behaviour.
* Clipper: add missing render2()
* Clipper, Form, View: add render_popup() with new semantics.
* Clipper, View: remove final stage and add a finish() fn instead.
* Clipper, Form, LayoutForm: set a default type of usize.
* Paired: improve Constraints.

## rat-menu

* break: PopupMenu: width() -> menu_width() and width_opt() ->
  menu_width_opt()
  at the same time adding width() and height() that return the dimensions.

* feature: add Block to MenuLine
* fix: minor things to conform to the api guidelines.

## rat-text

* feature: ColorInput mouse handling added.
* fix: SHIFT-Backspace should work everywhere now.
  Acts the same as plain Backspace.

## rat-reloc

* feature: add relocate_popup() and relocate_popup_hidden()
  widgets need to differentiate regular areas and popup areas,
  as they are not rendered at the same time.

## rat-focus

These changes are related to the introduction of on_gained()
and on_lost() callbacks:

* break: FocusFlag::name() changed from &str to Box<str>.
* feature: FocusFlag::set_name() now available.
* FocusFlag::with_name() adds a name later.

# 2.3.0

## ColorInput (new)

For input of 'Color' values. Supports RGB, HSV and hex-encoded for now.

## Text widgets

* feature: MaskedInput add
    * section_id(): get the section of the mask at a position
    * section_text() and set_section_text(): set the text content per
      section
    * value() and set_value(): parse out the text content/set a value type
      as content.
    * section_value(): parse out the text content per section.
    * set_section_value(): set the content per section.
* fix: sync text-styling between all the text-widgets.

# 2.2.0

## rat-theme4

New theme crate rat-theme4. Not using defined functions or a trait any
longer.
Just a map style-name -> style. But with some niceties that make life
easier.

## Widgets

### DialogFrame (new)

New widget that renders a dialog frame and Ok/Cancel.

### Button

fix: missing clear()

### Checkbox

fix: missing clear()

### Form

fix: no background was rendered when navigation is disabled.

### View

feature: improved api for defining the view-area.

## Focus

* feature: allow calling future() for container flags.

# 2.1.0

### Combobox (new)

* feature: add a Combobox widget. As in 'editable choice'.

### FormStyle

* feature: add show_navigation

### LayoutForm

* refactor: deprecate border() and replace with padding()
* feature: allow page-breaks for endless layouts. This will do a
  column-break for the layout.
* fix: column_spacing must apply only cols-1 times.
* fix: widget-width calculation must differentiate between regular and wide
  widgets.

### LayoutOuter (new)

* feature: add LayoutOuter for window/dialog areas. one more approach of
  this.

### Choice

* feature: add a behaviour for focus-gained. whether to open the popup
  immediately or not.
* fix: Choice need not render the selected item when used for a Combobox.

### Checkbox

* feature: add behaviour for mouse-checks. single or double click.

### Clipper/Form/View

* fix: sync rendering of Clipper and Form.
* fix: add locate_label and locate_widget back into Form
* fix: locating an area didn't check if the area itself is empty, before
  intersecting with the buffer area. or so.
  now it uses Rect::intersects() everywhere, this handles the empty-area
  case just fine.
* feature: Clipper::relocate() is available again with a better api.
* fix/feature: do all the fixes for View too. Can't break things now, so I
  add version-2 of some functions and deprecate
  everything else.

## rat-popup

* break: change the type of PopupCoreState::active to Rc<Cell<bool>>.
  This is a requirement for Choice to make the focus-callbacks work.

## rat-focus

* feature: add callbacks for on_gained/on_lost. These are meant for
  widget implementors to get reliable notifications for these.
  Of course, it requires that you put part of your state behind Rc's ...

  These are also called for container-flags for completeness.

## rat-text

* break: TextInput, TextInputMask, TextArea: change types of
  scroll_to_cursor, overwrite, on_focus_gained, on_focus_lost
  to allow using them as shared state.
* feature: TextArea; add set_value() and value() as alternatives for
  set_text() and text()
  This syncs with the other widgets.
* fix: range-bounds panic in delete_next_word()

## rat-ftable

* feature: set a default type for Table<Selection=RowSelection>
* feature: Table: add rows_changed()
* fix: EditableTableVec: auto-insert an empty row and start editing if the
  table starts with 0 rows.
* fix: EditableTableVec: up key when editing should move to the row above.
  same with down key
* fix: EditableTableVec: removing the last row should start editing a new
  row immediately.
* fix: rendering the scrollbars lagged. the relevant values where only set
  after the scrollbars where rendered. fixed by
  splitting block/scollbar rendering.
* fix: deprecate auto_layout_width. not useful.
* fix: remove debug()

## rat-reloc

* feature: add relocate_hidden to RelocatableState trait.

# 2.0.0

* breaking changes in rat-text
* breaking changes in rat-popup
* breaking changes in rat-menu

# 1.3.0

* feature: add ListState::selected_checked()
* feature: add StatusLineStacked widget
* fix: ListState::row_area()

# 1.2.2

* fix: render order in form::Form
* feature: FileDialog allows setting the last_path.

# 1.2.0

* docs: much updated

## major

* LayoutForm revisited.
    * add multi-column layout.
    * flex now correctly layout the columns.
    * add widgets()
    * add end_all()

* add form::Form
    * this replaces all the pager widgets with one widget.
        - DualPager is no longer useful with multicolumn layouts.
        - SinglePager and Form can merge and include Pager as well.
        - PageNavigation no longer needs to be a separate widget.
    * removed all useless api

## minor

* Button: add clear_areas()
* Tabbed: use Up/Down keys in addition to Left/Right to navigate.
* add simple_grid() layout function. supersede layout_grid() with
  layout_as_grid()
* Clipper: replace final widget with finish().
*
* remove Caption.

* remove unused feature 'unstable-widget-ref'

# 1.1.0

* new: Add widget `Caption` that can be used as a label.
  It can use a hotkey to set the focus to an associated widget.
  It can show the hotkey as part of the label either always, on hover
  or when the widget is focused.
    * added to SinglePager, DualPager, Form and Clipper as alternate label.

* new: PairedWidget is a wrapper for widgets. With this wrapper a Widget
  can be paired with a StatefulWidget for display.

* fix: SinglePager shows the first page if called with an unknown widget.
* fix: Display of the next page was wrong with DualPager.
* fix: Form, Pager, SinglePager, DualPager: render_label had a broken api.
  fix.
* fix: Split adds a few length checks and ignores some out-of-bounds
  requests.

* feature: Form, Pager, SinglePager, DualPager: add auto_label() flag to
  disable default label rendering.
* feature: View: add Style for areas outside the rendered view.
* feature: MsgDialogState::new_active() added.
* feature: add no_block() to FileDialog if you really don't want a border.

# 1.0.5

* fix: FileDialog: missing active()
* fix: MsgDialogState: missing new()
* fix: Hover should be marked as unstable.

# 1.0.4

* feature: Splitter: simplify usage with new into_widget_layout()
  which doesn't need the split-widget approach any longer.
* fix: Splitter: hidden splits shouldn't be resizable.
* feature: Form: add block() and style()
* feature: SingePager, DualPager, Form, Clipper: allow setting the layout
  with the widget. just forward to the state.

# 1.0.3

* fix: Rendering of selection in Month. Use underlined
  for lead instead of reversed().

# 1.0.2

* feature: Choice: add reverse_select_by_char()

# 1.0.1

* fix: ensure that the select_style is always patched onto the
  base-style. This makes a select-style `Style::new().underlined()`
  work fine.

# 1.0.0

... jump ...

# 0.37.2

* fix: Choice: manual popup-len should still consider number
  of items.
* feature: Choice: add width() and height() to ChoiceWidget; add
  layout() to ChoicePopup
* feature: FileDialog: use F1-F5 to jump to different parts.

# 0.37.1

* feature: add Hover widget
* fix: MsgDialog should focus the text.
* fix: use dirs instead of directories_next.

# 0.37.0

* break: CalendarSelection: remove clear()
* break: CalendarSelection: rename len() to count()
* break: Button: rebuild hot-key. make a very, very minimal thing
  that works with button.
* break: ListSelection add count()
* break: Pager&Co: add try_label_str_for() and try_label_str() for
  optional results. default returns "" as default for missing labels.
* feature: add new widget Form that further reduces the surface
  at the price of loosing functionality.

# 0.36.0

* break: full rebuild of the calendar module
    * add a Selection model
        * NoSelection
            * navigation but no selection
        * SingleSelection
            * single date selection + all the navigation.
        * RangeSelection
            * select date ranges
            * week/month selection
    * add Ctrl+Home for go to today.
    * add Home/End for start/end of month.
    * add click+drag selection for days and weeks
    *
    * add CalendarState for a true multi-month calendar. there is no
      default widget using
      this, as there are many possible layouts.
    * add Calender3 as a simple scrolling 3-month calendar. Using
      CalendarState.
    * rename MonthStyle to CalendarStyle

* break: Choice: remove Regular event-handling and do everything
  in the Popup event handler. Simplifies usage.

* fix: Choice eventhandling.
    * move_to, move_up and move_down now return a ChoiceOutcome to cover
      all of the behaviour.
    * event-handling for the popup is tricky. rewritten to make it more
      stable.
    * add PageUp/Down, Home, End key handling.
* fix: Splitter now does the base style correctly.

* feature: Splitter: use alt+ArrowKey for split navigation.
* feature: Splitter: add horizontal() and vertical() constructors.
* feature: Paired: can work with Widget now.

# 0.35.0

* break: ButtonOutcome moved to the event module as all the other
  Outcome types.
* break: add CheckOutcome::Value, ChoiceOutcome::Value, RadioOutcome::Value
  and SliderOutcome::Value to signal changed values separate from other
  changes.
* break: Outcome types are no longer non_exhaustive. Any change to an
  outcome type is breaking regardless of this flag.
* break: create ChoiceCore to define common behaviour between Choice
  and Radio.
    - Both can work with empty lists of choices now.
      They preserve any value set with set_value() regardless if it is
      present in the list. Such an undefined value will be displayed
      with all unchecked radios or an empty choice. This gives decent
      behaviour if the list of choices diverges from the actual data.
      At least it prevents a silent reset.
    - Adds back default_value semantics. The default-value falls back
      to T::default() if not set.
* break: Clipper, SinglePager, DualPager now hold a Rc<
  RefCell<GenericLayout>>.
  This enables clear() to reset any current layout. This comes in handy
  if some event handling invalidates the layout. This adds valid_layout()
  to all widgets. An empty layout is always invalid. And it detects size
  changes.

* feature: Allow setting the navigation markers for PagerNav.
  Hide page-numbers if there is only one page. If no explicit
  border is set for PagerNav no space will be reserved for
  the navigation markers. They will render over any content.
* feature: Choice: add clear()
* feature: Choice: add behaviour flags
    - ChoiceSelect::MouseScroll - select in the popup-list with scroll.
    - ChoiceSelect::MouseMove - select in the popup-list with mouse moves.
    - ChoiceSelect::MouseClick - select in the popup-list with click and
      allows drag.
    - ChoiceClose::SingleClick - close popup with single click
    - ChoiceClose::DoubleClick - close popup with double click.
* feature: calendar::Month uses ISO week-numbers now.
* feature: calender::Month can now operate without setting start-date
  on the widget. It uses any start-date coming from the state.
* feature: calender: better event-handing for `&[[MonthState]]`.
    - add a MultiMonth qualifier for event-handling. This allows
      setting a month-delta when moving beyond the displayed dates.
      It requires Focus now for correctly focusing the current Month
      widget.
    - Scrolling through dates outside the displayed months now changes
      the start_date in the state. So start-date must not be set
      when rendering the Month widgets.
    - Result is now plain CalOutcome::Day/CalOutcome::Week dependent on
      the actual selection.
    - PageUp/PageDown supported
* feature: Button: add hover functionality.
* feature: Clipper: add scroll_to(widget)

* fix: Choice must not send a change when it reacts to focus changes.
  The relevant repaint is already triggered by Focus itself.
  This leads to a double repaint and possible other disruptions.
* fix: Choice doesn't consume Enter and Esc if the popup is already hidden.
* fix: use unicode_display_width for Slider
* fix: LayoutForm: off by 1
* fix: Clipper renders the correct background style now.

# 0.34.0

* break: Choice: remove default_key, replace with simple select(0).
* break: Choice: change selection from optional to plain usize.
* break: Slider: refactor: change from Option<T> to T. out of bounds is
  handled differently. ease of use.
* break: Checkbox: remove default-settable. too complicated.
* fix: scrolling in Pager shouldn't consume event if nothing happened

# 0.33.1

* moved all rat-crates to one repo

# 0.33.0

* break: LayoutForm

  FormLabel::Str is split in FormLabel::Str and FormLabel::String with
  a simple &str or String as data. Makes using those much easier.
  Both behave the same otherwise.

  Remove FormLabel::Measure and FormWidget::Measure and replace them
  with min_label() and min_widget().

  FormWidget::Wide, StretchX, WideStretchX, StretchXY, WideStretchXY
  all gain a preferred width.

* break: Choice and Radio return an owned value for value().
  There are new value_ref() and value_opt_ref() that return a reference.
  Most of the time the owned value is easier to handle.

* feature: Pager et al get a few new render() methods for special cases.
* feature: add PairedWidget. Can render 2 widgets side by side in one
  layout area. There are a few simple constraints how to divide the
  space.
* feature: Pager et al allow access to the buffer during rendering.
* feature: Choice gets popup_offset()

* fix: SinglePager, DualPager ensure that the current page
  doesn't exceed page-count.
* fix: LayoutForm. StretchY doesn't work on the last page.
* fix: underflows in LayoutForm
* fix: Clipper::layout_size() must return a Size with height u16::MAX.
* fix: Pager styles labels only if expressedly set.
* fix/break: DualPager must use FnOnce for its render functions too.
* fix: Button cannot rely on Key Released. Add a flag to rat-focus
  to recognize this. The button doesn't show a 'clicked' behaviour
  if no Key Released is accessible.
* fix: Button triggered for a lone Mouse-Up event without
  a prior Mouse-Down.

# 0.32.0

* break: Replace StructuredLayout with GenericLayout
    * removes the array-based access of StructuredLayout with Label+Widget
      areas.
    * adds support to render arbitrary Blocks as part of the layout.
      this allows to add support for groups of widgets during
      layout calculation.

* feature: add new LayoutForm.
    * page-breaking layouts.
    * Flex support
    * widgets can fill the available width.
    * widgets can use remainder space after a page-break.
    * align labels with the widgets.
    * keep and auto-render labels.
    * allow groups of widgets with a surrounding block.
    * blocks can stack.
    * manual page-breaks.
    * line-spacing.
    * margins via Padding().
    * margins can switch between odd/even pages.

    * creates a GenericLayout

* break: add Pager and PageNavigation widgets and reimplement
  SinglePager and DualPager using those.
* break: SinglePager and DualPager use GenericLayout now, breaking all of
  their api.
* break: Clipper uses GenericLayout now, breaking all of their api.
* break: remove separate ClipperLayout and PagerLayout. Layout now only
  needs a single stage and creates a GenericLayout directly.
* break: layout_edit() reimplemented. Creates a GenericLayout now.
* break: layout_dialog() reimplemented. Creates a GenericLayout now.
* break: layout_grid() reimplemented. Creates a GenericLayout now.

* break: add a value type T to Choice and Radio. This makes
  them so much easier to use, as the underlying values never
  align with the displayed text. Requires only PartialEq from T.
* fix: show focus for Choice

# 0.31.0

* remove uses of ZRect. Choice now adds two areas for its parts.

# 0.30.0

** upgrade to ratatui 0.29 **

* break: removed View and Viewport. These container widgets are
  not good enough. and cumbersome to work with.

* add new View and the view-like Clipper, SinglePager and DualPager
  widgets.
    * Clipper minimizes the required rendering.
    * SinglePager/DualPager don't scroll but page.
      These don't use a temporary Buffer.
* add new StructuredLayout as a collection of Rect.
    * the various layout_xx() return one.
    * ClipperLayout and PagerLayout use it.
* add Checkbox widget
* add Radio widget
* add Slider widget
*
* feature: make Paragraph more useable. Add focus-style.
* feature: add width() and height() to the widgets with a known/required
  size.
* feature: show weekdays in Month widget.
* feat: implement RelocatableState for most widgets.
* fix: button click is not visible in some terminals. add armed_delay()
  as a primitive fix, which just sleeps for a few milliseconds.
  that's enough time for the terminal to render the armed-state
  before switching to clicked-state.
* fix: keyboard resizing of Split
* fix: allow drag to select tabs.
* check fallbacks when no styling is applied. across all widgets.

* refactor: styles for FileDialog
* fix: revert_style()
* fix: arg order in reset_buf_area()

# 0.29.0

* break: rename DualPagerRender to RenderDualPager
* break: rename SinglePagerRender to RenderSinglePager
* break: rename ClipperRender to RenderClipper
* break: move View and Viewport to separate module view.
* break:

* feature: add ViewStyle
* feature: add ChoiceStyle
* feature: add block and scroll styling to ListStyle
* feature: add block to MsgDialogStyle
* feature: add ParagraphStyle
* feature: add ShadowStyle
* feature: add block to SplitStyle
* feature: add tab_type, placement and block to TabbedStyle
*

# 0.28.2

* feature/fix: some api refinement with SinglePager and DualPager.

# 0.28.1

* feature: Choice widget looks quite complete now.
* update: rat-scrolled
* feature: add widget Clipper, similar to xxPager but does scroll.
* break: sync api for Clipper, SinglePager and DualPager.
  xxPager now uses into_widget() style and has a second stage
  that does all the area mapping.

# 0.28.0

* break: change name in xxxStyle

* feature: Choice widget started, wip.

* fix: changes in rat-popup
* fix: bigger close area for tabs

# 0.27.0

* break: final renames in rat-focus.

* add widgets SinglePager and DualPager.

# 0.26.0

* break: renamed MenuBarState to MenubarState.
* break: PopupMenu uses rat-popup as base. Changes the API.

* feature: add Shadow widget, that draws a drop shadow.

# 0.25.0

Sync version for beta.

* feature: Add movement between different calender::Month.
* feature: Add SplitResize strategy for resizing splits.
* fix: sync+document state structs.
* refactor: sync list edit with table edit. add examples.
* refactor: moved menu widgets to separate crate rat-menu.
* refactor: simplified Tabbed. The internal widgets for the frame
  are no longer exposed. Just an enum left.

# 0.16.2

* dont package gif

# 0.16.1

* feature: add day and week selection to Month.
* feature: add multi-month key-handling to Month.
* refactor: rename inner_area to inner in Button.
* fix: fix quirks with hide_split()
* fix: layout + focus in msgdialog.
* fix: keys with Paragraph

# 0.16.0

Beta preparations started.

* refactor: add lengths to SplitState and disentangle from
  split-areas. Add documentation for the state-values which
  are meant to be changed and which are not.

* feature: add hide_split()/show_split() to Splitter.

* feature: Add better render-parameters for AttachedTab.
  It can no fill in as the 4th side of a 3sided border around
  the widget.

* refactor: remove text-widgets and move them to rat-text.
  Rebuild around a common TextStore trait and build the
  functionality for all widgets upon that. Implement a
  single-line String based version and a second Rope based
  version for multi-line.

  re-export the result here.

* feature: simplify EditList
* feature: FileDialog can now work as directory-chooser.

* remove: Fill widget. Replaced with reset_buf_area() and
  fill_buf_area().
* remove: Remove split_char, join_0_char and join_1_char
  from Splitter. Overkill.

* fix: changes in rat-scroll
* fix: render bug in PopupMenu
* fix: some more bugs due to making StatefulWidgetRef
  a feature.
* fix: Creating a directory in FileDialog didn't work.

# 0.15.0

* update ratatui to 0.28

* use text widgets from rat-text instead of the old ones.

# 0.14.0

* add FileDialog
* add Split
* add Tabbed
* moved View and Viewport from rat-scrolled here.
* PopupMenu: add separators.

* List: add inline editing
* TextArea: tab support, undo, sync via replaying changes.
* TextArea: styling

... and about a few hundred changes more ...

# 0.13.0

Move all the widgets from rat-input over here. The original reason for the
split no longer applies, only the burden of maintaining the separation.

* use new internal Scroll<'a> instead of Scrolled widget.

# 0.12.4

* fix: reexport TextAreaStyle
* fix: Event-handling for TextArea
* feature: Add RMenuBar, RPopupMenu.

# 0.12.3

* impl StatefulWidgetRef for widgets.
    * this moved focus and invalid up to the rat-input widgets (et al.)
* date_input and number_input should provide all functions.
* fix: REditTable should use the focus flag.

# 0.12.2

* Prefix all widgets with 'R' to disambiguate from their rat-input cousins.

* add REditTable
* add RNumberInput
* add HasFocus for container widgets.

* fix: screen_cursor() should only return a value if the widget
  is focused. not correct everywhere.
* hack: Block event processing for TextInputState and MaskedInputState when
  gained_focus().
  This avoids thrashing the selection with the focus-click.

# 0.12.1

* add various functions to FTable
* add Fill widget

* fix missing event-handling for FTable
* fix missing re-exports
* fix broken event-handling. is_focused() is essential here.

# 0.12.0

* update FTable

# 0.11.0

* migrated after upstream change in rat-event

# 0.10.0

* Added all available widgets now.

# 0.9.0

Initial version from test area.

/// historic -- from rat-input

# 0.17.0

Discontinued. Moved everything to rat-widget as the original reason for
this split is no longer valid.

# ...

* fix: TextArea doesn't use focus-style. Too much color.
* add layout_middle to layout Rect with 4 outer constraints.
* use revert_style for fallback styles.
* use new internal Scroll<'a> instead of Scrolled widget.

# 0.16.6

* Add PopupMenu, MenuBar widgets. Synchronize APIs with MenuLine.

# 0.16.5

* refactor: moved focus and invalid from the widget to the state.
  when using StatefulWidgetRef this was the wrong place.
* impl StatefulWidgetRef
* DateInput, NumberInput: add all functions from the underlying
  MaskedInput.

* fix MsgDialog: must consume all events.
* fix TextInput replace text.
* fix Button + Enter
* fix Button + orphaned release Enter

# 0.16.4

* add NumberInput

* rename new_localized() to new_loc()
* fix: TextInput shouldn't render selection if not focused.
*

# 0.16.3

* add Fill widget. Clears an area.

* fix menuline panic by `- 1`
* fix strange but when a menu is selected at startup. reacted to
  Release-Enter
  of starting the program on the command line.

# 0.16.2

* add label_at, widget_at to LayoutEdit.

# 0.16.1

* rat-event got a reorg. mirror this.

# 0.16.0

* Use new MouseFlags.

# 0.15.0

* Add TextArea.
* Add support for 2-wide Emojis. Works ok. Input in Windows-Terminal
  seems somewhat broken? Alacritty does better, so I think its
  Windows-Terminal.
  Or somebody mixes up the events? Simple emojis work though, but the
  combined ones are jittery and break rendering sometimes ....
    * Added for TextArea, TextInput and MaskedInput
* API cleanup between the three text input widgets.

# 0.14.0

* Remove StatefulWidgetRef

# 0.13.3

* Add optimization when dragging the cursor to select text.
  Only return Changed if the selection changed.

# 0.13.2

* Use rat-event::Outcome

# 0.13.1

* Add missing Clone, Debug, Default.

# 0.13.0

* Use new trait UsedEvent.

# 0.12.0

* Add layout_edit() and layout_dialog()

# 0.11.0

* Add calender widget `Month`
* Add menu widget `MenuLine`
* Add basic `MsgDialog`
* Add widget `StatusLine`

# 0.10.1

Fix some docs.

# 0.10.0

* Move HandleEvent trait to separate crate and reexport.
* Add Button and DateInput

# 0.9.0

Initial release with TextInput and MaskedInput
