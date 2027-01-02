# 4.1.0-beta

* refactoring:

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

## Rebuild

Revisit EOF handling from the ground up. Removed all special casing
but retained the auto-insert of a newline at `(0, len_rows)`.

Most of the work went into rebuilding screen_to_pos and pos_to_screen
and everything that runs with it.

* fix: need to fill full_line_break for synthetic new-lines too.
* fix: next_pos.y doesn't increase before the synthetic breaks.
* fix: can skip prepare completely when everything is cached.
* fix: switch to panicking ropey functions. need to check bounds anyway.
* fix: remove any special terminal-newline handling. still `rows<=row_len`
  and `cols<=col_width(row)`.
* refactor: stop emitting synthetic glyphs at the very end. also removes
  the need for was_lf
* refactor: add terminal position of the full buffer. we only need an extra
  entry at the very end, everything else is confusing.
* fix: fill in the synthetic line-break to the same rules as other
  line-breaks. break at pos, new start pos advances by 1. don't duplicate
  with last_was_nl.
* refactor: stc_screen_row from break-cache.
* refactor: stc_sub_row_offset one bounds check changed.
* refactor: relative_screen_to_pos, fix glyph-loop for Shift.
  Can extract common path for wrap and use the same logic.
* refactor: pos_to_relative screen uses more or less the same glyph-loop.
* refactor: pos_to_line_start/end. cleanup, possible border case.
* fix: line_at() and lines_at() must allow row=len()
* fix: move_to_end() was overcomplicated.
* refactor: text_graphemes() can be simplified.
* defeat: build a screen-cache and throw it away.
* fix: relative_screen_to_pos special case `scr_pos.1 == 0`
* fix: pos_to_relative_screen check for `rendered_height == 0`
* fix: scroll_to_pos check for `rendered_height == 0`
* fix: oob screen_x_to_pos
* fix: relative_screen_to_pos:
  When trying to find a screen-position beyond the end always refer to the
  end.

# 4.0.3

* feat: Add STYLE_SELECT constant.
  You can set this style for a text-range, and it will be colored
  the same way as a selection. depending on focus state.

* fix: set_tab_width needs to invalidate the cache.
* fix: scrolling with TextWrap enabled doesn't work properly
  => A change of the sub_row_offset needs to indicate a change too.

# 4.0.2

* feat: Ctrl+D clears a TextInput or MaskedInput, until now this
  couldn't be undone. Fixed.

# 4.0.1

* clippy

# 4.0.0

## General

Several fixes when inserting suddenly joins a grapheme-cluster.
This may actually shorten the resulting string and needs some
breaking changes to handle correctly.

The odd behavior in text-wrapping mode when inserting on the
very last line is fixed. Inserting text on the very last line
works nicely now.

* break: Make TextStore a sealed trait.
* break: TextStore::insert_char() and TextStore::insert_str() need
  extra output for a ZWJ flag.
* break: TextStore::has_final_newline() no longer necessary and
  removed.
* break: TextStore::new*() all take the current newline convention
  now. Lets the TextStore handle any automatic inserts.
* break: TextStore::set_newline() changes the newline convention
  midflight.

* break: TextRange::expand() and expand_pos() take the same ZWJ flag as a
  new extra.
* break/feat: TextRange no longer panics for a reversed range,
  thus mimicking rust ranges. It is still rejected for most operations,
  but with an error.
* break: remove From<bool> implementation for TextOutcome.

* doc: add more

* test: add more

* feat: moving left/right with a selection now only clears the
  selection without additionally moving the cursor. This now matches
  the observed behaviour in other editors.
* feat: add is_empty() to Clipboard and impl for Option<&dyn Clipboard>.
* feat: Glyph2 gets the desired end position and fills in the cache with
  line-breaks up to the end-position. Solves the broken last line when
  text-wrapping.
* feat: unicode_lines and cr_lines are now implemented everywhere.
* feat: if the feature cli-clipboard is enabled it starts with
  the cli-clipboard by default. setup_cli_clipboard() is no longer needed.
* feat: empty pastes do nothing.
* feat: adopt the dragging flag.

* fix: move to format_num_pattern 1.0
* fix: tab_width 0
* fix: oob check fails in set_cursor()
* fix: insert_char reverts cursor and anchor.
* fix: better assertion text for TextRange.
* fix: some composite operations didn't track change exactly.
* fix: backspacing from virtual positions didn't work correctly.
* fix: don't copy empty selections to clipboard.
* fix: empty paste really should do nothing.
* refactor: move more functions to *op modules.
* fix: make HasFocus usable for LineNumberState.
* fix: possible panic with ilog10()

