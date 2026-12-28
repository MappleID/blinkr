//! An open window and what one egui pass does to it.

use std::{sync::Arc, time::Duration};

use egui::{FullOutput, ViewportId, ViewportInfo};
use egui_winit::accesskit_winit;
use winit::{
    event_loop::{ActiveEventLoop, EventLoopProxy},
    platform::windows::WindowExtWindows,
    window::Window,
};

use super::{
    Frontend, WindowSpec, arrangement::Arrangement, canvas::Canvas, commands, geometry, native,
    sync,
};
use crate::types::AppError;

mod layout;

const MAX_TEXTURE_SIDE: usize = 2048;

/// What the event loop has to do after a pass.
pub(super) struct Outcome {
    pub(super) close: bool,
    /// How soon egui wants the next pass; `Duration::MAX` for never.
    pub(super) repaint_delay: Duration,
}

pub(super) struct Session<F> {
    pub(super) frontend: F,
    // `state` (AccessKit) and `canvas` are dropped before the window.
    pub(super) state: egui_winit::State,
    pub(super) canvas: Canvas,
    pub(super) window: Arc<Window>,
    info: ViewportInfo,
    arrangement: Arrangement,
    wanted_visible: bool,
    shown: bool,
    sync: bool,
    /// The last pass already waited for the screen.
    synced: bool,
}

impl<F: Frontend> Session<F> {
    pub(super) fn open<T: From<accesskit_winit::Event> + Send>(
        event_loop: &ActiveEventLoop,
        proxy: EventLoopProxy<T>,
        ctx: &egui::Context,
        spec: &WindowSpec,
        create: impl FnOnce(&egui::Context) -> F,
    ) -> Result<Self, AppError> {
        let window = native::create(event_loop, spec)?;
        let mut state = egui_winit::State::new(
            ctx.clone(),
            ViewportId::ROOT,
            event_loop,
            Some(window.scale_factor() as f32),
            window.theme(),
            Some(MAX_TEXTURE_SIDE),
        );
        // Must happen while the window is invisible.
        state.init_accesskit(event_loop, &window, proxy);
        let canvas = Canvas::new(Arc::clone(&window))?;
        let frontend = create(ctx);
        // Placed while still invisible, so it never jumps.
        let layout = frontend.wants().layout;
        geometry::apply(&window, layout);
        let mut info = ViewportInfo::default();
        egui_winit::update_viewport_info(&mut info, ctx, &window, true);
        Ok(Self {
            frontend,
            state,
            canvas,
            window,
            info,
            arrangement: Arrangement::new(layout),
            wanted_visible: true,
            shown: false,
            sync: sync::enabled(),
            synced: false,
        })
    }

    pub(super) fn shown(&self) -> bool {
        self.shown
    }

    /// True if the next pass needs no timer to keep its distance.
    pub(super) fn synced(&self) -> bool {
        self.synced
    }

    pub(super) fn refresh_rate(&self) -> Option<f32> {
        self.info.monitor_refresh_rate
    }

    /// Runs the app once and brings the window up to date with the result.
    pub(super) fn pass(
        &mut self,
        ctx: &egui::Context,
        event_loop: &ActiveEventLoop,
    ) -> Result<Outcome, AppError> {
        let mut input = self.state.take_egui_input(&self.window);
        egui_winit::update_viewport_info(&mut self.info, ctx, &self.window, false);
        input.viewports.insert(ViewportId::ROOT, self.info.clone());
        self.info.events.clear();

        let frontend = &mut self.frontend;
        let FullOutput {
            platform_output,
            mut textures_delta,
            shapes,
            pixels_per_point,
            mut viewport_output,
        } = ctx.run_ui(input, |ui| {
            frontend.logic(ui.ctx());
            frontend.ui(ui);
        });
        self.state.handle_platform_output_with_event_loop(
            &self.window,
            event_loop,
            platform_output,
        );
        let (commands, repaint_delay) = viewport_output
            .remove(&ViewportId::ROOT)
            .map_or((Vec::new(), Duration::MAX), |output| {
                (output.commands, output.repaint_delay)
            });
        let mut commands = commands::sort(commands);
        self.wanted_visible = commands.visible.unwrap_or(self.wanted_visible);

        let wants = self.frontend.wants();
        let resized = self.arrange(wants);
        self.arrangement.filter(&mut commands.rest);

        self.synced = false;
        // Textures are applied even when nothing is painted.
        self.canvas.update_textures(&textures_delta);
        let presented = self.present(ctx, shapes, pixels_per_point, wants.blur);
        self.canvas.free_textures(&textures_delta);
        textures_delta.clear();
        presented?;

        // After any show, since focus only works on a visible window.
        egui_winit::process_viewport_commands(
            ctx,
            &mut self.info,
            commands.rest,
            &self.window,
            &mut Vec::new(),
        );
        Ok(Outcome {
            close: commands.close,
            // Draw again for a new size, or to replace a blend left showing.
            repaint_delay: if resized || self.canvas.blended() {
                Duration::ZERO
            } else {
                repaint_delay
            },
        })
    }

    fn present(
        &mut self,
        ctx: &egui::Context,
        shapes: Vec<egui::epaint::ClippedShape>,
        pixels_per_point: f32,
        blur: bool,
    ) -> Result<(), AppError> {
        if !self.wanted_visible {
            if self.shown {
                self.window.set_visible(false);
                self.shown = false;
            }
            self.canvas.forget();
            return Ok(());
        }
        // Drawn before showing, so the window never appears blank.
        let drawn = self.canvas.draw(ctx, shapes, pixels_per_point, blur)?;
        if !self.shown {
            self.window.set_visible(true);
            // Showing a window can bring its taskbar button back.
            self.window.set_skip_taskbar(true);
            self.shown = true;
            // GDI does not keep what was drawn into a hidden window.
            self.canvas.present()?;
        }
        if drawn && self.sync {
            self.synced = sync::wait_for_compositor();
        }
        Ok(())
    }
}
