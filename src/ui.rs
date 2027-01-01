use crate::actions;
use crate::bridge::*;
use crate::lookup::network::{self, Query, Reply};
use crate::skin::{self, View};
use crate::{
    config::{self, Target},
    wm,
};
use crate::{
    desktop,
    skin::shell::{
        self, studio, CITY, CLIPS, CTRL, CUSTOM, DASH, MEDIA, PERF, POWER, SETTINGS, SPOT,
    },
};
use std::{
    cell::RefCell,
    fs,
    mem::*,
    path::PathBuf,
    ptr::null_mut as nil,
    sync::mpsc::*,
    time::{Duration, Instant},
};
use windows::{Win32::System::WinRT::*, UI::Notifications::Management::*};
use windows_sys::Win32::UI::{Accessibility::*, Input::KeyboardAndMouse::GetKeyState};
use windows_sys::Win32::UI::{
    Input::KeyboardAndMouse::{IsWindowEnabled, ReleaseCapture, SetCapture},
    Shell::{ABN_FULLSCREENAPP, ABN_POSCHANGED},
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    System::{LibraryLoader::*, SystemInformation::*},
    UI::{
        Controls::Dialogs::*, HiDpi::*, Input::KeyboardAndMouse::SetFocus, WindowsAndMessaging::*,
    },
};

const WHITE: u32 = 0xfff2f5;
pub(crate) fn w(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
pub(crate) fn data(name: &str) -> PathBuf {
    PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default())
        .join("Glimmer")
        .join(name)
}
fn today() -> SYSTEMTIME {
    unsafe {
        let mut t = zeroed();
        GetLocalTime(&mut t);
        t
    }
}
fn key(s: &Song) -> String {
    let hash = s
        .artist
        .bytes()
        .chain([0])
        .chain(s.title.bytes())
        .fold(14695981039346656037u64, |a, b| {
            (a ^ b as u64).wrapping_mul(1099511628211)
        });
    format!("{hash:016x}.lrc")
}
struct App {
    manager: wm::Manager,
    shelf: HWND,
    tip: HWND,
    shelf_hover: i32,
    shelf_hits: Vec<skin::Hit>,
    shelf_scale: f32,
    fullscreen: bool,
    colors: Receiver<Option<u32>>,
    color_tx: Sender<bool>,
    audio: Sender<Option<i32>>,
    volume: Receiver<desktop::Volume>,
    frost: [bool; 3],
    dock: desktop::Dock,
    bar_hits: Vec<skin::Hit>,
    bar_hover: i32,
    system: shell::System,
    city_edit: HWND,
    weather: Sender<String>,
    forecasts: Receiver<(String, crate::features::Forecast)>,
    networks: Receiver<String>,
    timed: bool,
    last_request: Instant,
    display: Sender<Option<u32>>,
    levels: Receiver<Option<u32>>,
    drag: i32,
    activated: bool,

    h: HWND,
    edit: HWND,
    dpi: i32,
    page: i32,
    last: i32,
    hits: Vec<skin::Hit>,
    hover: i32,
    prefs: [u8; 16],
    lookup: String,
    revision: u64,
    search: Sender<Query>,
    results: Receiver<Reply>,
    metrics: skin::Metrics,
    monitor: Sender<bool>,
    samples: Receiver<skin::Metrics>,
    song: Song,
    lines: Vec<(i64, String)>,
    sample: Instant,
    tx: Sender<Command>,
    rx: Receiver<Event>,
    history: Vec<(String, String)>,
    seen: i64,
    scroll: usize,
    access: Option<windows::Foundation::IAsyncOperation<UserNotificationListenerAccessStatus>>,
    status: String,
    banner: Option<(Instant, String, String)>,
    remaining: i64,
    due: Option<Instant>,
    preset: i64,
    month: i32,
    note: String,

