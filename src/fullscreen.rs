//! Full screen on Windows, in one step. winit takes the title bar off first and
//! resizes the window afterwards; in between Windows paints the frame unthemed (the
//! old Windows 7 look) and the new area black until the app draws a frame at the new
//! size. Here the style and size change together with painting held off.
//!
//! The window is also made one pixel taller than the monitor: graphics drivers treat
//! an OpenGL window that exactly covers it as exclusive full screen, and blank the
//! whole screen for a frame each time they switch in or out of that mode.

/// The main window, from `main`.
#[cfg_attr(not(windows), allow(unused_variables))]
pub fn set_hwnd(hwnd: *mut std::ffi::c_void) {
    #[cfg(windows)]
    imp::init(hwnd as usize);
}

/// The main X11 window ID on Linux (X11 / XWayland), from `main`. Native Wayland leaves
/// this unset so callers degrade cleanly without assuming global coordinates.
#[cfg(target_os = "linux")]
pub fn set_x11_window(xid: u32) {
    imp::init(xid);
}

/// Whether this platform/session lets the app move the window to exact screen coordinates
/// synchronously (Windows, and Linux under X11/XWayland; not native Wayland).
pub fn can_move_window() -> bool {
    #[cfg(windows)]
    {
        true
    }
    #[cfg(target_os = "linux")]
    {
        imp::has_window()
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        false
    }
}

/// Enter or leave full screen. False when this platform (or a missing window handle)
/// leaves it to winit.
pub fn set(on: bool) -> bool {
    #[cfg(windows)]
    return imp::set(on);
    #[cfg(not(windows))]
    {
        let _ = on;
        false
    }
}

/// The work area (the monitor less the taskbar) of the monitor the window is on, in
/// physical pixels. None where the app can't ask (Wayland, macOS, no window handle yet).
pub fn work_area() -> Option<egui::Rect> {
    #[cfg(any(windows, target_os = "linux"))]
    {
        imp::work_area()
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        None
    }
}

/// The refresh rate (Hz) of the monitor the window is on. None where the app can't ask.
pub fn refresh_rate() -> Option<f64> {
    #[cfg(windows)]
    return imp::refresh_rate();
    #[cfg(not(windows))]
    None
}

/// Clip the window to a rounded rectangle (left, top, right and bottom edges and corner
/// diameter, in pixels from the window's corner), or back to all of it. Outside the
/// shape Windows neither draws its frame nor gives the window the mouse; the frame's own
/// border, shadow and rounding are switched off for as long as there is a shape. Nothing
/// where windows have no such frame. False when it couldn't be applied yet (no window handle).
pub fn set_window_shape(shape: Option<(i32, i32, i32, i32, i32)>) -> bool {
    #[cfg(any(windows, target_os = "linux"))]
    {
        imp::set_window_shape(shape)
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        let _ = shape;
        true
    }
}

/// Hide the window from the screen without hiding it from Windows (no taskbar blink, no
/// lost focus), or show it again. Nothing where windows can't be cloaked.
pub fn set_cloaked(on: bool) {
    #[cfg(windows)]
    imp::set_cloaked(on);
    #[cfg(not(windows))]
    let _ = on;
}

/// Whether the window still has the shape it was given. True where windows have none.
pub fn window_shaped() -> bool {
    #[cfg(windows)]
    return imp::window_shaped();
    #[cfg(not(windows))]
    true
}

/// Move the window's corner to `x`, `y` (pixels) now, not after the frame the way eframe
/// does: with its shape set in the same frame, what's drawn moves with it.
pub fn move_window(x: i32, y: i32) {
    #[cfg(any(windows, target_os = "linux"))]
    imp::move_window(x, y);
    #[cfg(not(any(windows, target_os = "linux")))]
    let _ = (x, y);
}

