//! Screen positions in fixed point, and the pixel coverage rule.

use egui::Pos2;

/// Sub-pixel steps per pixel.
pub(super) const ONE: i64 = 256;
pub(super) const HALF: i64 = ONE / 2;

/// Larger coordinates are rejected so that edge products cannot overflow.
const LIMIT: f32 = 1_048_576.0;

/// A position in physical pixels times [`ONE`].
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Point {
    pub(super) x: i64,
    pub(super) y: i64,
}

impl Point {
    pub(super) fn new(pos: Pos2, pixels_per_point: f32) -> Option<Self> {
        let fixed = |v: f32| {
            let pixels = v * pixels_per_point;
            (pixels.abs() <= LIMIT).then(|| (pixels * ONE as f32).round() as i64)
        };
        Some(Self {
            x: fixed(pos.x)?,
            y: fixed(pos.y)?,
        })
    }
}

/// The first pixel whose center is at or right of (below) `edge`.
pub(super) fn first_center(edge: i64) -> i64 {
    (edge - HALF + ONE - 1).div_euclid(ONE)
}
