use crate::splitter::{ResizeConstraint, SPLIT_WIDTH, Split, SplitState, SplitType};
use ratatui_core::layout::{Constraint, Direction, Flex, Layout, Position, Rect};
use ratatui_widgets::block::BlockExt;

/// Calculates the first layout according to the constraints.
/// When a resize is detected, the current widths are used as constraints.
pub(super) fn layout_split<'a>(widget: &Split<'a>, area: Rect, state: &mut SplitState) {
    state.area = area;
    state.inner = widget.block.inner_if_some(area);
    state.relocate_split = true;

    // use only the inner from here on
    let inner = state.inner;

    let initial_layout = state.area_length.len() != widget.constraints.len();
    let meta_change = state.direction != widget.direction
        || state.split_type != widget.split_type
        || state.mark_offset != widget.mark_offset;

    let old_len = |v: &Rect| {
        // must use the old direction to get a correct value.
        if state.direction == Direction::Horizontal {
            v.width
        } else {
            v.height
        }
    };
    let new_len = |v: &Rect| {
        // must use the old direction to get a correct value.
        if widget.direction == Direction::Horizontal {
            v.width
        } else {
            v.height
        }
    };

    let new_split_areas = if initial_layout {
        // initial
        let new_areas = Layout::new(widget.direction, widget.constraints.clone())
            .flex(Flex::Legacy)
            .split(inner);
        Some(new_areas)
    } else {
        let old_length: u16 = state.area_length.iter().sum();
        if meta_change || old_len(&inner) != old_length {
            // use cached constraints. avoids cumulative errors.
            if state.area_constraint.is_empty() {
                for i in 0..state.area_length.len() {
                    match widget.resize_constraints[i] {
                        ResizeConstraint::Fixed => {
                            state
                                .area_constraint
                                .push(Constraint::Length(state.area_length[i]));
                        }
                        ResizeConstraint::ScaleProportional => {
                            if state.is_hidden(i) {
                                state.area_constraint.push(Constraint::Length(0));
                            } else {
                                state
                                    .area_constraint
                                    .push(Constraint::Fill(state.area_length[i]));
                            }
                        }
                        ResizeConstraint::ScaleEqual => {
                            if state.is_hidden(i) {
                                state.area_constraint.push(Constraint::Length(0));
                            } else {
                                state.area_constraint.push(Constraint::Fill(1));
                            }
                        }
                    }
                }
            }
            let new_areas =
                Layout::new(widget.direction, state.area_constraint.clone()).split(inner);
            Some(new_areas)
        } else {
            None
        }
    };

    if let Some(new_split_areas) = new_split_areas {
        state.area_length.clear();
        for v in new_split_areas.iter() {
            state.area_length.push(new_len(v));
        }
        state.hidden_length.resize(state.area_length.len(), 0);
    }

    state.direction = widget.direction;
    state.split_type = widget.split_type;
    state.resize = widget.resize;
    state.mark_offset = widget.mark_offset;

    layout_from_widths(widget, state);
}

fn layout_from_widths<'a>(widget: &Split<'a>, state: &mut SplitState) {
    // Areas changed, create areas and splits.
    state.widget_areas.clear();
    state.splitline_areas.clear();
    state.splitline_mark_position.clear();

    let inner = state.inner;

    if !state.area_length.is_empty() {
        let mut total = 0;
        for idx in 0..state.area_length.len() - 1 {
            let length = state.area_length[idx];

            let mut area = if widget.direction == Direction::Horizontal {
                Rect::new(inner.x + total, inner.y, length, inner.height)
            } else {
                Rect::new(inner.x, inner.y + total, inner.width, length)
            };

            // all remaining splits are hidden?
            let split_width = if state.is_hidden(idx) || state.remaining_all_hidden(idx) {
                0
            } else {
                SPLIT_WIDTH
            };
            let mut split = if widget.direction == Direction::Horizontal {
                Rect::new(
                    inner.x + total + length.saturating_sub(split_width),
                    inner.y,
                    split_width,
                    inner.height,
                )
            } else {
                Rect::new(
                    inner.x,
                    inner.y + total + length.saturating_sub(split_width),
                    inner.width,
                    split_width,
                )
            };
            let mut mark = if widget.direction == Direction::Horizontal {
                Position::new(
                    inner.x + total + length.saturating_sub(split_width),
                    inner.y + widget.mark_offset,
                )
            } else {
                Position::new(
                    inner.x + widget.mark_offset,
                    inner.y + total + length.saturating_sub(split_width),
                )
            };

            adjust_for_split_type(
                widget.direction,
                widget.split_type,
                &mut area,
                &mut split,
                &mut mark,
            );

            state.widget_areas.push(area);
            state.splitline_areas.push(split);
            state.splitline_mark_position.push(mark);

            total += length;
        }

        let length = state.area_length[state.area_length.len() - 1];
        let area = if widget.direction == Direction::Horizontal {
            Rect::new(inner.x + total, inner.y, length, inner.height)
        } else {
            Rect::new(inner.x, inner.y + total, inner.width, length)
        };
        state.widget_areas.push(area);
    }
}

/// Adjust area and split according to the split_type.
fn adjust_for_split_type(
    direction: Direction,
    split_type: SplitType,
    area: &mut Rect,
    split: &mut Rect,
    mark: &mut Position,
) {
    use Direction::*;
    use SplitType::*;

    if direction == Horizontal {
        match split_type {
            FullEmpty | FullPlain | FullDouble | FullThick | FullQuadrantInside
            | FullQuadrantOutside => {
                area.width = area.width.saturating_sub(split.width);
            }
            Scroll => {
                split.y = mark.y;
                split.height = 2;
            }
            Widget => {}
        }
    } else {
        match split_type {
            FullEmpty | FullPlain | FullDouble | FullThick | FullQuadrantInside
            | FullQuadrantOutside => {
                area.height = area.height.saturating_sub(split.height);
            }
            Scroll => {
                split.x = mark.x;
                split.width = 2;
            }
            Widget => {}
        }
    }
}
