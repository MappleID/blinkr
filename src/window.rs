//! The native window and its event loop.

mod arrangement;
mod blur;
mod canvas;
mod commands;
mod geometry;
mod native;
mod placement;
mod schedule;
mod session;
mod shell;
mod sync;

use crate::types::{AppError, Layout, WindowWants};

/// What the window drives.
pub(crate) trait Frontend {
    /// Runs on every pass, shown or hidden.
    fn logic(&mut self, ctx: &egui::Context);
    fn ui(&mut self, ui: &mut egui::Ui);
    fn on_exit(&mut self);
    /// The layout and effects wanted now.
    fn wants(&self) -> WindowWants;
    /// The user moved or resized the window while `editing`.
    fn moved(&mut self, layout: Layout);
}

pub(crate) struct WindowSpec {
    pub(crate) title: &'static str,
    /// Inner size in points.
    pub(crate) size: [f32; 2],
}

/// Opens the window and blocks until it is closed.
pub(crate) fn run<F: Frontend + 'static>(
    spec: WindowSpec,
    create: impl FnOnce(&egui::Context) -> F + 'static,
) -> Result<(), AppError> {
    shell::run(spec, create)
}

/// Wraps any failure of the windowing layers.
fn ui_error(what: &str, error: impl std::fmt::Display) -> AppError {
    AppError::Ui(format!("{what}: {error}"))
}
