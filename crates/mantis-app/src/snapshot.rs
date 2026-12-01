//! Capture Mantis's own window to a PNG.
//!
//! A process may read back its own windows without the screen-recording
//! permission, so this works on a machine reached only over SSH. It exists so
//! the interface can be looked at and compared without someone at the screen:
//! `MANTIS_SNAPSHOT=out.png MANTIS_STATE=select=U2,tab=parts mantis`.

use anyhow::Result;
use gpui::Window;
use std::path::Path;

/// A pointer press or release.
#[derive(Copy, Clone)]
pub enum Press {
    LeftDown,
    LeftUp,
    RightDown,
    RightUp,
}

#[cfg(target_os = "macos")]
mod imp {
    use super::Press;
    use anyhow::{Context, Result, bail};
    use core_graphics::geometry::{CGPoint, CGRect, CGSize};
    use core_graphics::window::{
        create_image, kCGWindowImageBestResolution, kCGWindowImageBoundsIgnoreFraming,
        kCGWindowListOptionIncludingWindow,
    };
    use gpui::Window;
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use std::ffi::{CStr, c_char, c_void};
    use std::path::Path;

    #[link(name = "objc")]
    unsafe extern "C" {
        fn objc_msgSend();
        fn sel_registerName(name: *const c_char) -> *const c_void;
        fn objc_getClass(name: *const c_char) -> *mut c_void;
    }

    fn ns_view(window: &Window) -> Option<*mut c_void> {
        let handle = HasWindowHandle::window_handle(window).ok()?;
        let RawWindowHandle::AppKit(h) = handle.as_raw() else {
            return None;
        };
        Some(h.ns_view.as_ptr())
    }

    pub fn draw_soon(window: &Window) {
        let Some(view) = ns_view(window) else { return };
        unsafe {
            let layer_of: unsafe extern "C" fn(*mut c_void, *const c_void) -> *mut c_void =
                std::mem::transmute(objc_msgSend as unsafe extern "C" fn());
            let perform: unsafe extern "C" fn(
                *mut c_void,
                *const c_void,
                *const c_void,
                *mut c_void,
                f64,
            ) = std::mem::transmute(objc_msgSend as unsafe extern "C" fn());
            let layer = layer_of(view, sel(c"layer"));
            perform(
                view,
                sel(c"performSelector:withObject:afterDelay:"),
                sel(c"displayLayer:"),
                layer,
                0.0,
            );
        }
    }

    #[repr(C)]
    #[derive(Copy, Clone)]
    struct NsPoint {
        x: f64,
        y: f64,
    }

    #[link(name = "CoreGraphics", kind = "framework")]
    unsafe extern "C" {
        fn CGEventSetIntegerValueField(event: *mut c_void, field: u32, value: i64);
    }

    pub fn post_mouse(window: &Window, press: Press, x: f64, y: f64) {
        type Make = unsafe extern "C" fn(
            *mut c_void,
            *const c_void,
            usize,
            NsPoint,
            usize,
            f64,
            isize,
            *mut c_void,
            isize,
            isize,
            f32,
        ) -> *mut c_void;
        let Some(id) = window_id(window) else { return };
        let y = f64::from(f32::from(window.viewport_size().height)) - y;
        let (kind, right, pressure): (usize, bool, f32) = match press {
            Press::LeftDown => (1, false, 1.0),
            Press::LeftUp => (2, false, 0.0),
            Press::RightDown => (3, true, 1.0),
            Press::RightUp => (4, true, 0.0),
        };
        unsafe {
            let (event_class, app_class, info_class) = (
                objc_getClass(c"NSEvent".as_ptr()),
                objc_getClass(c"NSApplication".as_ptr()),
                objc_getClass(c"NSProcessInfo".as_ptr()),
            );
            if event_class.is_null() || app_class.is_null() || info_class.is_null() {
                return;
            }
            let make: Make = std::mem::transmute(objc_msgSend as unsafe extern "C" fn());
            let object: unsafe extern "C" fn(*mut c_void, *const c_void) -> *mut c_void =
                std::mem::transmute(objc_msgSend as unsafe extern "C" fn());
            let seconds: unsafe extern "C" fn(*mut c_void, *const c_void) -> f64 =
                std::mem::transmute(objc_msgSend as unsafe extern "C" fn());
            let wrap: unsafe extern "C" fn(*mut c_void, *const c_void, *mut c_void) -> *mut c_void =
                std::mem::transmute(objc_msgSend as unsafe extern "C" fn());
            let post: unsafe extern "C" fn(*mut c_void, *const c_void, *mut c_void, i8) =
                std::mem::transmute(objc_msgSend as unsafe extern "C" fn());
            let app = object(app_class, sel(c"sharedApplication"));
            let uptime = seconds(
                object(info_class, sel(c"processInfo")),
                sel(c"systemUptime"),
            );
            let selector = sel(c"mouseEventWithType:location:modifierFlags:timestamp:windowNumber:context:eventNumber:clickCount:pressure:");
            let mut event = make(
                event_class,
                selector,
                kind,
                NsPoint { x, y },
                0,
                uptime,
                id as isize,
                std::ptr::null_mut(),
                0,
                1,
                pressure,
            );
            if event.is_null() {
                return;
            }
            if right {
                const BUTTON_NUMBER: u32 = 3;
                let cg = object(event, sel(c"CGEvent"));
                if !cg.is_null() {
                    CGEventSetIntegerValueField(cg, BUTTON_NUMBER, 1);
                    let again = wrap(event_class, sel(c"eventWithCGEvent:"), cg);
                    if !again.is_null() {
                        event = again;
                    }
                }
            }
            post(app, sel(c"postEvent:atStart:"), event, 0);
        }
    }

