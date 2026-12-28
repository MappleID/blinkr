//! Keeps a window layout within what can be shown.

use crate::types::{Layout, MAX_HEIGHT, MAX_WIDTH, MIN_HEIGHT, MIN_WIDTH, Position};

/// No desktop reaches this far; Windows parks minimised windows at -32000.
const MAX_COORDINATE: i32 = 30_000;

/// `None` for a position that cannot be on any monitor.
pub(super) fn sane_position(position: Position) -> Option<Position> {
    let range = -MAX_COORDINATE..=MAX_COORDINATE;
    (range.contains(&position.x) && range.contains(&position.y)).then_some(position)
}

/// Brings the size within its limits and drops an absurd position.
pub(crate) fn clamp_layout(layout: Layout) -> Layout {
    Layout {
        width: layout.width.clamp(MIN_WIDTH, MAX_WIDTH),
        height: layout.height.clamp(MIN_HEIGHT, MAX_HEIGHT),
        position: layout.position.and_then(sane_position),
    }
}
