use desktop_cat::{config::SPRITE_SIZE, sim::Rect};
use winit::raw_window_handle::{
    HasDisplayHandle, HasWindowHandle, RawDisplayHandle, RawWindowHandle,
};
use winit::window::Window;
use x11rb::connection::Connection;
use x11rb::protocol::{randr, randr::ConnectionExt as _, xproto, xproto::ConnectionExt as _};
use x11rb::rust_connection::RustConnection;

pub struct Monitor(Option<X11Monitor>);

struct X11Monitor {
    connection: RustConnection,
    root: xproto::Window,
    window_id: xproto::Window,
}

impl Monitor {
    pub fn new(window: &Window) -> Self {
        Self(X11Monitor::new(window))
    }

    pub fn area(&self, window: &Window) -> Option<Rect> {
        match &self.0 {
            Some(monitor) => monitor.area(),
            None => super::winit_screen_area(window),
        }
    }
}

impl X11Monitor {
    fn new(window: &Window) -> Option<Self> {
        let display = window.display_handle().ok()?;
        let handle = window.window_handle().ok()?;
        let (RawDisplayHandle::Xlib(display), RawWindowHandle::Xlib(handle)) =
            (display.as_raw(), handle.as_raw())
        else {
            return None;
        };
        let (connection, _) = x11rb::connect(None).ok()?;
        let root = connection.setup().roots.get(display.screen as usize)?.root;
        let version = connection.randr_query_version(1, 5).ok()?.reply().ok()?;
        if (version.major_version, version.minor_version) < (1, 5) {
            return None;
        }
        let window_id = u32::try_from(handle.window).ok()?;
        Some(Self {
            connection,
            root,
            window_id,
        })
    }

    fn area(&self) -> Option<Rect> {
        // Winit caches X11 monitor geometry, including after some RandR mode
        // changes. Query the server directly and use the window's real position.
        let monitors = self.connection.randr_get_monitors(self.root, true).ok()?;
        let position = self
            .connection
            .translate_coordinates(self.window_id, self.root, 0, 0)
            .ok()?;
        let monitors = monitors.reply().ok()?.monitors;
        let position = position.reply().ok()?;
        let overlap = |monitor: &randr::MonitorInfo| {
            let left = i32::from(monitor.x);
            let top = i32::from(monitor.y);
            let x = i32::from(position.dst_x);
            let y = i32::from(position.dst_y);
            let side = SPRITE_SIZE as i32;
            let width = (x + side).min(left + i32::from(monitor.width)) - x.max(left);
            let height = (y + side).min(top + i32::from(monitor.height)) - y.max(top);
            width.max(0) * height.max(0)
        };
        let monitor = monitors.iter().max_by_key(|m| (overlap(m), m.primary))?;
        Some(Rect::new(
            f32::from(monitor.x),
            f32::from(monitor.y),
            f32::from(monitor.width),
            f32::from(monitor.height),
        ))
    }
}