    fn sel(name: &CStr) -> *const c_void {
        unsafe { sel_registerName(name.as_ptr()) }
    }

    pub fn window_id(window: &Window) -> Option<u32> {
        let view = ns_view(window)?;
        unsafe {
            let get_window: unsafe extern "C" fn(*mut c_void, *const c_void) -> *mut c_void =
                std::mem::transmute(objc_msgSend as unsafe extern "C" fn());
            let get_number: unsafe extern "C" fn(*mut c_void, *const c_void) -> isize =
                std::mem::transmute(objc_msgSend as unsafe extern "C" fn());
            let ns_window = get_window(view, sel(c"window"));
            if ns_window.is_null() {
                return None;
            }
            u32::try_from(get_number(ns_window, sel(c"windowNumber"))).ok()
        }
    }

    pub fn capture(window_id: u32, path: &Path) -> Result<()> {
        let null = CGRect::new(
            &CGPoint::new(f64::INFINITY, f64::INFINITY),
            &CGSize::new(0.0, 0.0),
        );
        let image = create_image(
            null,
            kCGWindowListOptionIncludingWindow,
            window_id,
            kCGWindowImageBoundsIgnoreFraming | kCGWindowImageBestResolution,
        )
        .context("the window server returned no image")?;
        let (w, h, stride) = (image.width(), image.height(), image.bytes_per_row());
        if image.bits_per_pixel() != 32 || w == 0 || h == 0 {
            bail!(
                "unexpected image format: {} bits, {w}x{h}",
                image.bits_per_pixel()
            );
        }
        let data = image.data();
        let bytes = data.bytes();
        let mut rgba = Vec::with_capacity(w * h * 4);
        for row in 0..h {
            for px in bytes[row * stride..row * stride + w * 4].as_chunks::<4>().0 {
                rgba.extend_from_slice(&[px[2], px[1], px[0], 255]);
            }
        }
        image::save_buffer(path, &rgba, w as u32, h as u32, image::ColorType::Rgba8)?;
        Ok(())
    }
}

