use std::cell::{Cell, RefCell};
use std::collections::HashSet;

use vietnamese_fix::Word;
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::PWSTR;

/// Marks the keys sent from here, so they are not taken again.
const OWN: usize = 0x5646_4958;
const VIETNAMESE: usize = 0x2A;

/// Apps whose text boxes complete what is being typed. The completion is selected, so the first
/// Backspace would only remove that and leave the old letter behind.
const COMPLETING: &[&str] = &[
    "chrome.exe",
    "msedge.exe",
    "firefox.exe",
    "brave.exe",
    "opera.exe",
    "vivaldi.exe",
    "browser.exe",
    "excel.exe",
];

/// Typed over a completion to get rid of it, then erased. No word or address contains it, and
/// unlike a plain space it does not start a site search in the address bar.
const FILLER: u16 = 0x202F;

/// Parts of Windows that come to the front while the tray menu is being opened.
const SHELL: &[&str] = &[
    "explorer.exe",
    "ShellExperienceHost.exe",
    "ShellHost.exe",
    "StartMenuExperienceHost.exe",
    "SearchHost.exe",
];

#[derive(Default)]
struct State {
    word: Word,
    /// Keys whose press was taken; their release has to be taken too.
    held: HashSet<u16>,
    /// The last app in front that is neither Windows itself nor this program.
    recent: Option<String>,
    /// The app in front is one of `COMPLETING`.
    completing: bool,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::default();
    static HOOK: Cell<Option<HHOOK>> = const { Cell::new(None) };
    /// The window that `follow` last looked at.
    static SEEN: Cell<HWND> = const { Cell::new(HWND(std::ptr::null_mut())) };
    static LISTENER: Cell<(HWND, u32)> = const { Cell::new((HWND(std::ptr::null_mut()), 0)) };
}

/// Sends `message` to `window` whenever another app comes to the front.
pub fn watch(window: HWND, message: u32) -> windows::core::Result<()> {
    LISTENER.set((window, message));
    let watch = unsafe {
        SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            None,
            Some(on_foreground),
            0,
            0,
            WINEVENT_OUTOFCONTEXT,
        )
    };
    if watch.is_invalid() {
        return Err(windows::core::Error::from_thread());
    }
    Ok(())
}

unsafe extern "system" fn on_foreground(
    _: HWINEVENTHOOK,
    _: u32,
    _: HWND,
    _: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    let (window, message) = LISTENER.get();
    let _ = unsafe { PostMessageW(Some(window), message, WPARAM(0), LPARAM(0)) };
}

/// File name of the program in front.
pub fn front() -> Option<String> {
    process_name(unsafe { GetForegroundWindow() }).filter(|name| !own(name))
}

fn own(name: &str) -> bool {
    std::env::current_exe()
        .ok()
        .and_then(|path| Some(path.file_name()?.to_str()?.eq_ignore_ascii_case(name)))
        .unwrap_or(false)
}

pub fn recent() -> Option<String> {
    STATE.with_borrow(|state| state.recent.clone())
}

/// Whether another window is in front than the last time `follow` looked. Excel, for one, is
/// announced while it is still opening and not again when it really comes to the front.
pub fn moved() -> bool {
    SEEN.get() != unsafe { GetForegroundWindow() }
}

/// Listens to the keyboard only while one of `apps` is in front; tells whether it does.
pub fn follow(apps: Vec<String>) -> bool {
    SEEN.set(unsafe { GetForegroundWindow() });
    let name = front();
    let is = |list: &str| name.as_ref().is_some_and(|n| n.eq_ignore_ascii_case(list));
    let wanted = apps.iter().any(|app| is(app));
    STATE.with_borrow_mut(|state| {
        state.word.clear();
        state.held.clear();
        state.completing = COMPLETING.iter().any(|app| is(app));
        if name.is_some() && (wanted || !SHELL.iter().any(|shell| is(shell))) {
            state.recent = name.clone();
        }
    });
    match (wanted, HOOK.get()) {
        (true, None) => {
            HOOK.set(unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(on_key), None, 0) }.ok());
        }
        (false, Some(hook)) => {
            HOOK.set(None);
            let _ = unsafe { UnhookWindowsHookEx(hook) };
        }
        _ => {}
    }
    HOOK.get().is_some()
}
fn process_name(window: HWND) -> Option<String> {
    unsafe {
        let mut id = 0;
        GetWindowThreadProcessId(window, Some(&mut id));
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id).ok()?;
        let mut path = [0u16; 1024];
        let mut length = path.len() as u32;
        let read = QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            PWSTR(path.as_mut_ptr()),
            &mut length,
        );
        let _ = CloseHandle(process);
        read.ok()?;
        let path = String::from_utf16_lossy(&path[..length as usize]);
        path.rsplit('\\').next().map(str::to_owned)
    }
}

