//! The hidden window behind the tray icon: its menu, the hotkey and what they change.

use std::cell::RefCell;
use std::path::PathBuf;

use windows::Win32::Foundation::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::{
    CreateMutexW, OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject,
};
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::{NIN_SELECT, NINF_KEY};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCWSTR, Result, w};

use crate::keyboard;
use crate::rules::Rules;
use crate::startup::{self, Startup};
use crate::tray::Tray;

const CLASS: PCWSTR = w!("VietnameseFix");
const HOTKEY: &str = "Ctrl+Alt+Shift+V";

const WM_TRAY: u32 = WM_APP + 1;
/// Another app came to the front.
const WM_FRONT: u32 = WM_APP + 2;
/// The program was started a second time.
const WM_AGAIN: u32 = WM_APP + 3;

const TOGGLE: usize = 1;
const PAUSE: usize = 2;
const STARTUP: usize = 3;
const QUIT: usize = 4;
/// Followed by one number for each listed app.
const APPS: usize = 100;

struct App {
    rules: Rules,
    tray: Tray,
    paused: bool,
    hotkey: bool,
    /// What Explorer broadcasts when it has started again.
    taskbar_created: u32,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

/// Never held while Windows may call back into this window.
fn with<T>(action: impl FnOnce(&mut App) -> T) -> Option<T> {
    APP.with_borrow_mut(|app| app.as_mut().map(action))
}

pub fn fatal(text: &str) {
    // SAFETY: both strings outlive the call.
    unsafe { MessageBoxW(None, &HSTRING::from(text), CLASS, MB_ICONERROR) };
}

/// Closes the running copy and waits for it to be gone.
pub fn quit_running() {
    // SAFETY: the handle is used only when it was opened, and closed once.
    unsafe {
        let Ok(window) = FindWindowW(CLASS, None) else {
            return;
        };
        let mut id = 0;
        GetWindowThreadProcessId(window, Some(&mut id));
        let process = OpenProcess(PROCESS_SYNCHRONIZE, false, id);
        let _ = PostMessageW(Some(window), WM_CLOSE, WPARAM(0), LPARAM(0));
        if let Ok(process) = process {
            WaitForSingleObject(process, 5000);
            let _ = CloseHandle(process);
        }
    }
}

pub fn run(path: PathBuf) -> Result<()> {
    // SAFETY: plain Win32 calls on this thread; the class name and procedure are static.
    unsafe {
        let _only = CreateMutexW(None, false, w!("Local\\VietnameseFix"))?;
        if GetLastError() == ERROR_ALREADY_EXISTS {
            if let Ok(window) = FindWindowW(CLASS, None) {
                let _ = PostMessageW(Some(window), WM_AGAIN, WPARAM(0), LPARAM(0));
            }
            return Ok(());
        }
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let instance = GetModuleHandleW(None)?.into();
        let class = WNDCLASSW {
            lpfnWndProc: Some(on_message),
            hInstance: instance,
            lpszClassName: CLASS,
            ..Default::default()
        };
        if RegisterClassW(&class) == 0 {
            return Err(windows::core::Error::from_thread());
        }
        let window = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            CLASS,
            CLASS,
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(instance),
            None,
        )?;
        let hotkey = RegisterHotKey(
            Some(window),
            1,
            MOD_CONTROL | MOD_ALT | MOD_SHIFT | MOD_NOREPEAT,
            VK_V.0.into(),
        )
        .is_ok();
        let (rules, broken) = Rules::load(path);
        let mut tray = Tray::new(window, WM_TRAY)?;
        tray.add();
        if broken {
            tray.notify(
                "Không đọc được danh sách ứng dụng",
                "Đang dùng danh sách mặc định. File cũ, nếu đổi tên được, là rules.json.bad.",
            );
        } else if !hotkey {
            tray.notify(
                "Phím tắt đang bị ứng dụng khác dùng",
                "Vẫn thêm và bỏ ứng dụng được từ biểu tượng này.",
            );
        }
        APP.set(Some(App {
            rules,
            tray,
            paused: false,
            hotkey,
            taskbar_created: RegisterWindowMessageW(w!("TaskbarCreated")),
        }));
        keyboard::watch(window, WM_FRONT)?;
        SetTimer(Some(window), 1, 250, None);
        refresh();

        let mut message = MSG::default();
        while GetMessageW(&mut message, None, 0, 0).as_bool() {
            DispatchMessageW(&message);
        }
        with(|app| app.tray.remove());
    }
    Ok(())
}

/// Applies the list to the app in front and shows the result on the icon.
fn refresh() {
    let Some(apps) = with(|app| (!app.paused).then(|| app.rules.apps.clone())) else {
        return;
    };
    let paused = apps.is_none();
    let on = keyboard::follow(apps.unwrap_or_default());
    let tip = match keyboard::recent() {
        _ if paused => "VietnameseFix: tạm dừng".to_owned(),
        Some(name) if on => format!("VietnameseFix: đang sửa cho {name}"),
        _ => "VietnameseFix: không can thiệp".to_owned(),
    };
    with(|app| app.tray.show(on, &tip));
}