/// How the window starts the system's move (winit's, which also lets go of the button
/// afterwards), from `main`.
pub fn set_drag(start: impl Fn() -> bool + Send + Sync + 'static) {
    #[cfg(windows)]
    imp::set_drag(Box::new(start));
    #[cfg(not(windows))]
    let _ = start;
}

/// Hand the window to the system to move, pressed at `from` (pixels from the window's
/// drawing area's corner). The move is only recognized once the pointer has gone some way,
/// a long way on a quick flick, and the system's move keeps whatever gap there is then: the
/// window first catches up. False where the app can't (it's then up to eframe).
pub fn start_drag(from: (i32, i32)) -> bool {
    #[cfg(windows)]
    return imp::start_drag(from);
    #[cfg(not(windows))]
    {
        let _ = from;
        false
    }
}

/// Whether some of `rect` (physical pixels) is on a connected monitor. True where the
/// app can't ask.
pub fn on_a_monitor(rect: egui::Rect) -> bool {
    #[cfg(windows)]
    return imp::on_a_monitor(rect);
    #[cfg(not(windows))]
    {
        let _ = rect;
        true
    }
}

#[cfg(windows)]
mod imp {
    use std::sync::{Mutex, OnceLock};

    use windows::Win32::Foundation::{HWND, LPARAM, RECT, WPARAM};
    use windows::Win32::Graphics::Gdi::{
        DEVMODEW, ENUM_CURRENT_SETTINGS, EnumDisplaySettingsW, GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTONULL, MONITORINFO, MONITORINFOEXW, MonitorFromRect,
        MonitorFromWindow, RDW_ALLCHILDREN, RDW_ERASE, RDW_FRAME, RDW_INVALIDATE, RedrawWindow,
    };
    use windows::core::PCWSTR;
    use windows::Win32::UI::WindowsAndMessaging::{
        GWL_EXSTYLE, GWL_STYLE, GetWindowLongW, GetWindowPlacement, IsZoomed, SW_RESTORE, ShowWindow, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOCOPYBITS, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER,
        SendMessageW, SetWindowLongW, SetWindowPlacement, SetWindowPos, WINDOWPLACEMENT, WM_SETREDRAW, WS_CAPTION, WS_EX_CLIENTEDGE,
        WS_EX_DLGMODALFRAME, WS_EX_STATICEDGE, WS_EX_WINDOWEDGE, WS_MAXIMIZE, WS_THICKFRAME,
    };

    static WINDOW: OnceLock<usize> = OnceLock::new();

    /// The window's style and placement from before full screen.
    struct Saved {
        style: i32,
        ex_style: i32,
        placement: WINDOWPLACEMENT,
    }

    // SAFETY: plain data; only touched on the UI thread, under the mutex.
    unsafe impl Send for Saved {}

    static SAVED: Mutex<Option<Saved>> = Mutex::new(None);

    /// The window keeps winit's class without a background brush. With one, Windows
    /// erased the whole window to it at every repaint, over the OpenGL frame the app had
    /// just shown and until the next: it flashed while resized (#100). Vulkan's frames
    /// don't go through that window surface, so they never did.
    pub fn init(hwnd: usize) {
        let _ = WINDOW.set(hwnd);
    }

    pub fn work_area() -> Option<egui::Rect> {
        let &h = WINDOW.get()?;
        let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        // SAFETY: the app's own window; `info` is ours and sized.
        unsafe { GetMonitorInfoW(MonitorFromWindow(HWND(h as *mut _), MONITOR_DEFAULTTONEAREST), &mut info) }.as_bool().then(|| {
            let r = info.rcWork;
            egui::Rect::from_min_max(egui::pos2(r.left as f32, r.top as f32), egui::pos2(r.right as f32, r.bottom as f32))
        })
    }

