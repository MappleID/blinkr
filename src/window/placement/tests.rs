use super::*;

const PRIMARY: Screen = Screen {
    x: 0,
    y: 0,
    width: 2560,
    height: 1440,
    scale: 1.25,
    primary: true,
};
const SECOND: Screen = Screen {
    x: -1920,
    y: 200,
    width: 1920,
    height: 1080,
    scale: 1.0,
    primary: false,
};
const BOTH: [Screen; 2] = [SECOND, PRIMARY];

fn at(x: i32, y: i32) -> Layout {
    Layout {
        width: 600,
        height: 400,
        position: Some(Position { x, y }),
    }
}

fn placed(x: i32, y: i32, screens: &[Screen]) -> Option<(i32, i32)> {
    place(at(x, y), screens).map(|position| (position.x, position.y))
}

#[test]
fn centres_on_the_primary_at_its_scale() {
    let layout = Layout {
        position: None,
        ..at(0, 0)
    };
    assert_eq!(place(layout, &BOTH), Some(Position { x: 905, y: 470 }));
    assert_eq!(place(layout, &[]), None);
}

#[test]
fn a_position_on_a_monitor_is_kept() {
    assert_eq!(placed(100, 100, &BOTH), Some((100, 100)));
    assert_eq!(placed(-1000, 500, &BOTH), Some((-1000, 500)));
}

#[test]
fn an_unplugged_monitor_pulls_the_window_back() {
    assert_eq!(placed(-1000, 500, &[PRIMARY]), Some((0, 500)));
    assert_eq!(placed(9000, 9000, &BOTH), Some((1810, 940)));
    assert_eq!(placed(-9000, 0, &BOTH), Some((-1920, 200)));
    assert_eq!(placed(i32::MAX, i32::MIN, &BOTH), Some((1810, 0)));
}

#[test]
fn a_straddling_window_moves_onto_the_monitor_it_is_most_on() {
    assert_eq!(placed(-100, 500, &BOTH), Some((0, 500)));
    assert_eq!(placed(-500, 500, &BOTH), Some((-600, 500)));
}

#[test]
fn a_window_larger_than_the_monitor_starts_at_its_corner() {
    let small = Screen {
        width: 640,
        height: 480,
        ..PRIMARY
    };
    assert_eq!(placed(50, 50, &[small]), Some((0, 0)));
}

#[test]
fn measuring_gives_points_within_limits() {
    let position = Position { x: 3, y: 4 };
    let layout = measured((751, 500), 1.25, position);
    assert_eq!((layout.width, layout.height), (601, 400));
    let tiny = measured((1, 9999), 1.0, position);
    assert_eq!((tiny.width, tiny.height), (MIN_WIDTH, MAX_HEIGHT));
}
