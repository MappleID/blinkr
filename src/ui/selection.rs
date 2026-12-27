//! Pure selection movement over the result list.

/// Keeps `selected` inside a list of `len` items (0 when empty).
pub(super) fn clamp(selected: usize, len: usize) -> usize {
    selected.min(len.saturating_sub(1))
}

/// Moves by `up` then `down` steps, stopping at both ends.
pub(super) fn step(selected: usize, up: usize, down: usize, len: usize) -> usize {
    clamp(
        clamp(selected, len).saturating_sub(up).saturating_add(down),
        len,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamps_to_list_bounds() {
        assert_eq!(clamp(5, 0), 0);
        assert_eq!(clamp(5, 3), 2);
        assert_eq!(clamp(1, 3), 1);
    }

    #[test]
    fn moves_and_stops_at_ends() {
        assert_eq!(step(0, 1, 0, 3), 0);
        assert_eq!(step(0, 0, 1, 3), 1);
        assert_eq!(step(2, 0, 1, 3), 2);
        assert_eq!(step(2, 1, 0, 3), 1);
        assert_eq!(step(0, 0, 9, 3), 2);
        assert_eq!(step(0, 0, 1, 0), 0);
    }

    #[test]
    fn stale_selection_is_clamped_before_moving() {
        assert_eq!(step(7, 1, 0, 3), 1);
    }
}
