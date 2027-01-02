use crate::{
    lookup::network::fetch,
    skin::{shell::System, Metrics},
};
use std::{mem::*, ptr::null_mut as nil, sync::mpsc::*};
use windows::Win32::{
    Media::Audio::{Endpoints::IAudioEndpointVolume, *},
    System::Com::*,
};
use windows_sys::Win32::{
    Devices::Display::*,
    Foundation::*,
    Graphics::Gdi::*,
    Storage::FileSystem::*,
    System::{Power::*, SystemInformation::*},
    UI::{Shell::*, WindowsAndMessaging::*},
};

pub const NOTICE: u32 = WM_APP + 10;
pub struct AppBar {
    pub hwnd: HWND,
    pub rc: RECT,
    pub registered: bool,
    pub restart: u32,
}
impl AppBar {
    pub unsafe fn new(hwnd: HWND) -> Self {
        Self {
            hwnd,
            rc: zeroed(),
            registered: false,
            restart: RegisterWindowMessageW(windows_sys::core::w!("TaskbarCreated")),
        }
    }
    unsafe fn data(&self) -> APPBARDATA {
        APPBARDATA {
            cbSize: size_of::<APPBARDATA>() as u32,
            hWnd: self.hwnd,
            uCallbackMessage: NOTICE,
            uEdge: ABE_TOP,
            ..zeroed()
        }
    }
    pub unsafe fn remove(&mut self) {
        if self.registered {
            self.registered = false;
            SHAppBarMessage(ABM_REMOVE, &mut self.data());
        }
        ShowWindow(self.hwnd, SW_HIDE);
    }
    pub unsafe fn place(&mut self, height: i32, top: bool) {
        let mut info = self.data();
        if !self.registered {
            self.registered = SHAppBarMessage(ABM_NEW, &mut info) != 0;
        }
        info.rc = RECT {
            left: 0,
            top: 0,
            right: GetSystemMetrics(SM_CXSCREEN),
            bottom: height,
        };
        if self.registered {
            SHAppBarMessage(ABM_QUERYPOS, &mut info);
            info.rc.bottom = info.rc.top + height;
            SHAppBarMessage(ABM_SETPOS, &mut info);
        }
        self.rc = info.rc;
        let r = self.rc;
        SetWindowPos(
            self.hwnd,
            if top { HWND_TOPMOST } else { HWND_NOTOPMOST },
            r.left,
            r.top,
            r.right - r.left,
            height,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
        InvalidateRect(self.hwnd, nil(), 0);
    }
}
unsafe fn device() -> windows::core::Result<IAudioEndpointVolume> {
    let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
    devices
        .GetDefaultAudioEndpoint(eRender, eMultimedia)?
        .Activate(CLSCTX_ALL, None)
}
unsafe fn sound(s: &mut System, change: Option<i32>) {
    let Ok(dev) = device() else {
        s.vol = None;
        return;
    };
    match change {
        Some(-1) => {
            let _ = dev.SetMute(!dev.GetMute().unwrap_or_default().as_bool(), nil());
        }
        Some(n) => {
            let _ = dev.SetMasterVolumeLevelScalar(n.clamp(0, 100) as f32 / 100., nil());
            let _ = dev.SetMute(false, nil());
        }
        None => {}
    }
    s.vol = dev
        .GetMasterVolumeLevelScalar()
        .ok()
        .map(|v| (v * 100.).round() as u32);
    s.muted = dev.GetMute().unwrap_or_default().as_bool();
}
pub unsafe fn status(s: &mut System, m: &mut Metrics) {
    s.uptime = GetTickCount64() / 60000;
    let mut ram: MEMORYSTATUSEX = zeroed();
    ram.dwLength = size_of_val(&ram) as u32;
    if GlobalMemoryStatusEx(&mut ram) != 0 {
        m.ram = Some(ram.dwMemoryLoad);
        m.total = ram.ullTotalPhys;
        m.used = m.total - ram.ullAvailPhys;
    }
    let mut pow = zeroed();
    if GetSystemPowerStatus(&mut pow) != 0 {
        s.battery = (pow.BatteryLifePercent <= 100 && pow.BatteryFlag & 128 == 0)
            .then_some(pow.BatteryLifePercent);
    }
}
pub unsafe fn storage(s: &mut System) {
    let drive = std::env::var("SystemDrive").unwrap_or("C:".into()) + "\\";
    let w: Vec<u16> = drive.encode_utf16().chain([0]).collect();
    GetDiskFreeSpaceExW(w.as_ptr(), nil(), &mut s.disk, &mut s.free);
}
unsafe fn brightness(change: Option<u32>) -> Option<u32> {
    let h = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
    let mut n = 0;
    if GetNumberOfPhysicalMonitorsFromHMONITOR(h, &mut n) == 0 || n == 0 || n > 32 {
        return None;
    }
    let mut monitors = vec![zeroed::<PHYSICAL_MONITOR>(); n as usize];
    if GetPhysicalMonitorsFromHMONITOR(h, n, monitors.as_mut_ptr()) == 0 {
        return None;
    }
    let monitor = monitors[0].hPhysicalMonitor;
    let (mut min, mut current, mut max) = (0, 0, 0);
    let mut result = None;
    if GetMonitorBrightness(monitor, &mut min, &mut current, &mut max) != 0 && max > min {
        if let Some(request) = change {
            let v = min + ((max - min) as f64 * request.min(100) as f64 / 100.).round() as u32;
            if SetMonitorBrightness(monitor, v) != 0 {
                result = Some(request);
            }
        } else {
            result = Some(
                ((current.clamp(min, max) - min) as f64 * 100. / (max - min) as f64).round() as u32,
            );
        }
    }
    DestroyPhysicalMonitors(n, monitors.as_ptr());
    result
}
pub fn displays() -> (Sender<Option<u32>>, Receiver<Option<u32>>) {
    let (tx, rx) = channel();
    let (send, events) = channel();
    std::thread::spawn(move || {
        while let Ok(job) = rx.recv() {
            let latest = rx.try_iter().last().unwrap_or(job);
            if send.send(unsafe { brightness(latest) }).is_err() {
                break;
            }
        }
    });
    (tx, events)
}
pub fn weather() -> (
    Sender<String>,
    Receiver<(String, crate::features::Forecast)>,
) {
    let (tx, rx) = channel::<String>();
    let (send, events) = channel();
    std::thread::spawn(move || unsafe {
        use windows::Win32::System::WinRT::*;
        let _ = RoInitialize(RO_INIT_MULTITHREADED);
        while let Ok(city) = rx.recv() {
            let city = rx.try_iter().last().unwrap_or(city);
            let answer = crate::features::forecast(&city, |url| fetch(url).ok());
            if send.send((city, answer)).is_err() {
                break;
            }
        }
    });
    (tx, events)
}
pub unsafe fn shortcut(id: i32) {
    let uri = match id {
        140 => "ms-settings:network",
        141 => "ms-settings:bluetooth",
        143 => "ms-settings:display",
        147 => "ms-settings:sound",
        148 => "ms-settings:notifications",
        _ => return,
    };
    let wide: Vec<u16> = uri.encode_utf16().chain([0]).collect();
    ShellExecuteW(nil(), nil(), wide.as_ptr(), nil(), nil(), SW_SHOWNORMAL);
}
pub fn networks() -> Receiver<String> {
    let (tx, rx) = channel();
    std::thread::spawn(move || unsafe {
        use windows::Win32::System::WinRT::*;
        let init = RoInitialize(RO_INIT_MULTITHREADED);
        while tx.send(crate::actions::network()).is_ok() {
            std::thread::sleep(std::time::Duration::from_secs(8));
        }
        if init.is_ok() {
            RoUninitialize();
        }
    });
    rx
}

pub type Volume = (Option<u32>, bool);
pub fn audio() -> (Sender<Option<i32>>, Receiver<Volume>) {
    let (tx, rx) = channel::<Option<i32>>();
    let (send, out) = channel();
    std::thread::spawn(move || unsafe {
        if CoInitializeEx(None, COINIT_MULTITHREADED).is_err() {
            return;
        }
        let mut s = System::default();
        while let Ok(job) = rx.recv() {
            let mut value = job;
            for next in rx.try_iter() {
                if next.is_none() {
                    continue;
                }
                if next == Some(-1) || value == Some(-1) {
                    sound(&mut s, value);
                }
                value = next;
            }
            sound(&mut s, value);
            if send.send((s.vol, s.muted)).is_err() {
                break;
            }
        }
        CoUninitialize();
    });
    (tx, out)
}