    pub fn set_window_shape(shape: Option<(i32, i32, i32, i32, i32)>) -> bool {
        use windows::Win32::Graphics::Dwm::{
            DWM_WINDOW_CORNER_PREFERENCE, DWMNCRENDERINGPOLICY, DWMNCRP_DISABLED, DWMNCRP_USEWINDOWSTYLE, DWMWA_BORDER_COLOR, DWMWA_COLOR_DEFAULT, DWMWA_COLOR_NONE, DWMWA_NCRENDERING_POLICY,
            DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DEFAULT, DWMWCP_DONOTROUND, DwmSetWindowAttribute,
        };
        use windows::Win32::Graphics::Gdi::{CreateRoundRectRgn, SetWindowRgn};
        let Some(&h) = WINDOW.get() else { return false };
        let hwnd = HWND(h as *mut _);
        let (policy, border, corners): (DWMNCRENDERINGPOLICY, u32, DWM_WINDOW_CORNER_PREFERENCE) = match shape {
            Some(_) => (DWMNCRP_DISABLED, DWMWA_COLOR_NONE, DWMWCP_DONOTROUND),
            None => (DWMNCRP_USEWINDOWSTYLE, DWMWA_COLOR_DEFAULT, DWMWCP_DEFAULT),
        };
        // SAFETY: the app's own window; once set, the system owns the region. The border color
        // and corners are Windows 11's: older Windows says no, which is fine.
        unsafe {
            let region = shape.map(|(left, top, right, bottom, d)| CreateRoundRectRgn(left, top, right + 1, bottom + 1, d, d));
            SetWindowRgn(hwnd, region, true);
            let _ = DwmSetWindowAttribute(hwnd, DWMWA_NCRENDERING_POLICY, &policy as *const _ as *const _, size_of_val(&policy) as u32);
            let _ = DwmSetWindowAttribute(hwnd, DWMWA_BORDER_COLOR, &border as *const _ as *const _, size_of_val(&border) as u32);
            let _ = DwmSetWindowAttribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, &corners as *const _ as *const _, size_of_val(&corners) as u32);
        }
        true
    }

    pub fn set_cloaked(on: bool) {
        use windows::Win32::Graphics::Dwm::{DWMWA_CLOAK, DwmSetWindowAttribute};
        let Some(&h) = WINDOW.get() else { return };
        let v = i32::from(on);
        // SAFETY: the app's own window; `v` is ours.
        unsafe {
            let _ = DwmSetWindowAttribute(HWND(h as *mut _), DWMWA_CLOAK, &v as *const _ as *const _, size_of_val(&v) as u32);
        }
    }

    pub fn window_shaped() -> bool {
        use windows::Win32::Graphics::Gdi::GetWindowRgnBox;
        let Some(&h) = WINDOW.get() else { return true };
        let mut r = RECT::default();
        // SAFETY: the app's own window; `r` is ours. Zero is an error: no region.
        unsafe { GetWindowRgnBox(HWND(h as *mut _), &mut r) }.0 != 0
    }

    pub fn move_window(x: i32, y: i32) {
        let Some(&h) = WINDOW.get() else { return };
        // SAFETY: the app's own window.
        unsafe {
            let _ = SetWindowPos(HWND(h as *mut _), None, x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
        }
    }

    static DRAG: OnceLock<Box<dyn Fn() -> bool + Send + Sync>> = OnceLock::new();

    pub fn set_drag(start: Box<dyn Fn() -> bool + Send + Sync>) {
        let _ = DRAG.set(start);
    }

    pub fn start_drag((x, y): (i32, i32)) -> bool {
        use windows::Win32::Foundation::POINT;
        use windows::Win32::Graphics::Gdi::ClientToScreen;
        use windows::Win32::UI::WindowsAndMessaging::{GetCursorPos, GetWindowRect};
        let (Some(&h), Some(start)) = (WINDOW.get(), DRAG.get()) else { return false };
        let hwnd = HWND(h as *mut _);
        let (mut pressed, mut cursor, mut r) = (POINT { x, y }, POINT::default(), RECT::default());
        // SAFETY: the app's own window, on its UI thread; every struct passed is ours.
        unsafe {
            if !ClientToScreen(hwnd, &mut pressed).as_bool() || GetCursorPos(&mut cursor).is_err() || GetWindowRect(hwnd, &mut r).is_err() {
                return false;
            }
            // winit only posts the system's move, so this still comes first. Maximized, the
            // system puts the window back to its size under the pointer itself.
            if !start() {
                return false;
            }
            if !IsZoomed(hwnd).as_bool() {
                let _ = SetWindowPos(hwnd, None, r.left + cursor.x - pressed.x, r.top + cursor.y - pressed.y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
            }
        }
        true
    }

    pub fn refresh_rate() -> Option<f64> {
        let &h = WINDOW.get()?;
        let mut info = MONITORINFOEXW { monitorInfo: MONITORINFO { cbSize: size_of::<MONITORINFOEXW>() as u32, ..Default::default() }, ..Default::default() };
        let mut mode = DEVMODEW { dmSize: size_of::<DEVMODEW>() as u16, ..Default::default() };
        // SAFETY: the app's own window; `info` and `mode` are ours and sized, and
        // `szDevice` is a NUL-terminated name.
        unsafe {
            GetMonitorInfoW(MonitorFromWindow(HWND(h as *mut _), MONITOR_DEFAULTTONEAREST), (&raw mut info).cast()).ok().ok()?;
            EnumDisplaySettingsW(PCWSTR(info.szDevice.as_ptr()), ENUM_CURRENT_SETTINGS, &mut mode).ok().ok()?;
        }
        // 0 and 1 mean the hardware's default rate, which says nothing.
        (mode.dmDisplayFrequency > 1).then_some(mode.dmDisplayFrequency as f64)
    }

    pub fn on_a_monitor(rect: egui::Rect) -> bool {
        let r = RECT { left: rect.left() as i32, top: rect.top() as i32, right: rect.right() as i32, bottom: rect.bottom() as i32 };
        // SAFETY: plain query.
        !unsafe { MonitorFromRect(&r, MONITOR_DEFAULTTONULL) }.is_invalid()
    }

    pub fn set(on: bool) -> bool {
        let Some(&h) = WINDOW.get() else { return false };
        let hwnd = HWND(h as *mut _);
        let mut saved = SAVED.lock().unwrap();
        if on == saved.is_some() {
            return true;
        }
        // SAFETY: the app's own window, on its UI thread; every struct passed is ours.
        unsafe {
            SendMessageW(hwnd, WM_SETREDRAW, Some(WPARAM(0)), None);
            if on {
                let style = GetWindowLongW(hwnd, GWL_STYLE);
                let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE);
                let mut placement = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
                let _ = GetWindowPlacement(hwnd, &mut placement);
                let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
                let _ = GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut info);
                let r = info.rcMonitor;
                // winit keeps a maximized window without the system frame (the app's own
                // title bar) to the work area, which would leave the taskbar's strip out:
                // restore it first. The saved placement maximizes it again on the way out.
                if IsZoomed(hwnd).as_bool() {
                    let _ = ShowWindow(hwnd, SW_RESTORE);
                }
                SetWindowLongW(hwnd, GWL_STYLE, style & !((WS_CAPTION | WS_THICKFRAME | WS_MAXIMIZE).0 as i32));
                let edges = WS_EX_DLGMODALFRAME | WS_EX_WINDOWEDGE | WS_EX_CLIENTEDGE | WS_EX_STATICEDGE;
                SetWindowLongW(hwnd, GWL_EXSTYLE, ex_style & !(edges.0 as i32));
                // No copying the old picture to its old spot: the app draws a frame at
                // the new size.
                let flags = SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED | SWP_NOCOPYBITS;
                let _ = SetWindowPos(hwnd, None, r.left, r.top, r.right - r.left, r.bottom - r.top + 1, flags);
                *saved = Some(Saved { style, ex_style, placement });
            } else if let Some(s) = saved.take() {
                SetWindowLongW(hwnd, GWL_STYLE, s.style);
                SetWindowLongW(hwnd, GWL_EXSTYLE, s.ex_style);
                let _ = SetWindowPlacement(hwnd, &s.placement);
                let _ = SetWindowPos(hwnd, None, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED);
            }
            SendMessageW(hwnd, WM_SETREDRAW, Some(WPARAM(1)), Some(LPARAM(0)));
            let _ = RedrawWindow(Some(hwnd), None, None, RDW_ERASE | RDW_FRAME | RDW_INVALIDATE | RDW_ALLCHILDREN);
        }
        true
    }
}

