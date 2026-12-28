//! Sorts out the viewport commands the window has to time itself.

use egui::ViewportCommand;

#[derive(Debug, Default, PartialEq)]
pub(super) struct Commands {
    /// The last visibility asked for, if any.
    pub(super) visible: Option<bool>,
    pub(super) close: bool,
    /// Everything else, in order, for `egui_winit`.
    pub(super) rest: Vec<ViewportCommand>,
}

pub(super) fn sort(commands: Vec<ViewportCommand>) -> Commands {
    let mut sorted = Commands::default();
    let mut cancelled = false;
    for command in commands {
        match command {
            ViewportCommand::Visible(visible) => sorted.visible = Some(visible),
            ViewportCommand::Close => sorted.close = true,
            ViewportCommand::CancelClose => cancelled = true,
            other => sorted.rest.push(other),
        }
    }
    sorted.close &= !cancelled;
    sorted
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn last_visibility_wins_and_others_keep_their_order() {
        let sorted = sort(vec![
            ViewportCommand::Visible(true),
            ViewportCommand::Focus,
            ViewportCommand::Visible(false),
        ]);
        assert_eq!(sorted.visible, Some(false));
        assert_eq!(sorted.rest, vec![ViewportCommand::Focus]);
        assert!(!sorted.close);
    }

    #[test]
    fn close_can_be_cancelled() {
        assert!(sort(vec![ViewportCommand::Close]).close);
        let both = vec![ViewportCommand::Close, ViewportCommand::CancelClose];
        assert!(!sort(both).close);
    }
}
