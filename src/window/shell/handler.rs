//! Feeds events to the session and sleeps in between.

use std::time::Instant;

use egui_winit::accesskit_winit;
use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow},
    window::WindowId,
};

use super::{Shell, UserEvent, pace};
use crate::{
    types::AppError,
    window::{Frontend, session::Session},
};

impl<F: Frontend, C> Shell<F, C> {
    /// Tells the app it is over, once, and stops the loop.
    fn close(&mut self, event_loop: &ActiveEventLoop) {
        if let Some(mut session) = self.session.take() {
            self.ctx.on_exit();
            session.frontend.on_exit();
        }
        event_loop.exit();
    }

    fn fail(&mut self, event_loop: &ActiveEventLoop, error: AppError) {
        self.error.get_or_insert(error);
        self.close(event_loop);
    }

    fn access(&mut self, event: accesskit_winit::Event) {
        let Some(session) = &mut self.session else {
            return;
        };
        match event.window_event {
            accesskit_winit::WindowEvent::InitialTreeRequested => self.ctx.enable_accesskit(),
            accesskit_winit::WindowEvent::ActionRequested(request) => {
                session.state.on_accesskit_action_request(request);
            }
            accesskit_winit::WindowEvent::AccessibilityDeactivated => {
                self.ctx.disable_accesskit();
                return;
            }
        }
        self.schedule.request(Instant::now());
    }

    fn run_pass(&mut self, event_loop: &ActiveEventLoop) {
        let Some(session) = &mut self.session else {
            return;
        };
        self.schedule.started(Instant::now());
        match session.pass(&self.ctx, event_loop) {
            Ok(outcome) if outcome.close => self.close(event_loop),
            Ok(outcome) => self
                .schedule
                .request_after(Instant::now(), outcome.repaint_delay),
            Err(error) => self.fail(event_loop, error),
        }
    }

    fn run_due(&mut self, event_loop: &ActiveEventLoop) {
        let Some(session) = &self.session else {
            return;
        };
        let due = self.schedule.due(pace(session));
        if due.is_some_and(|due| due <= Instant::now()) {
            self.run_pass(event_loop);
        }
    }

    /// Windows runs its own loop while the window is dragged, and
    /// `about_to_wait` is not reached: passes have to run from events.
    fn keep_drawing(&mut self, event_loop: &ActiveEventLoop, at_once: bool) {
        if !self.session.as_ref().is_some_and(Session::dragging) {
            return;
        }
        if at_once {
            self.run_pass(event_loop);
        } else {
            self.run_due(event_loop);
        }
    }
}

impl<F: Frontend, C: FnOnce(&egui::Context) -> F> ApplicationHandler<UserEvent> for Shell<F, C> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let Some(create) = self.create.take() else {
            return;
        };
        match Session::open(
            event_loop,
            self.proxy.clone(),
            &self.ctx,
            &self.spec,
            create,
        ) {
            Ok(session) => {
                self.session = Some(session);
                self.schedule.request(Instant::now());
            }
            Err(error) => self.fail(event_loop, error),
        }
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: UserEvent) {
        match event {
            UserEvent::Repaint { at, pass } => {
                // Requests older than the last pass were already served by it.
                if self.ctx.cumulative_pass_nr().saturating_sub(pass) <= 1 {
                    self.schedule.request(at);
                }
            }
            UserEvent::Access(event) => self.access(event),
        }
        self.keep_drawing(event_loop, false);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let Some(session) = &mut self.session else {
            return;
        };
        let at_once = match event {
            WindowEvent::CloseRequested => return self.close(event_loop),
            // Only the system asks for this; our own frames are presented
            // straight after their pass.
            WindowEvent::RedrawRequested => match session.canvas.present() {
                Ok(true) => false,
                Ok(false) => {
                    self.schedule.request(Instant::now());
                    true
                }
                Err(error) => return self.fail(event_loop, error),
            },
            event => {
                let response = session.on_window_event(&self.ctx, &event);
                if response.repaint {
                    self.schedule.request(Instant::now());
                }
                response.at_once
            }
        };
        self.keep_drawing(event_loop, at_once);
    }

    /// Runs a due pass, then sleeps until the next one or the next event.
    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        self.run_due(event_loop);
        let Some(session) = &self.session else {
            return;
        };
        let interval = pace(session);
        event_loop.set_control_flow(
            self.schedule
                .due(interval)
                .map_or(ControlFlow::Wait, ControlFlow::WaitUntil),
        );
    }

    fn exiting(&mut self, event_loop: &ActiveEventLoop) {
        self.close(event_loop);
    }
}