#[cfg(target_os = "linux")]
mod imp {
    use std::sync::{Mutex, OnceLock};

    use x11rb::connection::Connection;
    use x11rb::protocol::shape::{self, ConnectionExt as ShapeExt, SK, SO};
    use x11rb::protocol::xproto::{AtomEnum, ClipOrdering, ConfigureWindowAux, ConnectionExt, Rectangle, Window};
    use x11rb::rust_connection::RustConnection;

    struct X11State {
        conn: RustConnection,
        root: Window,
        win: Window,
        has_shape: bool,
    }

    static X11: OnceLock<Option<Mutex<X11State>>> = OnceLock::new();

    pub fn init(xid: u32) {
        let _ = X11.get_or_init(|| {
            let (conn, screen_num) = RustConnection::connect(None).ok()?;
            let root = conn.setup().roots.get(screen_num)?.root;
            let has_shape = conn.shape_query_version().ok().and_then(|c| c.reply().ok()).is_some();
            if !has_shape {
                log::debug!("mini player: X11 SHAPE extension unavailable");
            }
            Some(Mutex::new(X11State { conn, root, win: xid, has_shape }))
        });
    }

    pub fn has_window() -> bool {
        X11.get().and_then(Option::as_ref).is_some()
    }

    /// Approximate a rounded rectangle as non-overlapping horizontal scanline strips in
    /// strictly ascending Y order (`ClipOrdering::YX_BANDED`) for X11 `XShape` input masking.
    pub(super) fn rounded_rect_strips(left: i32, top: i32, right: i32, bottom: i32, diameter: i32) -> Vec<Rectangle> {
        let w = (right - left).max(1);
        let h = (bottom - top).max(1);
        let r = (diameter / 2).clamp(0, (w / 2).min(h / 2));
        let clamp_i16 = |v: i32| v.clamp(i16::MIN as i32, i16::MAX as i32) as i16;
        let clamp_u16 = |v: i32| v.clamp(1, u16::MAX as i32) as u16;
        if r <= 1 {
            return vec![Rectangle { x: clamp_i16(left), y: clamp_i16(top), width: clamp_u16(w), height: clamp_u16(h) }];
        }
        let rf = r as f32;
        let mut rects = Vec::with_capacity((r as usize) * 2 + 1);
        // Top rounded cap
        for row in 0..r {
            let dy = rf - (row as f32 + 0.5);
            let dx = (rf - (rf * rf - dy * dy).max(0.0).sqrt()).floor() as i32;
            let sw = (w - 2 * dx).max(1);
            rects.push(Rectangle { x: clamp_i16(left + dx), y: clamp_i16(top + row), width: clamp_u16(sw), height: 1 });
        }
        // Solid middle band
        let mid_h = h - 2 * r;
        if mid_h > 0 {
            rects.push(Rectangle { x: clamp_i16(left), y: clamp_i16(top + r), width: clamp_u16(w), height: clamp_u16(mid_h) });
        }
        // Bottom rounded cap
        for row in 0..r {
            let dy = row as f32 + 0.5;
            let dx = (rf - (rf * rf - dy * dy).max(0.0).sqrt()).floor() as i32;
            let sw = (w - 2 * dx).max(1);
            rects.push(Rectangle { x: clamp_i16(left + dx), y: clamp_i16(bottom - r + row), width: clamp_u16(sw), height: 1 });
        }
        rects
    }

