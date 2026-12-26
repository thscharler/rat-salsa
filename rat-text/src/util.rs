use ratatui_core::layout::Rect;
use ratatui_widgets::block::{Block, BlockExt, Padding};

/// Get the padding the block imposes as Padding.
pub(crate) fn block_padding(block: &Option<Block<'_>>) -> Padding {
    let area = Rect::new(0, 0, 20, 20);
    let inner = block.inner_if_some(area);
    Padding {
        left: inner.left() - area.left(),
        right: area.right() - inner.right(),
        top: inner.top() - area.top(),
        bottom: area.bottom() - inner.bottom(),
    }
}
