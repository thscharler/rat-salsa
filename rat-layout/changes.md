# 1.1.0

* add LayoutOuter::center()

# 1.0.0

* feat: fill in gaps in the constraint definitions.
  mainly add *FillX* variants that stretch to the max available width
  instead of the widest widget. WideStretchY was missing too.
* break: remove deprecated

# 0.1.0

* refactor: moved from rat-widget, minimal

* fix: used str.len() which is wrong for layout purposes.
* fix: overwrite areas if a widget is re-added.
* fix: first reports a widget for any page-no when a page-height is 0.
* fix: pedantic overflow checks.
* fix: more pedantic overflow checks.