    pub fn set_window_shape(shape: Option<(i32, i32, i32, i32, i32)>) -> bool {
        let Some(state) = X11.get().and_then(Option::as_ref) else {
            // Native Wayland: no X11 window handle; transparent OpenGL surface handles visuals.
            return true;
        };
        let Ok(st) = state.lock() else { return true };
        if !st.has_shape {
            return true;
        }
        // Only mask the input region (`SK::INPUT`) so clicks outside the pill pass through to
        // windows behind it while keeping smooth OpenGL-antialiased rounded corners visually.
        match shape {
            Some((left, top, right, bottom, diameter)) => {
                let rects = rounded_rect_strips(left, top, right, bottom, diameter);
                let _ = shape::rectangles(&st.conn, SO::SET, SK::INPUT, ClipOrdering::YX_BANDED, st.win, 0, 0, &rects);
            }
            None => {
                let _ = shape::mask(&st.conn, SO::SET, SK::INPUT, st.win, 0, 0, x11rb::NONE);
            }
        }
        let _ = st.conn.flush();
        true
    }

    pub fn move_window(x: i32, y: i32) {
        let Some(state) = X11.get().and_then(Option::as_ref) else { return };
        let Ok(st) = state.lock() else { return };
        let _ = st.conn.configure_window(st.win, &ConfigureWindowAux::new().x(x).y(y));
        let _ = st.conn.flush();
    }

