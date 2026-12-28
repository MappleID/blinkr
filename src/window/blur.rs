//! A little of the previous frame blended into the new one.

/// Share of the previous frame in the blend, out of 256.
const PREVIOUS: u32 = 72;
const NEW: u32 = 256 - PREVIOUS;

/// The last frame as rasterized, so trails never build up.
#[derive(Default)]
pub(super) struct Blur {
    history: Vec<u32>,
    /// The size `history` holds a frame of; `None` when it holds none.
    size: Option<(u32, u32)>,
    blended: bool,
}

impl Blur {
    /// True if the last blended frame differs from its sharp self.
    pub(super) fn blended(&self) -> bool {
        self.blended
    }

    /// Call before painting over `shown`, the sharp frame now on screen.
    pub(super) fn prepare(&mut self, shown: Option<&[u32]>, size: (u32, u32)) {
        if self.size == Some(size) {
            return;
        }
        self.stop();
        if let Some(shown) = shown {
            self.remember(shown, size);
        }
    }

    /// Blends the previous frame into `frame` and keeps `frame` as it was.
    pub(super) fn apply(&mut self, frame: &mut [u32], size: (u32, u32)) {
        self.blended = false;
        if self.size != Some(size) || self.history.len() != frame.len() {
            self.remember(frame, size);
            return;
        }
        let mut difference = 0;
        for (pixel, previous) in frame.iter_mut().zip(&mut self.history) {
            let new = *pixel;
            difference |= new ^ *previous;
            *pixel = mix(new, *previous);
            *previous = new;
        }
        self.blended = difference != 0;
    }

    /// Forgets the previous frame, keeping the memory for the next time.
    pub(super) fn stop(&mut self) {
        self.size = None;
        self.blended = false;
    }

    fn remember(&mut self, frame: &[u32], size: (u32, u32)) {
        self.history.clear();
        self.history.extend_from_slice(frame);
        self.size = Some(size);
    }
}

/// Mixes two `0x00RRGGBB` pixels, rounding to the nearest level.
fn mix(new: u32, previous: u32) -> u32 {
    // Red and blue share a word: each has 16 bits to overflow into.
    let red_blue = (new & 0x00FF_00FF) * NEW + (previous & 0x00FF_00FF) * PREVIOUS;
    let green = (new & 0x0000_FF00) * NEW + (previous & 0x0000_FF00) * PREVIOUS;
    (((red_blue + 0x0080_0080) >> 8) & 0x00FF_00FF) | (((green + 0x0000_8000) >> 8) & 0x0000_FF00)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: (u32, u32) = (2, 1);

    #[test]
    fn mixing_keeps_equal_pixels_and_channels_apart() {
        for pixel in [0, 0x00FF_FFFF, 0x0012_3456, 0x00FF_00FF, 0x0000_FF00] {
            assert_eq!(mix(pixel, pixel), pixel);
        }
        assert_eq!(mix(0x00FF_0000, 0x0000_00FF), 0x00B7_0048);
        assert_eq!(mix(0x0000_FF00, 0), 0x0000_B700);
    }

    #[test]
    fn blends_with_the_unblended_frame_before() {
        let mut blur = Blur::default();
        blur.prepare(Some(&[0, 0]), SIZE);
        let mut first = [0x00FF_FFFF, 0];
        blur.apply(&mut first, SIZE);
        assert_eq!(first, [0x00B7_B7B7, 0]);
        assert!(blur.blended());
        // The same frame again is sharp: no trail is carried over.
        let mut again = [0x00FF_FFFF, 0];
        blur.apply(&mut again, SIZE);
        assert_eq!(again, [0x00FF_FFFF, 0]);
        assert!(!blur.blended());
    }

    #[test]
    fn nothing_to_blend_leaves_the_frame_sharp() {
        let mut blur = Blur::default();
        blur.prepare(None, SIZE);
        let mut frame = [7, 8];
        blur.apply(&mut frame, SIZE);
        assert_eq!(frame, [7, 8]);
        blur.apply(&mut [1, 2, 3], (3, 1));
        assert!(!blur.blended());
        blur.stop();
        blur.apply(&mut frame, SIZE);
        assert_eq!(frame, [7, 8]);
    }
}
