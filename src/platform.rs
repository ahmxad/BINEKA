//! Operating-system specific window handling.
//!
//! Anything that differs between Linux, Windows and macOS belongs here.

use desktop_cat::config::{FALLBACK_SCREEN, SPRITE_SIZE};
use desktop_cat::sim::Rect;
use winit::dpi::PhysicalSize;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Window, WindowAttributes, WindowLevel};

#[cfg(not(target_os = "windows"))]
mod buffered;
#[cfg(not(target_os = "windows"))]
pub use buffered::Presenter;

#[cfg(target_os = "windows")]
#[allow(unsafe_code)]
mod layered;
#[cfg(target_os = "windows")]
pub use layered::Presenter;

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

/// Creates the small, transparent, borderless, always-on-top cat window.
pub fn create_window(event_loop: &ActiveEventLoop) -> Window {
    let attributes = WindowAttributes::default()
        .with_title("desktop-cat")
        .with_inner_size(PhysicalSize::new(SPRITE_SIZE, SPRITE_SIZE))
        .with_resizable(false)
        .with_decorations(false)
        .with_transparent(!cfg!(target_os = "windows"))
        .with_window_level(WindowLevel::AlwaysOnTop);

    event_loop
        .create_window(attributes)
        .expect("failed to create the window")
}

#[cfg(target_os = "linux")]
mod x11;
#[cfg(target_os = "linux")]
pub use x11::Monitor;

// These platforms can query current bounds directly without a connection.
#[cfg(not(target_os = "linux"))]
pub struct Monitor;

#[cfg(not(target_os = "linux"))]
impl Monitor {
    pub fn new(_window: &Window) -> Self {
        Self
    }

    pub fn area(&self, window: &Window) -> Option<Rect> {
        #[cfg(target_os = "windows")]
        {
            layered::screen_area(window)
        }

        #[cfg(not(target_os = "windows"))]
        {
            winit_screen_area(window)
        }
    }
}

#[cfg(not(target_os = "windows"))]
fn winit_screen_area(window: &Window) -> Option<Rect> {
    window
        .current_monitor()
        .or_else(|| window.primary_monitor())
        .map(|monitor| {
            let position = monitor.position();
            let size = monitor.size();
            Rect::new(
                position.x as f32,
                position.y as f32,
                size.width as f32,
                size.height as f32,
            )
        })
}

pub fn fallback_area() -> Rect {
    Rect::new(0.0, 0.0, FALLBACK_SCREEN.0, FALLBACK_SCREEN.1)
}