## TextStore

* feat/fix: Make both TextStores comply fully and exactly to the
  model `rows <= len_lines` & `cols <= line_width(r)`. Handle
  all the edge cases and don't let implementation details bleed out.

* break: Grapheme no longer implements PartialEq<char>

* fix: wrong comparison in TextRope::insert_str()
* fix: don't add extra line if the text is empty.
* fix: make normalize_row() and normalize() less of a hazard.
* fix: line_graphemes() must not fail for rows == len
* fix: TextRope: some codepoints can combine indefinitely, so
  our tmp buffer is worthless. the line boundary should work though.
* fix: TextStore::remove shouldn't change the given TextRange. Messes with
  Cursor.

## TextCore

* feat: add AddStyle/RemoveStyle to undo. Still onyl used
  with undo_styles_enabled().

* fix: TextCore::insert_str() adds fast path for empty strings.
* fix: remove_next_char() at the very end panicked.
* refactor: reformulate remove_next_char() and remove_prev_char()
* fix: _remove_range() add fast path for empty removal.

## TextInputMask

* internal workings of text_input_mask public: Mask, MaskToken,
  EditDirection.
* fix: match documentation and allow unicode above 255 unescaped.
* fix: set_format_loc() now sets the locale correctly.
* fix: format_num_pattern patterns can not be reused for MaskedInput. Add a
  translation layer.
* fix: format() should return the format not the mask pattern.
* fix: invalid pattern terminating with '\\' is now rejected.
* fix: pasting text now treats it as inserting one char at a time.

# 3.2.0

* fix: a change in format_num_pattern lead to the leading 0 being
  left visible.
* feat: add overwrite_text() as a proper function.

# 3.1.5

* fix: textarea scrolling should detect changes. avoids a repaint.

# 3.1.4

* missed some logging...

# 3.1.3

* fix: a cursor in the first row or column of the screen was hidden.

# 3.1.2

* fix: some docs

# 3.1.1

* fix: #39
  relocate_dark_offset needs to use the original value of self.inner.
* fix: Focus breaking change.
* fix: cloning the state for the text-widgets cloned
  the Rc for the cursor position, this is wrong.
* fix: cloning the state rebuilt the focus callbacks
  for the wrong instance.

# 3.1.0

* feat: support for mouse-focus.
* feat: add Paste event handling. Doesn't seem to work with any terminal
  I could find on Windows, but otherwise ...

# 3.0.3

* feat: TextInput: add bidi(). This renders bidi isolates for the
  text-field.
  This allows for proper bidi rendering with ratatui-wgpu.
  I'm not aware of any terminal supporting this.

# 3.0.2

* feat: add cli_clipboard as optional dependency and add a function to set
  it up.
* feat: TextInputState::new_focused() initializes the state as focused
  widget.
  Useful for minimal, one-widget ui's. Don't need to set up the full focus
  system.

# 3.0.1

the real deal ...

# 3.0.0

ratatui 0.30

# 2.8.0

* feat: add support for a rendered cursor. this is an application wide
  setting, not per widget.
* feat: add styling for rendered cursor.

# 2.7.1

* fix dependencies

# 2.7.0

* break: move ColorInput to new rat-widget-extra. Optional widgets
  are a better fit there.

# 2.6.0

* fix: TextInput, TextInputMask: selection was not shown when the invalid
  flag is set.
* feature: add a derive_text_widget! macro to generate most
  of the function forwarding when implementing a specialized text-input.
  can be used wholesale or for groups of functions.
* fix: oob
* break: make a few fields in ColorInputState private that should only
  be changed by an api call.

# 2.5.0

* fix: rename feature palette to color_input

# 2.4.0

* fix: ColorInput: mouse scrolling should only change values
  when the input is focused.
* refactor: Default for TextFocusLost changed to Position0
* refactor: Default for TextFocusGained changed to Overwrite

# 2.3.0

* feature: ColorInput mouse handling added.
* feature/break: remove increment()/decrement() replace with change_section
  ()
  and add change_section_pos()
* fix: SHIFT-Backspace should work everywhere now.
  Acts the same as plain Backspace.

# 2.2.0

* feature: add ColorInput
* feature: MaskedInput add
    * section_id(): get the section of the mask at a position
    * section_text() and set_section_text(): set the text content per
      section
    * value() and set_value(): parse out the text content/set a value type
      as content.
    * section_value(): parse out the text content per section.
    * set_section_value(): set the content per section.
* fix: sync text-styling betwen all the text-widgets.

