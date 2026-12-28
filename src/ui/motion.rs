//! Whether the result list is scrolling, which is when motion blur applies.

/// Smallest change of scroll offset that counts as movement, in points.
const STILL: f32 = 0.1;

#[derive(Default)]
pub(super) struct Motion {
    /// Scroll offset the list was last drawn at.
    offset: f32,
    scrolling: bool,
}

impl Motion {
    /// Forgets this frame's movement; call before drawing.
    pub(super) fn begin_frame(&mut self) {
        self.scrolling = false;
    }

    /// The list was drawn at `offset`. `jumped` marks a new list, whose
    /// change of offset is not scrolling.
    pub(super) fn drawn_at(&mut self, offset: f32, jumped: bool) {
        self.scrolling = !jumped && (offset - self.offset).abs() > STILL;
        self.offset = offset;
    }

    pub(super) fn scrolling(&self) -> bool {
        self.scrolling
    }
}
