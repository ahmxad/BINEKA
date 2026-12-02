use std::mem::size_of;
use std::ptr::{null, null_mut, NonNull};
use std::rc::Rc;
use std::{io, slice};

use desktop_cat::{assets::Frame, config::SPRITE_SIZE, render, sim::Rect};
use windows_sys::Win32::Foundation::{HWND, POINT, SIZE};
use windows_sys::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetMonitorInfoW,
    MonitorFromWindow, SelectObject, AC_SRC_ALPHA, AC_SRC_OVER, BITMAPINFO, BITMAPINFOHEADER,
    BI_RGB, BLENDFUNCTION, DIB_RGB_COLORS, HBITMAP, HDC, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetWindowLongW, SetWindowLongW, UpdateLayeredWindow, GWL_EXSTYLE, ULW_ALPHA, WS_EX_LAYERED,
};
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::Window;

fn hwnd(window: &Window) -> HWND {
    let handle = window
        .window_handle()
        .expect("failed to get the window handle");
    let RawWindowHandle::Win32(handle) = handle.as_raw() else {
        unreachable!("expected a Win32 window");
    };
    handle.hwnd.get() as HWND
}

/// Read the complete monitor rectangle in one call. A monitor can disappear
/// between lookup and query; keep the last bounds if that happens.
pub fn screen_area(window: &Window) -> Option<Rect> {
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: The window is alive, and info is writable with the expected size.
    unsafe {
        let monitor = MonitorFromWindow(hwnd(window), MONITOR_DEFAULTTONEAREST);
        if monitor.is_null() || GetMonitorInfoW(monitor, &mut info) == 0 {
            return None;
        }
    }

    let rect = info.rcMonitor;
    Some(Rect::new(
        rect.left as f32,
        rect.top as f32,
        (rect.right - rect.left) as f32,
        (rect.bottom - rect.top) as f32,
    ))
}

const SIDE: i32 = SPRITE_SIZE as i32;
const PIXEL_COUNT: usize = SPRITE_SIZE as usize * SPRITE_SIZE as usize;

pub struct Presenter {
    window: Rc<Window>,
    dc: HDC,
    bitmap: HBITMAP,
    pixels: NonNull<u32>,
}

impl Presenter {
    pub fn new(window: &Rc<Window>) -> Self {
        // Negative height lays out rows top to bottom. A 32-bit DIB stores
        // BGRA bytes, matching the renderer's little-endian 0xAARRGGBB pixels.
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: SIDE,
                biHeight: -SIDE,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..Default::default()
            },
            ..Default::default()
        };

        // SAFETY: The DIB descriptor and output pointer match the Win32 ABI.
        // The DC and DIB are private to this presenter on the event-loop thread.
        unsafe {
            let dc = CreateCompatibleDC(null_mut());
            assert!(!dc.is_null(), "failed to create the frame DC");
            let mut bits = null_mut();
            let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            let Some(pixels) = NonNull::new(bits.cast::<u32>()).filter(|_| !bitmap.is_null())
            else {
                DeleteDC(dc);
                if !bitmap.is_null() {
                    DeleteObject(bitmap);
                }
                panic!("failed to create the frame bitmap");
            };
            if SelectObject(dc, bitmap).is_null() {
                DeleteDC(dc);
                DeleteObject(bitmap);
                panic!("failed to select the frame bitmap");
            }
            pixels.as_ptr().write_bytes(0, PIXEL_COUNT);
            Self {
                window: window.clone(),
                dc,
                bitmap,
                pixels,
            }
        }
    }

    pub fn present(&mut self, frame: &Frame, flip: bool) {
        let hwnd = hwnd(&self.window);
        let size = SIZE { cx: SIDE, cy: SIDE };
        let origin = POINT { x: 0, y: 0 };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: u8::MAX,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };

        // SAFETY: The bitmap owns PIXEL_COUNT initialized pixels, exclusively
        // accessed here. UpdateLayeredWindow consumes the selected bitmap while
        // the DC and the window are live and does not retain the pixel pointer.
        unsafe {
            let pixels = slice::from_raw_parts_mut(self.pixels.as_ptr(), PIXEL_COUNT);
            render::draw_frame(pixels, SPRITE_SIZE as usize, frame, flip);

            // Winit may rewrite the extended style on a window state change.
            let style = GetWindowLongW(hwnd, GWL_EXSTYLE);
            if style & WS_EX_LAYERED as i32 == 0 {
                SetWindowLongW(hwnd, GWL_EXSTYLE, style | WS_EX_LAYERED as i32);
            }
            // A null destination point keeps the position set by the tick.
            let result = UpdateLayeredWindow(
                hwnd,
                null_mut(),
                null(),
                &size,
                self.dc,
                &origin,
                0,
                &blend,
                ULW_ALPHA,
            );
            assert_ne!(
                result,
                0,
                "failed to present the frame: {}",
                io::Error::last_os_error()
            );
        }
    }
}

impl Drop for Presenter {
    fn drop(&mut self) {
        // SAFETY: Both handles are owned here. Deleting the DC deselects the
        // bitmap before it is deleted.
        unsafe {
            DeleteDC(self.dc);
            DeleteObject(self.bitmap);
        }
    }
}