# 2.1.0

* break: TextInput, TextInputMask, TextArea: change types of
  scroll_to_cursor, overwrite, on_focus_gained, on_focus_lost
  to allow using them as shared state.
* feature: TextArea; add set_value() and value() as alternatives for
  set_text() and text()
  This syncs with the other widgets.
* fix: range-bounds panic in delete_next_word()

# 2.0.0

* break: change offset/scroll type from usize to upos_type.
* break?: change various functions to return the concrete type TextStore::
  GraphemeIter
  instead of just impl Iterator or impl Cursor.
* break: change parameters from TextPosition/TextRange to
  Into<TextPosition> and
  Into<TextRange>. Might be breaking.
* break: TextStore::should_insert_newline() replaced with has_final_newline
  ()
* break: move newline, tab_width and expand_tabs from TextCore to
  TextAreaState. Is a misfit inside core.
* break: TextInput and MaskedInput don't support Tab any longer.
* break: remove deprecated.

* refactor: move implementations of some functions to core_ops and
  text_area_ops.

* feature: add regex search
* feature: add remove_style_fully()
* feature: add scroll_to_pos()
* feature: add len_bytes()
* fix: style_match to styles_at_match. deprecate the former for now.
* fix: LineNumbers where too wide.
  fix: GlyphIterator with tab-width 0 failed.

# 1.3.1

* fix: scrolling issue with wrapped text.
* refactor: remove some useless codepaths.
* docs: some updates

# 1.3.0

* fix: several small behaviour bugs with wrapped text.
* fix: cleaning up the GlyphIter2 code fixed a handful
  of bugs. not sure if they were ever hit in rl.
* fix: cleanup of the screen pos/text pos mapping functions.

* feature: when setting the cursor, the scroll_cursor_to_visible()
  logic differentiates between near and far moves. Near moves
  change the offset one line at a time. far moves place the
  cursor a bit off the middle of the rendered area.
  the limit is one page before/after the visible page.

* cargo: forward features cr_lines and unicode_lines from ropey.
  sync rat-text new-line handling with ropey features.

# 1.2.0

* break: remove HandleEvent with FocusTraversal. not useful.

* feature: allow setting TextWrap on the widget.
* fix: use focus_style for the TextArea too. styling has been
  synced across all text widgets.

# 1.1.0

* break: change move_col from upos_type to i16.
  this is a screen-position now.
* break: TextStore now uses an associated type for it's iterator and
  has a few other changes.

* feature: new glyph iteration.
    * Adds a word-breaking algorithm.
    * activate with text_area_state.set_text_wrap()
    * adds TextWrap::Shift for current behaviour, TextWrap::Hard for
      vi-style wrapping
      and TextWrap::Word for word-breaking.
    * Word-breaking supports soft-hyphen and zero-width-spaces in text.

* feature: TextAreaState::set_show_ctrl(true) shows all control-characters
  and introduced line-breaks.
* feature: TextAreaState::set_wrap_ctrl(true) shows all line-breaks and
  hidden characters
  as soft-hyphen and zero-width-space.
* feature: TextAreaState::set_focus_navigation() to change the default
  navigation.
  If set to regular Tab is used for navigation instead of editing.
* feature: TextArea::text_style_idx() added.

* feature: LineNumbers::with_textarea() can now take the row data
  from the textarea. This is very necessary when using text-wrapping and
  shows only the first occurrence of a line.

* add a caching layer. used for line-breaking and a few common but
  expensive functions (len_lines() and line_width()).
  Navigation functions now use this cache to speed up cursor
  positioning.
* speed up glyph iteration with SkipLine trait. This is implemented
  by the grapheme level iterators and allows to skip the rest of
  a text-line or to jump to a specific byte-index. This significantly
  speeds up rendering long lines too.

* deprecated old glyphs() function and made the new one only pub(crate).
* deprecated old screen to pos and pos to screen functions.
  they still work, but only if no text-wrapping is used.

* fix: word_end() at the end of a line gave a wrong offset.

# 1.0.5

* update dependencies
*
* fix #5: It was not possible to scroll the cursor to a sensible
  position before the first render.

  This also adds auto-scroll to set_cursor(), set_selection() and
  select_all()
  for TextArea, TextInput and MaskedInput.

# 1.0.4

* fix: set the default line-ending via compile time cfg.

# 1.0.3

* feature: TextArea: add text_style_map() as a HashMap instead of a Vec
* fix: TextArea: if the select_style has no fg or bg don't patch it onto
  the base style. This way Style::new().reversed() works nicely.

# 1.0.2

