//! The icon in the notification area.

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::{CreateIcon, HICON};
use windows::core::Result;

const SIZE: usize = 32;

pub struct Tray {
    data: NOTIFYICONDATAW,
    on: HICON,
    off: HICON,
}

impl Tray {
    /// Clicks arrive at `window` as `message`.
    pub fn new(window: HWND, message: u32) -> Result<Self> {
        let (on, off) = (icon([64, 150, 40])?, icon([120, 112, 108])?);
        let mut data = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: window,
            uID: 1,
            uCallbackMessage: message,
            hIcon: off,
            ..Default::default()
        };
        data.Anonymous.uVersion = NOTIFYICON_VERSION_4;
        Ok(Self { data, on, off })
    }

    /// Also puts the icon back after Explorer restarted.
    pub fn add(&mut self) {
        self.data.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP | NIF_SHOWTIP;
        // SAFETY: `data` is fully initialised.
        unsafe {
            let _ = Shell_NotifyIconW(NIM_ADD, &self.data);
            let _ = Shell_NotifyIconW(NIM_SETVERSION, &self.data);
        }
    }

    /// Green while keys are being handled, grey otherwise.
    pub fn show(&mut self, on: bool, tip: &str) {
        self.data.hIcon = if on { self.on } else { self.off };
        put(&mut self.data.szTip, tip);
        self.data.uFlags = NIF_ICON | NIF_TIP | NIF_SHOWTIP;
        // SAFETY: as above.
        let _ = unsafe { Shell_NotifyIconW(NIM_MODIFY, &self.data) };
    }

    pub fn notify(&mut self, title: &str, text: &str) {
        put(&mut self.data.szInfoTitle, title);
        put(&mut self.data.szInfo, text);
        self.data.dwInfoFlags = NIIF_NOSOUND | NIIF_RESPECT_QUIET_TIME;
        self.data.uFlags = NIF_INFO;
        // SAFETY: as above.
        let _ = unsafe { Shell_NotifyIconW(NIM_MODIFY, &self.data) };
    }

    pub fn remove(&mut self) {
        // SAFETY: as above.
        let _ = unsafe { Shell_NotifyIconW(NIM_DELETE, &self.data) };
    }
}

/// Copies what fits and always ends with a zero.
fn put(target: &mut [u16], text: &str) {
    target.fill(0);
    let room = target.len() - 1;
    for (slot, unit) in target[..room].iter_mut().zip(text.encode_utf16()) {
        *slot = unit;
    }
}

/// A white upside-down V on a rounded square; `colour` is blue, green, red.
fn icon(colour: [u8; 3]) -> Result<HICON> {
    let mut pixels = [0u8; SIZE * SIZE * 4];
    for (i, pixel) in pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let (x, y) = ((i % SIZE) as f32 + 0.5, (i / SIZE) as f32 + 0.5);
        let half = SIZE as f32 / 2.0;
        let corner = |v: f32| ((v - half).abs() - (half - 8.0)).max(0.0);
        let inside = (8.0 - corner(x).hypot(corner(y))).clamp(0.0, 1.0);
        let stroke =
            distance(x, y, (8.5, 23.5), (16.0, 8.0)).min(distance(x, y, (23.5, 23.5), (16.0, 8.0)));
        let white = (3.0 - stroke).clamp(0.0, 1.0);
        for (channel, base) in pixel.iter_mut().zip(colour) {
            *channel = (f32::from(base) + (255.0 - f32::from(base)) * white) as u8;
        }
        pixel[3] = (inside * 255.0) as u8;
    }
    let mask = [0u8; SIZE * SIZE / 8];
    // SAFETY: both buffers have the size that the dimensions and depths imply.
    unsafe {
        CreateIcon(
            None,
            SIZE as i32,
            SIZE as i32,
            1,
            32,
            mask.as_ptr(),
            pixels.as_ptr(),
        )
    }
}

/// From a point to a line segment.
fn distance(x: f32, y: f32, from: (f32, f32), to: (f32, f32)) -> f32 {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let along = ((x - from.0) * dx + (y - from.1) * dy) / (dx * dx + dy * dy);
    let along = along.clamp(0.0, 1.0);
    (x - from.0 - along * dx).hypot(y - from.1 - along * dy)
}
