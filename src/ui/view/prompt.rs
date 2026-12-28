//! The `>` prompt line: search box with a block cursor, and the gear key.

use std::time::Duration;

use eframe::egui::{
    self, Align, Frame, Id, Layout, Margin, Rect, RichText, Stroke, TextEdit, TextStyle,
    text::CCursor, text_edit::TextEditOutput, vec2,
};

use super::Action;
use crate::ui::{
    Launcher, SEARCH_ID,
    gear::{gear_button, gear_side},
    theme::Palette,
    widgets::DEPTH,
};

impl Launcher {
    pub(super) fn draw_prompt(&mut self, ui: &mut egui::Ui, palette: &Palette) -> Action {
        let mut action = Action::None;
        let side = gear_side(ui);
        let row = vec2(ui.available_width(), side);
        // Laid out from the right, so the box gets the remaining width.
        ui.allocate_ui_with_layout(row, Layout::right_to_left(Align::Center), |ui| {
            if gear_button(ui, palette, "Settings") {
                action = Action::OpenSettings;
            }
            let frame = Frame::new()
                .fill(palette.panel)
                .stroke(Stroke::new(1.0, palette.outline))
                .inner_margin(Margin::symmetric(8, 0))
                .show(ui, |ui| {
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        ui.set_min_height(side - DEPTH);
                        self.draw_search_box(ui, palette);
                    });
                });
            // The margin and the prompt sign are part of the box too.
            if ui.input(|i| i.pointer.primary_clicked())
                && ui.rect_contains_pointer(frame.response.rect)
            {
                ui.memory_mut(|memory| memory.request_focus(Id::unique(SEARCH_ID)));
                ui.ctx().request_repaint();
            }
        });
        action
    }

    fn draw_search_box(&mut self, ui: &mut egui::Ui, palette: &Palette) {
        ui.label(
            RichText::new(">")
                .text_style(TextStyle::Heading)
                .color(palette.accent),
        );
        // The thin caret is replaced by the block painted below, which also
        // does its own blinking.
        let cursor = &mut ui.visuals_mut().text_cursor;
        cursor.stroke = Stroke::NONE;
        cursor.blink = false;
        let id = Id::unique(SEARCH_ID);
        // Before the box is drawn, so it handles this frame's typing.
        if std::mem::take(&mut self.focus_box) {
            ui.memory_mut(|memory| memory.request_focus(id));
        }
        let output = TextEdit::singleline(&mut self.query)
            .id(id)
            .hint_text("Type to search")
            // Keeps egui from moving focus on Tab, which switches lists and is
            // consumed before the box could type it.
            .lock_focus(true)
            .font(TextStyle::Heading)
            .frame(Frame::NONE)
            .desired_width(f32::INFINITY)
            .show(ui);
        self.draw_cursor(ui, palette, &output);
        if output.response.response.changed() {
            self.launch_error = None;
            self.select_first();
            self.refresh();
        }
    }

    /// The block cursor, blinking while the box has the keyboard.
    fn draw_cursor(&mut self, ui: &egui::Ui, palette: &Palette, output: &TextEditOutput) {
        let focused =
            self.visible && output.response.response.has_focus() && ui.input(|i| i.focused);
        let Some(range) = output.cursor_range.filter(|_| focused) else {
            self.blink.stop();
            return;
        };
        let (now, frame_time) = ui.input(|i| (i.time, i.predicted_dt));
        let phase = self.blink.phase(now, range.primary.index.0, &self.query);
        // egui wakes one frame early by design, so ask for that much later.
        let wait = phase.until_change + Duration::from_secs_f32(frame_time.max(0.0));
        ui.ctx().request_repaint_after(wait);
        if phase.on {
            paint_block(ui, palette, output, &self.query, range.primary);
        }
    }
}

/// A solid block where the next keystroke goes. Mid-text the covered character
/// is drawn again on top, so it stays readable.
fn paint_block(
    ui: &egui::Ui,
    palette: &Palette,
    output: &TextEditOutput,
    text: &str,
    cursor: CCursor,
) {
    let caret = output.galley.pos_from_cursor(cursor);
    let offset = output.galley_pos.to_vec2() - vec2(output.galley.rect.left(), 0.0);
    let font = TextStyle::Heading.resolve(ui.style());
    let height = ui.text_style_height(&TextStyle::Heading);
    let under = text.chars().nth(cursor.index.0).map(|character| {
        ui.painter()
            .layout_no_wrap(character.to_string(), font, palette.on_accent)
    });
    let width = under
        .as_ref()
        .map(|galley| galley.size().x)
        .filter(|&width| width > 0.0)
        .unwrap_or(height * 0.5);
    let block = Rect::from_min_size(caret.min + offset, vec2(width, height));
    let painter = ui.painter().with_clip_rect(output.text_clip_rect);
    painter.rect_filled(block, 0.0, palette.accent);
    if let Some(galley) = under {
        painter.galley(block.min, galley, palette.on_accent);
    }
}