* fix: ensure that the select_style is always patched onto the
  base-style. This makes a select-style `Style::new().underlined()`
  work fine.

# 1.0.1

* feature: UndoBuffer: add open_undo() and open_redo().
  Those give back the remaining number of operations.
  Useful to mark a 'needs saving' flag.

# 1.0.0

... jump ...

# 0.30.4

* add TextRange::MAX

# 0.30.3

* fix: LineNumbers must render a background if there is no Block.

# 0.30.2

* feature: set_global_clipboard()

# 0.30.1

* feature: NumberInput::new_pattern() and NumberInput::new_loc_pattern()
  constructors.

# 0.30.0

* fix: reset cursor to default position with set_text()

* feature: add border_style to TextStyle. Sets the border_style
  for any pre-existing Block.
* feature: add on_focus_gained() and on_focus_lost() behaviour.
    - Fixed set of behaviours:
        - TextFocusGained::Overwrite - set the overwrite-flag.
          Any text-input overwrites all content, but if you use any
          navigation keys this flag is reset and changing the content
          is possible.
        - TextFocusGained::SelectAll - select all text.
        - TextFocusLost::Position0 - set the cursor to the default
          position,
          which is 0 for most widgets. MaskedInput may have a different
          default.
          This prevents clipped left text after an edit.
    - Behaviours can be set via TextStyle.
    - adds set_overwrite() to set this behaviour selectively.
* feature: MaskedInput: ',' and '.' are recognized as universal separator
  matches.
  If these characters are not allowed for the current field they match
  with the next separator whatever that separator is. This makes date-input
  with the num-pad only possible: '1' '.' '1' '.' '2025'
* feature: add global_clipboard() to set a application global clipboard.
    - used as default for all text-widgets.
    - enables copy&paste between all text widgets out of the box.

# 0.29.5

* update rat-focus

# 0.29.4

* moved all rat-crates to one repo

# 0.29.3

* feature: add TextInput::value() which auto-converts the text-field
  content to any target type if an Into conversion exists.
* feature: add NumberInput::value_opt() which returns None for an
  empty number field.

# 0.29.2

* fix: default pattern for number_input
* fix: remove select-all on focus-gained. not very useful, but looks ugly.
  todo: might add a flag for 'overwrite on focus-gained' which
  does the same without showing a selection.

# 0.29.1

* add doc-changes from #1 by nick42d.

# 0.29.0

** upgrade to ratatui 0.29 **
** upgrade to unicode-width 0.2 **

* feat: make useable when no styles are set.
* fix: rendering of LineNumbers.
* feature: implement RelocatableState for TextInput, TextArea and
  MaskedInput.
  Those work correctly even when partially clipped.

# 0.28.0

* refactor: merge TextInputStyle and TextAreaStyle to TextStyle.

# 0.27.1

* update rat-scrolled

# 0.27.0

* break: names in xxStyle changed

# 0.26.0

break: final renames in rat-focus.

# 0.25.1

fix: update dependencies

# 0.25.0

Sync version for beta.

* fix: set a default format for number-input.

# 0.12.1

* feature: add auto_quote when inserting '"', '(', ...
* fix: replay didn't work with undo sequences

# 0.12.0

* Update changes in rat-scroll.

* feature: add begin_undo_seq() + end_undo_seq() to combine
  multiple changes into a single undo/redo. Quite useful for
  delete/insert combinations.

* feature: trait `HasScreenCursor` for general cursor display.

* feature: add styles_in(range)

* feature: add str_slice_byte(byte-range)

* feature: selection + tab now indents the selection.

* refactor: styles_at() now returns range+style

* fix: inserting \r \n as single characters panicked. rewrite
  glyph combination code.

* fix: bytes_to_range failed when the position was equal to
  len().

* fix: undo-count limits the number of changes. This counts
  grouped changes as 1 change now.

* fix: When the scrollbar/border don't paint the complete area of
  the widget it looks a bit broken. fill the complete area with
  the default-style.

* fix: invalidation of the style cache sometimes was broken.

# 0.11.0

* feature: add LineNumbers widget

* fix: text_input_mask cleanup section navigation.

# 0.10.0

Moved the text-widgets from rat-widgets to this crate. This was
not a simple migration, but a start from scratch with the goal to
use one backend for all text-widgets.

This introduces the TextStore trait which acts as backend for the
backend and does the text manipulation and mapping from graphemes
to bytes. There is a String based implementation which supports
only a single line of text and a rope based implementation for
the full textarea.

The api of the widgets stays more or less the same, but
everything is re-implemented based on text-store.
