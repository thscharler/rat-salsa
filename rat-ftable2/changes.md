# 1.0.0

* feat: adopt the dragging flag.

* fix: missing export of RowHeights.
* fix: used inner instead of table_area once.
* fix: possible underflow for page_len.
* fix: row_at_drag off by 1
* fix: scroll_to_row: set the offset to the given value if
  rowheights are 0.
* fix: possible underflow
* fix: if a row is bigger than the area always set the offset
  directly to that row.
* fix: used inner instead of table_area once.
* fix: possible underflow for page_len.

# 0.6.0

* feat: TableEditState::clear() needs to stop the editor for
  completeness.

* refactor: change stored row-heights to u8 and fix related
  stuff.

* fix: possible overflow
* fix: ctx.row not set for all cases.
* fix: state.row_heights.push() must account for varying
  row-heights.
* fix: use inner area instead of area in a few cases.
* fix: possible division by 0
* fix: skip rendering hidden columns was wrong. the temp buffer
  hid the fact that every cell has been rendered.

# 0.5.1

* feat: add free functions for event-handling

# 0.5.0

* fix: implement Debug for States
* fix: some quirks with table-editing.
* fix: row count was wrong if there is less than one page of data.
* fix: for tables with a single row-height don't try
  to find the row-height for every data-row.
* fix: skip rows by iterating over them instead of using nth.
  this gives an exact row-count even for iterators that
  don't provide a size_hint.
* feat: move a few temporary allocations to the state and reuse them.

# 0.4.2

* fix: Table::scroll_to_pos used the wrong area for the widget height.

# 0.4.1

* fix: scroll_to_pos used the wrong area.

# 0.4

* first released version.

* refactor: reuse types from rat-ftable where possible.
  makes their coexistence inside rat-widget feasible.
* fix: add RowHeights for storing all row-heights.

# 0.3 (never released)

Moved to rat-salsa and add to rat-widget as table2.

Merge Table and TableCore. Reduces the surface and looks ok.
Found a clean definition for the lifetimes in TableVec and
TableEdit, they still can't implement StatefulWidget but
that's ok.

# 0.2 (never released)

Replaced the trait with separated closures for row-height,
row-render and cell-render.

Removed more dubiously useless functions.
Added proper support for varying row-heights.

# 0.1 (never released)

Initial version. Reused the rendering logic from rat-ftable but
removed a bit of cruft.

Table-rendering is now based on a plain-old Iterator for the data.
The actual rendering is still handed out to some implementation,
but the previous TableData/TableDataIter traits where fused into
RenderTableRow and stripped of everything but rendering of one
row.

__Renames__

|---------------|----------------|
| TableContext | RenderContext |
| TableData | RenderTableRow |
| TableDataIter | RenderTableRow |

__Removed__

EditableTable has been removed. It has been way too complicated
to use.

## Table

* Removed support for ratatui-style Tables.
* Now uses a standard Iterator for the data.
* Header/Footer now uses Text instead of Row+Cell.
* Layout-width changed to enum to cover all cases.
    * replaces separate layout_width(), layout_column_widths() and
      auto_layout_width()

## TableVec

* New widget that holds the table-data as part of its state.

## TableEditVec

* Replaces EditableTableVec.
* Holds the table-data in a Vec as part of its state. 

