use crate::{
    config::{self, Entry, Target},
    skin::shell::{self, System},
    ui::w as wide,
};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    ptr::null_mut as nil,
    sync::mpsc::*,
    time::Duration,
};
use windows_sys::{
    core::w,
    Win32::{
        Foundation::*,
        Graphics::{Dwm::*, Gdi::*},
        UI::{
            Controls::MARGINS, Input::KeyboardAndMouse::*, Shell::ShellExecuteW,
            WindowsAndMessaging::*,
        },
    },
};
fn pid(h: HWND) -> u32 {
    let mut p = 0;
    unsafe {
        GetWindowThreadProcessId(h, &mut p);
    }
    p
}
unsafe fn attr(h: HWND, key: i32) -> Option<u32> {
    let mut out = 0u32;
    (DwmGetWindowAttribute(h, key as u32, (&mut out as *mut u32).cast(), 4) >= 0).then_some(out)
}
unsafe fn set(h: HWND, key: i32, v: u32) -> bool {
    DwmSetWindowAttribute(h, key as u32, (&v as *const u32).cast(), 4) >= 0
}
pub unsafe fn glass(h: HWND, enable: bool, dark: bool) -> bool {
    if h.is_null() {
        return false;
    }
    set(h, DWMWA_USE_IMMERSIVE_DARK_MODE, dark as u32);
    let ok = set(h, DWMWA_SYSTEMBACKDROP_TYPE, if enable { 3 } else { 1 });
    let n = if ok && enable { -1 } else { 0 };
    let m = MARGINS {
        cxLeftWidth: n,
        cxRightWidth: n,
        cyTopHeight: n,
        cyBottomHeight: n,
    };
    DwmExtendFrameIntoClientArea(h, &m) >= 0 && n < 0
}
fn index(root: &Path, out: &mut Vec<Entry>, depth: u8) {
    if depth > 7 {
        return;
    }
    let Ok(paths) = std::fs::read_dir(root) else {
        return;
    };
    for item in paths.flatten() {
        let p = item.path();
        let Ok(t) = item.file_type() else { continue };
        if t.is_symlink() {
            continue;
        }
        if t.is_dir() {
            index(&p, out, depth + 1);
        } else if p.extension().is_some_and(|s| s.eq_ignore_ascii_case("lnk")) {
            let name = p
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();
            out.push(Entry(name, Target::File(p)));
        }
    }
}
pub fn apps() -> Receiver<Vec<Entry>> {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let mut files = vec![];
        for dir in ["APPDATA", "ProgramData"] {
            if let Some(base) = std::env::var_os(dir) {
                index(
                    &PathBuf::from(base).join(r"Microsoft\Windows\Start Menu\Programs"),
                    &mut files,
                    0,
                );
            }
        }
        files.sort_by_cached_key(|e| e.0.to_lowercase());
        files.dedup_by(|a, b| a.0 == b.0);
        let _ = tx.send(files);
    });
    rx
}
fn sample(path: &Path) -> windows::core::Result<Vec<u8>> {
    use windows::{
        core::HSTRING,
        Graphics::Imaging::*,
        Storage::{FileAccessMode, StorageFile},
    };
    let file = StorageFile::GetFileFromPathAsync(&HSTRING::from(path.as_os_str()))?.get()?;
    let stream = file.OpenAsync(FileAccessMode::Read)?.get()?;
    let decoder = BitmapDecoder::CreateAsync(&stream)?.get()?;
    let t = BitmapTransform::new()?;
    t.SetScaledWidth(80)?;
    t.SetScaledHeight(50)?;
    Ok(decoder
        .GetPixelDataTransformedAsync(
            BitmapPixelFormat::Bgra8,
            BitmapAlphaMode::Ignore,
            &t,
            ExifOrientationMode::IgnoreExifOrientation,
            ColorManagementMode::DoNotColorManage,
        )?
        .get()?
        .DetachPixelData()?
        .to_vec())
}
pub fn colors() -> (Sender<bool>, Receiver<Option<u32>>) {
    let (tx, rx) = channel();
    let (send, events) = channel();
    std::thread::spawn(move || unsafe {
        use windows::Win32::System::WinRT::*;
        let _ = RoInitialize(RO_INIT_MULTITHREADED);
        let mut last = None;
        let mut active = false;
        loop {
            match rx.recv_timeout(if active {
                Duration::from_secs(20)
            } else {
                Duration::from_secs(3600)
            }) {
                Ok(on) => active = on,
                Err(RecvTimeoutError::Disconnected) => break,
                _ => {}
            }
            if !active {
                last = None;
                continue;
            }
            let mut buf = [0u16; 32768];
            if SystemParametersInfoW(
                SPI_GETDESKWALLPAPER,
                buf.len() as _,
                buf.as_mut_ptr().cast(),
                0,
            ) == 0
            {
                continue;
            }
            let path = PathBuf::from(String::from_utf16_lossy(
                &buf[..buf.iter().position(|u| *u == 0).unwrap_or(0)],
            ));
            let key = (
                path.clone(),
                std::fs::metadata(&path).and_then(|m| m.modified()).ok(),
            );
            if last.as_ref() == Some(&key) {
                continue;
            }
            let rgb = sample(&path)
                .ok()
                .and_then(|p| config::dominant(&p))
                .or_else(|| {
                    let bgr = GetSysColor(COLOR_DESKTOP);
                    Some(bgr.swap_bytes() >> 8)
                });
            last = Some(key);
            if send.send(rgb).is_err() {
                break;
            }
        }
    });
    (tx, events)
}
#[derive(Clone)]
struct Win {
    h: HWND,
    title: String,
}
unsafe extern "system" fn collect(h: HWND, data: isize) -> i32 {
    let p = pid(h);
    if p == 0
        || p == std::process::id()
        || IsWindowVisible(h) == 0
        || !GetWindow(h, GW_OWNER).is_null()
        || GetWindowLongW(h, GWL_EXSTYLE) as u32 & (WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE) != 0
    {
        return 1;
    }
    let mut name = [0u16; 256];
    let n = GetWindowTextW(h, name.as_mut_ptr(), 256);
    if n <= 0 || attr(h, DWMWA_CLOAKED).unwrap_or(0) != 0 {
        return 1;
    }
    let mut class = [0u16; 128];
    let m = GetClassNameW(h, class.as_mut_ptr(), 128);
    let class = String::from_utf16_lossy(&class[..m as usize]);
    if matches!(
        class.as_str(),
        "Progman"
            | "WorkerW"
            | "Shell_TrayWnd"
            | "Shell_SecondaryTrayWnd"
            | "Windows.UI.Core.CoreWindow"
            | "#32770"
    ) {
        return 1;
    }
    let list = &mut *(data as *mut Vec<Win>);
    list.push(Win {
        h,
        title: String::from_utf16_lossy(&name[..n as usize]),
    });
    1
}

