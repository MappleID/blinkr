//! Reads and changes the window's size, place and resizability.

use winit::{
    dpi::{LogicalSize, PhysicalPosition},
    window::Window,
};

use super::placement::{self, Screen};
use crate::types::{Layout, MAX_HEIGHT, MAX_WIDTH, MIN_HEIGHT, MIN_WIDTH, Position};

/// Moves and sizes the window. True if its pixel size or scale changed, so
/// what was last drawn no longer fits.
pub(super) fn apply(window: &Window, layout: Layout) -> bool {
    let before = (window.inner_size(), window.scale_factor());
    let position = placement::place(layout, &screens(window))
        .map(|position| PhysicalPosition::new(position.x, position.y));
    // Moved first, so the size is scaled for the monitor it lands on.
    if let Some(position) = position {
        window.set_outer_position(position);
    }
    let size = LogicalSize::new(f64::from(layout.width), f64::from(layout.height));
    // Windows applies it through `Resized` and returns nothing here.
    let _pending = window.request_inner_size(size);
    // Again: a change of scale on the way can nudge the window.
    if let Some(position) = position {
        window.set_outer_position(position);
    }
    before != (window.inner_size(), window.scale_factor())
}

/// Lets the user resize the window, within limits, or stops them.
pub(super) fn set_editing(window: &Window, editing: bool) {
    let limit = |width: u16, height: u16| {
        editing.then(|| LogicalSize::new(f64::from(width), f64::from(height)))
    };
    window.set_resizable(editing);
    window.set_min_inner_size(limit(MIN_WIDTH, MIN_HEIGHT));
    window.set_max_inner_size(limit(MAX_WIDTH, MAX_HEIGHT));
}

/// Where the window is now; `None` if Windows will not say.
pub(super) fn read(window: &Window) -> Option<Layout> {
    let origin = match window.outer_position() {
        Ok(origin) => origin,
        Err(error) => {
            eprintln!("window position unavailable: {error}");
            return None;
        }
    };
    let size = window.inner_size();
    // Minimized windows have no size worth remembering.
    if size.width == 0 || size.height == 0 {
        return None;
    }
    let position = Position {
        x: origin.x,
        y: origin.y,
    };
    Some(placement::measured(
        (size.width, size.height),
        window.scale_factor(),
        position,
    ))
}

fn screens(window: &Window) -> Vec<Screen> {
    let primary = window.primary_monitor();
    window
        .available_monitors()
        .map(|monitor| Screen {
            x: monitor.position().x,
            y: monitor.position().y,
            width: monitor.size().width,
            height: monitor.size().height,
            scale: monitor.scale_factor(),
            primary: primary.as_ref() == Some(&monitor),
        })
        .collect()
}
