//! Integer premultiplied-alpha blending in gamma space.

/// A premultiplied source color, ready to blend onto `0x00RRGGBB`.
#[derive(Clone, Copy)]
pub(super) struct Source {
    rgb: u32,
    alpha: u8,
}

/// `a * b / 255`, rounded.
fn mul(a: u8, b: u8) -> u8 {
    let t = u32::from(a) * u32::from(b) + 128;
    ((t + (t >> 8)) >> 8) as u8
}

impl Source {
    /// Vertex color times texel, both premultiplied RGBA.
    pub(super) fn modulate(color: [u8; 4], texel: [u8; 4]) -> Self {
        let [r, g, b, a] = color;
        let [tr, tg, tb, ta] = texel;
        Self {
            rgb: u32::from_be_bytes([0, mul(r, tr), mul(g, tg), mul(b, tb)]),
            alpha: mul(a, ta),
        }
    }

    /// Zero alpha with non-zero color is additive, so both must be zero.
    pub(super) fn is_transparent(self) -> bool {
        self.alpha == 0 && self.rgb == 0
    }

    /// `src + dst * (1 - src_a)`, saturating per channel.
    pub(super) fn over(self, dst: u32) -> u32 {
        if self.alpha == 255 {
            return self.rgb;
        }
        let inverse = 255 - u32::from(self.alpha);
        // Red and blue are scaled together, 16 bits apart.
        let rb = (dst & 0x00FF_00FF) * inverse + 0x0080_0080;
        let rb = ((rb + ((rb >> 8) & 0x00FF_00FF)) >> 8) & 0x00FF_00FF;
        let g = ((dst >> 8) & 0xFF) * inverse + 128;
        let g = (g + (g >> 8)) >> 8;

        let rb = rb + (self.rgb & 0x00FF_00FF);
        let carry = rb & 0x0100_0100;
        let rb = (rb | (carry - (carry >> 8))) & 0x00FF_00FF;
        let g = (g + ((self.rgb >> 8) & 0xFF)).min(255);
        rb | (g << 8)
    }

    /// Blends this one color over a whole run of pixels.
    pub(super) fn fill(self, span: &mut [u32]) {
        if self.alpha == 255 {
            span.fill(self.rgb);
        } else if !self.is_transparent() {
            for pixel in span {
                *pixel = self.over(*pixel);
            }
        }
    }
}
