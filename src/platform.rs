//! Operating-system specific window handling.
//!
//! Anything that differs between Linux, Windows and macOS belongs here.

use bineka::assets;
use bineka::config::{FALLBACK_SCREEN, PICKER_SIZE, SPRITE_SIZE};
use bineka::sim::Rect;
use winit::dpi::PhysicalSize;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Icon, Window, WindowAttributes, WindowLevel};

/// Creates the event loop.
///
/// On Linux the X11 backend (XWayland on Wayland sessions) is always used,
/// because a native Wayland client cannot position its own window.
/// Windows and macOS use the default backend.
pub fn create_event_loop() -> EventLoop<()> {
    let mut builder = EventLoop::builder();

    #[cfg(target_os = "linux")]
    {
        use winit::platform::x11::EventLoopBuilderExtX11;
        builder.with_x11();
    }

    builder.build().expect("failed to create the event loop")
}

/// Returns a random seed for the cat's decisions.
///
/// The standard library seeds its hash maps from the operating system's
/// random source, which is reused here so that no extra dependency is needed.
pub fn random_seed() -> u64 {
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};

    RandomState::new().build_hasher().finish()
}

/// The icon shown for a window in the taskbar. macOS ignores it.
fn window_icon() -> Icon {
    Icon::from_rgba(assets::app_icon(), SPRITE_SIZE, SPRITE_SIZE).expect("the icon is square RGBA")
}

/// Creates the small, transparent, borderless, always-on-top cat window.
pub fn create_pet_window(event_loop: &ActiveEventLoop) -> Window {
    let attributes = WindowAttributes::default()
        .with_title("bineka")
        .with_window_icon(Some(window_icon()))
        .with_inner_size(PhysicalSize::new(SPRITE_SIZE, SPRITE_SIZE))
        .with_resizable(false)
        .with_decorations(false)
        .with_transparent(true)
        .with_window_level(WindowLevel::AlwaysOnTop);

    event_loop
        .create_window(attributes)
        .expect("failed to create the cat window")
}

/// Creates the (opaque, fixed size) cat selection window.
pub fn create_picker_window(event_loop: &ActiveEventLoop) -> Window {
    let attributes = WindowAttributes::default()
        .with_title("BINEKA - Select your pet cat")
        .with_window_icon(Some(window_icon()))
        .with_inner_size(PhysicalSize::new(PICKER_SIZE.0, PICKER_SIZE.1))
        .with_resizable(false);

    event_loop
        .create_window(attributes)
        .expect("failed to create the selection window")
}

/// Returns the area of the monitor showing `window`, or of the primary
/// monitor, or a fallback if no monitor can be detected.
pub fn screen_area(window: &Window) -> Rect {
    let monitor = window
        .current_monitor()
        .or_else(|| window.primary_monitor());

    match monitor {
        Some(monitor) => {
            let position = monitor.position();
            let size = monitor.size();
            Rect::new(
                position.x as f32,
                position.y as f32,
                size.width as f32,
                size.height as f32,
            )
        }
        None => Rect::new(0.0, 0.0, FALLBACK_SCREEN.0, FALLBACK_SCREEN.1),
    }
}
