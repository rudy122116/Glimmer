use crate::{
    config::{self, Area, Config, Entry, Target},
    skin::shell::{self, System},
    ui::w as wide,
};
use std::{
    collections::HashMap,
    mem::zeroed,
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
const FLAG: *const u16 = w!("Glimmer.Dock.ReplacesTaskbar");
// Only this short-lived helper hides Explorer's primary taskbar. The owning
// window and property both disappear if the app terminates unexpectedly.
pub unsafe fn guard(parent: u32) {
    let owner = FindWindowW(w!("GlimmerOverlay01"), w!("Glimmer"));
    if owner.is_null() || pid(owner) != parent {
        return;
    }
    let mut hidden = nil();
    while IsWindow(owner) != 0 && pid(owner) == parent && !GetPropW(owner, FLAG).is_null() {
        let task = FindWindowW(w!("Shell_TrayWnd"), nil());
        if !task.is_null() && IsWindowVisible(task) != 0 {
            ShowWindowAsync(task, SW_HIDE);
            hidden = task;
        }
        std::thread::sleep(Duration::from_millis(220));
    }
    if !hidden.is_null() && hidden == FindWindowW(w!("Shell_TrayWnd"), nil()) {
        ShowWindowAsync(hidden, SW_SHOWNA);
    }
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
    tile: bool,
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
    let style = GetWindowLongW(h, GWL_STYLE) as u32;
    let tile = GetWindowLongW(h, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST == 0
        && style & WS_THICKFRAME != 0
        && style & WS_CAPTION == WS_CAPTION
        && IsIconic(h) == 0
        && IsZoomed(h) == 0
        && MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST)
            == MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
    let list = &mut *(data as *mut Vec<Win>);
    list.push(Win {
        h,
        title: String::from_utf16_lossy(&name[..n as usize]),
        tile,
    });
    1
}
unsafe fn move_to(h: HWND, Area(x, y, w, hgt): Area) {
    let mut r: RECT = zeroed();
    let mut frame: RECT = zeroed();
    let (mut x, mut y, mut w, mut hgt) = (x, y, w, hgt);
    if GetWindowRect(h, &mut r) != 0
        && DwmGetWindowAttribute(
            h,
            DWMWA_EXTENDED_FRAME_BOUNDS as _,
            (&mut frame as *mut RECT).cast(),
            std::mem::size_of::<RECT>() as _,
        ) >= 0
    {
        let margins = [
            frame.left - r.left,
            frame.top - r.top,
            r.right - frame.right,
            r.bottom - frame.bottom,
        ];
        if margins.iter().all(|n| (0..=32).contains(n)) {
            x -= margins[0];
            y -= margins[1];
            w += margins[0] + margins[2];
            hgt += margins[1] + margins[3];
        }
    }
    place_raw(h, Area(x, y, w, hgt));
}
unsafe fn place_raw(h: HWND, Area(x, y, w, hgt): Area) {
    SetWindowPos(
        h,
        nil(),
        x,
        y,
        w,
        hgt,
        SWP_NOACTIVATE | SWP_NOZORDER | SWP_ASYNCWINDOWPOS | SWP_NOOWNERZORDER,
    );
}
#[derive(Default)]
pub struct Manager {
    saved: HashMap<HWND, (u32, Area)>,
    colors: HashMap<HWND, (u32, [u32; 3], u32)>,
    list: Vec<HWND>,
    last: Option<(Config, Area)>,
    pub force: bool,
    pub windows: Vec<isize>,
    pub programs: Vec<Entry>,
    pub indexed: Option<Receiver<Vec<Entry>>>,
    guard: Option<std::process::Child>,
    hot: bool,
    tiling_key: bool,
    floating: HashMap<HWND, u32>,
    master: Option<(HWND, u32)>,
}
impl Manager {
    pub unsafe fn taskbar(&mut self, owner: HWND, hide: bool) {
        if !hide {
            RemovePropW(owner, FLAG);
            return;
        }
        if let Some(child) = self.guard.as_mut() {
            if let Ok(None) = child.try_wait() {
                SetPropW(owner, FLAG, 1usize as _);
                return;
            }
        }
        if SetPropW(owner, FLAG, 1usize as _) == 0 {
            return;
        }
        self.guard = std::env::current_exe().ok().and_then(|exe| {
            std::process::Command::new(exe)
                .arg("--taskbar-guard")
                .arg(std::process::id().to_string())
                .spawn()
                .ok()
        });
    }
    pub unsafe fn bindings(&mut self, h: HWND, s: &mut System) {
        if s.config.tile && !self.tiling_key {
            self.tiling_key = true;
            for (id, key) in [(2, 0x54), (4, 0x46), (5, 0x4d)] {
                if RegisterHotKey(h, id, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, key) == 0 {
                    s.notice = format!(
                        "Ctrl + Alt + {} is already in use.",
                        char::from_u32(key).unwrap_or('?')
                    );
                }
            }
        } else if !s.config.tile && self.tiling_key {
            UnregisterHotKey(h, 2);
            UnregisterHotKey(h, 4);
            UnregisterHotKey(h, 5);
            self.tiling_key = false;
        }
        if s.config.spot {
            if !s.prefer_alt && !s.win_space {
                s.win_space = RegisterHotKey(h, 6, MOD_WIN | MOD_NOREPEAT, 32) != 0;
            }
            if s.prefer_alt && s.win_space {
                UnregisterHotKey(h, 6);
                s.win_space = false;
            }
            if !self.hot {
                self.hot = RegisterHotKey(h, 3, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, 32) != 0;
            }
            if self.indexed.is_none() && self.programs.is_empty() {
                self.indexed = Some(apps());
            }
        } else {
            if self.hot {
                UnregisterHotKey(h, 3);
                self.hot = false;
            }
            if s.win_space {
                UnregisterHotKey(h, 6);
                s.win_space = false;
            }
        }
        s.fallback = self.hot;
    }
    pub fn reset_floating(&mut self) {
        self.floating.clear();
        self.master = None;
        self.force = true;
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
        s.results = config::matches(&s.entries, &s.query);
        s.selected = 0;
    }
    pub unsafe fn focus_action(&mut self, id: usize) {
        let h = GetForegroundWindow();
        if !self.windows.contains(&(h as isize)) || IsZoomed(h) != 0 || IsIconic(h) != 0 {
            return;
        }
        if id == 4 {
            if self.floating.remove(&h).is_none() {
                if !self.list.contains(&h) {
                    return;
                }
                self.floating.insert(h, pid(h));
                if let Some((p, area)) = self.saved.remove(&h) {
                    if p == pid(h) {
                        place_raw(h, area);
                    }
                }
            }
        } else {
            self.floating.remove(&h);
            self.master = Some((h, pid(h)));
        }
        self.force = true;
    }
    unsafe fn restore(&mut self) {
        self.master = None;
        self.floating.clear();
        for (h, (p, area)) in self.saved.drain() {
            if pid(h) == p && IsIconic(h) == 0 && IsZoomed(h) == 0 {
                place_raw(h, area);
            }
        }
        self.last = None;
        self.list.clear();
    }
    pub unsafe fn end(&mut self, h: HWND) {
        self.taskbar(h, false);
        self.restore();
        self.theme(&[], None);
        for id in 1..=6 {
            UnregisterHotKey(h, id);
        }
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
    pub unsafe fn sync(&mut self, s: &mut System, dpi: i32, top: i32) -> bool {
        let c = s.config;
        let mut wins = Vec::<Win>::new();
        if c.dock || c.spot || c.tile || c.frames && c.wallpaper {
            EnumWindows(Some(collect), (&mut wins as *mut Vec<Win>) as isize);
        }
        self.theme(&wins, s.color.filter(|_| c.frames && c.wallpaper));
        wins.sort_by_key(|e| {
            self.windows
                .iter()
                .position(|&id| id == e.h as isize)
                .unwrap_or(usize::MAX)
        });
        let fg = GetForegroundWindow();
        let active = wins.iter().position(|e| e.h == fg);
        let active_changed = active != s.active;
        s.active = active;
        s.first = s.first.min(wins.len().saturating_sub(7));
        let names: Vec<_> = wins.iter().map(|e| e.title.clone()).collect();
        let icons: Vec<_> = wins
            .iter()
            .map(|w| {
                let big = GetClassLongPtrW(w.h, GCLP_HICON);
                if big == 0 {
                    GetClassLongPtrW(w.h, GCLP_HICONSM)
                } else {
                    big
                }
            })
            .collect();
        let mut changed = active_changed || s.windows != names || s.icons != icons;
        s.icons = icons;
        s.windows = names;
        self.windows = wins.iter().map(|e| e.h as isize).collect();
        if let Some(files) = self.indexed.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.programs = files;
            self.indexed = None;
            changed = true;
        }
        if !c.tile {
            s.tiles_count = 0;
            if self.last.is_some() || !self.saved.is_empty() {
                self.restore();
            }
            return changed;
        }
        if GetAsyncKeyState(VK_LBUTTON as i32) < 0 && !self.force {
            return changed;
        }
        let mut rc: RECT = zeroed();
        SystemParametersInfoW(SPI_GETWORKAREA, 0, (&mut rc as *mut RECT).cast(), 0);
        let mut bottom = rc.bottom;
        let y = rc.top.max(top);
        if c.dock {
            let edge = if c.hide {
                GetSystemMetrics(SM_CYSCREEN)
            } else {
                bottom
            };
            bottom = bottom.min(edge - (c.size as i32 + 38) * dpi / 96);
        }
        let area = Area(rc.left, y, rc.right - rc.left, bottom - y);
        self.saved.retain(|&h, (p, _)| pid(h) == *p);
        self.floating.retain(|&h, p| pid(h) == *p);
        let mut ids: Vec<_> = wins
            .iter()
            .filter(|e| e.tile && !self.floating.contains_key(&e.h))
            .map(|e| e.h)
            .collect();
        if let Some((h, p)) = self.master {
            if pid(h) != p {
                self.master = None;
            } else if let Some(i) = ids.iter().position(|v| *v == h) {
                ids.swap(0, i);
            }
        }
        ids.truncate(12);
        if ids.len() == 1 && !s.solo {
            let only = ids[0];
            if let Some((p, old)) = self.saved.remove(&only) {
                if pid(only) == p {
                    place_raw(only, old);
                }
            }
            ids.clear();
        }
        s.tiles_count = ids.len();
        let geometry = Config {
            layout: c.layout,
            gap: c.gap,
            pad: c.pad,
            split: c.split,
            ..Default::default()
        };
        if self.last != Some((geometry, area)) || self.list != ids || self.force {
            self.force = false;
            self.list = ids;
            self.last = Some((geometry, area));
            for (&h, a) in self
                .list
                .iter()
                .zip(config::tiles(c, area, self.list.len(), dpi))
            {
                let mut r: RECT = zeroed();
                if GetWindowRect(h, &mut r) == 0 {
                    continue;
                }
                self.saved.entry(h).or_insert((
                    pid(h),
                    Area(r.left, r.top, r.right - r.left, r.bottom - r.top),
                ));
                move_to(h, a);
            }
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
