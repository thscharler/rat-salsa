# 3.3.1

* clippy

# 3.3.0

* update dependencies

# 3.2.0

* feat: wrote tests for alignment calculations.
* feat: add constraints LeftOrRight and RightOrLeft
* refactor: rebuild calculations using i32. prevents
  accidental truncating.
* fix: for AboveOrBelow, BelowOrAbove, LeftOrRight and RightOrLeft
  prefer the first if neither fits.
*

# 3.1.2

* fix: mistakenly reset z-index in clear_areas. this doesn't need
  and shouldn't be reset.

# 3.1.1

* fix: clone needs to create an independent state.

# 3.1.0

* feat: add Regular event handling.

# 3.0.2

use workspace dependencies

# 3.0.1

the real deal ...

# 3.0.0

ratatui 0.30

# 2.2.1

* fix dependencies

# 2.2.0

* refactor: changes to RelocatableState

# 2.1.0

* break: change the type of PopupCoreState::active to Rc<Cell<bool>>.
  This is a requirement for Choice to make the focus-callbacks work.

# 2.0.0

* remove deprecated

# 1.2.0

* deprecate all but the basic rendering. everything else should be
  done by the widget using PopupCore.

# 1.1.0

* simplify active to a boolean flag. really replace it in a future
  iteration.

# 1.0.2

* update dependencies

# 1.0.1

* fix: ensure that the select_style is always patched onto the
  base-style. This makes a select-style `Style::new().underlined()`
  work fine.

# 1.0.0

... jump ...

# 0.29.0

* break: Simplify Placement by splitting it into Placement + Alignment.
  Alignment is not a perfect fit for this, but it will do.

# 0.28.7

* feature: set_active() returns a bool to indicate a change.

# 0.28.6

* fix: version bump for rat-focus

# 0.28.5

* fix: didn't behave correctly on overflow of boundary.

# 0.28.4

* moved all rat-crates to one repo

# 0.28.3

* add border_style to PopupStyle. Allows setting the style
  without providing a definite border. When applying the PopupStyle
  style+border_style override the settings of a previously set block.

# 0.28.2

* clippy fixes

# 0.28.1

* Allow setting the z-value for the popup.

# 0.28.0

** upgrade to ratatui 0.29 **

* feature: all values of PopupCore can be public.
* feature: add support for rat-reloc to change position after rendering.
* feature: enable StatefulWidgetRef for PopupCore.
* feat: provide usable fallbacks when no styles are set.

# 0.27.2

* feature: add Placement to styles.
* feature: add get_block_padding() and inner()

# 0.27.1

* fix: when using AboveOrBelow/BelowOrAbove the offset must be mirrored.
* upgrade: rat-scrolled

# 0.27.0

* break: split current Placement into Placement and PopupConstraint.  
  The first contains only the flags. Can be used by other widgets now.

* feature: Add new Placement variants: Left,Right,Above,Below - just
  synonyms.
  AboveOrBelow, BelowOrAbove: Switch places depending on available space.

* feature: add PopupStyle
* feature: add PopupCore::xxx_opt()
* feature: add Scroll support for PopupCore.

# 0.26.0

* break: final renames in rat-focus.

# 0.25.0

* feat: Initial release.

Took some inspiration from PopupMenu and generalized this.
Reimplemented PopupMenu with PopupCore afterwards . 
