# 1.0.1

* dependencies

# 1.0.0

* moved from rat-widget

## **Calendar**

* finally a Calendar widget.
    * N months
    * layout as NxM grid with the usual Layout constraints.
    * fill Months according to a Direction

## Month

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

## Selection

* break: add CalendarSelection::set_lead(), this allows for
  general move_to and move_to_today.

* feat: RangeSelection: add anchor_selection()
* feat: SingleSelection: add mouse behaviour when clicking
  on the weeknumber or anywhere in the widget that is not a date.

## CalendarState

* refactor: rebuild movement such that it still works if n and
  the step-size is not synced nicely.
* fix: panic for N == 0. And document that behaviour.
* feat: fill up the api for each SelectionModel.
* fix: selecting a week-number should focus on the clicked month.
* fix: scrolling should use the calendar area
* fix: use container area for focus and doc its usage
* fix: named() should propagate to each Month
