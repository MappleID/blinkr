//! When the next egui pass is due.

use std::time::{Duration, Instant};

/// Shortest time between passes while hidden, so a busy hidden app stays cheap.
const HIDDEN_INTERVAL: Duration = Duration::from_millis(100);

const FALLBACK_HZ: f32 = 60.0;

/// The pending pass, if any, and when the last one started.
#[derive(Debug, Default)]
pub(super) struct Schedule {
    wanted: Option<Instant>,
    last_pass: Option<Instant>,
}

impl Schedule {
    /// Asks for a pass at `at`; the earliest request wins.
    pub(super) fn request(&mut self, at: Instant) {
        self.wanted = Some(self.wanted.map_or(at, |wanted| wanted.min(at)));
    }

    /// Asks for a pass after `delay`. `Duration::MAX` means never.
    pub(super) fn request_after(&mut self, now: Instant, delay: Duration) {
        if let Some(at) = now.checked_add(delay) {
            self.request(at);
        }
    }

    /// When to run the pending pass, keeping `interval` since the last one.
    pub(super) fn due(&self, interval: Duration) -> Option<Instant> {
        let wanted = self.wanted?;
        let earliest = self.last_pass.and_then(|last| last.checked_add(interval));
        Some(earliest.map_or(wanted, |earliest| wanted.max(earliest)))
    }

    /// A pass is starting and serves every request so far.
    pub(super) fn started(&mut self, now: Instant) {
        self.wanted = None;
        self.last_pass = Some(now);
    }
}

/// The minimum time between passes for a monitor refreshing at `hz`.
pub(super) fn interval(shown: bool, hz: Option<f32>) -> Duration {
    let hz = hz
        .filter(|hz| hz.is_finite() && *hz >= 1.0)
        .unwrap_or(FALLBACK_HZ);
    let refresh = Duration::from_secs_f32(hz.recip());
    if shown {
        refresh
    } else {
        refresh.max(HIDDEN_INTERVAL)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: Duration = Duration::from_millis(16);

    #[test]
    fn idle_has_nothing_due() {
        let mut schedule = Schedule::default();
        assert_eq!(schedule.due(FRAME), None);
        schedule.request_after(Instant::now(), Duration::MAX);
        assert_eq!(schedule.due(FRAME), None);
        schedule.request(Instant::now());
        schedule.started(Instant::now());
        assert_eq!(schedule.due(FRAME), None);
    }

    #[test]
    fn the_earliest_request_wins() {
        let now = Instant::now();
        let mut schedule = Schedule::default();
        schedule.request_after(now, Duration::from_secs(1));
        schedule.request(now);
        schedule.request_after(now, FRAME);
        assert_eq!(schedule.due(FRAME), Some(now));
    }

    #[test]
    fn passes_are_a_frame_apart() {
        let now = Instant::now();
        let mut schedule = Schedule::default();
        schedule.started(now);
        schedule.request(now);
        assert_eq!(schedule.due(FRAME), Some(now + FRAME));
        let mut later = Schedule::default();
        later.started(now);
        later.request(now + FRAME * 3);
        assert_eq!(later.due(FRAME), Some(now + FRAME * 3));
    }

    #[test]
    fn interval_follows_the_monitor_with_a_fallback() {
        assert_eq!(interval(true, Some(100.0)).as_millis(), 10);
        for hz in [None, Some(0.0), Some(f32::NAN)] {
            assert_eq!(interval(true, hz).as_millis(), 16);
        }
        assert_eq!(interval(false, Some(144.0)), HIDDEN_INTERVAL);
    }
}
