use std::{os::windows::process::CommandExt, ptr::null_mut};
use windows_sys::{
    core::w,
    Win32::{
        Foundation::*,
        System::{
            DataExchange::*, Memory::*, Power::SetSuspendState, Registry::*,
            Shutdown::LockWorkStation, SystemInformation::GetSystemDirectoryW,
        },
        UI::WindowsAndMessaging::*,
    },
};
const PERSONALIZE: *const u16 =
    w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize");
unsafe fn theme_value(key: *const u16) -> Option<u32> {
    let mut v = 0u32;
    let mut len = 4;
    (RegGetValueW(
        HKEY_CURRENT_USER,
        PERSONALIZE,
        key,
        RRF_RT_REG_DWORD,
        null_mut(),
        (&mut v as *mut u32).cast(),
        &mut len,
    ) == 0)
        .then_some(v)
}
pub unsafe fn light() -> bool {
    theme_value(w!("AppsUseLightTheme")).unwrap_or(1) == 1
}
pub unsafe fn theme(light: bool) -> bool {
    let v = u32::from(light);
    for key in [w!("SystemUsesLightTheme"), w!("AppsUseLightTheme")] {
        if RegSetKeyValueW(
            HKEY_CURRENT_USER,
            PERSONALIZE,
            key,
            REG_DWORD,
            (&v as *const u32).cast(),
            4,
        ) != 0
        {
            return false;
        }
    }
    std::thread::spawn(|| unsafe {
        SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_SETTINGCHANGE,
            0,
            w!("ImmersiveColorSet") as isize,
            SMTO_ABORTIFHUNG,
            200,
            null_mut(),
        );
    });
    true
}
pub fn network() -> String {
    use windows::Networking::Connectivity::*;
    let Ok(p) = NetworkInformation::GetInternetConnectionProfile() else {
        return "Offline".into();
    };
    if p.IsWlanConnectionProfile().unwrap_or(false) {
        p.WlanConnectionProfileDetails()
            .and_then(|d| d.GetConnectedSsid())
            .map(|x| x.to_string())
            .ok()
            .filter(|n| !n.is_empty())
            .unwrap_or("Wi-Fi connected".into())
    } else if p.IsWwanConnectionProfile().unwrap_or(false) {
        "Cellular".into()
    } else {
        "Ethernet / VPN".into()
    }
}
pub unsafe fn execute(choice: i32) -> bool {
    if choice == 0 {
        return LockWorkStation() != 0;
    }
    if choice == 1 {
        return SetSuspendState(0, 0, 0) != 0;
    }
    let flags: &[&str] = match choice {
        2 => &["/l"],
        3 => &["/r", "/t", "0"],
        4 => &["/s", "/t", "0"],
        _ => return false,
    };
    let mut dir = [0u16; 512];
    let n = GetSystemDirectoryW(dir.as_mut_ptr(), 512) as usize;
    if n == 0 || n >= 512 {
        return false;
    }
    std::process::Command::new(
        std::path::PathBuf::from(String::from_utf16_lossy(&dir[..n])).join("shutdown.exe"),
    )
    .args(flags)
    .creation_flags(0x08000000)
    .spawn()
    .is_ok()
}
pub unsafe fn listen(h: HWND, on: bool) -> bool {
    if on {
        AddClipboardFormatListener(h) != 0
    } else {
        RemoveClipboardFormatListener(h);
        false
    }
}
struct Open;
impl Drop for Open {
    fn drop(&mut self) {
        unsafe {
            CloseClipboard();
        }
    }
}
const TEXT: u32 = 13;
pub unsafe fn read(h: HWND) -> Result<Option<String>, ()> {
    if GetClipboardOwner() == h || IsClipboardFormatAvailable(TEXT) == 0 {
        return Ok(None);
    }
    if OpenClipboard(h) == 0 {
        return Err(());
    }
    let _guard = Open;
    for format in [
        w!("ExcludeClipboardContentFromMonitorProcessing"),
        w!("CanIncludeInClipboardHistory"),
        w!("CanUploadToCloudClipboard"),
        w!("Clipboard Viewer Ignore"),
        w!("application/x-kde-passwordManagerHint"),
    ] {
        if IsClipboardFormatAvailable(RegisterClipboardFormatW(format)) != 0 {
            return Ok(None);
        }
    }
    let data = GetClipboardData(TEXT);
    if data.is_null() {
        return Ok(None);
    }
    let n = GlobalSize(data) / 2;
    if n == 0 || n > 65537 {
        return Ok(None);
    }
    let ptr = GlobalLock(data) as *const u16;
    if ptr.is_null() {
        return Ok(None);
    }
    let raw = std::slice::from_raw_parts(ptr, n);
    let text = String::from_utf16_lossy(&raw[..raw.iter().position(|u| *u == 0).unwrap_or(n)]);
    GlobalUnlock(data);
    Ok(Some(text))
}
pub unsafe fn copy(h: HWND, text: &str) -> bool {
    let input: Vec<u16> = text.encode_utf16().chain([0]).collect();
    if OpenClipboard(h) == 0 {
        return false;
    }
    let _guard = Open;
    let mem = GlobalAlloc(GMEM_MOVEABLE, input.len() * 2);
    if mem.is_null() {
        return false;
    }
    let out = GlobalLock(mem) as *mut u16;
    if out.is_null() {
        GlobalFree(mem);
        return false;
    }
    std::ptr::copy_nonoverlapping(input.as_ptr(), out, input.len());
    GlobalUnlock(mem);
    if EmptyClipboard() == 0 || SetClipboardData(TEXT, mem).is_null() {
        GlobalFree(mem);
        false
    } else {
        true
    }
}
