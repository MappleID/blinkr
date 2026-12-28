//! Where a layout lands on the monitors there are.

use crate::types::{Layout, MAX_HEIGHT, MAX_WIDTH, MIN_HEIGHT, MIN_WIDTH, Position};

/// One monitor, in physical pixels of the virtual desktop.
#[derive(Debug, Clone, Copy)]
pub(super) struct Screen {
    pub(super) x: i32,
    pub(super) y: i32,
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) scale: f64,
    pub(super) primary: bool,
}

/// A rectangle, wide enough that no sum of coordinates overflows.
#[derive(Clone, Copy)]
struct Area {
    x: i64,
    y: i64,
    width: i64,
    height: i64,
}

impl Screen {
    fn area(&self) -> Area {
        Area {
            x: self.x.into(),
            y: self.y.into(),
            width: self.width.into(),
            height: self.height.into(),
        }
    }

    /// The window `layout` would be at `position`, scaled for this monitor.
    fn window(&self, layout: Layout, position: Position) -> Area {
        let pixels = |points: u16| (f64::from(points) * self.scale).round() as i64;
        Area {
            x: position.x.into(),
            y: position.y.into(),
            width: pixels(layout.width),
            height: pixels(layout.height),
        }
    }
}

/// How much two rectangles share.
fn overlap(a: Area, b: Area) -> i64 {
    let shared =
        |a: i64, a_len: i64, b: i64, b_len: i64| ((a + a_len).min(b + b_len) - a.max(b)).max(0);
    shared(a.x, a.width, b.x, b.width) * shared(a.y, a.height, b.y, b.height)
}

/// Squared distance from a point to the nearest point of a rectangle.
fn distance(point: Position, area: Area) -> i128 {
    let gap = |at: i32, start: i64, length: i64| {
        let at = i64::from(at);
        i128::from((start - at).max(at - (start + length)).max(0))
    };
    let across = gap(point.x, area.x, area.width);
    let down = gap(point.y, area.y, area.height);
    across * across + down * down
}

/// The top left corner for `layout`: centred on the primary monitor, or the
/// saved position pulled fully onto the monitor it is most on (or nearest to).
/// `None` if there is no monitor.
pub(super) fn place(layout: Layout, screens: &[Screen]) -> Option<Position> {
    let Some(position) = layout.position else {
        let screen = screens.iter().find(|s| s.primary).or(screens.first())?;
        let window = screen.window(layout, Position { x: 0, y: 0 });
        let area = screen.area();
        return Some(Position {
            x: coordinate(area.x + (area.width - window.width).max(0) / 2),
            y: coordinate(area.y + (area.height - window.height).max(0) / 2),
        });
    };
    let screen = screens.iter().max_by_key(|screen| {
        let area = screen.area();
        let shared = overlap(screen.window(layout, position), area);
        (shared, -distance(position, area))
    })?;
    let window = screen.window(layout, position);
    let area = screen.area();
    // A window larger than the monitor keeps its top left corner on it.
    let inside = |at: i64, length: i64, start: i64, room: i64| {
        coordinate(at.min(start + (room - length).max(0)).max(start))
    };
    Some(Position {
        x: inside(window.x, window.width, area.x, area.width),
        y: inside(window.y, window.height, area.y, area.height),
    })
}

fn coordinate(value: i64) -> i32 {
    value.clamp(i32::MIN.into(), i32::MAX.into()) as i32
}

/// The layout of a window of `size` pixels at `scale`, kept within limits.
pub(super) fn measured(size: (u32, u32), scale: f64, position: Position) -> Layout {
    let points = |pixels: u32, min: u16, max: u16| {
        (f64::from(pixels) / scale)
            .round()
            .clamp(min.into(), max.into()) as u16
    };
    Layout {
        width: points(size.0, MIN_WIDTH, MAX_WIDTH),
        height: points(size.1, MIN_HEIGHT, MAX_HEIGHT),
        position: Some(position),
    }
}

#[cfg(test)]
mod tests;
