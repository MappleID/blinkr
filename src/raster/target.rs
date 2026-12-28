//! The frame being drawn, restricted to a clip rectangle.

use egui::Rect;

/// Half-open pixel bounds.
#[derive(Clone, Copy)]
pub(super) struct Bounds {
    pub(super) x0: i64,
    pub(super) y0: i64,
    pub(super) x1: i64,
    pub(super) y1: i64,
}

impl Bounds {
    pub(super) fn is_empty(self) -> bool {
        self.x0 >= self.x1 || self.y0 >= self.y1
    }

    pub(super) fn intersect(self, other: Self) -> Self {
        Self {
            x0: self.x0.max(other.x0),
            y0: self.y0.max(other.y0),
            x1: self.x1.min(other.x1),
            y1: self.y1.min(other.y1),
        }
    }

    /// Rounds like `egui_glow`'s scissor rectangle.
    fn rounded(rect: Rect, pixels_per_point: f32) -> Self {
        let round = |v: f32| i64::from((v * pixels_per_point).round() as i32);
        Self {
            x0: round(rect.min.x),
            y0: round(rect.min.y),
            x1: round(rect.max.x),
            y1: round(rect.max.y),
        }
    }
}

pub(super) struct Target<'a> {
    frame: &'a mut [u32],
    width: usize,
    clip: Bounds,
}

impl<'a> Target<'a> {
    pub(super) fn new(
        frame: &'a mut [u32],
        [width, height]: [usize; 2],
        clip_rect: Rect,
        pixels_per_point: f32,
    ) -> Self {
        // Only whole rows that the buffer really holds are drawable.
        let rows = frame.len().checked_div(width).unwrap_or(0).min(height);
        let screen = Bounds {
            x0: 0,
            y0: 0,
            x1: i64::try_from(width).unwrap_or(0),
            y1: i64::try_from(rows).unwrap_or(0),
        };
        let clip = Bounds::rounded(clip_rect, pixels_per_point).intersect(screen);
        Self { frame, width, clip }
    }

    pub(super) fn clip(&self) -> Bounds {
        self.clip
    }

    /// Pixels `x0..x1` of row `y`, or `None` if empty or outside the clip.
    pub(super) fn span(&mut self, y: i64, x0: i64, x1: i64) -> Option<&mut [u32]> {
        let (x0, x1) = (x0.max(self.clip.x0), x1.min(self.clip.x1));
        if y < self.clip.y0 || y >= self.clip.y1 || x0 >= x1 {
            return None;
        }
        let row = usize::try_from(y).ok()?.checked_mul(self.width)?;
        let start = row.checked_add(usize::try_from(x0).ok()?)?;
        let end = row.checked_add(usize::try_from(x1).ok()?)?;
        self.frame.get_mut(start..end)
    }

    /// Sets the clipped part of `rect` to black without blending.
    pub(super) fn clear(&mut self, rect: Rect, pixels_per_point: f32) {
        let area = Bounds::rounded(rect, pixels_per_point).intersect(self.clip);
        for y in area.y0..area.y1 {
            if let Some(span) = self.span(y, area.x0, area.x1) {
                span.fill(0);
            }
        }
    }
}