#[derive(Default)]
pub struct Manager {
    colors: HashMap<HWND, (u32, [u32; 3], u32)>,
    windows: Vec<isize>,
    programs: Vec<Entry>,
    indexed: Option<Receiver<Vec<Entry>>>,
    ready: bool,
}
impl Manager {
    pub unsafe fn bindings(&mut self, _h: HWND, s: &mut System) {
        for id in 1..=4 {
            UnregisterHotKey(nil(), id);
        }
        for (i, k) in s.personal.keys.iter().enumerate() {
            s.registered[i] = RegisterHotKey(nil(), i as i32 + 1, k.0 | MOD_NOREPEAT, k.1) != 0;
        }
        if !self.ready && self.indexed.is_none() {
            self.indexed = Some(apps());
        }
    }
    pub unsafe fn end(&mut self, _h: HWND) {
        self.theme(&[], None);
        for id in 1..=4 {
            UnregisterHotKey(nil(), id);
        }
    }
    pub fn results(&self, s: &mut System) {
        s.entries = vec![];
        for (title, id) in [
            ("Glimmer Settings", shell::SETTINGS),
            ("File Explorer", 450),
            ("Dashboard", shell::DASH),
            ("Media", shell::MEDIA),
            ("Notes", 4),
            ("Timer", 3),
            ("Clipboard", shell::CLIPS),
            ("Performance", shell::PERF),
            ("Control center", shell::CTRL),
            ("Top bar editor", shell::CUSTOM),
            ("Power menu", shell::POWER),
        ] {
            s.entries.push(Entry(title.into(), Target::Action(id)));
        }
        s.entries.extend(
            s.windows
                .iter()
                .zip(&self.windows)
                .map(|(name, h)| Entry(name.clone(), Target::Window(*h))),
        );
        s.entries.extend(self.programs.clone());
        s.results = config::matches(&s.entries, &s.query, s.scope);
        s.selected = 0;
    }
    unsafe fn theme(&mut self, wins: &[Win], key: Option<u32>) {
        let keys = [DWMWA_BORDER_COLOR, DWMWA_CAPTION_COLOR, DWMWA_TEXT_COLOR];
        self.colors.retain(|&h, (p, values, old)| {
            if pid(h) != *p {
                return false;
            }
            if key == Some(*old) && wins.iter().any(|e| e.h == h) {
                return true;
            }
            for (k, v) in keys.iter().zip(values.iter()) {
                set(h, *k, *v);
            }
            false
        });
        if let Some(rgb) = key {
            for e in wins {
                if self.colors.contains_key(&e.h) {
                    continue;
                }
                let old = keys.map(|k| attr(e.h, k).unwrap_or(0xffffffff));
                let bgr = rgb.swap_bytes() >> 8;
                if set(e.h, keys[0], bgr) {
                    set(e.h, keys[1], (bgr & 0xfefefe) >> 1);
                    set(e.h, keys[2], 0xf6f6f6);
                    self.colors.insert(e.h, (pid(e.h), old, rgb));
                }
            }
        }
    }

