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
        && (style & WS_CAPTION == WS_CAPTION || style & WS_SYSMENU != 0 && style & WS_POPUP == 0)
        && IsIconic(h) == 0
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
unsafe fn outer(h: HWND, Area(x, y, w, hgt): Area) -> Area {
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
    Area(x, y, w, hgt)
}
unsafe fn place_raw(h: HWND, Area(x, y, w, hgt): Area) -> bool {
    SetWindowPos(
        h,
        nil(),
        x,
        y,
        w,
        hgt,
        SWP_NOACTIVATE | SWP_NOZORDER | SWP_ASYNCWINDOWPOS | SWP_NOOWNERZORDER,
    ) != 0
}
unsafe fn rect(h: HWND) -> Option<Area> {
    let mut r: RECT = zeroed();
    (GetWindowRect(h, &mut r) != 0).then_some(Area(
        r.left,
        r.top,
        r.right - r.left,
        r.bottom - r.top,
    ))
}
struct Slide {
    h: HWND,
    p: u32,
    start: Area,
    end: Area,
}
struct Animation {
    start: std::time::Instant,
    speed: i32,
    slides: Vec<Slide>,
}
struct Caption {
    window: HWND,
    owner: HWND,
    p: u32,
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
    captions: Vec<Caption>,
    animation: Option<Animation>,
    verify: Vec<(HWND, u32, Area)>,
    pub dragging: Option<(HWND, Area)>,
    pub maximize_again: HashMap<HWND, u32>,
    pub waiting: u8,
    icon_cache: HashMap<PathBuf, usize>,
    icon_rx: Option<Receiver<(PathBuf, usize)>>,
    icon_tx: Option<Sender<PathBuf>>,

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
    pub unsafe fn bindings(&mut self, _h: HWND, s: &mut System) {
        use crate::personal::Chord;
        // Thread registrations work while the popup is hidden or a child edit owns focus.
        for id in 1..=8 {
            UnregisterHotKey(nil(), id);
        }
        for (i, &Chord(mods, key)) in s.personal.keys.iter().enumerate() {
            s.registered[i] = (i != 1 || s.config.spot)
                && RegisterHotKey(nil(), i as i32 + 1, mods | MOD_NOREPEAT, key) != 0;
        }
        s.win_space = s.config.spot
            && !s.prefer_alt
            && !s.personal.keys.contains(&Chord(MOD_WIN, 32))
            && RegisterHotKey(nil(), 8, MOD_WIN | MOD_NOREPEAT, 32) != 0;
        if s.config.spot && self.indexed.is_none() && self.programs.is_empty() {
            self.indexed = Some(apps());
        }
    }
    unsafe fn pinned_icons(&mut self, s: &mut System) -> bool {
        if !s.config.dock {
            return false;
        }
        if self.icon_rx.is_none() && !s.personal.apps.is_empty() {
            let (request, rx) = channel::<PathBuf>();
            let (tx, results) = channel();
            self.icon_tx = Some(request);
            self.icon_rx = Some(results);
            std::thread::spawn(move || {
                use windows::Win32::System::WinRT::*;
                use windows_sys::Win32::UI::Shell::*;
                let _ = RoInitialize(RO_INIT_MULTITHREADED);
                for path in rx {
                    let mut info: SHFILEINFOW = zeroed();
                    SHGetFileInfoW(
                        wide(&path.to_string_lossy()).as_ptr(),
                        0,
                        &mut info,
                        std::mem::size_of::<SHFILEINFOW>() as _,
                        SHGFI_ICON | SHGFI_LARGEICON,
                    );
                    if tx.send((path, info.hIcon as usize)).is_err() {
                        if !info.hIcon.is_null() {
                            DestroyIcon(info.hIcon);
                        }
                        break;
                    }
                }
            });
        }
        if let Some(rx) = &self.icon_rx {
            while let Ok((path, icon)) = rx.try_recv() {
                if let Some(old) = self.icon_cache.insert(path, icon) {
                    if old != 0 {
                        DestroyIcon(old as _);
                    }
                }
            }
        }
        self.icon_cache.retain(|p, &mut icon| {
            if s.personal.apps.contains(p) {
                return true;
            }
            if icon != 0 {
                DestroyIcon(icon as _);
            }
            false
        });
        let mut icons = vec![];
        for path in &s.personal.apps {
            let item = self.icon_cache.entry(path.clone()).or_insert_with(|| {
                if let Some(tx) = &self.icon_tx {
                    let _ = tx.send(path.clone());
                }
                0
            });
            icons.push(*item);
        }
        let changed = s.pin_icons != icons;
        s.pin_icons = icons;
        changed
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
    pub unsafe fn focus_action(&mut self, h: HWND, first: bool) -> bool {
        if h.is_null() || pid(h) == std::process::id() || IsIconic(h) != 0 || IsZoomed(h) != 0 {
            return false;
        }
        if first {
            self.floating.remove(&h);
            self.master = Some((h, pid(h)));
        } else if self.floating.remove(&h).is_none() && self.list.contains(&h) {
            self.floating.insert(h, pid(h));
            self.restore_one(h);
        }
        self.force = true;
        true
    }
    unsafe fn restore_one(&mut self, h: HWND) {
        if let Some((p, area)) = self.saved.remove(&h) {
            if pid(h) == p && IsIconic(h) == 0 && IsZoomed(h) == 0 {
                place_raw(h, area);
            }
        }
        if self.maximize_again.remove(&h) == Some(pid(h)) && IsIconic(h) == 0 {
            ShowWindowAsync(h, SW_MAXIMIZE);
        }
    }
    pub unsafe fn restore(&mut self) {
        self.master = None;
        self.floating.clear();
        self.animation = None;
        self.verify.clear();
        self.waiting = 0;
        self.force = false;
        for h in self
            .saved
            .keys()
            .chain(self.maximize_again.keys())
            .copied()
            .collect::<Vec<_>>()
        {
            self.restore_one(h);
        }
        self.last = None;
        self.list.clear();
        for cap in self.captions.drain(..) {
            DestroyWindow(cap.window);
        }
    }
    pub unsafe fn end(&mut self, h: HWND) {
        self.taskbar(h, false);
        self.restore();
        self.theme(&[], None);
        for id in 1..=8 {
            UnregisterHotKey(nil(), id);
        }
        for (_, icon) in self.icon_cache.drain() {
            if icon != 0 {
                DestroyIcon(icon as _);
            }
        }
    }
    pub unsafe fn drag(&mut self, h: HWND, begin: bool, free: bool) {
        if begin {
            if let Some(a) = rect(h) {
                self.dragging = Some((h, a));
                if let Some(anim) = &mut self.animation {
                    anim.slides.retain(|v| v.h != h);
                }
                for cap in &self.captions {
                    if cap.owner == h {
                        ShowWindow(cap.window, SW_HIDE);
                    }
                }
            }
        } else if let Some((win, old)) = self.dragging.take() {
            if h == win && self.list.contains(&h) && rect(h) != Some(old) {
                if free {
                    self.saved.remove(&h);
                    self.maximize_again.remove(&h);
                    self.floating.insert(h, pid(h));
                    self.list.retain(|w| *w != h);
                }
                self.last = None;
            }
        }
    }
    pub unsafe fn check_positions(&mut self, s: &mut System) {
        if self.verify.is_empty() || self.animation.is_some() {
            return;
        }
        let mut adjusted = 0;
        for (h, p, a) in self.verify.drain(..) {
            if pid(h) != p || !self.list.contains(&h) {
                continue;
            }
            if let Some(b) = rect(h) {
                if (b.0 - a.0).abs() > 4
                    || (b.1 - a.1).abs() > 4
                    || (b.2 - a.2).abs() > 4
                    || (b.3 - a.3).abs() > 4
                {
                    adjusted += 1;
                }
            }
        }
        if adjusted > 0 {
            s.tile_info = format!(
                "{adjusted} window(s) limited their size or position. Try Grid or exclude them."
            );
        }
    }
    pub fn pending_check(&self) -> bool {
        !self.verify.is_empty()
    }
    pub fn moving(&self) -> bool {
        self.animation.is_some()
    }
    pub unsafe fn frame(&mut self, s: &mut System) {
        let Some(anim) = &mut self.animation else {
            return;
        };
        let t = config::transition(anim.start.elapsed().as_secs_f32() * 1000., anim.speed);
        anim.slides.retain(|slide| {
            let h = slide.h;
            pid(h) == slide.p
                && IsIconic(h) == 0
                && IsZoomed(h) == 0
                && place_raw(h, slide.start.tween(slide.end, t))
        });
        if t >= 1. || anim.slides.is_empty() {
            if anim.slides.len() < self.list.len() {
                s.tiles_count = anim.slides.len();
                s.tile_info = "Some windows declined to move or changed state.".into();
            }
            self.animation = None;
        }
    }
    pub unsafe fn caption_target(&self, h: HWND) -> Option<HWND> {
        self.captions
            .iter()
            .find(|c| c.window == h && pid(c.owner) == c.p)
            .map(|c| c.owner)
    }
    pub unsafe fn captions(&mut self, s: &System, dpi: i32, top: i32) {
        self.captions.retain(|c| {
            if s.personal.titles && self.list.contains(&c.owner) && pid(c.owner) == c.p {
                return true;
            }
            DestroyWindow(c.window);
            false
        });
        if !s.personal.titles {
            return;
        }
        for &owner in &self.list {
            if !self.captions.iter().any(|c| c.owner == owner)
                && self
                    .saved
                    .get(&owner)
                    .is_some_and(|(p, _)| *p == pid(owner))
            {
                let window = CreateWindowExW(
                    WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                    w!("GlimmerOverlay01"),
                    w!("Glimmer tile"),
                    WS_POPUP,
                    0,
                    0,
                    1,
                    1,
                    nil(),
                    nil(),
                    windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(nil()),
                    nil(),
                );
                if !window.is_null() {
                    self.captions.push(Caption {
                        window,
                        owner,
                        p: pid(owner),
                    });
                }
            }
        }
        for c in &self.captions {
            let h = c.owner;
            let bar = c.window;
            let mut r: RECT = zeroed();
            let gap = (32 * dpi + 48) / 96;
            if self.animation.is_some()
                || self.dragging.is_some_and(|a| a.0 == h)
                || IsWindowVisible(h) == 0
                || IsIconic(h) != 0
                || IsZoomed(h) != 0
                || attr(h, DWMWA_CLOAKED).unwrap_or_default() != 0
                || !self.windows.contains(&(h as isize))
                || DwmGetWindowAttribute(
                    h,
                    DWMWA_EXTENDED_FRAME_BOUNDS as _,
                    (&mut r as *mut RECT).cast(),
                    std::mem::size_of::<RECT>() as _,
                ) < 0
                || r.top - gap < top
                || r.right - r.left < 190 * dpi / 96
                || MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST)
                    != MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY)
            {
                ShowWindow(bar, SW_HIDE);
                continue;
            }
            // Keep the strip directly behind its window, never over another focused application.
            let a = Area(r.left, r.top - gap, r.right - r.left, gap - 2);
            if rect(bar) != Some(a) || GetWindow(bar, GW_HWNDPREV) != h || IsWindowVisible(bar) == 0
            {
                SetWindowPos(
                    bar,
                    h,
                    a.0,
                    a.1,
                    a.2,
                    a.3,
                    SWP_NOACTIVATE | SWP_SHOWWINDOW | SWP_NOOWNERZORDER,
                );
            }
            InvalidateRect(bar, nil(), 0);
        }
    }
    pub unsafe fn select_window(&mut self, i: usize, s: &System) {
        if let Some(&v) = self.windows.get(i) {
            let h = v as HWND;
            match s.choices.get(i).copied() {
                Some("Floating") => {
                    self.floating.remove(&h);
                }
                Some("Included" | "Restore & tile") => {
                    self.floating.insert(h, pid(h));
                    self.list.retain(|w| *w != h);
                    if let Some(a) = &mut self.animation {
                        a.slides.retain(|v| v.h != h);
                    }
                    self.restore_one(h);
                }
                _ => return,
            }
            self.last = None;
        }
    }
    pub unsafe fn prepare(&mut self, include_max: bool, solo: bool) {
        self.force = true;
        if !include_max {
            return;
        }
        let mut wins = Vec::<Win>::new();
        EnumWindows(Some(collect), (&mut wins as *mut Vec<Win>) as isize);
        if !solo
            && wins
                .iter()
                .filter(|w| w.tile && !self.floating.contains_key(&w.h))
                .take(2)
                .count()
                < 2
        {
            return;
        }
        for win in wins
            .iter()
            .filter(|w| w.tile && !self.floating.contains_key(&w.h))
            .take(12)
        {
            if IsZoomed(win.h) != 0 && ShowWindowAsync(win.h, SW_RESTORE) != 0 {
                self.maximize_again.insert(win.h, pid(win.h));
                self.waiting = 4;
            }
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
        if c.dock
            || c.spot
            || c.tile
            || self.force
            || s.section == 11
            || !self.list.is_empty()
            || c.frames && c.wallpaper
        {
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
        let choices: Vec<_> = wins
            .iter()
            .map(|w| {
                if IsIconic(w.h) != 0 {
                    "Minimized"
                } else if !w.tile {
                    "Not eligible"
                } else if self.floating.get(&w.h) == Some(&pid(w.h)) {
                    "Floating"
                } else if IsZoomed(w.h) != 0 {
                    if s.personal.include_max {
                        "Restore & tile"
                    } else {
                        "Maximized"
                    }
                } else {
                    "Included"
                }
            })
            .collect();
        let mut changed = choices != s.choices;
        s.choices = choices;
        s.window_page = s.window_page.min(names.len().saturating_sub(1) / 6);
        changed |= self.pinned_icons(s) || active_changed || s.windows != names || s.icons != icons;
        s.icons = icons;
        s.windows = names;
        self.windows = wins.iter().map(|e| e.h as isize).collect();
        if let Some(files) = self.indexed.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.programs = files;
            self.indexed = None;
            changed = true;
        }
        self.saved.retain(|&h, (p, _)| pid(h) == *p);
        self.maximize_again.retain(|&h, p| pid(h) == *p);
        let n = self.list.len();
        self.list.retain(|h| self.saved.contains_key(h));
        if self.list.len() != n {
            self.last = None;
        }
        if !c.tile && s.tiles_count != self.list.len() {
            s.tile_info = format!(
                "{} tiled   ·   {} floating   ·   Main display",
                self.list.len(),
                self.floating.len()
            );
        }
        s.tiles_count = self.list.len();
        if self.dragging.is_some_and(|(h, _)| IsWindow(h) == 0) {
            self.dragging = None;
        }
        if self.waiting > 0
            || (!c.tile && !self.force)
            || self.dragging.is_some()
            || (GetAsyncKeyState(VK_LBUTTON as i32) < 0 && !self.force)
        {
            return changed;
        }
        let mut rc: RECT = zeroed();
        SystemParametersInfoW(SPI_GETWORKAREA, 0, (&mut rc as *mut RECT).cast(), 0);
        let mut bottom = rc.bottom;
        let y = rc.top.max(top);
        if c.dock && (s.pins() > 0 || s.running() > 0) {
            let edge = if c.hide {
                GetSystemMetrics(SM_CYSCREEN)
            } else {
                bottom
            };
            bottom = bottom.min(edge - (c.size as i32 + 38) * dpi / 96);
        }
        let area = Area(rc.left, y, rc.right - rc.left, bottom - y);
        self.floating.retain(|&h, p| pid(h) == *p);
        let mut ids: Vec<_> = wins
            .iter()
            .filter(|e| e.tile && IsZoomed(e.h) == 0 && !self.floating.contains_key(&e.h))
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
        let lone = ids.len() == 1 && !s.solo;
        if lone {
            let h = ids[0];
            if self.saved.contains_key(&h) {
                self.restore_one(h);
            }
            ids.clear();
        }
        let geometry = Config {
            layout: c.layout,
            gap: c.gap,
            pad: c.pad,
            split: c.split,
            ..Default::default()
        };
        if self.last != Some((geometry, area)) || self.list != ids || self.force {
            self.force = false;
            self.last = Some((geometry, area));
            self.animation = None;
            self.verify.clear();
            let boxes = config::plan(c, area, ids.len(), dpi, s.personal.titles);
            if boxes.is_empty() {
                for h in self.maximize_again.keys().copied().collect::<Vec<_>>() {
                    self.restore_one(h);
                }
                s.tile_info = if lone {
                    "One window found. Enable Expand a single window to fill the screen."
                } else if ids.is_empty() {
                    "No eligible windows. Check Choose windows or restore two resizable apps."
                } else {
                    "Too little space. Reduce gaps or minimize some windows."
                }
                .into();
                self.list.clear();
                s.tiles_count = 0;
                return true;
            }
            let mut slides = vec![];
            self.list.clear();
            for (&h, a) in ids.iter().zip(boxes) {
                let Some(start) = rect(h) else { continue };
                let p = pid(h);
                self.saved.entry(h).or_insert((p, start));
                self.list.push(h);
                slides.push(Slide {
                    h,
                    p,
                    start,
                    end: outer(h, a),
                });
            }
            s.tiles_count = self.list.len();
            s.tile_info = format!(
                "{} tiled   ·   {} floating   ·   Main display",
                s.tiles_count,
                self.floating.len()
            );
            let mut enabled = 0i32;
            SystemParametersInfoW(
                SPI_GETCLIENTAREAANIMATION,
                0,
                (&mut enabled as *mut i32).cast(),
                0,
            );
            let speed = if c.motion && enabled != 0 {
                s.personal.speed
            } else {
                0
            };
            self.verify = slides
                .iter()
                .map(|slide| (slide.h, slide.p, slide.end))
                .collect();
            self.animation = Some(Animation {
                start: std::time::Instant::now(),
                speed,
                slides,
            });
            self.frame(s);
            changed = true;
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

pub unsafe fn executable(h: HWND) -> Option<PathBuf> {
    use windows_sys::Win32::System::Threading::*;
    let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid(h));
    if process.is_null() {
        return None;
    }
    let mut buf = vec![0u16; 32768];
    let mut len = buf.len() as u32;
    let ok = QueryFullProcessImageNameW(process, 0, buf.as_mut_ptr(), &mut len);
    CloseHandle(process);
    if ok == 0 {
        return None;
    }
    let path = PathBuf::from(String::from_utf16_lossy(&buf[..len as usize]));
    if path
        .file_name()?
        .eq_ignore_ascii_case("ApplicationFrameHost.exe")
    {
        return None;
    }
    Some(path)
}
pub unsafe fn launch(path: &Path) -> bool {
    let dir = wide(&path.parent().unwrap_or(path).to_string_lossy());
    ShellExecuteW(
        nil(),
        nil(),
        wide(&path.to_string_lossy()).as_ptr(),
        nil(),
        dir.as_ptr(),
        SW_SHOWNORMAL,
    ) as isize
        > 32
}
