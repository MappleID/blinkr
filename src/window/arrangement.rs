//! Keeps track of who decides the window's layout: the app or the user's drag.

use egui::ViewportCommand;

use crate::types::Layout;

/// What the window has to change to match the app's wishes.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Change {
    pub(super) editing: Option<bool>,
    pub(super) layout: Option<Layout>,
}

#[derive(Debug)]
pub(super) struct Arrangement {
    /// The layout last applied to the window, or read back from it.
    applied: Layout,
    editing: bool,
    button_down: bool,
    /// The user is moving or resizing the window.
    dragging: bool,
}

impl Arrangement {
    pub(super) fn new(applied: Layout) -> Self {
        Self {
            applied,
            editing: false,
            button_down: false,
            dragging: false,
        }
    }

    pub(super) fn dragging(&self) -> bool {
        self.dragging
    }

    /// The layout to put a window back to; `None` during a drag.
    pub(super) fn settled(&self) -> Option<Layout> {
        (!self.dragging).then_some(self.applied)
    }

    pub(super) fn wanted(&mut self, layout: Layout, editing: bool) -> Change {
        let toggled = (editing != self.editing).then_some(editing);
        self.editing = editing;
        self.dragging &= editing;
        // A drag is never fought.
        let new = (!self.dragging && layout != self.applied).then_some(layout);
        self.applied = new.unwrap_or(self.applied);
        Change {
            editing: toggled,
            layout: new,
        }
    }

    /// The window was read back while the user drags it.
    pub(super) fn reported(&mut self, layout: Layout) {
        self.applied = layout;
    }

    /// Notes the left button. True if letting go ended a drag.
    pub(super) fn button(&mut self, down: bool) -> bool {
        self.button_down = down;
        std::mem::take(&mut self.dragging) && !down
    }

    /// Drops drags that must not start, and notes the one that does.
    pub(super) fn filter(&mut self, commands: &mut Vec<ViewportCommand>) {
        commands.retain(|command| {
            let drag = matches!(
                command,
                ViewportCommand::StartDrag | ViewportCommand::BeginResize(_)
            );
            // With the button already up, Windows would glue the window to
            // the pointer until the next click.
            let allowed = self.editing && self.button_down;
            self.dragging |= drag && allowed;
            !drag || allowed
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wide(width: u16) -> Layout {
        Layout {
            width,
            ..Layout::default()
        }
    }

    fn drag(arrangement: &mut Arrangement) -> usize {
        let mut commands = vec![ViewportCommand::StartDrag];
        arrangement.filter(&mut commands);
        commands.len()
    }

    #[test]
    fn only_changes_are_applied() {
        let mut arrangement = Arrangement::new(wide(600));
        let same = arrangement.wanted(wide(600), false);
        assert_eq!((same.editing, same.layout), (None, None));
        let new = arrangement.wanted(wide(700), true);
        assert_eq!((new.editing, new.layout), (Some(true), Some(wide(700))));
        assert_eq!(arrangement.wanted(wide(700), true).layout, None);
    }

    #[test]
    fn drags_need_editing_and_a_held_button() {
        let mut arrangement = Arrangement::new(wide(600));
        arrangement.button(true);
        assert_eq!(drag(&mut arrangement), 0);
        arrangement.wanted(wide(600), true);
        arrangement.button(false);
        assert_eq!(drag(&mut arrangement), 0);
        assert!(!arrangement.dragging());
        arrangement.button(true);
        assert_eq!(drag(&mut arrangement), 1);
        assert!(arrangement.dragging());
    }

    #[test]
    fn a_drag_is_not_fought_and_ends_on_release() {
        let mut arrangement = Arrangement::new(wide(600));
        arrangement.wanted(wide(600), true);
        arrangement.button(true);
        drag(&mut arrangement);
        arrangement.reported(wide(650));
        assert_eq!(arrangement.wanted(wide(600), true).layout, None);
        assert_eq!(arrangement.settled(), None);
        assert!(arrangement.button(false));
        assert_eq!(arrangement.settled(), Some(wide(650)));
        assert!(!arrangement.button(false));
        // Cancelling afterwards puts the old layout back.
        assert_eq!(arrangement.wanted(wide(600), false).layout, Some(wide(600)));
    }
}
