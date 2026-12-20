use rat_focus::{FocusBuilder, FocusFlag, HasFocus};
use ratatui_core::buffer::Buffer;
use ratatui_core::layout::Rect;
use ratatui_core::widgets::StatefulWidget;

/// Render a hover.
///
/// Holds a [Buffer] in its state that can be used to render
/// the content for the hover.
///
/// When everything else is rendered, render the Hover widget.
/// It will render the internal Buffer at the position and size
/// of the internal Buffer.
///
/// Copying to the output buffer will be clipped to the
/// area given to render() or, if this is empty, to the area
/// of the output Buffer.
#[derive(Debug, Default, Clone)]
pub struct Hover {}

#[derive(Debug, Default, Clone)]
pub struct HoverState {
    pub hover_buf: Option<Buffer>,
}

impl Hover {
    pub fn new() -> Self {
        Self::default()
    }
}

impl HasFocus for HoverState {
    fn build(&self, _builder: &mut FocusBuilder) {}

    fn focus(&self) -> FocusFlag {
        unimplemented!("not focusable")
    }

    fn area(&self) -> Rect {
        unimplemented!("not focusable")
    }
}

impl StatefulWidget for Hover {
    type State = HoverState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        if let Some(hover_buf) = &mut state.hover_buf {
            let src_area = hover_buf.area;
            let tgt_area = if area.is_empty() {
                buf.area
            } else {
                area.intersection(buf.area)
            };

            let copy_area = src_area.intersection(tgt_area);

            for y in 0..copy_area.height {
                let len = copy_area.width;
                let src_0 = hover_buf.index_of(copy_area.x, copy_area.y + y);
                let tgt_0 = buf.index_of(copy_area.x, copy_area.y + y);

                let src = &hover_buf.content[src_0..src_0 + len as usize];
                let tgt = &mut buf.content[tgt_0..tgt_0 + len as usize];
                tgt.clone_from_slice(src);
            }

            // avoid future artifacts.
            hover_buf.reset();
            hover_buf.area = Rect::default();
        }
    }
}

impl HoverState {
    pub fn new() -> Self {
        Self { hover_buf: None }
    }

    /// Get the buffer for the hover area.
    ///
    /// __Note__
    ///
    /// Resizes the buffer, any previous content will be
    /// (partially) lost.
    ///
    /// __Note__
    ///
    /// The buffer is cleared after rendering.
    pub fn buffer_mut(&mut self, area: Rect) -> &mut Buffer {
        self.hover_buf = match self.hover_buf.take() {
            None => Some(Buffer::empty(area)),
            Some(mut buf) => {
                buf.resize(area);
                Some(buf)
            }
        };
        self.hover_buf.as_mut().expect("buffer")
    }
}