unsafe extern "system" fn on_key(code: i32, message: WPARAM, data: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let key = unsafe { *(data.0 as *const KBDLLHOOKSTRUCT) };
        let down = matches!(message.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
        if key.dwExtraInfo != OWN && take(key.vkCode as u16, down) {
            return LRESULT(1);
        }
    }
    unsafe { CallNextHookEx(None, code, message, data) }
}

/// Handles one real key; `true` keeps it from Windows and the app.
fn take(key: u16, down: bool) -> bool {
    if !down {
        return STATE.with_borrow_mut(|state| state.held.remove(&key));
    }
    let vk = VIRTUAL_KEY(key);
    if matches!(vk, VK_SHIFT | VK_LSHIFT | VK_RSHIFT | VK_CAPITAL) {
        return false;
    }
    let edit = STATE.with_borrow_mut(|state| {
        // A click may have moved the caret.
        let clicked = [VK_LBUTTON, VK_RBUTTON, VK_MBUTTON]
            .iter()
            .fold(false, |any, &button| {
                any | (unsafe { GetAsyncKeyState(button.0.into()) } != 0)
            });
        let command = [VK_CONTROL, VK_MENU, VK_LWIN, VK_RWIN]
            .iter()
            .any(|&key| pressed(key));
        if clicked || command || !vietnamese() {
            state.word.clear();
        }
        let letter = (0x41..=0x5A).contains(&key);
        let erase = vk == VK_BACK && !state.word.is_empty();
        if command || !vietnamese() || !(letter || erase) {
            state.word.clear();
            return None;
        }
        let before = state.word.text();
        if erase {
            state.word.pop();
        } else {
            let capital =
                pressed(VK_SHIFT) != (unsafe { GetKeyState(VK_CAPITAL.0.into()) } & 1 != 0);
            let letter = key as u8 as char;
            state.word.push(if capital {
                letter
            } else {
                letter.to_ascii_lowercase()
            });
        }
        state.held.insert(key);
        Some((before, state.word.text(), state.completing))
    });
    // Sending calls the hook again, so the state must not be borrowed here.
    let Some((before, after, completing)) = edit else {
        return false;
    };
    replace(&before, &after, completing);
    true
}

fn pressed(key: VIRTUAL_KEY) -> bool {
    unsafe { GetAsyncKeyState(key.0.into()) < 0 }
}

/// Whether the app in front has the Vietnamese keyboard selected.
fn vietnamese() -> bool {
    unsafe {
        let thread = GetWindowThreadProcessId(GetForegroundWindow(), None);
        GetKeyboardLayout(thread).0 as usize & 0x3FF == VIETNAMESE
    }
}

/// Turns `before` into `after` at the caret, in one go so no other key gets in between.
fn replace(before: &str, after: &str, completing: bool) {
    let same = before
        .chars()
        .zip(after.chars())
        .take_while(|(a, b)| a == b)
        .count();
    let mut inputs = Vec::new();
    let mut erase = before.chars().count() - same;
    if completing && erase > 0 {
        inputs.extend(unicode(FILLER));
        erase += 1;
    }
    for _ in 0..erase {
        inputs.push(input(VK_BACK, 0, KEYBD_EVENT_FLAGS(0)));
        inputs.push(input(VK_BACK, 0, KEYEVENTF_KEYUP));
    }
    for unit in after.chars().skip(same).collect::<String>().encode_utf16() {
        inputs.extend(unicode(unit));
    }
    unsafe { SendInput(&inputs, size_of::<INPUT>() as i32) };
}

/// Press and release of one character.
fn unicode(unit: u16) -> [INPUT; 2] {
    [
        input(VIRTUAL_KEY(0), unit, KEYEVENTF_UNICODE),
        input(VIRTUAL_KEY(0), unit, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP),
    ]
}

fn input(key: VIRTUAL_KEY, unit: u16, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: key,
                wScan: unit,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: OWN,
            },
        },
    }
}