    pub unsafe fn sync(&mut self, s: &mut System, search: bool) -> bool {
        let mut wins = Vec::<Win>::new();
        let c = s.config;
        if search || c.frames && c.wallpaper {
            EnumWindows(Some(collect), (&mut wins as *mut Vec<Win>) as isize);
        }
        self.theme(&wins, s.color.filter(|_| c.frames && c.wallpaper));
        let mut changed = false;
        if let Some(files) = self.indexed.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.programs = files;
            self.ready = true;
            self.indexed = None;
            changed = true;
        }
        if search {
            let names: Vec<_> = wins.iter().map(|w| w.title.clone()).collect();
            let ids: Vec<_> = wins.iter().map(|w| w.h as isize).collect();
            changed |= s.windows != names || self.windows != ids;
            s.windows = names;
            self.windows = ids;
        }
        changed
    }
}
pub unsafe fn open(t: Target) {
    match t {
        Target::File(path) => {
            ShellExecuteW(
                nil(),
                nil(),
                wide(&path.to_string_lossy()).as_ptr(),
                nil(),
                nil(),
                SW_SHOWNORMAL,
            );
        }
        Target::Window(n) => {
            let h = n as HWND;
            if IsWindow(h) != 0 {
                if IsIconic(h) != 0 {
                    ShowWindowAsync(h, SW_RESTORE);
                }
                SetForegroundWindow(h);
            }
        }
        _ => {}
    }
}
pub unsafe fn explorer() {
    ShellExecuteW(
        nil(),
        nil(),
        w!("shell:MyComputerFolder"),
        nil(),
        nil(),
        SW_SHOWNORMAL,
    );
}