    reveal: Option<Instant>,
    lift_time: Instant,
    pressed: Option<isize>,
    caption_press: Option<(HWND, i32)>,
    frame: i32,
    meter: crate::meter::Meter,
    wave_color: u32,
    lyric_index: i32,
}
thread_local! {static APP:RefCell<Option<App>>=const{RefCell::new(None)};}
impl App {
    fn px(&self, n: i32) -> i32 {
        (n * self.dpi + 48) / 96
    }
    fn save_timing(&mut self, ms: i32) {
        self.system.track_ms = ms.clamp(-60000, 60000);
        let _ = fs::write(
            data(&(key(&self.song) + ".sync")),
            self.system.track_ms.to_string(),
        );
    }
    fn pos(&self) -> i64 {
        (self.song.pos
            + if self.song.playing {
                self.sample.elapsed().as_millis() as i64
            } else {
                0
            })
        .clamp(
            0,
            if self.song.len > 0 {
                self.song.len
            } else {
                i64::MAX
            },
        )
    }
    fn time(&self) -> i64 {
        self.due
            .map(|t| t.saturating_duration_since(Instant::now()).as_millis() as i64)
            .unwrap_or(self.remaining)
    }
    fn bar(&self) -> bool {
        self.prefs[15] == 0
    }
    fn wide(&self) -> bool {
        matches!(
            self.page,
            DASH..=CITY | POWER | CLIPS | CUSTOM | SETTINGS | SPOT
        )
    }
    fn scale(&self) -> f32 {
        if self.page == POWER {
            return unsafe {
                (self.dpi as f32 / 96.)
                    .min(GetSystemMetrics(SM_CXSCREEN) as f32 / 850.)
                    .min(GetSystemMetrics(SM_CYSCREEN) as f32 / 560.)
            };
        }
        let (w, h) = shell::extent(self.page);
        let available =
            unsafe { GetSystemMetrics(SM_CYSCREEN) } - self.dock.rc.bottom - self.px(62);
        (self.dpi as f32 / 96.)
            .min((unsafe { GetSystemMetrics(SM_CXSCREEN) } - 16) as f32 / w as f32)
            .min(available as f32 / h as f32)
            .max(0.35)
    }
    unsafe fn label(&mut self) {
        if self.tip.is_null() {
            return;
        }
        let k = self.shelf_scale;
        let Some(&(_, x, _, width, _)) = self.shelf_hits.iter().find(|e| e.0 == self.shelf_hover)
        else {
            ShowWindow(self.tip, SW_HIDE);
            return;
        };
        let img = studio::tooltip(
            &self.system,
            &View {
                prefs: self.prefs,
                ..Default::default()
            },
            self.shelf_hover,
            k,
        );
        let (w, h) = (img.width() as i32, img.height() as i32);
        let mut rc = zeroed();
        GetWindowRect(self.shelf, &mut rc);
        let l = (rc.left + ((x + width / 2) as f32 * k) as i32 - w / 2)
            .max(0)
            .min(GetSystemMetrics(SM_CXSCREEN) - w);
        SetWindowRgn(self.tip, CreateRoundRectRgn(0, 0, w + 1, h + 1, h, h), 0);
        SetWindowPos(
            self.tip,
            HWND_TOPMOST,
            l,
            rc.top - h - self.px(7),
            w,
            h,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
        InvalidateRect(self.tip, nil(), 0);
    }
    unsafe fn position_shelf(&mut self) {
        if !self.tip.is_null() {
            ShowWindow(self.tip, SW_HIDE);
        }
        self.shelf_hover = 0;
        self.system.lift = [0.; 24];
        let c = self.system.config;
        let show = c.dock
            && !self.shelf.is_null()
            && (self.system.pins() > 0 || self.system.running() > 0);
        if !show {
            self.manager.taskbar(self.h, false);
        }
        if !show || self.fullscreen {
            if !self.shelf.is_null() {
                ShowWindow(self.shelf, SW_HIDE);
            }
            return;
        }
        let (sw, sh) = (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
        let ww = studio::dock_width(&self.system);
        let k = (self.dpi as f32 / 96.).min((sw - 18) as f32 / ww as f32);
        self.shelf_scale = k;
        let width = (ww as f32 * k).round() as i32;
        let height = ((c.size as f32 + 20.) * k).round() as i32;
        let mut rc: RECT = zeroed();
        SystemParametersInfoW(SPI_GETWORKAREA, 0, (&mut rc as *mut RECT).cast(), 0);
        let bottom = if c.hide || rc.bottom <= 0 {
            sh
        } else {
            rc.bottom
        };
        SetWindowRgn(
            self.shelf,
            CreateRoundRectRgn(0, 0, width + 1, height + 1, height, height),
            0,
        );
        SetWindowPos(
            self.shelf,
            HWND_TOPMOST,
            [9, (sw - width) / 2, sw - width - 9][self.system.personal.align],
            bottom - height - self.px(9),
            width,
            height,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
        self.manager
            .taskbar(self.h, c.hide && IsWindowVisible(self.shelf) != 0);
        InvalidateRect(self.shelf, nil(), 0);
    }
    unsafe fn sync_shell(&mut self, force: bool) {
        let count = self.system.tiles_count;
        let changed = self
            .manager
            .sync(&mut self.system, self.dpi, self.dock.rc.bottom);
        if self.manager.pending_check() && !self.manager.moving() {
            SetTimer(self.h, 9, 300, None);
        }
        if self.manager.moving() {
            SetTimer(
                self.h,
                7,
                if self.system.config.low { 30 } else { 15 },
                None,
            );
        }
        self.manager
            .captions(&self.system, self.dpi, self.dock.rc.bottom);
        if (changed || count != self.system.tiles_count) && self.page == SETTINGS {
            InvalidateRect(self.h, nil(), 0);
        }
        if changed || force {
            if force
                || self.shelf_hits.len()
                    != self.system.pins()
                        + self.system.running().min(7)
                        + if self.system.running() > 7 { 2 } else { 0 }
            {
                self.position_shelf();
            } else if self.system.config.dock && !self.shelf.is_null() {
                InvalidateRect(self.shelf, nil(), 0);
            }
        } else if self.system.config.dock
            && self.system.config.hide
            && !self.shelf.is_null()
            && IsWindowVisible(self.shelf) != 0
        {
            self.manager.taskbar(self.h, true);
        }
        if changed && self.page == SPOT {
            let prev = self.system.selected;
            self.manager.results(&mut self.system);
            self.system.selected = prev.min(self.system.results.len().saturating_sub(1));
            InvalidateRect(self.h, nil(), 0);
        }
    }
    unsafe fn apply_desktop(&mut self) {
        let c = self.system.config;
        self.manager.bindings(self.h, &mut self.system);
        let _ = self.color_tx.send(c.wallpaper);
        self.sync_shell(true);
        self.apply_glass();
    }
    unsafe fn apply_glass(&mut self) {
        let on = self.system.config.glass;
        let dark = self.prefs[4] != 1;
        self.frost[0] = wm::glass(self.dock.hwnd, on, dark);
        self.frost[1] = wm::glass(self.h, on && self.wide() && self.page != POWER, dark);
        self.frost[2] = wm::glass(self.shelf, on && self.system.config.dock, dark);
    }
    unsafe fn draw_shelf(&mut self, dc: HDC) {
        let v = View {
            prefs: self.prefs,
            hover: self.shelf_hover,
            ..Default::default()
        };
        let (mut img, hits) = studio::shelf(&v, &self.system, self.shelf_scale);
        if self.frost[2] {
            studio::tint(&mut img, self.system.light);
        }
        self.shelf_hits = hits;
        Self::blit(dc, img, 0, 0);
        let k = self.shelf_scale;
        for &(id, x, _, width, _) in &self.shelf_hits {
            let (icon, lift) = match id {
                420..=426 => {
                    let i = (id - 420) as usize;
                    (
                        self.system.icons.get(i + self.system.first),
                        self.system.lift[5 + i],
                    )
                }
                600..=611 => {
                    let i = (id - 600) as usize;
                    (self.system.pin_icons.get(i), self.system.lift[12 + i])
                }
                _ => continue,
            };
            let Some(&icon) = icon.filter(|&&i| i != 0) else {
                continue;
            };
            let n = (self.system.config.size as f32 * (0.68 + 0.09 * lift) * k).round() as i32;
            let x = (x + width / 2) as f32 * k;
            let y = (self.system.config.size as f32 + 20.) * k / 2. - 5. * lift * k;
            DrawIconEx(
                dc,
                x.round() as i32 - n / 2,
                y.round() as i32 - n / 2,
                icon as _,
                n,
                n,
                0,
                nil(),
                DI_NORMAL,
            );
        }
    }
    unsafe fn arrange(&mut self) {
        if self.bar() {
            self.dock
                .place(self.px(shell::bar_h(&self.prefs)), self.prefs[2] == 0);
        } else {
            self.dock.remove();
            self.dock.rc = zeroed();
        }
    }
    fn size(&self) -> (i32, i32) {
        if self.wide() {
            return shell::extent(self.page);
        }

        skin::size(self.page, self.banner.is_some(), &self.prefs)
    }
    unsafe fn finish_fade(&mut self) {
        if self.reveal.take().is_some() {
            KillTimer(self.h, 2);
            SetLayeredWindowAttributes(self.h, 0, 255, LWA_ALPHA);
            SetWindowLongW(
                self.h,
                GWL_EXSTYLE,
                GetWindowLongW(self.h, GWL_EXSTYLE) & !(WS_EX_LAYERED as i32),
            );
            InvalidateRect(self.h, nil(), 0);
        }
    }
    unsafe fn fade(&mut self) {
        if let Some(start) = self.reveal {
            let v = config::transition(
                start.elapsed().as_secs_f32() * 1000.,
                self.system.personal.speed,
            );
            if v >= 1. {
                self.finish_fade();
            } else {
                SetLayeredWindowAttributes(self.h, 0, 10 + (245. * v) as u8, LWA_ALPHA);
            }
        }
    }
    unsafe fn lift(&mut self) {
        let dt = self.lift_time.elapsed().as_secs_f32();
        self.lift_time = Instant::now();
        let factor = if self.system.config.motion && self.system.personal.speed > 0 {
            1. - (-dt / 0.055).exp()
        } else {
            1.
        };
        let mut settled = true;
        for (i, n) in self.system.lift.iter_mut().enumerate() {
            let id = if i < 5 {
                [
                    if self.system.config.spot { SPOT } else { DASH },
                    450,
                    MEDIA,
                    4,
                    SETTINGS,
                ][i]
            } else if i < 12 {
                415 + i as i32
            } else {
                588 + i as i32
            };
            let goal = if id == self.shelf_hover { 1. } else { 0. };
            *n += (goal - *n) * factor;
            if (*n - goal).abs() < 0.015 {
                *n = goal;
            } else {
                settled = false;
            }
        }
        if settled {
            KillTimer(self.shelf, 6);
        }
        InvalidateRect(self.shelf, nil(), 0);
    }
    unsafe fn animate_dock(&mut self) {
        self.lift_time = Instant::now();
        SetTimer(
            self.shelf,
            6,
            if self.system.config.low { 32 } else { 15 },
            None,
        );
    }
    unsafe fn clip(&mut self) {
        let (w, h) = self.size();
        let (x, y) = self.dimensions(w, h);
        let r = if self.wide() {
            (52. * self.scale()).round() as i32
        } else {
            self.px(if self.page == 0 { h } else { 60 })
        };
        let (inset, bottom) = (0, y);
        let region = CreateRoundRectRgn(
            inset,
            if self.prefs[0] == 1 && !self.wide() {
                -r
            } else {
                0
            },
            x - inset + 1,
            bottom + 1,
            r,
            r,
        );
        if SetWindowRgn(self.h, region, 0) == 0 {
            DeleteObject(region);
        }
        InvalidateRect(self.h, nil(), 0);
    }
    fn dimensions(&self, w: i32, h: i32) -> (i32, i32) {
        if self.wide() {
            let k = self.scale();
            ((w as f32 * k).round() as i32, (h as f32 * k).round() as i32)
        } else {
            (self.px(w), self.px(h))
        }
    }
    unsafe fn layout(&mut self) {
        self.system.light = self.prefs[4] == 1;
        if self.system.config.glass {
            self.apply_glass();
        }
        if self.system.config.dock && !self.shelf.is_null() {
            InvalidateRect(self.shelf, nil(), 0);
        }
        InvalidateRect(self.dock.hwnd, nil(), 0);
        if self.page == POWER {
            self.hits.clear();
            self.hover = 0;
            self.finish_fade();
            KillTimer(self.h, 2);
            ShowWindow(self.edit, SW_HIDE);
            ShowWindow(self.city_edit, SW_HIDE);
            let width = GetSystemMetrics(SM_CXSCREEN);
            let height = GetSystemMetrics(SM_CYSCREEN);
            let k = self.scale();
            self.system.screen = (
                (width as f32 / k).ceil() as i32,
                (height as f32 / k).ceil() as i32,
            );
            SetWindowRgn(self.h, nil(), 0);
            SetWindowPos(self.h, HWND_TOPMOST, 0, 0, width, height, SWP_SHOWWINDOW);
            SetForegroundWindow(self.h);
            self.activated = GetForegroundWindow() == self.h;
            InvalidateRect(self.h, nil(), 0);
            return;
        }
        if self.bar() && self.page == 0 {
            self.meter.toggle(false);
            KillTimer(self.h, 2);
            KillTimer(self.h, 3);
            KillTimer(self.h, 4);
            self.timed = false;
            self.finish_fade();
            self.activated = false;
            ShowWindow(self.h, SW_HIDE);
            return;
        }

        self.hits.clear();
        self.hover = 0;
        let (width, height) = self.size();
        let (x, y) = self.dimensions(width, height);
        let notch = self.prefs[0] == 1;
        let mut old: RECT = zeroed();
        GetWindowRect(self.h, &mut old);
        let mut animate = 0i32;
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            (&mut animate as *mut i32).cast(),
            0,
        );
        if self.system.config.motion
            && self.system.personal.speed > 0
            && animate != 0
            && self.page != 0
            && (IsWindowVisible(self.h) == 0 || old.bottom - old.top < self.px(100))
        {
            self.reveal = Some(Instant::now());
            SetWindowLongW(
                self.h,
                GWL_EXSTYLE,
                GetWindowLongW(self.h, GWL_EXSTYLE) | WS_EX_LAYERED as i32,
            );
            SetLayeredWindowAttributes(self.h, 0, 10, LWA_ALPHA);
            SetTimer(
                self.h,
                2,
                if self.system.config.low { 25 } else { 15 },
                None,
            );
        }
        self.clip();
        let left = if matches!(self.page, CTRL | CLIPS) {
            GetSystemMetrics(SM_CXSCREEN) - x - self.px(10)
        } else {
            (GetSystemMetrics(SM_CXSCREEN) - x) / 2
        };
        SetWindowPos(
            self.h,
            if self.prefs[2] == 0 {
                HWND_TOPMOST
            } else {
                HWND_NOTOPMOST
            },
            left,
            if matches!(self.page, SETTINGS | SPOT) {
                ((GetSystemMetrics(SM_CYSCREEN) - y) / 2).max(self.dock.rc.bottom + self.px(4))
            } else if self.bar() {
                self.dock.rc.bottom + self.px(7)
            } else if notch {
                0
            } else {
                self.px(10)
            },
            x,
            y,
            SWP_NOACTIVATE,
        );
        ShowWindow(self.h, SW_SHOWNOACTIVATE);
        if self.page != 0 {
            SetForegroundWindow(self.h);
            self.activated = GetForegroundWindow() == self.h;
        }
        ShowWindow(
            self.city_edit,
            if self.page == CITY { SW_SHOW } else { SW_HIDE },
        );
        if self.page == CITY {
            let k = self.scale();
            let px = |n: f32| (k * n).round() as i32;
            MoveWindow(self.city_edit, px(23.), px(90.), px(353.), px(37.), 1);
        }
        ShowWindow(self.edit, if self.page == 4 { SW_SHOW } else { SW_HIDE });
        if self.page == 4 {
            let (k, dx, dy) = skin::transform(&self.prefs);
            let f = |i: f32| (k * i).round() as i32;
            MoveWindow(
                self.edit,
                self.px(dx + f(36.)),
                self.px(dy + f(125.)),
                self.px(f(432.)),
                self.px(f(176.)),
                1,
            );
            SetFocus(self.edit);
        } else if self.page == CITY {
            SetFocus(self.city_edit);
        } else if GetForegroundWindow() == self.h {
            SetFocus(self.h);
        }
        InvalidateRect(self.h, nil(), 0);
    }
    fn show(&mut self, a: &str, b: &str) {
        self.banner = Some((Instant::now() + Duration::from_secs(5), a.into(), b.into()));
    }
    fn push(&mut self, a: String, b: String, popup: bool) {
        if popup && self.prefs[5] == 0 {
            self.show(&a, &b)
        }
        self.history.insert(0, (a, b));
        self.history.truncate(50);
        self.scroll = 0;
    }
    unsafe fn save_note(&mut self) {
        let mut buf = vec![0; GetWindowTextLengthW(self.edit) as usize + 1];
        let n = GetWindowTextW(self.edit, buf.as_mut_ptr(), buf.len() as i32);
        let s = String::from_utf16_lossy(&buf[..n as usize]);
        if self.note != s {
            if fs::write(data("notes.tmp"), &s)
                .and_then(|_| fs::rename(data("notes.tmp"), data("notes.txt")))
                .is_ok()
            {
                self.note = s;
                self.status.clear()
            } else {
                self.status = "Save failed".into()
            }
        }
    }
    fn search_now(&mut self) {
        self.revision += 1;
        self.lookup.clear();
        let s = &self.song;
        if s.title.trim().is_empty() {
            return;
        }
        if s.artist.trim().is_empty() {
            self.lookup = "Missing artist name".into();
            return;
        }
        self.lookup = "Searching LRCLIB…".into();
        let _ = self.search.send(Query(
            self.revision,
            s.title.clone(),
            s.artist.clone(),
            s.len,
        ));
    }
    unsafe fn tick(&mut self) {
        if self.system.recording.is_some() && GetForegroundWindow() != self.h {
            self.system.recording = None;
            InvalidateRect(self.h, nil(), 0);
        }
        let size = self.size();
        let mut changed = false;
        self.frame = (self.frame + 1) % 1200;
        if self.page != 0 && self.page != SETTINGS && self.bar() && IsWindowEnabled(self.h) != 0 {
            let fg = GetForegroundWindow();
            if fg == self.h {
                self.activated = true
            } else if self.activated
                && !fg.is_null()
                && fg != self.dock.hwnd
                && self.access.is_none()
            {
                self.action(7, 0);
            }
        }
        if self.system.layout.seconds
            && (self.bar() || self.page == POWER)
            && self.system.second != today().wSecond
        {
            if self.bar() {
                InvalidateRect(self.dock.hwnd, nil(), 0);
            }
            if self.page == POWER {
                InvalidateRect(self.h, nil(), 0);
            }
        }
        let mut update = false;
        while let Ok(rgb) = self.colors.try_recv() {
            if self.system.config.wallpaper && self.system.color != rgb {
                self.system.color = rgb;
                changed = true;
                update = true;
            }
        }
        while let Ok((vol, muted)) = self.volume.try_recv() {
            if self.drag != 144 && (self.system.vol != vol || self.system.muted != muted) {
                self.system.vol = vol;
                self.system.muted = muted;
                changed = true;
            }
        }
        if update || self.frame % (if self.system.config.low { 12 } else { 6 }) == 0 {
            self.sync_shell(update);
        }
        while let Ok(name) = self.networks.try_recv() {
            if name != self.system.network {
                self.system.network = name;
                changed = true;
            }
        }
        if self.frame % 7 == 0 {
            if self.page == CTRL {
                self.system.os_light = actions::light();
            }
            let previous = (self.system.uptime, self.system.battery, self.metrics.ram);
            desktop::status(&mut self.system, &mut self.metrics);
            if self.frame % 210 == 0 && matches!(self.page, DASH | PERF) {
                desktop::storage(&mut self.system);
            }
            if self.frame % 14 == 0
                && (self.page == CTRL || self.bar() && self.system.layout.show[3])
            {
                let _ = self.audio.send(None);
            }
            if self.bar()
                && self.page != POWER
                && (previous != (self.system.uptime, self.system.battery, self.metrics.ram)
                    || today().wSecond <= 1
                    || self.due.is_some())
            {
                InvalidateRect(self.dock.hwnd, nil(), 0);
            }
            changed |= matches!(self.page, DASH | PERF | CTRL);
            if !self.system.city.is_empty()
                && self.last_request.elapsed()
                    >= Duration::from_secs(if self.system.weather_error.is_empty() {
                        1800
                    } else {
                        300
                    })
            {
                let _ = self.weather.send(self.system.city.clone());
                self.last_request = Instant::now();
            }
        }
        while let Ok((city, response)) = self.forecasts.try_recv() {
            if city == self.system.city {
                match response {
                    Ok((temp, cond, place)) => {
                        self.system.weather = temp;
                        self.system.condition = cond;
                        self.system.matched = place;
                        self.system.weather_error.clear();
                    }
                    Err(reason) => {
                        self.system.weather_error = reason.into();
                        if self.system.matched.is_empty() {
                            self.system.weather =
                                if reason.contains("city") || reason.contains("City not") {
                                    "Check city"
                                } else {
                                    "Retry"
                                }
                                .into();
                        }
                    }
                }
                changed = true;
            }
        }
        while let Ok(level) = self.levels.try_recv() {
            self.system.brightness = level;
            changed = true;
        }
        if self.page == 4 && self.frame % 4 == 0 {
            self.save_note()
        }
        if self.banner.as_ref().is_some_and(|b| b.0 <= Instant::now()) {
            self.banner = None;
            changed = true;
        }
        if self.due.is_some() && self.time() == 0 {
            self.due = None;
            self.remaining = self.preset;
            self.push("Timer complete".into(), "Time for a break".into(), false);
            self.show("Timer complete", "Time for a break");
            changed = true;
            if self.prefs[6] == 0 {
                windows_sys::Win32::System::Diagnostics::Debug::MessageBeep(0x40);
            }
        }
        if let Some(op) = &self.access {
            if op.Status().ok() != Some(windows::Foundation::AsyncStatus::Started) {
                if op
                    .GetResults()
                    .is_ok_and(|s| s == UserNotificationListenerAccessStatus::Allowed)
                {
                    self.enable()
                } else {
                    self.status = "Access denied • check Windows permissions".into()
                }
                self.access = None;
                changed = true;
            }
        }
        while let Ok(m) = self.samples.try_recv() {
            self.metrics = m;
            changed |= matches!(self.page, 16 | DASH | PERF);
        }
        while let Ok((id, res)) = self.results.try_recv() {
            if self.revision == id {
                changed = true;
                match res {
                    Ok(lines) => {
                        self.lines = lines;
                        self.lookup.clear()
                    }
                    Err(msg) => self.lookup = msg.into(),
                }
            }
        }
        while let Ok(ev) = self.rx.try_recv() {
            match ev {
                Event::Music(mut s) => {
                    let track = s.title != self.song.title
                        || s.artist != self.song.artist
                        || s.album != self.song.album;
                    changed |= track
                        || self.song.playing != s.playing
                        || !std::sync::Arc::ptr_eq(&s.art, &self.song.art) && !s.art.is_empty()
                        || (matches!(self.page, 1 | MEDIA | 24)
                            && !s.playing
                            && self.song.pos != s.pos);
                    self.system.album = s.album.clone();
                    if s.playing {
                        if let Some(t) = s.sampled {
                            s.pos += t.elapsed().as_millis() as i64;
                        }
                        if !track && self.song.playing {
                            s.pos = if s.raw == self.song.raw
                                || (s.stamp > 0 && s.stamp < self.song.stamp)
                            {
                                self.pos()
                            } else {
                                crate::features::reconcile(self.pos(), s.pos)
                            };
                        }
                    }
                    self.song = s;
                    self.sample = Instant::now();
                    if track {
                        self.system.calibrating = false;
                        self.system.track_ms =
                            fs::read_to_string(data(&(key(&self.song) + ".sync")))
                                .ok()
                                .and_then(|v| v.parse::<i32>().ok())
                                .unwrap_or_default()
                                .clamp(-60000, 60000);
                        if self.page == 24 {
                            self.page = 1;
                        }
                        self.revision += 1;
                        self.lookup.clear();
                        if matches!(self.page, 1 | MEDIA) {
                            self.status.clear();
                        }
                        self.lines = crate::lyrics(
                            &fs::read_to_string(data(&key(&self.song))).unwrap_or_default(),
                        );
                        if self.lines.is_empty() && self.prefs[14] == 0 {
                            self.search_now();
                        }
                    }
                }
                Event::Alerts(rows) if self.prefs[3] == 1 => {
                    let prev = self.seen;
                    for (t, a, b) in rows {
                        if t > prev {
                            changed = true;
                            self.push(a, b, prev > 0);
                            self.seen = t;
                        }
                    }
                    self.seen = self.seen.max(1);
                }
                Event::Disabled if self.prefs[3] == 1 => {
                    self.prefs[3] = 0;
                    self.status = "Register the package and allow access".into();
                    let _ = self.tx.send(Command::Listen(false));
                    self.save();
                }
                _ => {}
            }
        }
        if changed && self.bar() {
            InvalidateRect(self.dock.hwnd, nil(), 0);
        }
        if self.size() != size {
            self.layout()
        }
        if self.page == POWER {
            if self.frame % 7 == 0 && today().wSecond <= 1 {
                InvalidateRect(self.h, nil(), 0);
            }
            return;
        }
        if changed
            || (matches!(self.page, 1 | 24 | DASH | MEDIA)
                && self.song.playing
                && self.frame % 4 == 0)
            || (self.due.is_some() && self.frame % 6 == 0)
            || self.frame % 7 == 0 && today().wSecond <= 1
        {
            InvalidateRect(self.h, nil(), 0);
        }
    }
    fn save(&self) {
        let _ = fs::write(data("settings"), self.prefs);
    }
    fn enable(&mut self) {
        self.prefs[3] = 1;
        self.status.clear();
        self.save();
        let _ = self.tx.send(Command::Listen(true));
    }
    fn save_personal(&mut self) {
        let tmp = data("personal.tmp");
        if fs::write(&tmp, self.system.personal.encode())
            .and_then(|_| fs::rename(tmp, data("personal.json")))
            .is_err()
        {
            self.system.notice = "Could not save your desktop preferences.".into();
        }
    }
    fn save_desktop(&mut self) {
        if fs::write(data("desktop.bin"), self.system.config.bytes()).is_err() {
            self.system.notice = "Could not save desktop settings.".into();
        }
    }
    unsafe fn add_pin(&mut self, path: PathBuf) {
        match self.system.personal.pin(path) {
            Ok(()) => {
                self.system.pin_page = (self.system.personal.apps.len() - 1) / 5;
                self.system.notice = if self.system.config.dock {
                    "Pinned to dock."
                } else {
                    "Pinned. Enable Show dock in Dock & Spotlight to see it."
                }
                .into();
                self.save_personal();
                self.sync_shell(true);
            }
            Err(msg) => self.system.notice = msg.into(),
        }
        InvalidateRect(self.h, nil(), 0);
    }
    unsafe fn rebind(&mut self, key: crate::personal::Chord) {
        let Some(i) = self.system.recording.take() else {
            return;
        };
        let prev = self.system.personal.keys;
        self.system.notice.clear();
        if key.1 != 27 {
            match self.system.personal.assign(i, key) {
                Err(msg) => self.system.notice = msg.into(),
                Ok(()) => {
                    self.manager.bindings(self.h, &mut self.system);
                    if !self.system.registered[i] {
                        self.system.personal.keys = prev;
                        self.manager.bindings(self.h, &mut self.system);
                        self.system.notice =
                            "Windows declined this shortcut. Your previous key was kept.".into();
                    } else {
                        self.system.notice =
                            format!("{} now uses {}.", crate::personal::ACTIONS[i], key.label());
                        self.save_personal();
                    }
                }
            }
        }
        InvalidateRect(self.h, nil(), 0);
    }
    unsafe fn shortcut(&mut self, id: usize) {
        if self.system.recording.is_some() {
            let chord = if id == 8 {
                crate::personal::Chord(8, 32)
            } else if let Some(k) = self.system.personal.keys.get(id.wrapping_sub(1)) {
                *k
            } else {
                return;
            };
            self.rebind(chord);
            return;
        }
        match id {
            1 | 2 | 8 => {
                let target = if id == 1 { SETTINGS } else { SPOT };
                if self.page == target && GetForegroundWindow() == self.h {
                    self.action(7, 0);
                } else {
                    self.action(target, 0);
                }
            }
            3 => self.action(349, 0),
            4 | 5 => {
                if self.manager.focus_action(GetForegroundWindow(), id == 5) {
                    self.sync_shell(false);
                }
            }
            6 => self.action(501, 0),
            7 => {
                self.system.config.change(348);
                self.save_desktop();
                self.action(349, 0);
            }
            _ => {}
        }
    }
    unsafe fn arrange_once(&mut self) {
        self.system.notice.clear();
        self.manager
            .prepare(self.system.personal.include_max, self.system.solo);
        if self.manager.waiting > 0 {
            SetTimer(self.h, 8, 55, None);
        } else {
            self.sync_shell(false);
        }
        InvalidateRect(self.h, nil(), 0);
    }
    unsafe fn shelf_menu(&mut self, target: i32) {
        let built_in = match target {
            SPOT | DASH => Some(0),
            450 => Some(1),
            MEDIA => Some(2),
            4 => Some(3),
            SETTINGS => Some(4),
            _ => None,
        };
        let custom = (600..=611).contains(&target);
        let win = if (420..=426).contains(&target) {
            self.manager
                .windows
                .get(self.system.first + (target - 420) as usize)
                .copied()
                .map(|n| n as HWND)
        } else {
            None
        };
        let path = win.and_then(|h| wm::executable(h));
        let menu = CreatePopupMenu();
        if menu.is_null() {
            return;
        }
        let item = |id, label: &str| {
            AppendMenuW(menu, MF_STRING, id, w(label).as_ptr());
        };
        if custom || built_in.is_some() {
            item(1, "Unpin from dock");
        }
        if custom {
            if target > 600 {
                item(5, "Move left");
            }
            if ((target - 600) as usize) + 1 < self.system.personal.apps.len() {
                item(6, "Move right");
            }
        }
        if let Some(path) = &path {
            if self.system.personal.find(path).is_some() {
                item(7, "Unpin from dock");
            } else {
                item(8, "Pin this app");
            }
        }
        if win.is_some() {
            item(9, "Float / tile");
            item(10, "Make first tile");
        }
        item(3, "Pin application…");
        item(4, "Manage pins");
        item(2, "Dock settings");
        let mut pt = zeroed();
        GetCursorPos(&mut pt);
        let choice = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_NONOTIFY,
            pt.x,
            pt.y,
            0,
            self.shelf,
            nil(),
        );
        DestroyMenu(menu);
        match choice {
            1 => self.action(built_in.map_or(target + 60, |i| 460 + i), 0),
            2 => self.action(312, 0),
            3 => {
                self.action(319, 0);
                self.action(508, 0);
            }
            4 => self.action(319, 0),
            5 => self.action(target + 20, 0),
            6 => self.action(target + 40, 0),
            7 => {
                if let Some(i) = path.as_ref().and_then(|p| self.system.personal.find(p)) {
                    self.action(660 + i as i32, 0);
                }
            }
            8 => {
                if let Some(path) = path {
                    self.add_pin(path);
                    if self.system.notice != "Pinned to dock." {
                        let msg = self.system.notice.clone();
                        self.action(319, 0);
                        self.system.notice = msg;
                    }
                }
            }
            9 | 10 => {
                if let Some(h) = win {
                    if self.manager.focus_action(h, choice == 10) {
                        self.sync_shell(false);
                    }
                }
            }
            _ => {}
        }
    }

    unsafe fn action(&mut self, id: i32, x: i32) {
        if self.page == 4 {
            self.save_note()
        }
        let old_page = self.page;
        self.system.recording = None;
        match id {
            DASH..=CITY | POWER | CUSTOM | CLIPS | SETTINGS | SPOT => {
                if id == SPOT {
                    if !self.system.config.spot {
                        return;
                    }
                    self.system.notice.clear();
                    self.system.query.clear();
                    self.manager.results(&mut self.system);
                }

                self.system.pending = None;
                self.system.problem.clear();
                if id == CTRL {
                    self.system.os_light = actions::light();
                }
                if id == CLIPS {
                    self.system.clips.message.clear();
                }
                self.page = id;
                self.status.clear();
                if id == CTRL {
                    let _ = self.display.send(None);
                    let _ = self.audio.send(None);
                }
                if id == CITY {
                    SetWindowTextW(self.city_edit, w(&self.system.city).as_ptr());
                }
                if matches!(id, DASH | PERF) {
                    desktop::storage(&mut self.system);
                }
            }
            527 => {
                self.system.section = 11;
                self.system.window_page = 0;
                self.system.notice.clear();
                self.sync_shell(false);
                InvalidateRect(self.h, nil(), 0);
                return;
            }
            530..=537 if self.system.section == 11 => {
                match id {
                    536 => self.system.window_page = self.system.window_page.saturating_sub(1),
                    537 => self.system.window_page += 1,
                    _ => self.manager.select_window(
                        self.system.window_page * 6 + (id - 530) as usize,
                        &self.system,
                    ),
                }
                self.sync_shell(false);
                InvalidateRect(self.h, nil(), 0);
                return;
            }
            501 => {
                self.manager.restore();
                self.system.config.tile = false;
                self.system.tiles_count = 0;
                self.system.tile_info =
                    "Original positions restored. Automatic tiling is off.".into();
                self.save_desktop();
                self.sync_shell(false);
                InvalidateRect(self.h, nil(), 0);
                return;
            }
            508 => {
                PostMessageW(self.h, WM_APP + 1, 0, 0);
                return;
            }
            510..=516 => {
                let i = (id - 510) as usize;
                self.system.notice.clear();
                if i == 1 && !self.system.config.spot {
                    self.system.notice = "Turn on Spotlight in Dock & Spotlight first.".into();
                } else {
                    self.system.recording = Some(i);
                    SetFocus(self.h);
                }
                InvalidateRect(self.h, nil(), 0);
                return;
            }
            519 => {
                self.manager.bindings(self.h, &mut self.system);
                let count = self.system.personal.repair(
                    &mut self.system.registered,
                    self.system.config.spot,
                    |i, chord| {
                        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
                            RegisterHotKey, MOD_NOREPEAT,
                        };
                        RegisterHotKey(nil(), i as i32 + 1, chord.0 | MOD_NOREPEAT, chord.1) != 0
                    },
                );
                let missing = self
                    .system
                    .registered
                    .iter()
                    .enumerate()
                    .any(|(i, &on)| !on && (i != 1 || self.system.config.spot));
                self.system.notice = if missing {
                    "Some shortcuts are still unavailable. Click those actions to choose keys."
                        .into()
                } else if count > 0 {
                    format!("Reassigned {count} shortcut(s). New combinations are shown above.")
                } else {
                    "No active shortcut conflicts.".into()
                };
                if count > 0 {
                    self.save_personal();
                }
                InvalidateRect(self.h, nil(), 0);
                return;
            }
            517 | 518 => {
                self.system.notice.clear();
                if id == 518 {
                    self.system.personal.keys = crate::personal::DEFAULTS;
                    self.save_personal();
                }
                self.manager.bindings(self.h, &mut self.system);
                InvalidateRect(self.h, nil(), 0);
                return;
            }
            600..=611 => {
                if let Some(path) = self.system.personal.apps.get((id - 600) as usize).cloned() {
                    self.action(7, 0);
                    if !wm::launch(&path) {
                        self.action(319, 0);
                        self.system.notice="Windows could not launch this app. Check its location or pin it again.".into();
                    }
                }
                return;
            }
            680..=686 if self.page == SPOT => {
                if let Some(config::Entry(_, Target::File(path))) = self
                    .system
                    .results
                    .get((id - 680) as usize)
                    .and_then(|i| self.system.entries.get(*i))
                {
                    if let Some(i) = self.system.personal.find(path) {
                        self.action(660 + i as i32, 0);
                    } else {
                        self.add_pin(path.clone());
                    }
                }
                return;
            }
            502..=507 | 520..=526 | 620..=631 | 640..=651 | 660..=671 => {
                self.system.notice.clear();
                let p = &mut self.system.personal;
                let len = p.apps.len();
                match id {
                    502 => p.running ^= true,
                    503 => p.spacing = (p.spacing - 2).max(0),
                    504 => p.spacing = (p.spacing + 2).min(20),
                    505..=507 => p.align = (id - 505) as usize,
                    520 => p.speed = (p.speed - 20).max(0),
                    521 => p.speed = (p.speed + 20).min(400),
                    522 => self.system.pin_page = self.system.pin_page.saturating_sub(1),
                    523 => self.system.pin_page += 1,
                    524 => {
                        p.titles ^= true;
                        self.manager.force = self.system.tiles_count > 0;
                    }
                    525 => p.include_max ^= true,
                    526 => p.drag_free ^= true,
                    620..=631 | 640..=651 | 660..=671 => {
                        let i = ((id - 620) % 20) as usize;
                        if i >= len {
                            return;
                        }
                        if id >= 660 {
                            p.apps.remove(i);
                            self.system.notice = "Unpinned from dock.".into();
                        } else {
                            let j = if id < 640 {
                                i.saturating_sub(1)
                            } else {
                                (i + 1).min(len - 1)
                            };
                            p.apps.swap(i, j);
                            self.system.pin_page = j / 5;
                        }
                    }
                    _ => {}
                }
                self.system.pin_page = self.system.pin_page.min(p.apps.len().saturating_sub(1) / 5);
                if !matches!(id, 522 | 523) {
                    self.save_personal();
                }
                self.sync_shell(true);
                InvalidateRect(self.h, nil(), 0);
                return;
            }

            460..=465 | 483 | 485 => {
                match id {
                    460..=464 => self.system.removed ^= 1 << (id - 460),
                    465 => self.system.removed = 0,
                    483 => self.system.solo ^= true,
                    _ => self.system.prefer_alt ^= true,
                }
                if fs::write(
                    data("options.bin"),
                    [
                        self.system.removed,
                        self.system.solo as u8,
                        self.system.prefer_alt as u8,
                    ],
                )
                .is_err()
                {
                    self.system.notice = "Could not save options".into();
                }
                self.manager.bindings(self.h, &mut self.system);
                self.manager.force |= id == 483 && self.system.config.tile;
                self.sync_shell(true);
                InvalidateRect(self.h, nil(), 0);
                return;
            }
            480..=482 | 484 => {
                self.system.notice.clear();
                if id == 484 {
                    self.manager.reset_floating();
                } else {
                    self.system.config.layout = (id - 480) as u8;
                    self.save_desktop();
                    self.manager.force = self.system.config.tile;
                }
                self.sync_shell(false);
                InvalidateRect(self.h, nil(), 0);
                return;
            }
            470..=473 if self.page == MEDIA => {
                if id == 473 {
                    self.system.calibrating ^= true;
                } else {
                    self.system.calibrating = false;
                    self.save_timing(match id {
                        470 => self.system.track_ms - 100,
                        471 => self.system.track_ms + 100,
                        _ => 0,
                    });
                }
                InvalidateRect(self.h, nil(), 0);
                return;
            }
            310..=319 | 500 => {
                self.system.notice.clear();
                self.status.clear();
                self.system.section = if id == 500 { 10 } else { (id - 310) as usize };
                self.page = SETTINGS;
            }
            320..=349 => {
                if id == 349 {
                    self.arrange_once();
                    return;
                }
                let was = self.system.config;
                self.system.config.change(id);
                if self.system.config != was {
                    if (320..=322).contains(&id) && self.system.config.profile != was.profile {
                        self.manager.restore();
                        self.system.tile_info.clear();
                    }
                    if fs::write(data("desktop.bin"), self.system.config.bytes()).is_err() {
                        self.system.notice = "Settings could not be saved.".into();
                    }
                    if (320..=322).contains(&id) {
                        self.prefs[15] = 0;
                        self.save();
                        self.arrange();
                    }
                    if self.system.config.low != was.low {
                        KillTimer(self.h, 3);
                        KillTimer(self.h, 4);
                        self.timed = false;
                        self.meter.toggle(false);
                    }
                    if matches!(id,320..=322|330|331|332|335..=338) {
                        self.apply_desktop();
                    } else if matches!(id, 340..=348) {
                        self.sync_shell(matches!(id, 346 | 347));
                    }
                    if !self.system.config.motion {
                        self.finish_fade();
                    }
                }
            }
            400..=406 if self.page == SPOT => {
                if let Some(entry) = self
                    .system
                    .results
                    .get((id - 400) as usize)
                    .and_then(|i| self.system.entries.get(*i))
                {
                    let target = entry.1.clone();
                    match target {
                        Target::Action(a) => self.action(a, 0),
                        other => {
                            self.action(7, 0);
                            wm::open(other);
                        }
                    }
                }
                return;
            }
            420..=426 => {
                if let Some(&h) = self
                    .manager
                    .windows
                    .get(self.system.first + (id - 420) as usize)
                {
                    if self.pressed.take() != Some(h) {
                        return;
                    }
                    if GetForegroundWindow() == h as HWND {
                        ShowWindowAsync(h as HWND, SW_MINIMIZE);
                        return;
                    }
                    self.action(7, 0);
                    wm::open(Target::Window(h));
                }
                return;
            }
            428 | 429 => {
                if !self.tip.is_null() {
                    ShowWindow(self.tip, SW_HIDE);
                }
                let end = self.system.windows.len().saturating_sub(7);
                let pos = self.system.first;
                self.system.first = if id == 428 {
                    if pos == 0 {
                        end
                    } else {
                        pos.saturating_sub(7)
                    }
                } else if pos == end {
                    0
                } else {
                    (pos + 7).min(end)
                };
                InvalidateRect(self.shelf, nil(), 0);
                return;
            }
            450 => {
                self.action(7, 0);
                wm::explorer();
                return;
            }
            136 => {
                let _ = self.tx.send(Command::Seek(
                    self.song.len * (x - 277).clamp(0, 218) as i64 / 218,
                ));
                return;
            }
            140 | 141 | 143 | 147..=148 => {
                self.action(7, 0);
                desktop::shortcut(id);
                return;
            }
            142 => {
                let light = !actions::light();
                if actions::theme(light) {
                    self.system.os_light = light;
                    self.system.problem.clear();
                } else {
                    self.system.problem = "Could not change Windows colors".into();
                }
            }
            160..=164 if self.page == POWER => {
                self.system.pending = Some(id - 160);
                self.system.problem.clear();
            }
            165 if self.page == POWER => {
                if let Some(choice) = self.system.pending.take() {
                    if actions::execute(choice) {
                        self.action(7, 0);
                        return;
                    }
                    self.system.problem = "Windows could not perform this action".into();
                }
            }
            166 => self.system.pending = None,
            170..=173 | 180..=189 if self.page == CLIPS => {
                let clips = &mut self.system.clips;
                clips.message.clear();
                match id {
                    170 => {
                        let start = !clips.enabled;
                        clips.enabled = actions::listen(self.h, start);
                        if start && !clips.enabled {
                            clips.message = "Clipboard unavailable".into();
                        }
                    }
                    171 => {
                        clips.items.clear();
                        clips.first = 0;
                    }
                    172 => clips.first = clips.first.saturating_sub(5),
                    173 if clips.first + 5 < clips.items.len() => clips.first += 5,
                    180..=184 => {
                        if let Some(text) = clips.items.get(clips.first + (id - 180) as usize) {
                            clips.message = if actions::copy(self.h, text) {
                                "Copied to Windows clipboard"
                            } else {
                                "Clipboard busy. Try again."
                            }
                            .into();
                        }
                    }
                    185..=189 => clips.remove(clips.first + (id - 185) as usize),
                    _ => {}
                }
            }
            200..=242 if matches!(self.page, CUSTOM | SETTINGS) => {
                self.system.layout.change(id);
                let _ = fs::write(data("layout.bin"), self.system.layout.encode());
            }
            155 => {
                self.prefs[4] ^= 1;
            }
            144..=146 => {
                let n = ((x - 74).clamp(0, 203) * 100 + 101) / 203;
                if id == 145 {
                    self.system.brightness = Some(n as u32);
                    let _ = self.display.send(Some(n as u32));
                } else {
                    if id != 146 {
                        self.system.vol = Some(n as u32);
                        self.system.muted = false;
                    }
                    let _ = self.audio.send(Some(if id == 146 { -1 } else { n }));
                }
                InvalidateRect(self.h, nil(), 0);
                InvalidateRect(self.dock.hwnd, nil(), 0);
                return;
            }
            150 | 151 => {
                let mut buf = [0u16; 96];
                let n = GetWindowTextW(self.city_edit, buf.as_mut_ptr(), 96);
                let name = if id == 150 {
                    String::new()
                } else {
                    String::from_utf16_lossy(&buf[..n as usize])
                        .trim()
                        .to_owned()
                };
                self.system.city = name.clone();
                let _ = fs::write(data("city.txt"), &name);
                self.system.weather.clear();
                self.system.condition.clear();
                self.system.weather_error.clear();
                self.system.matched.clear();
                if !name.is_empty() {
                    self.system.weather = "…".into();
                    let _ = self.weather.send(name);
                    self.last_request = Instant::now();
                }
                self.page = DASH;
            }
            153 => {
                self.prefs[15] ^= 1;
                self.arrange();
            }
            1..=6 | 16..=18 => {
                self.page = id;
                if id <= 5 || id == 16 {
                    self.last = id
                }
                self.status.clear();
                self.banner = None;
            }
            7 => {
                self.system.pending = None;
                self.page = 0;
                self.banner = None;
            }
            8 => {
                self.page = if self.banner.is_some() { 2 } else { self.last };
                self.banner = None;
            }
            9 => {
                PostQuitMessage(0);
                return;
            }
            10..=13 => {
                let _ = self.tx.send(match id {
                    10 => Command::Back,
                    11 => Command::Play,
                    12 => Command::Next,
                    _ => Command::Seek(self.song.len * (x - 84).clamp(0, 336) as i64 / 336),
                });
                return;
            }
            14 => {
                PostMessageW(self.h, WM_APP, 0, 0);
                return;
            }
            24 => self.page = 24,
            107..=113 => {
                let offset = self.system.timing() as i64;

                let k = self.lyric_index;
                if let Some((ms, _)) = self.lines.get((k + id - 110) as usize) {
                    if self.page == MEDIA && self.system.calibrating {
                        let shift =
                            crate::features::align(*ms, self.pos(), self.system.layout.offset);
                        self.save_timing(shift);
                        self.system.calibrating = false;
                        InvalidateRect(self.h, nil(), 0);
                    } else {
                        let _ = self.tx.send(Command::Seek((*ms - offset).max(0)));
                    }
                }
                return;
            }
            19 => {
                self.status.clear();
                self.search_now();
            }
            15 => {
                self.revision += 1;
                self.lookup.clear();
                self.lines.clear();
                let _ = fs::remove_file(data(&key(&self.song)));
            }
            20 => {
                if self.prefs[3] == 1 {
                    self.prefs[3] = 0;
                    let _ = self.tx.send(Command::Listen(false));
                    self.status.clear();
                } else if self.access.is_none() {
                    match UserNotificationListener::Current().and_then(|l| l.RequestAccessAsync()) {
                        Ok(op) => {
                            self.access = Some(op);
                            self.status = "Waiting for Windows…".into()
                        }
                        Err(_) => self.status = "Run Register.cmd first • see README".into(),
                    }
                }
            }
            21 => {
                self.history.clear();
                self.scroll = 0
            }
            22 => self.scroll = self.scroll.saturating_sub(4),
            23 => {
                if self.scroll + 4 < self.history.len() {
                    self.scroll += 4
                }
            }
            30..=33 => {
                self.preset = [5, 15, 25, 60][(id - 30) as usize] * 60000;
                self.remaining = self.preset;
                self.due = None
            }
            34 => {
                if self.due.is_some() {
                    self.remaining = self.time();
                    self.due = None
                } else {
                    self.due = Some(Instant::now() + Duration::from_millis(self.remaining as u64))
                }
            }
            35 => {
                self.due = None;
                self.remaining = self.preset
            }
            36 | 37 => {
                self.preset =
                    (self.preset + if id == 36 { -60000 } else { 60000 }).clamp(60000, 59940000);
                self.due = None;
                self.remaining = self.preset
            }
            50 => self.month = (self.month - 1).max(-1200),
            51 => self.month = 0,
            52 => self.month = (self.month + 1).min(1200),
            80..=87 => {
                self.prefs[4] = 0;
                self.prefs[8] = (id - 80) as u8;
                self.prefs[1] = 6;
                self.prefs[9] = 0;
            }
            88 => {
                self.prefs[4] = 0;
                self.prefs[9] ^= 1;
            }
            89 => {
                self.prefs[14] ^= 1;
                self.revision += 1;
                self.lookup.clear();
                if self.prefs[14] == 0 && self.lines.is_empty() {
                    self.search_now()
                }
            }
            90..=97 => {
                let i = ((id - 90) / 2) as usize;
                let p = &mut self.prefs[10 + i];
                *p = if id % 2 == 0 {
                    p.saturating_sub(1)
                } else {
                    (*p + 1).min([42, 26, 24, 19][i])
                }
            }
            98 | 99 | 101 => self.prefs[10..14].copy_from_slice(&match id {
                98 => [0, 2, 0, 0],
                99 => [18, 5, 6, 6],
                _ => [30, 12, 16, 14],
            }),
            70..=76 => self.prefs[1] = (id - 70) as u8,
            60..=67 => {
                let i = (id - 60) as usize;
                self.prefs[i] = (self.prefs[i] + 1) % if i == 1 { 6 } else { 2 };
                if i == 7 {
                    let _ = self.tx.send(Command::Prefer(self.prefs[7] == 0));
                }
            }
            _ => return,
        }
        if self.page != MEDIA {
            self.system.calibrating = false;
        }
        let monitoring = |p| matches!(p, 16 | DASH | PERF);
        if monitoring(old_page) != monitoring(self.page) {
            let _ = self.monitor.send(monitoring(self.page));
        }
        if matches!(id,70..=76|80..=88) && self.system.config.wallpaper {
            self.system.config.wallpaper = false;
            self.system.config.frames = false;
            let _ = fs::write(data("desktop.bin"), self.system.config.bytes());
            self.apply_desktop();
        }
        if self.page == SETTINGS && old_page == SETTINGS && matches!(id,20|62|65..=67|80..=93|155) {
            self.save();
            self.system.light = self.prefs[4] == 1;
            if matches!(id, 62 | 92 | 93) {
                self.arrange();
            }
            if matches!(id, 80..=88 | 155) {
                self.apply_glass();
            }
            InvalidateRect(self.h, nil(), 0);
            InvalidateRect(self.dock.hwnd, nil(), 0);
            if !self.shelf.is_null() {
                InvalidateRect(self.shelf, nil(), 0);
            }
            return;
        }
        if old_page == self.page && matches!(id,160..=166|170..=189|200..=242|310..=349|500) {
            if matches!(id,310..=322|160..=166|500) {
                self.hits.clear();
                self.hover = 0;
            }
            InvalidateRect(self.h, nil(), 0);
            InvalidateRect(self.dock.hwnd, nil(), 0);
            return;
        }
        if self.bar() && matches!(id, 62 | 92..=93 | 98..=99 | 101) {
            self.arrange();
        }
        if matches!(id, 20 | 60..=101 | 155 | 153) {
            self.save();
        }
        self.layout()
    }
}

