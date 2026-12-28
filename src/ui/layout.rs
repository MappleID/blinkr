//! Edit layout mode: the window is dragged and resized into place.

use egui::{
    self, Align, CursorIcon, Id, PointerButton, Rect, ResizeDirection, RichText, Role, Sense,
    Stroke, TextStyle, UiBuilder, ViewportCommand, WidgetInfo, pos2, vec2,
};

use super::{Launcher, View, input::Keys, theme::Palette, view::Action, widgets};
use crate::{settings, types::Layout};

const GRIP: f32 = 28.0;

impl Launcher {
    pub(super) fn edit_layout(&mut self) {
        self.close_prompts();
        self.view = View::EditLayout(self.prefs.settings.layout);
    }

    /// Drops the unconfirmed layout, if one is being edited.
    pub(super) fn cancel_layout(&mut self) {
        if matches!(self.view, View::EditLayout(_)) {
            self.view = View::Settings;
        }
    }

    /// The window reports where the user has put it; nothing is saved yet.
    pub(super) fn move_layout(&mut self, layout: Layout) {
        if let View::EditLayout(draft) = &mut self.view {
            let mut next = settings::clamp_layout(layout);
            // An absurd position keeps the last good one.
            if layout.position.is_some() && next.position.is_none() {
                next.position = draft.position;
            }
            *draft = next;
        }
    }

    /// Acts on the editor's keys and buttons.
    pub(super) fn finish_layout(&mut self, ctx: &egui::Context, keys: &Keys, action: Action) {
        let View::EditLayout(draft) = self.view else {
            return;
        };
        if keys.quit {
            ctx.send_viewport_cmd(ViewportCommand::Close);
            return;
        }
        if keys.escape || action == Action::CancelLayout {
            self.cancel_layout();
        } else if action == Action::KeepLayout {
            self.prefs.settings.layout = draft;
            self.prefs.save_if_changed();
            self.view = View::Settings;
        } else if action == Action::ResetLayout {
            self.view = View::EditLayout(Layout::default());
        } else {
            return;
        }
        ctx.request_repaint();
    }

    /// Fills the window: instructions, buttons, and the two things to drag.
    pub(super) fn draw_layout_editor(
        &self,
        ui: &mut egui::Ui,
        palette: &Palette,
        draft: Layout,
    ) -> Action {
        let window = ui.max_rect();
        // Added first, so everything else is on top of it.
        let background = ui
            .interact(window, Id::unique("layout drag"), Sense::drag())
            .on_hover_cursor(CursorIcon::Move);
        let mut action = Action::None;
        let mut buttons = Rect::NOTHING;
        let area = UiBuilder::new()
            .max_rect(window.shrink(GRIP))
            .layout(egui::Layout::top_down(Align::Center));
        ui.scope_builder(area, |ui| {
            // A selectable label would take the drag for itself.
            ui.style_mut().interaction.selectable_labels = false;
            ui.label(
                RichText::new("edit layout_")
                    .text_style(TextStyle::Heading)
                    .color(palette.accent),
            );
            ui.label("Drag to move, drag the corner to resize.");
            let size = format!("{} x {} pt", draft.width, draft.height);
            ui.colored_label(palette.dim, size);
            self.draw_errors(ui);
            ui.add_space(8.0);
            for (label, choice) in [
                ("Done", Action::KeepLayout),
                ("Cancel", Action::CancelLayout),
                ("Reset", Action::ResetLayout),
            ] {
                let button = widgets::button(ui, palette, label);
                buttons |= button.rect;
                if button.clicked() {
                    action = choice;
                }
            }
        });
        let grip = resize_grip(ui, palette, window);
        let ctx = ui.ctx();
        // egui also offers a press on a button to the drag area behind it.
        let on_button = ctx
            .input(|i| i.pointer.press_origin())
            .is_some_and(|at| buttons.contains(at));
        if grip.drag_started_by(PointerButton::Primary) {
            ctx.send_viewport_cmd(ViewportCommand::BeginResize(ResizeDirection::SouthEast));
        } else if background.drag_started_by(PointerButton::Primary) && !on_button {
            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
        }
        action
    }
}

/// The corner handle, painted as three diagonal strokes.
fn resize_grip(ui: &mut egui::Ui, palette: &Palette, window: Rect) -> egui::Response {
    let rect = Rect::from_min_max(window.max - vec2(GRIP, GRIP), window.max);
    let grip = ui
        .interact(rect, Id::unique("layout resize"), Sense::drag())
        .on_hover_cursor(CursorIcon::ResizeNwSe);
    grip.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Resize"));
    let color = if grip.hovered() {
        palette.accent
    } else {
        palette.text
    };
    let corner = rect.max - vec2(3.0, 3.0);
    for reach in [8.0, 14.0, 20.0] {
        ui.painter().line_segment(
            [
                pos2(corner.x - reach, corner.y),
                pos2(corner.x, corner.y - reach),
            ],
            Stroke::new(2.0, color),
        );
    }
    grip
}
