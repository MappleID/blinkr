//! Detects the moment a window that had focus loses it.

/// Edge detector for focus going from held to not held.
#[derive(Debug, Default)]
pub struct FocusWatch {
    /// Whether the last frame fed since the latest reset had focus.
    focused: bool,
}

impl FocusWatch {
    /// Forgets earlier focus, so a new show has to gain it again.
    pub fn reset(&mut self) {
        self.focused = false;
    }

    /// Feed once per shown frame; true only on the frame focus is lost.
    pub fn lost(&mut self, focused: bool) -> bool {
        std::mem::replace(&mut self.focused, focused) && !focused
    }
}

#[cfg(test)]
mod tests {
    use super::FocusWatch;

    fn feed(watch: &mut FocusWatch, frames: &[bool]) -> Vec<bool> {
        frames.iter().map(|&focused| watch.lost(focused)).collect()
    }

    #[test]
    fn never_fires_before_focus_is_gained() {
        let mut watch = FocusWatch::default();
        assert_eq!(feed(&mut watch, &[false; 5]), [false; 5]);
    }

    #[test]
    fn does_not_fire_while_focus_is_gained_or_held() {
        let mut watch = FocusWatch::default();
        assert_eq!(
            feed(&mut watch, &[false, false, true, true, true]),
            [false; 5]
        );
    }

    #[test]
    fn fires_exactly_once_when_focus_is_lost() {
        let mut watch = FocusWatch::default();
        assert_eq!(
            feed(&mut watch, &[true, true, false, false, false]),
            [false, false, true, false, false]
        );
    }

    #[test]
    fn fires_after_a_single_focused_frame() {
        let mut watch = FocusWatch::default();
        assert_eq!(feed(&mut watch, &[true, false]), [false, true]);
    }

    #[test]
    fn fires_again_only_after_focus_returns() {
        let mut watch = FocusWatch::default();
        assert_eq!(
            feed(&mut watch, &[true, false, false, true, false, false]),
            [false, true, false, false, true, false]
        );
    }

    #[test]
    fn reset_forgets_held_focus() {
        let mut watch = FocusWatch::default();
        assert!(!watch.lost(true));
        watch.reset();
        assert_eq!(feed(&mut watch, &[false, false]), [false, false]);
    }

    #[test]
    fn works_again_after_reset() {
        let mut watch = FocusWatch::default();
        assert_eq!(feed(&mut watch, &[true, false]), [false, true]);
        watch.reset();
        assert_eq!(
            feed(&mut watch, &[false, true, false]),
            [false, false, true]
        );
    }

    #[test]
    fn reset_on_a_new_watch_is_harmless() {
        let mut watch = FocusWatch::default();
        watch.reset();
        assert!(!watch.lost(false));
    }
}
