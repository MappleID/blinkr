//! Texture storage and sampling.

use std::collections::HashMap;

use egui::epaint::{ImageData, ImageDelta};
use egui::{TextureFilter, TextureId, TexturesDelta};

#[derive(Default)]
pub(super) struct Textures(HashMap<TextureId, Texture>);

impl Textures {
    pub(super) fn get(&self, id: TextureId) -> Option<&Texture> {
        self.0.get(&id)
    }

    pub(super) fn set(&mut self, delta: &TexturesDelta) {
        for (id, images) in &delta.set {
            for image in images {
                if image.pos.is_some() {
                    if let Some(texture) = self.0.get_mut(id) {
                        texture.patch(image);
                    }
                } else if let Some(texture) = Texture::new(image) {
                    self.0.insert(*id, texture);
                }
            }
        }
    }

    pub(super) fn free(&mut self, delta: &TexturesDelta) {
        for id in &delta.free {
            self.0.remove(id);
        }
    }
}

/// Premultiplied RGBA texels, row by row. Never empty.
pub(super) struct Texture {
    width: usize,
    height: usize,
    texels: Vec<[u8; 4]>,
    nearest: bool,
}

impl Texture {
    fn new(delta: &ImageDelta) -> Option<Self> {
        let ImageData::Color(image) = &delta.image;
        let (width, height) = (image.width(), image.height());
        let len = width.checked_mul(height)?;
        (len > 0 && len == image.pixels().len()).then(|| Self {
            width,
            height,
            texels: image.pixels().iter().map(|c| c.to_array()).collect(),
            nearest: delta.options.magnification == TextureFilter::Nearest,
        })
    }

    /// Overwrites a sub-region; a patch that does not fit is ignored.
    fn patch(&mut self, delta: &ImageDelta) {
        let ImageData::Color(image) = &delta.image;
        let Some([x, y]) = delta.pos else {
            return;
        };
        let (width, height) = (image.width(), image.height());
        let fits = |start: usize, len: usize, max| start.checked_add(len).is_some_and(|e| e <= max);
        if width == 0 || !fits(x, width, self.width) || !fits(y, height, self.height) {
            return;
        }
        let rows = self.texels.chunks_exact_mut(self.width).skip(y);
        for (dst, src) in rows.zip(image.pixels().chunks_exact(width).take(height)) {
            if let Some(dst) = dst.get_mut(x..x + width) {
                for (texel, color) in dst.iter_mut().zip(src) {
                    *texel = color.to_array();
                }
            }
        }
    }

    /// Size in texels, for scaling normalized coordinates.
    pub(super) fn size(&self) -> [f32; 2] {
        [self.width as f32, self.height as f32]
    }

    /// `len` texels of one row, only if all of them exist.
    pub(super) fn row(&self, x: i64, y: i64, len: usize) -> Option<&[[u8; 4]]> {
        let x = usize::try_from(x).ok()?;
        let y = usize::try_from(y).ok()?;
        if y >= self.height || x.checked_add(len)? > self.width {
            return None;
        }
        let start = y * self.width + x;
        self.texels.get(start..start + len)
    }

    fn texel(&self, x: i64, y: i64) -> [u8; 4] {
        let x = x.clamp(0, self.width as i64 - 1) as usize;
        let y = y.clamp(0, self.height as i64 - 1) as usize;
        let texel = self.texels.get(y * self.width + x);
        texel.copied().unwrap_or_default()
    }

    /// Samples at texel coordinates times 256, where 0 is the first texel's center.
    pub(super) fn sample(&self, x: i64, y: i64) -> [u8; 4] {
        if self.nearest {
            return self.texel((x + 128) >> 8, (y + 128) >> 8);
        }
        let (fx, fy) = ((x & 255) as u32, (y & 255) as u32);
        let (x, y) = (x >> 8, y >> 8);
        if fx == 0 && fy == 0 {
            return self.texel(x, y);
        }
        let mix = |a: [u8; 4], b: [u8; 4], t: u32| -> [u8; 4] {
            std::array::from_fn(|i| {
                let (a, b) = (u32::from(a[i]), u32::from(b[i]));
                ((a * (256 - t) + b * t + 128) >> 8) as u8
            })
        };
        let top = mix(self.texel(x, y), self.texel(x + 1, y), fx);
        let bottom = mix(self.texel(x, y + 1), self.texel(x + 1, y + 1), fx);
        mix(top, bottom, fy)
    }

    /// Samples at normalized coordinates.
    pub(super) fn sample_uv(&self, u: f32, v: f32) -> [u8; 4] {
        let [width, height] = self.size();
        let fixed = |t: f32| ((t - 0.5) * 256.0).round() as i64;
        self.sample(fixed(u * width), fixed(v * height))
    }
}