impl App {
    fn at(&self, x: i32, y: i32) -> i32 {
        self.hits
            .iter()
            .rev()
            .find(|&&(_, l, t, w, h)| x >= l && x < l + w && y >= t && y < t + h)
            .map_or(0, |v| v.0)
    }
    fn moving(&self) -> bool {
        self.system.config.clocks
            && self.song.playing
            && !self.song.title.is_empty()
            && (matches!(self.page, 1 | MEDIA)
                || (!self.bar() && self.page == 0 && self.due.is_none() && self.banner.is_none()))
    }
    unsafe fn highlight(&mut self) {
        if !matches!(self.page, 1 | 24 | MEDIA) || !self.song.playing || self.lines.is_empty() {
            return;
        }
        let pos = self.pos() + self.system.timing() as i64;
        let k = self.lines.partition_point(|x| x.0 <= pos) as i32 - 1;
        if k != self.lyric_index {
            InvalidateRect(self.h, nil(), 0);
            return;
        }
        if self.page == MEDIA {
            if k < 0 {
                return;
            }
            let scale = self.scale();
            let v = View {
                pos,
                len: self.song.len,
                prefs: self.prefs,
                art: &self.song.art,
                lines: &self.lines,
                ..Default::default()
            };
            let mut image = shell::lyric_strip(&v, &self.system, scale);
            if self.frost[1] {
                studio::tint(&mut image, self.system.light);
            }
            let dc = GetDC(self.h);
            if !dc.is_null() {
                Self::blit(
                    dc,
                    image,
                    (526. * scale).round() as i32,
                    (239. * scale).round() as i32,
                );
                ReleaseDC(self.h, dc);
            }
            return;
        }
        let (x, y, s) = skin::active_origin(self.page, &self.prefs, self.dpi as f32 / 96.);
        if let Some(image) = skin::active_layer(
            self.page,
            &self.lines,
            k,
            pos,
            self.song.len,
            s,
            self.wave_color,
            skin::palette(&self.prefs).1,
        ) {
            let dc = GetDC(self.h);
            if !dc.is_null() {
                Self::blit(dc, image, x, y);
                ReleaseDC(self.h, dc);
            }
        }
    }
    unsafe fn motion(&mut self) {
        if !self.moving() {
            return;
        }
        self.meter.step();
        if self.page == MEDIA {
            let k = self.scale();
            let v = View {
                prefs: self.prefs,
                art: &self.song.art,
                playing: true,
                pos: self.pos(),
                len: self.song.len,
                phase: self.meter.phase,
                level: self.meter.envelope,
                ..Default::default()
            };
            let mut img = shell::radial(&v, &self.system, k);
            if self.frost[1] {
                studio::tint(&mut img, self.system.light);
            }
            let dc = GetDC(self.h);
            if !dc.is_null() {
                Self::blit(dc, img, (17. * k).round() as i32, (120. * k).round() as i32);
                ReleaseDC(self.h, dc);
            }
            return;
        }
        let (x, y, w, h) = skin::wave_rect(self.page, &self.prefs, self.dpi as f32 / 96.);
        let image = skin::wave(
            w,
            h,
            self.meter.phase,
            self.meter.envelope,
            self.wave_color,
            skin::palette(&self.prefs).0,
        );
        let dc = GetDC(self.h);
        if !dc.is_null() {
            Self::blit(dc, image, x, y);
            ReleaseDC(self.h, dc);
        }
    }
    unsafe fn draw(&mut self, d: HDC, bar: bool) {
        if !bar {
            let moving = self.moving();
            if self.meter.toggle(moving) {
                if moving {
                    SetTimer(
                        self.h,
                        3,
                        if self.system.config.low { 40 } else { 16 },
                        None,
                    );
                } else {
                    KillTimer(self.h, 3);
                }
            }
            self.wave_color = skin::accent(&self.prefs, &self.song.art);
        }
        let timed =
            matches!(self.page, 1 | 24 | MEDIA) && self.song.playing && !self.lines.is_empty();
        if timed != self.timed {
            self.timed = timed;
            if timed {
                SetTimer(
                    self.h,
                    4,
                    if self.system.config.low { 40 } else { 20 },
                    None,
                );
            } else {
                KillTimer(self.h, 4);
            }
        }
        let t = today();
        self.system.second = t.wSecond;
        let song = &self.song;
        let v = View {
            page: self.page,
            sync: self.system.timing(),
            hover: if bar { self.bar_hover } else { self.hover },
            prefs: self.prefs,
            metrics: self.metrics,
            lookup: &self.lookup,
            title: &song.title,
            artist: &song.artist,
            art: &song.art,
            spotify: song.spotify,
            playing: song.playing,
            pos: self.pos(),
            len: song.len,
            lines: &self.lines,
            history: &self.history,
            scroll: self.scroll,
            banner: self
                .banner
                .as_ref()
                .map(|(_, a, b)| (a.as_str(), b.as_str())),
            status: &self.status,
            time: self.time(),
            running: self.due.is_some(),
            preset: self.preset,
            date: (t.wYear as i32, t.wMonth as i32, t.wDay as i32),
            month: self.month,
            now: &format!("{:02}:{:02}", t.wHour, t.wMinute),
            phase: self.meter.phase,
            level: self.meter.envelope,
        };
        if bar {
            let k = self.dpi as f32 / 96.;
            let width = ((self.dock.rc.right - self.dock.rc.left) as f32 / k).ceil() as i32;
            let (mut img, hits) = shell::bar(&v, &self.system, width, k);
            if self.frost[0] {
                studio::tint(&mut img, self.system.light);
            }
            self.bar_hits = hits;
            Self::blit(d, img, 0, 0);
            return;
        }
        self.lyric_index = v.lines.partition_point(|x| x.0 <= v.pos + v.sync as i64) as i32 - 1;
        if self.wide() {
            let (mut img, hits) = shell::panel(&v, &self.system, self.scale());
            if self.frost[1] {
                studio::tint(&mut img, self.system.light);
            }
            self.hits = hits;
            Self::blit(d, img, 0, 0);
            return;
        }

        let (image, hits) = skin::render(&v, self.dpi as f32 / 96.);
        self.hits = hits;
        Self::blit(d, image, 0, 0);
    }
    unsafe fn blit(d: HDC, mut image: tiny_skia::Pixmap, x: i32, y: i32) {
        let (width, height) = (image.width() as i32, image.height() as i32);
        for px in image.data_mut().chunks_exact_mut(4) {
            px.swap(0, 2);
        }
        let mut info: BITMAPINFO = zeroed();
        let b = &mut info.bmiHeader;
        b.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        b.biWidth = width;
        b.biHeight = -height;
        b.biPlanes = 1;
        b.biBitCount = 32;
        StretchDIBits(
            d,
            x,
            y,
            width,
            height,
            0,
            0,
            width,
            height,
            image.data().as_ptr().cast(),
            &info,
            DIB_RGB_COLORS,
            SRCCOPY,
        );
    }
}
unsafe fn import(h: HWND) {
    let track = APP
        .with(|cell| cell.borrow().as_ref().map(|a| key(&a.song)))
        .unwrap_or_default();
    let mut file = [0u16; 32768];
    let mut dialog: OPENFILENAMEW = zeroed();
    let filter = w("Timed lyrics (*.lrc)\0*.lrc\0");
    dialog.lStructSize = size_of::<OPENFILENAMEW>() as u32;
    dialog.hwndOwner = h;
    dialog.lpstrFilter = filter.as_ptr();
    dialog.lpstrFile = file.as_mut_ptr();
    dialog.nMaxFile = file.len() as u32;
    dialog.Flags = OFN_FILEMUSTEXIST | OFN_NOCHANGEDIR | OFN_DONTADDTORECENT;
    if GetOpenFileNameW(&mut dialog) != 0 {
        let path =
            String::from_utf16_lossy(&file[..file.iter().position(|v| *v == 0).unwrap_or(0)]);
        let input = fs::read_to_string(path).unwrap_or_default();
        let lines = crate::lyrics(&input);
        APP.with(|cell| {
            if let Some(a) = cell.borrow_mut().as_mut() {
                if key(&a.song) != track {
                    a.status = "Track changed • try again".into()
                } else if lines.is_empty() {
                    a.status = "Use a UTF-8 file with [mm:ss] tags".into()
                } else if fs::write(data(&track), input).is_ok() {
                    a.revision += 1;
                    a.lookup.clear();
                    a.lines = lines;
                    a.status.clear()
                } else {
                    a.status = "Could not save lyrics".into()
                }
            }
        });
    }
}
unsafe fn pick_pin(h: HWND) {
    let mut file = [0u16; 32768];
    let mut dialog: OPENFILENAMEW = zeroed();
    let filter = w("Applications and shortcuts\0*.exe;*.lnk\0");
    let title = w("Pin an application to Glimmer");
    dialog.lStructSize = size_of::<OPENFILENAMEW>() as u32;
    dialog.hwndOwner = h;
    dialog.lpstrTitle = title.as_ptr();
    dialog.lpstrFilter = filter.as_ptr();
    dialog.lpstrFile = file.as_mut_ptr();
    dialog.nMaxFile = file.len() as u32;
    dialog.Flags =
        OFN_FILEMUSTEXIST | OFN_NOCHANGEDIR | OFN_DONTADDTORECENT | OFN_NODEREFERENCELINKS;
    if GetOpenFileNameW(&mut dialog) != 0 {
        let path =
            String::from_utf16_lossy(&file[..file.iter().position(|v| *v == 0).unwrap_or(0)]);
        APP.with(|cell| {
            if let Some(a) = cell.borrow_mut().as_mut() {
                a.add_pin(path.into());
            }
        });
    }
}
unsafe extern "system" fn move_event(
    _: HWINEVENTHOOK,
    event: u32,
    h: HWND,
    _: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    let owner = FindWindowW(w("GlimmerOverlay01").as_ptr(), w("Glimmer").as_ptr());
    if !owner.is_null() {
        PostMessageW(owner, WM_APP + 2, event as usize, h as isize);
    }
}
unsafe fn read_chord(vk: u32) -> crate::personal::Chord {
    let mut mods = 0;
    for (k, flag) in [(0x11, 2), (0x12, 1), (0x10, 4), (0x5b, 8), (0x5c, 8)] {
        if GetKeyState(k) < 0 {
            mods |= flag;
        }
    }
    crate::personal::Chord(mods, vk)
}

