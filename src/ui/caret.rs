//! When the block cursor is lit.

use std::time::Duration;

/// How long the cursor stays on, and then off.
const HALF_PERIOD: f64 = 0.5;

#[derive(Default)]
pub(super) struct Blink {
    /// When the text or caret last changed; `None` while not blinking.
    since: Option<f64>,
    index: usize,
    text: String,
}

pub(super) struct Phase {
    pub(super) on: bool,
    pub(super) until_change: Duration,
}

impl Blink {
    /// Typing or moving the caret restarts the cycle with the cursor lit.
    pub(super) fn phase(&mut self, now: f64, index: usize, text: &str) -> Phase {
        let moved = self.index != index || self.text != text;
        let since = match self.since {
            Some(since) if !moved => since,
            _ => {
                self.since = Some(now);
                self.index = index;
                text.clone_into(&mut self.text);
                now
            }
        };
        let halves = (now - since).max(0.0) / HALF_PERIOD;
        Phase {
            on: halves.floor() % 2.0 == 0.0,
            until_change: Duration::from_secs_f64((1.0 - halves.fract()) * HALF_PERIOD),
        }
    }

    /// Forgets the cycle, so the cursor is lit when it comes back.
    pub(super) fn stop(&mut self) {
        self.since = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alternates_and_restarts_on_change() {
        let mut blink = Blink::default();
        assert!(blink.phase(10.0, 0, "").on);
        assert!(!blink.phase(10.6, 0, "").on);
        assert!(blink.phase(11.1, 0, "").on);
        assert!(!blink.phase(11.6, 0, "").on);
        assert!(blink.phase(11.7, 1, "a").on);
        assert!(!blink.phase(12.3, 1, "a").on);
        assert!(blink.phase(12.4, 0, "a").on);
        blink.stop();
        assert!(blink.phase(13.0, 0, "a").on);
    }

    #[test]
    fn waits_only_until_the_next_change() {
        let mut blink = Blink::default();
        assert_eq!(blink.phase(1.0, 0, "").until_change.as_millis(), 500);
        assert_eq!(blink.phase(1.375, 0, "").until_change.as_millis(), 125);
    }
}
