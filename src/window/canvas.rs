//! The pixels on screen: a softbuffer surface drawn by the CPU rasterizer.

use std::{num::NonZeroU32, sync::Arc};

use egui::{TexturesDelta, epaint::ClippedShape};
use winit::window::Window;

use super::{blur::Blur, ui_error};
use crate::{raster::Raster, types::AppError};

/// What the retained buffer shows.
struct Drawn {
    shapes: Vec<ClippedShape>,
    pixels_per_point: f32,
    size: (NonZeroU32, NonZeroU32),
}

pub(super) struct Canvas {
    surface: softbuffer::Surface<Arc<Window>, Arc<Window>>,
    window: Arc<Window>,
    raster: Raster,
    /// `None` when the next frame has to be rasterized whatever it holds.
    drawn: Option<Drawn>,
    blur: Blur,
    /// The buffer holds what the visible window shows.
    on_screen: bool,
}

impl Canvas {
    pub(super) fn new(window: Arc<Window>) -> Result<Self, AppError> {
        let context = softbuffer::Context::new(Arc::clone(&window))
            .map_err(|error| ui_error("could not open the display", error))?;
        let surface = softbuffer::Surface::new(&context, Arc::clone(&window))
            .map_err(|error| ui_error("could not create the surface", error))?;
        Ok(Self {
            surface,
            window,
            raster: Raster::default(),
            drawn: None,
            blur: Blur::default(),
            on_screen: false,
        })
    }

    /// Call before `draw` on every pass, drawn or not.
    pub(super) fn update_textures(&mut self, delta: &TexturesDelta) {
        if !delta.set.is_empty() {
            self.drawn = None;
        }
        self.raster.update_textures(delta);
    }

    /// Call after `draw` on every pass, drawn or not.
    pub(super) fn free_textures(&mut self, delta: &TexturesDelta) {
        self.raster.free_textures(delta);
    }

    /// Forgets the last frame, so the next one is drawn in full.
    pub(super) fn forget(&mut self) {
        self.drawn = None;
        self.blur.stop();
        self.on_screen = false;
    }

    /// True if the screen shows a blend that still needs its sharp frame.
    pub(super) fn blended(&self) -> bool {
        self.blur.blended()
    }

    /// Rasterizes and presents, unless the screen already shows exactly this.
    /// True if a new frame was presented.
    pub(super) fn draw(
        &mut self,
        ctx: &egui::Context,
        shapes: Vec<ClippedShape>,
        pixels_per_point: f32,
        blur: bool,
    ) -> Result<bool, AppError> {
        let inner = self.window.inner_size();
        let size = (NonZeroU32::new(inner.width), NonZeroU32::new(inner.height));
        // Minimized windows have no size and nothing to show.
        let (Some(width), Some(height)) = size else {
            return Ok(false);
        };
        let sharp = !self.blur.blended();
        let unchanged = self.drawn.as_ref().is_some_and(|drawn| {
            sharp
                && drawn.size == (width, height)
                && drawn.pixels_per_point == pixels_per_point
                && drawn.shapes == shapes
        });
        if unchanged {
            return Ok(false);
        }
        self.drawn = None;
        self.surface
            .resize(width, height)
            .map_err(|error| ui_error("could not resize the surface", error))?;
        let mut buffer = self
            .surface
            .buffer_mut()
            .map_err(|error| ui_error("could not get a frame", error))?;
        let primitives = ctx.tessellate(shapes.clone(), pixels_per_point);
        let pixels = (width.get(), height.get());
        if blur {
            // Read before painting over the frame on screen.
            let shown = self.on_screen && buffer.age() > 0;
            self.blur.prepare(shown.then_some(&buffer[..]), pixels);
        } else {
            self.blur.stop();
        }
        self.raster.paint(
            &primitives,
            pixels_per_point,
            &mut buffer,
            [inner.width as usize, inner.height as usize],
        );
        if blur {
            self.blur.apply(&mut buffer, pixels);
        }
        buffer
            .present()
            .map_err(|error| ui_error("could not present", error))?;
        self.on_screen = true;
        self.drawn = Some(Drawn {
            shapes,
            pixels_per_point,
            size: (width, height),
        });
        Ok(true)
    }

    /// Copies the last frame to the screen again. False if there is none that
    /// fits the window.
    pub(super) fn present(&mut self) -> Result<bool, AppError> {
        let inner = self.window.inner_size();
        let fits = self.drawn.as_ref().is_some_and(|drawn| {
            (drawn.size.0.get(), drawn.size.1.get()) == (inner.width, inner.height)
        });
        if !fits {
            return Ok(false);
        }
        let buffer = self
            .surface
            .buffer_mut()
            .map_err(|error| ui_error("could not get a frame", error))?;
        if buffer.age() == 0 {
            self.drawn = None;
            return Ok(false);
        }
        buffer
            .present()
            .map_err(|error| ui_error("could not present", error))?;
        Ok(true)
    }
}