#[cfg(target_os = "windows")]
mod imp {
    use super::Press;
    use anyhow::{Result, bail};
    use gpui::Window;
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use std::path::Path;
    use windows_sys::Win32::Foundation::{HWND, RECT};
    use windows_sys::Win32::Graphics::Gdi::{
        BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS,
        DeleteDC, DeleteObject, GetDC, InvalidateRect, ReleaseDC, SelectObject,
    };
    use windows_sys::Win32::Storage::Xps::PrintWindow;
    use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetClientRect, PostMessageW, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_RBUTTONDOWN, WM_RBUTTONUP,
    };

    fn hwnd_of(window: &Window) -> Option<HWND> {
        let handle = HasWindowHandle::window_handle(window).ok()?;
        let RawWindowHandle::Win32(h) = handle.as_raw() else {
            return None;
        };
        Some(h.hwnd.get() as HWND)
    }

    pub fn draw_soon(window: &Window) {
        if let Some(hwnd) = hwnd_of(window) {
            unsafe {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        }
    }

    pub fn post_mouse(window: &Window, press: Press, x: f64, y: f64) {
        let Some(hwnd) = hwnd_of(window) else { return };
        let scale = unsafe { GetDpiForWindow(hwnd) }.max(96) as f64 / 96.0;
        let px = (x * scale).round() as i32;
        let py = (y * scale).round() as i32;
        let lparam = ((py as isize) << 16) | ((px as isize) & 0xFFFF);
        let (msg, wparam) = match press {
            Press::LeftDown => (WM_LBUTTONDOWN, 1usize),
            Press::LeftUp => (WM_LBUTTONUP, 0usize),
            Press::RightDown => (WM_RBUTTONDOWN, 2usize),
            Press::RightUp => (WM_RBUTTONUP, 0usize),
        };
        unsafe {
            PostMessageW(hwnd, msg, wparam, lparam);
        }
    }

    pub fn window_id(window: &Window) -> Option<u32> {
        hwnd_of(window).map(|h| h as usize as u32)
    }

    pub fn capture(window_id: u32, path: &Path) -> Result<()> {
        let hwnd = window_id as usize as HWND;
        let mut rect = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        if unsafe { GetClientRect(hwnd, &mut rect) } == 0 {
            bail!("GetClientRect failed");
        }
        let w = (rect.right - rect.left).max(0) as usize;
        let h = (rect.bottom - rect.top).max(0) as usize;
        if w == 0 || h == 0 {
            bail!("window has zero size: {w}x{h}");
        }

        let hdc_screen = unsafe { GetDC(hwnd) };
        let hdc_mem = unsafe { CreateCompatibleDC(hdc_screen) };
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w as i32,
                biHeight: -(h as i32),
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                biSizeImage: 0,
                biXPelsPerMeter: 0,
                biYPelsPerMeter: 0,
                biClrUsed: 0,
                biClrImportant: 0,
            },
            bmiColors: [windows_sys::Win32::Graphics::Gdi::RGBQUAD {
                rgbBlue: 0,
                rgbGreen: 0,
                rgbRed: 0,
                rgbReserved: 0,
            }],
        };
        let mut bits: *mut std::ffi::c_void = std::ptr::null_mut();
        let hbm = unsafe {
            CreateDIBSection(
                hdc_mem,
                &bmi,
                DIB_RGB_COLORS,
                &mut bits,
                std::ptr::null_mut(),
                0,
            )
        };
        if hbm.is_null() || bits.is_null() {
            unsafe {
                DeleteDC(hdc_mem);
                ReleaseDC(hwnd, hdc_screen);
            }
            bail!("CreateDIBSection failed");
        }
        let old = unsafe { SelectObject(hdc_mem, hbm) };
        // PW_CLIENTONLY (1) | PW_RENDERFULLCONTENT (2) = 3
        let ok = unsafe { PrintWindow(hwnd, hdc_mem, 3) };
        let bgra = unsafe { std::slice::from_raw_parts(bits as *const u8, w * h * 4) };
        let mut rgba = Vec::with_capacity(w * h * 4);
        for px in bgra.as_chunks::<4>().0 {
            rgba.extend_from_slice(&[px[2], px[1], px[0], 255]);
        }
        unsafe {
            SelectObject(hdc_mem, old);
            DeleteObject(hbm);
            DeleteDC(hdc_mem);
            ReleaseDC(hwnd, hdc_screen);
        }
        if ok == 0 {
            bail!("PrintWindow failed");
        }
        image::save_buffer(path, &rgba, w as u32, h as u32, image::ColorType::Rgba8)?;
        Ok(())
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
mod imp {
    use super::Press;
    use anyhow::{Result, bail};
    use gpui::Window;
    use std::path::Path;

    pub fn draw_soon(_window: &Window) {}
    pub fn post_mouse(_window: &Window, _press: Press, _x: f64, _y: f64) {}
    pub fn window_id(_window: &Window) -> Option<u32> {
        None
    }
    pub fn capture(_window_id: u32, _path: &Path) -> Result<()> {
        bail!("window capture is not implemented on this platform")
    }
}

pub fn draw_soon(window: &Window) {
    imp::draw_soon(window);
}

pub fn post_mouse(window: &Window, press: Press, x: f64, y: f64) {
    imp::post_mouse(window, press, x, y);
}

pub fn window_id(window: &Window) -> Option<u32> {
    imp::window_id(window)
}

pub fn capture(window_id: u32, path: &Path) -> Result<()> {
    imp::capture(window_id, path)
}