    pub fn work_area() -> Option<egui::Rect> {
        let state = X11.get().and_then(Option::as_ref)?;
        let st = state.lock().ok()?;
        let atom_work = st.conn.intern_atom(false, b"_NET_WORKAREA").ok()?.reply().ok()?.atom;
        let atom_desk = st.conn.intern_atom(false, b"_NET_CURRENT_DESKTOP").ok()?.reply().ok()?.atom;
        let desktop = st
            .conn
            .get_property(false, st.root, atom_desk, AtomEnum::CARDINAL, 0, 1)
            .ok()
            .and_then(|c| c.reply().ok())
            .and_then(|r| r.value32()?.next())
            .unwrap_or(0) as usize;
        let reply = st.conn.get_property(false, st.root, atom_work, AtomEnum::CARDINAL, 0, 64).ok()?.reply().ok()?;
        let vals: Vec<u32> = reply.value32()?.collect();
        let base = if (desktop + 1) * 4 <= vals.len() { desktop * 4 } else { 0 };
        if vals.len() < base + 4 || vals[base + 2] == 0 || vals[base + 3] == 0 {
            return None;
        }
        let (x, y, w, h) = (vals[base] as f32, vals[base + 1] as f32, vals[base + 2] as f32, vals[base + 3] as f32);
        Some(egui::Rect::from_min_size(egui::pos2(x, y), egui::vec2(w, h)))
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::imp::rounded_rect_strips;

    #[test]
    fn xshape_rounded_rect_strips_are_yx_banded_and_symmetric() {
        let rects = rounded_rect_strips(10, 2, 230, 60, 58);
        assert!(rects.len() > 3);
        // Strictly ascending, contiguous Y bands with no overlaps.
        for pair in rects.windows(2) {
            assert_eq!(pair[0].y + pair[0].height as i16, pair[1].y);
        }
        assert_eq!(rects.first().unwrap().y, 2);
        let last = rects.last().unwrap();
        assert_eq!(last.y + last.height as i16, 60);
        // Top and bottom caps mirror each other.
        assert_eq!(rects.first().unwrap().x, last.x);
        assert_eq!(rects.first().unwrap().width, last.width);
    }

    #[test]
    fn xshape_zero_radius_emits_single_rectangle() {
        let rects = rounded_rect_strips(0, 0, 300, 250, 0);
        assert_eq!(rects.len(), 1);
        assert_eq!((rects[0].x, rects[0].y, rects[0].width, rects[0].height), (0, 0, 300, 250));
    }
}