unsafe extern "system" fn proc(h: HWND, m: u32, wp: usize, lp: isize) -> isize {
    if m == WM_ERASEBKGND {
        return 1;
    }
    if m == WM_APP + 1 {
        pick_pin(h);
        return 0;
    }
    if m == WM_APP {
        import(h);
        return 0;
    }
    let res = APP.with(|cell| {
        let mut guard = cell.try_borrow_mut().ok()?;
        let a = guard.as_mut()?;
        let x = (lp as i16 as i32) * 96 / a.dpi;
        let y = ((lp >> 16) as i16 as i32) * 96 / a.dpi;
        if m == WM_APP + 2 {
            a.manager.drag(
                lp as HWND,
                wp as u32 == EVENT_SYSTEM_MOVESIZESTART,
                a.system.personal.drag_free,
            );
            if wp as u32 == EVENT_SYSTEM_MOVESIZEEND {
                a.sync_shell(false);
            }
            return Some(0);
        }
        if let Some(owner) = a.manager.caption_target(h) {
            let mut r = zeroed();
            GetClientRect(h, &mut r);
            let k = a.dpi as f32 / 96.;
            let width = (r.right as f32 / k).ceil() as i32;
            match m {
                WM_PAINT => {
                    let mut ps = zeroed();
                    let dc = BeginPaint(h, &mut ps);
                    let title = a
                        .manager
                        .windows
                        .iter()
                        .position(|&i| i == owner as isize)
                        .and_then(|i| a.system.windows.get(i))
                        .map_or("Window", String::as_str);
                    let img = studio::caption(
                        &View {
                            prefs: a.prefs,
                            ..Default::default()
                        },
                        &a.system,
                        title,
                        width,
                        k,
                        GetForegroundWindow() == owner,
                    );
                    blit(dc, img, 0, 0);
                    EndPaint(h, &ps);
                }
                WM_LBUTTONDOWN => {
                    let button = studio::caption_hit(width, x);
                    a.caption_press = Some((owner, button));
                    if button == 0 {
                        SetForegroundWindow(owner);
                        PostMessageW(
                            owner,
                            WM_NCLBUTTONDOWN,
                            HTCAPTION as _,
                            GetMessagePos() as isize,
                        );
                    }
                }
                WM_LBUTTONUP
                    if a.caption_press.take() == Some((owner, studio::caption_hit(width, x))) =>
                {
                    match studio::caption_hit(width, x) {
                        1 => {
                            a.manager.focus_action(owner, false);
                            a.sync_shell(false);
                        }
                        2 => {
                            ShowWindowAsync(owner, SW_MINIMIZE);
                            ShowWindow(h, SW_HIDE);
                        }
                        3 => {
                            ShowWindowAsync(owner, SW_MAXIMIZE);
                            ShowWindow(h, SW_HIDE);
                        }
                        4 => {
                            PostMessageW(owner, WM_CLOSE, 0, 0);
                        }
                        _ => {
                            SetForegroundWindow(owner);
                        }
                    }
                }
                WM_MOUSEMOVE => {
                    SetCursor(LoadCursorW(nil(), IDC_HAND));
                }
                WM_CLOSE => {
                    ShowWindow(h, SW_HIDE);
                }
                _ => return None,
            }
            return Some(0);
        }
        let bar = h == a.dock.hwnd;
        let shelf = h == a.shelf;
        if h == a.tip {
            if m == WM_PAINT {
                let mut ps = zeroed();
                let dc = BeginPaint(h, &mut ps);
                let img = studio::tooltip(
                    &a.system,
                    &View {
                        prefs: a.prefs,
                        ..Default::default()
                    },
                    a.shelf_hover,
                    a.shelf_scale,
                );
                blit(dc, img, 0, 0);
                EndPaint(h, &ps);
                return Some(0);
            }
            return None;
        }
        if shelf && m == WM_PAINT {
            let mut ps = zeroed();
            let dc = BeginPaint(h, &mut ps);
            a.draw_shelf(dc);
            EndPaint(h, &ps);
            return Some(0);
        }
        if a.page == SPOT && !bar && !shelf {
            if m == WM_CHAR {
                if wp == 8 {
                    a.system.query.pop();
                } else if let Some(ch) = char::from_u32(wp as u32).filter(|ch| !ch.is_control()) {
                    if a.system.query.len() < 128 {
                        a.system.query.push(ch);
                    }
                } else {
                    return Some(0);
                }
                a.system.results = config::matches(&a.system.entries, &a.system.query);
                a.system.selected = 0;
                InvalidateRect(h, nil(), 0);
                return Some(0);
            }
            if m == WM_KEYDOWN {
                let count = a.system.results.len().max(1);
                match wp {
                    38 => a.system.selected = (a.system.selected + count - 1) % count,
                    40 => a.system.selected = (a.system.selected + 1) % count,
                    13 => a.action(400 + a.system.selected as i32, 0),
                    _ => return None,
                }
                InvalidateRect(h, nil(), 0);
                return Some(0);
            }
        }

        if bar && m == a.dock.restart && m != 0 {
            a.dock.registered = false;
            if a.bar() {
                a.arrange();
            }
            return Some(0);
        }
        if bar && m == desktop::NOTICE {
            if a.bar() {
                match wp as u32 {
                    ABN_POSCHANGED => {
                        a.arrange();
                        if a.page != 0 {
                            a.layout();
                        }
                    }
                    ABN_FULLSCREENAPP if a.page != POWER => {
                        a.fullscreen = lp != 0;
                        a.position_shelf();
                        if lp != 0 {
                            a.action(7, 0);
                            ShowWindow(h, SW_HIDE);
                        } else {
                            a.arrange();
                        }
                    }
                    _ => {}
                }
            }
            return Some(0);
        }
        if bar && m == WM_DISPLAYCHANGE && a.bar() {
            a.arrange();
            a.position_shelf();
            a.layout();
            return Some(0);
        }
        let (x, y) = if shelf {
            (
                (lp as i16 as f32 / a.shelf_scale) as i32,
                ((lp >> 16) as i16 as f32 / a.shelf_scale) as i32,
            )
        } else if bar || a.page == 0 {
            (x, y)
        } else if a.wide() {
            let k = a.scale();
            (
                ((lp as i16) as f32 / k) as i32,
                (((lp >> 16) as i16) as f32 / k) as i32,
            )
        } else {
            let (k, dx, dy) = skin::transform(&a.prefs);
            (((x - dx) as f32 / k) as i32, ((y - dy) as f32 / k) as i32)
        };
        let target = if bar || shelf {
            (if bar { &a.bar_hits } else { &a.shelf_hits })
                .iter()
                .rev()
                .find(|&&(_, l, t, w, h)| x >= l && x < l + w && y >= t && y < t + h)
                .map_or(0, |v| v.0)
        } else {
            a.at(x, y)
        };
        match m {
            WM_PAINT => {
                let mut ps = zeroed();
                let dest = BeginPaint(h, &mut ps);
                a.draw(dest, bar);
                EndPaint(h, &ps);
            }
            WM_CTLCOLOREDIT => {
                SetTextColor(wp as HDC, WHITE);
                let rgb = skin::palette(&a.prefs).1;
                let bgr = rgb.swap_bytes() >> 8;
                SetBkColor(wp as HDC, bgr);
                SetDCBrushColor(wp as HDC, bgr);
                return Some(GetStockObject(DC_BRUSH) as isize);
            }
            WM_CLIPBOARDUPDATE | WM_TIMER if m == WM_CLIPBOARDUPDATE || wp == 5 => {
                KillTimer(a.h, 5);
                if a.system.clips.enabled {
                    match actions::read(a.h) {
                        Ok(Some(value)) => {
                            a.system.clips.push(value);
                            if a.page == CLIPS {
                                InvalidateRect(a.h, nil(), 0);
                            }
                        }
                        Err(()) if m == WM_CLIPBOARDUPDATE => {
                            SetTimer(a.h, 5, 75, None);
                        }
                        _ => {}
                    }
                }
            }
            WM_TIMER if wp == 9 => {
                KillTimer(h, 9);
                a.manager.check_positions(&mut a.system);
                if a.page == SETTINGS {
                    InvalidateRect(h, nil(), 0);
                }
            }
            WM_TIMER if wp == 7 => {
                a.manager.frame(&mut a.system);
                if !a.manager.moving() {
                    KillTimer(h, 7);
                    if a.manager.pending_check() {
                        SetTimer(h, 9, 300, None);
                    }
                    a.manager.captions(&a.system, a.dpi, a.dock.rc.bottom);
                    if a.page == SETTINGS {
                        InvalidateRect(h, nil(), 0);
                    }
                }
            }
            WM_TIMER if wp == 8 => {
                a.manager.waiting = a.manager.waiting.saturating_sub(1);
                if a.manager.waiting == 0 {
                    KillTimer(h, 8);
                    a.sync_shell(false);
                }
            }
            WM_TIMER if wp == 4 => a.highlight(),
            WM_TIMER if wp == 3 => a.motion(),
            WM_TIMER if wp == 2 => a.fade(),
            WM_TIMER if wp == 6 && shelf => a.lift(),
            WM_TIMER => a.tick(),
            0x02A3 => {
                if shelf {
                    a.shelf_hover = 0;
                    a.animate_dock();
                    a.label();
                } else if bar {
                    a.bar_hover = 0
                } else {
                    a.hover = 0;
                }
                InvalidateRect(h, nil(), 0);
            }
            WM_MOUSEMOVE => {
                use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
                    TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT,
                };
                let mut track = TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: h,
                    dwHoverTime: 0,
                };
                TrackMouseEvent(&mut track);
                if !bar && a.drag != 0 {
                    a.action(a.drag, x);
                    return Some(0);
                }
                let id = target;
                let hovered = if shelf {
                    &mut a.shelf_hover
                } else if bar {
                    &mut a.bar_hover
                } else {
                    &mut a.hover
                };
                if *hovered != id {
                    *hovered = id;
                    if shelf {
                        a.animate_dock();
                        a.label();
                    }
                    InvalidateRect(h, nil(), 0);
                }
                if id > 0 {
                    SetCursor(LoadCursorW(nil(), IDC_HAND));
                }
            }
            WM_MOUSEWHEEL if shelf && a.system.running() > 7 => {
                a.action(if (wp >> 16) as i16 > 0 { 428 } else { 429 }, 0)
            }
            WM_MOUSEWHEEL if a.page == CLIPS && !bar => {
                a.action(if (wp >> 16) as i16 > 0 { 172 } else { 173 }, 0)
            }
            WM_RBUTTONUP if shelf => a.shelf_menu(target),
            WM_RBUTTONUP => a.action(
                if matches!(a.page, SETTINGS | POWER) {
                    7
                } else {
                    SETTINGS
                },
                x,
            ),
            WM_LBUTTONDOWN if a.page == SETTINGS && h == a.h && y < 75 && target == 0 => {
                ReleaseCapture();
                PostMessageW(
                    h,
                    WM_NCLBUTTONDOWN,
                    HTCAPTION as usize,
                    GetMessagePos() as isize,
                );
            }
            WM_LBUTTONDOWN if shelf => {
                a.pressed = if (420..=426).contains(&target) {
                    a.manager
                        .windows
                        .get(a.system.first + (target - 420) as usize)
                        .copied()
                } else {
                    None
                };
            }
            WM_LBUTTONDOWN if matches!(target, 144 | 145) => {
                a.drag = target;
                SetCapture(h);
                a.action(target, x);
            }
            WM_CAPTURECHANGED => a.drag = 0,
            WM_LBUTTONUP => {
                if a.drag != 0 {
                    let id = a.drag;
                    a.drag = 0;
                    ReleaseCapture();
                    a.action(id, x);
                } else if (bar || shelf) && target == a.page && target != 0 {
                    a.action(7, x);
                } else {
                    a.action(target, x);
                }
            }
            WM_CLOSE if h == a.h && a.page != 0 => {
                a.action(7, 0);
            }
            WM_CLOSE if h == a.h => {
                a.save_note();
                PostQuitMessage(0);
            }
            _ => return None,
        }
        Some(0)
    });
    res.unwrap_or_else(|| DefWindowProcW(h, m, wp, lp))
}
pub unsafe fn run() {
    let _ = RoInitialize(RO_INIT_SINGLETHREADED);
    SetProcessDPIAware();
    let class = w("GlimmerOverlay01");
    if !FindWindowW(class.as_ptr(), nil()).is_null() {
        return;
    }
    let instance = GetModuleHandleW(nil());
    let wc = WNDCLASSW {
        lpfnWndProc: Some(proc),
        hInstance: instance,
        lpszClassName: class.as_ptr(),
        hCursor: LoadCursorW(nil(), IDC_ARROW),
        ..zeroed()
    };
    RegisterClassW(&wc);
    let h = CreateWindowExW(
        WS_EX_TOOLWINDOW,
        class.as_ptr(),
        w("Glimmer").as_ptr(),
        WS_POPUP | WS_CLIPCHILDREN,
        0,
        0,
        1,
        1,
        nil(),
        nil(),
        instance,
        nil(),
    );
    if h.is_null() {
        return;
    }
    let dpi = GetDpiForWindow(h) as i32;
    let px = |n: i32| (n * dpi + 48) / 96;
    let _ = fs::create_dir_all(data(""));
    let bar = CreateWindowExW(
        WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
        class.as_ptr(),
        w("Glimmer bar").as_ptr(),
        WS_POPUP,
        0,
        0,
        1,
        1,
        nil(),
        nil(),
        instance,
        nil(),
    );
    if bar.is_null() {
        DestroyWindow(h);
        return;
    }
    let shelf = CreateWindowExW(
        WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
        class.as_ptr(),
        w("Glimmer dock").as_ptr(),
        WS_POPUP,
        0,
        0,
        1,
        1,
        nil(),
        nil(),
        instance,
        nil(),
    );
    let tip = CreateWindowExW(
        WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT,
        class.as_ptr(),
        w("Glimmer label").as_ptr(),
        WS_POPUP,
        0,
        0,
        1,
        1,
        nil(),
        nil(),
        instance,
        nil(),
    );
    let prefs = skin::decode(&fs::read(data("settings")).unwrap_or_default());
    let (search, results) = network::start();
    let (monitor, samples) = crate::sensors::start();
    let note = fs::read_to_string(data("notes.txt")).unwrap_or_default();
    let edit = CreateWindowExW(
        0,
        w("EDIT").as_ptr(),
        w(&note).as_ptr(),
        WS_CHILD | WS_VSCROLL | (ES_MULTILINE | ES_AUTOVSCROLL | ES_WANTRETURN) as u32,
        px(36),
        px(125),
        px(432),
        px(176),
        h,
        nil(),
        instance,
        nil(),
    );
    let font_bytes = include_bytes!("../assets/Manrope.ttf");
    let mut count = 0;
    AddFontMemResourceEx(
        font_bytes.as_ptr().cast(),
        font_bytes.len() as u32,
        nil(),
        &raw mut count,
    );
    let font = CreateFontW(
        -px(17),
        0,
        0,
        0,
        400,
        0,
        0,
        0,
        1,
        0,
        0,
        5,
        0,
        w("Manrope").as_ptr(),
    );
    SendMessageW(edit, WM_SETFONT, font as usize, 1);
    let (tx, rx) = start(prefs[7] == 0, prefs[3] == 1);
    let city_edit = CreateWindowExW(
        0,
        w("EDIT").as_ptr(),
        nil(),
        WS_CHILD | ES_AUTOHSCROLL as u32,
        0,
        0,
        1,
        1,
        h,
        nil(),
        instance,
        nil(),
    );
    SendMessageW(city_edit, WM_SETFONT, font as usize, 1);
    let (weather, forecasts) = desktop::weather();
    let (display, levels) = desktop::displays();
    let (audio, volume) = desktop::audio();
    let (color_tx, colors) = wm::colors();
    let options = fs::read(data("options.bin")).unwrap_or_default();
    let mut system = shell::System {
        personal: crate::personal::Personal::load(
            &fs::read(data("personal.json")).unwrap_or_default(),
        ),
        removed: options.first().copied().unwrap_or(0) & 31,
        solo: options.get(1) == Some(&1),
        prefer_alt: options.get(2) == Some(&1),
        config: config::Config::load(&fs::read(data("desktop.bin")).unwrap_or_default()),
        layout: crate::features::Layout::load(&fs::read(data("layout.bin")).unwrap_or_default()),
        network: "Checking…".into(),
        name: std::env::var("USERNAME").unwrap_or("Windows".into()),
        computer: std::env::var("COMPUTERNAME").unwrap_or_default(),
        city: fs::read_to_string(data("city.txt")).unwrap_or_default(),
        ..Default::default()
    };
    if !system.city.is_empty() {
        let _ = weather.send(system.city.clone());
        system.weather = "…".into();
    }
    let _ = audio.send(None);
    let mut a = App {
        manager: wm::Manager::default(),
        shelf,
        tip,
        shelf_hover: 0,
        shelf_hits: vec![],
        shelf_scale: 1.,
        fullscreen: false,
        audio,
        volume,
        colors,
        color_tx,
        frost: [false; 3],
        dock: desktop::Dock::new(bar),
        system,
        city_edit,
        bar_hits: vec![],
        bar_hover: 0,
        weather,
        forecasts,
        timed: false,
        networks: desktop::networks(),
        display,
        levels,
        last_request: Instant::now(),
        drag: 0,
        activated: false,
        lookup: String::new(),
        revision: 0,
        search,
        results,
        monitor,
        samples,
        metrics: skin::Metrics::default(),
        h,
        edit,
        dpi,
        page: 0,
        last: 1,
        hits: vec![],
        hover: 0,
        prefs,
        song: Song::default(),
        lines: vec![],
        sample: Instant::now(),
        tx,
        rx,
        history: vec![],
        seen: 0,
        scroll: 0,
        access: None,
        status: String::new(),
        banner: None,
        remaining: 1500000,
        due: None,
        preset: 1500000,
        month: 0,
        note,

        reveal: None,
        lift_time: Instant::now(),
        pressed: None,
        caption_press: None,
        frame: 0,
        meter: crate::meter::Meter::new(),
        wave_color: 0,
        lyric_index: -1,
    };
    desktop::status(&mut a.system, &mut a.metrics);
    a.arrange();
    a.layout();
    let move_hook = SetWinEventHook(
        EVENT_SYSTEM_MOVESIZESTART,
        EVENT_SYSTEM_MOVESIZEEND,
        nil(),
        Some(move_event),
        0,
        0,
        WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
    );
    APP.with(|cell| *cell.borrow_mut() = Some(a));
    InvalidateRect(bar, nil(), 0);
    UpdateWindow(bar);
    APP.with(|cell| {
        if let Some(a) = cell.borrow_mut().as_mut() {
            a.apply_desktop();
        }
    });
    SetTimer(h, 1, 150, None);
    let mut msg: MSG = zeroed();
    while GetMessageW(&mut msg, nil(), 0, 0) > 0 {
        if msg.message == WM_HOTKEY {
            APP.with(|cell| {
                if let Some(a) = cell.borrow_mut().as_mut() {
                    a.shortcut(msg.wParam);
                }
            });
            continue;
        }
        if msg.hwnd == h
            && matches!(msg.message, WM_KEYDOWN | WM_SYSKEYDOWN)
            && APP.with(|cell| {
                let mut guard = cell.borrow_mut();
                let Some(a) = guard.as_mut() else {
                    return false;
                };
                if a.system.recording.is_none() {
                    return false;
                }
                if !matches!(msg.wParam,16..=18|91|92|160..=165) {
                    a.rebind(read_chord(msg.wParam as u32));
                }
                true
            })
        {
            continue;
        }
        if msg.hwnd == city_edit && msg.message == WM_KEYDOWN && msg.wParam == 13 {
            APP.with(|cell| {
                if let Some(a) = cell.borrow_mut().as_mut() {
                    a.action(151, 0)
                }
            });
            continue;
        }
        if msg.message == WM_KEYDOWN && msg.wParam == 27 {
            APP.with(|cell| {
                if let Some(a) = cell.borrow_mut().as_mut() {
                    a.action(7, 0)
                }
            });
            continue;
        }
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }
    if !move_hook.is_null() {
        UnhookWinEvent(move_hook);
    }
    APP.with(|cell| {
        if let Some(mut a) = cell.borrow_mut().take() {
            if a.system.clips.enabled {
                actions::listen(h, false);
            }
            a.manager.end(h);
            a.dock.remove();
        }
    });
    if !tip.is_null() {
        DestroyWindow(tip);
    }
    if !shelf.is_null() {
        DestroyWindow(shelf);
    }
    DestroyWindow(bar);
    DestroyWindow(h);
    DeleteObject(font);
}

pub(crate) unsafe fn blit(dc: HDC, img: tiny_skia::Pixmap, x: i32, y: i32) {
    App::blit(dc, img, x, y)
}
