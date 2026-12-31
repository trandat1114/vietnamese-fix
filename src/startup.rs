//! Starting with Windows, through the user's `Run` key.

use windows::Win32::System::Registry::*;
use windows::core::{HSTRING, PCWSTR, w};

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
const NAME: PCWSTR = w!("VietnameseFix");
/// Windows ignores longer commands in the `Run` key.
const MAX_COMMAND: usize = 260;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Startup {
    /// Not registered, or another copy of the program is.
    Off,
    On,
    /// Registered, but turned off in Task Manager or Windows Settings.
    Blocked,
}

/// Quoted path of this copy of the program.
fn command() -> Option<String> {
    Some(format!("\"{}\"", std::env::current_exe().ok()?.to_str()?))
}

pub fn state() -> Startup {
    command().map_or(Startup::Off, |command| read(RUN, APPROVED, &command))
}

pub fn set(on: bool) -> bool {
    command().is_some_and(|command| write(RUN, &command, on))
}

fn value(key: &str, kind: REG_ROUTINE_FLAGS) -> Option<Vec<u8>> {
    // Both kinds of value read here are shorter than this.
    let mut data = vec![0u8; 2 * 1024];
    let mut size = data.len() as u32;
    let key = HSTRING::from(key);
    // SAFETY: at most `size` bytes are written to `data`.
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            &key,
            NAME,
            kind,
            None,
            Some(data.as_mut_ptr().cast()),
            Some(&mut size),
        )
    }
    .ok()
    .ok()?;
    data.truncate(size as usize);
    Some(data)
}

fn read(run: &str, approved: &str, command: &str) -> Startup {
    let registered = value(run, RRF_RT_REG_SZ).map(|bytes| {
        let wide = bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|b| u16::from_le_bytes([b[0], b[1]]));
        String::from_utf16_lossy(&wide.take_while(|&u| u != 0).collect::<Vec<_>>())
    });
    if !registered.is_some_and(|r| r.eq_ignore_ascii_case(command)) {
        return Startup::Off;
    }
    // An odd first byte means disabled; without a record the entry runs.
    match value(approved, RRF_RT_REG_BINARY) {
        Some(state) if state.first().is_some_and(|b| b & 1 == 1) => Startup::Blocked,
        _ => Startup::On,
    }
}

fn write(run: &str, command: &str, on: bool) -> bool {
    let run = HSTRING::from(run);
    if !on {
        // SAFETY: both names are null-terminated and outlive the call.
        return unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, &run, NAME) }.is_ok();
    }
    let wide: Vec<u16> = command.encode_utf16().chain([0]).collect();
    if wide.len() > MAX_COMMAND {
        return false;
    }
    // SAFETY: the size is that of `wide` in bytes, terminator included.
    unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            &run,
            NAME,
            REG_SZ.0,
            Some(wide.as_ptr().cast()),
            (wide.len() * 2) as u32,
        )
    }
    .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registers_only_this_copy_and_respects_task_manager() {
        // A key of its own: the real `Run` key is never touched.
        let root = format!(r"Software\VietnameseFixTest-{}", std::process::id());
        let (run, approved) = (format!(r"{root}\Run"), format!(r"{root}\Approved"));
        let command = r#""C:\Gõ\vietnamese-fix.exe""#;

        assert_eq!(read(&run, &approved, command), Startup::Off);
        assert!(write(&run, command, true));
        assert_eq!(read(&run, &approved, command), Startup::On);
        assert_eq!(read(&run, &approved, r"D:\other.exe"), Startup::Off);

        let disabled = [3u8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        // SAFETY: the size is that of `disabled`.
        let written = unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                &HSTRING::from(&approved),
                NAME,
                REG_BINARY.0,
                Some(disabled.as_ptr().cast()),
                disabled.len() as u32,
            )
        };
        assert!(written.is_ok());
        assert_eq!(read(&run, &approved, command), Startup::Blocked);

        assert!(write(&run, command, false));
        assert_eq!(read(&run, &approved, command), Startup::Off);
        assert!(!write(&run, &"x".repeat(MAX_COMMAND), true));
        // SAFETY: deletes only the key made above.
        assert!(unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, &HSTRING::from(&root)) }.is_ok());
    }
}
