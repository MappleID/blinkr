//! Sets up the winit event loop and what it shares with its handler.

use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use egui::ViewportId;
use egui_winit::accesskit_winit;
use winit::event_loop::{EventLoop, EventLoopProxy};

use super::{Frontend, WindowSpec, schedule, schedule::Schedule, session::Session, ui_error};
use crate::types::AppError;

mod handler;

/// The timer's share of frame pacing: none after waiting for the compositor.
fn pace<F: Frontend>(session: &Session<F>) -> Duration {
    if session.synced() {
        Duration::ZERO
    } else {
        schedule::interval(session.shown(), session.refresh_rate())
    }
}

enum UserEvent {
    /// egui asked for a pass, possibly from another thread.
    Repaint {
        at: Instant,
        pass: u64,
    },
    Access(accesskit_winit::Event),
}

impl From<accesskit_winit::Event> for UserEvent {
    fn from(event: accesskit_winit::Event) -> Self {
        Self::Access(event)
    }
}

struct Shell<F, C> {
    ctx: egui::Context,
    proxy: EventLoopProxy<UserEvent>,
    spec: WindowSpec,
    create: Option<C>,
    session: Option<Session<F>>,
    schedule: Schedule,
    error: Option<AppError>,
}

pub(super) fn run<F: Frontend, C: FnOnce(&egui::Context) -> F>(
    spec: WindowSpec,
    create: C,
) -> Result<(), AppError> {
    let event_loop = EventLoop::<UserEvent>::with_user_event()
        .build()
        .map_err(|error| ui_error("could not start the event loop", error))?;
    let ctx = egui::Context::default();
    wake_on_repaint(&ctx, event_loop.create_proxy());
    // Fallback fonts for app names the built-in ones cannot draw.
    ctx.add_font_provider(Arc::new(
        egui_system_font_provider::SystemFontProvider::new(),
    ));
    let mut shell = Shell {
        ctx,
        proxy: event_loop.create_proxy(),
        spec,
        create: Some(create),
        session: None,
        schedule: Schedule::default(),
        error: None,
    };
    let ran = event_loop.run_app(&mut shell);
    if let Some(error) = shell.error {
        return Err(error);
    }
    ran.map_err(|error| ui_error("the event loop failed", error))
}

fn wake_on_repaint(ctx: &egui::Context, proxy: EventLoopProxy<UserEvent>) {
    ctx.set_request_repaint_callback(move |info| {
        let Some(at) = Instant::now().checked_add(info.delay) else {
            return;
        };
        let pass = info.current_cumulative_pass_nr;
        if info.viewport_id == ViewportId::ROOT
            && proxy.send_event(UserEvent::Repaint { at, pass }).is_err()
        {
            eprintln!("repaint request dropped: the window is closed");
        }
    });
}