fn toggle(name: &str) {
    with(|app| match app.rules.toggle(name) {
        Ok(true) => app.tray.notify(
            &format!("Đã thêm {name}"),
            "Chữ Việt trong ứng dụng này sẽ được sửa.",
        ),
        Ok(false) => app.tray.notify(
            &format!("Đã bỏ {name}"),
            "Ứng dụng này dùng lại bộ gõ Windows.",
        ),
        Err(error) => app
            .tray
            .notify("Không lưu được danh sách", &error.to_string()),
    });
    refresh();
}

fn command(window: HWND, id: usize) {
    match id {
        TOGGLE => {
            if let Some(name) = keyboard::recent() {
                toggle(&name);
            }
        }
        PAUSE => {
            with(|app| app.paused = !app.paused);
            refresh();
        }
        STARTUP => {
            let state = startup::state();
            if !startup::set(state == Startup::Off) {
                with(|app| {
                    app.tray
                        .notify("Không đổi được", "Windows không cho ghi mục khởi động.");
                });
            }
        }
        // SAFETY: our own window.
        QUIT => unsafe {
            let _ = DestroyWindow(window);
        },
        _ => {
            let name = with(|app| app.rules.apps.get(id.wrapping_sub(APPS)).cloned()).flatten();
            if let Some(name) = name {
                toggle(&name);
            }
        }
    }
}

/// Everything the menu shows is read first: Windows calls back while it is open.
fn open_menu(window: HWND) {
    let recent = keyboard::recent();
    let Some((apps, listed, paused, hotkey)) = with(|app| {
        let listed = recent.as_ref().is_some_and(|name| app.rules.contains(name));
        (app.rules.apps.clone(), listed, app.paused, app.hotkey)
    }) else {
        return;
    };
    let add = |menu: HMENU, id: usize, text: &str, flags: MENU_ITEM_FLAGS| {
        // An ampersand would underline the next letter.
        let text = HSTRING::from(text.replace('&', "&&"));
        // SAFETY: Windows copies the text.
        let _ = unsafe { AppendMenuW(menu, MF_STRING | flags, id, &text) };
    };
    let checked = |on: bool| if on { MF_CHECKED } else { MF_UNCHECKED };
    // SAFETY: the submenu is destroyed with the menu that owns it.
    unsafe {
        let (Ok(menu), Ok(list)) = (CreatePopupMenu(), CreatePopupMenu()) else {
            return;
        };
        if let Some(name) = recent {
            let key = if hotkey {
                format!("\t{HOTKEY}")
            } else {
                String::new()
            };
            add(
                menu,
                TOGGLE,
                &format!("Sửa cho {name}{key}"),
                checked(listed),
            );
        }
        for (index, name) in apps.iter().enumerate() {
            add(list, APPS + index, &format!("Bỏ {name}"), MF_ENABLED);
        }
        if apps.is_empty() {
            add(list, 0, "Chưa có ứng dụng nào", MF_GRAYED);
        }
        add(menu, list.0 as usize, "Danh sách ứng dụng", MF_POPUP);
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
        add(menu, PAUSE, "Tạm dừng", checked(paused));
        let state = startup::state();
        let text = match state {
            Startup::Blocked => "Khởi động cùng Windows (đang bị tắt trong Task Manager)",
            _ => "Khởi động cùng Windows",
        };
        add(menu, STARTUP, text, checked(state == Startup::On));
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
        add(menu, QUIT, "Thoát", MF_ENABLED);

        let mut at = POINT::default();
        let _ = GetCursorPos(&mut at);
        // Without this the menu stays open when the user clicks elsewhere.
        let _ = SetForegroundWindow(window);
        let _ = TrackPopupMenu(menu, TPM_RIGHTBUTTON, at.x, at.y, None, window, None);
        let _ = DestroyMenu(menu);
    }
}

unsafe extern "system" fn on_message(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_TRAY => {
            let event = lparam.0 as u32 & 0xFFFF;
            if event == WM_CONTEXTMENU || event == NIN_SELECT || event == NIN_SELECT | NINF_KEY {
                open_menu(window);
            }
        }
        WM_FRONT => refresh(),
        WM_TIMER => {
            if keyboard::moved() {
                refresh();
            }
        }
        WM_AGAIN => {
            with(|app| {
                app.tray
                    .notify("VietnameseFix đang chạy", "Mở danh sách từ biểu tượng này.");
            });
        }
        WM_HOTKEY => {
            if let Some(name) = keyboard::front() {
                toggle(&name);
            }
        }
        WM_COMMAND => command(window, wparam.0 & 0xFFFF),
        // SAFETY: ends the loop in `run`.
        WM_DESTROY => unsafe { PostQuitMessage(0) },
        _ => {
            // Creating the window sends messages before there is an app.
            let created = APP.with(|app| {
                app.try_borrow()
                    .is_ok_and(|app| app.as_ref().is_some_and(|a| a.taskbar_created == message))
            });
            if created {
                with(|app| app.tray.add());
                refresh();
            }
            // SAFETY: passes on what it was given.
            return unsafe { DefWindowProcW(window, message, wparam, lparam) };
        }
    }
    LRESULT(0)
}
