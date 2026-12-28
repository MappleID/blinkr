//! Creates the borderless launcher window.

use std::sync::Arc;

use winit::{
    dpi::LogicalSize,
    event_loop::ActiveEventLoop,
    platform::windows::{IconExtWindows, WindowAttributesExtWindows},
    window::{Icon, Window, WindowAttributes, WindowButtons, WindowLevel},
};

use super::{WindowSpec, ui_error};
use crate::types::AppError;

/// Resource id `build.rs` gives the icon in the executable.
const ICON_RESOURCE: u16 = 1;

/// Creates the window, still invisible.
pub(super) fn create(
    event_loop: &ActiveEventLoop,
    spec: &WindowSpec,
) -> Result<Arc<Window>, AppError> {
    let [width, height] = spec.size;
    let size = LogicalSize::new(f64::from(width), f64::from(height));
    // A missing icon only costs the picture in Alt+Tab, so it is not an error.
    let icon = match Icon::from_resource(ICON_RESOURCE, None) {
        Ok(icon) => Some(icon),
        Err(error) => {
            eprintln!("window icon unavailable: {error}");
            None
        }
    };
    let attributes = WindowAttributes::default()
        .with_title(spec.title)
        .with_inner_size(size)
        .with_decorations(false)
        .with_resizable(false)
        // No maximize or minimize, so a drag cannot snap the window away.
        .with_enabled_buttons(WindowButtons::CLOSE)
        .with_window_level(WindowLevel::AlwaysOnTop)
        .with_visible(false)
        .with_window_icon(icon.clone())
        .with_taskbar_icon(icon)
        .with_skip_taskbar(true);
    event_loop
        .create_window(attributes)
        .map(Arc::new)
        .map_err(|error| ui_error("could not create the window", error))
}
