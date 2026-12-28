//! The session's layout: the app's wishes and the user's drags.

use egui::{Event, PointerButton};
use winit::event::{ElementState, MouseButton, WindowEvent};

use super::Session;
use crate::{
    types::WindowWants,
    window::{Frontend, geometry},
};

/// What the event loop has to do about an event.
pub(in crate::window) struct Response {
    pub(in crate::window) repaint: bool,
    /// The window changed size in a drag: draw before the screen shows it.
    pub(in crate::window) at_once: bool,
}

impl<F: Frontend> Session<F> {
    pub(in crate::window) fn dragging(&self) -> bool {
        self.arrangement.dragging()
    }

    /// Brings the window's layout up to date. True if it has to be redrawn.
    pub(super) fn arrange(&mut self, wants: WindowWants) -> bool {
        let change = self.arrangement.wanted(wants.layout, wants.editing);
        if let Some(editing) = change.editing {
            geometry::set_editing(&self.window, editing);
        }
        // Placed again on every show: the monitors may have changed.
        let showing = !self.shown && self.wanted_visible;
        let settled = self.arrangement.settled().filter(|_| showing);
        change
            .layout
            .or(settled)
            .is_some_and(|layout| geometry::apply(&self.window, layout))
    }

    pub(in crate::window) fn on_window_event(
        &mut self,
        ctx: &egui::Context,
        event: &WindowEvent,
    ) -> Response {
        if let WindowEvent::MouseInput {
            state,
            button: MouseButton::Left,
            ..
        } = event
            && self.arrangement.button(*state == ElementState::Pressed)
        {
            self.release(ctx);
            self.report();
            return Response {
                repaint: true,
                at_once: false,
            };
        }
        let repaint = self.state.on_window_event(&self.window, event).repaint;
        let resized = matches!(event, WindowEvent::Resized(_));
        if self.dragging() && (resized || matches!(event, WindowEvent::Moved(_))) {
            self.report();
            return Response {
                repaint: true,
                at_once: resized,
            };
        }
        Response {
            repaint,
            at_once: false,
        }
    }

    /// Tells egui the button is up. `egui_winit` drops the release if the
    /// pointer left the window during the drag, and egui would hold on.
    fn release(&mut self, ctx: &egui::Context) {
        let (pos, modifiers) = ctx.input(|i| (i.pointer.interact_pos(), i.modifiers));
        self.state
            .egui_input_mut()
            .events
            .push(Event::PointerButton {
                pos: pos.unwrap_or_default(),
                button: PointerButton::Primary,
                pressed: false,
                modifiers,
            });
    }

    fn report(&mut self) {
        if let Some(layout) = geometry::read(&self.window) {
            self.arrangement.reported(layout);
            self.frontend.moved(layout);
        }
    }
}
