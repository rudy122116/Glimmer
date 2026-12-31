use crate::{
    config::Config,
    skin::{shell::studio, Hit},
    ui::{blit, data, w},
};
use std::{
    cell::RefCell,
    fs,
    mem::zeroed,
    os::windows::ffi::OsStrExt,
    path::{Path, PathBuf},
    process::Command,
    ptr::null_mut as nil,
};
use windows::{
    core::{Interface, PCWSTR},
    Win32::{
        System::Com::*,
        UI::Shell::{IShellLinkW, ShellLink},
    },
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture;
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    System::{LibraryLoader::GetModuleHandleW, Registry::*},
    UI::WindowsAndMessaging::*,
};
const KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\GlimmerDesktop";
fn destination() -> PathBuf {
    data("Desktop").join("glimmer.exe")
}
fn programs() -> PathBuf {
    PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default())
        .join(r"Microsoft\Windows\Start Menu\Programs\Glimmer.lnk")
}
fn wide(p: &Path) -> Vec<u16> {
    p.as_os_str().encode_wide().chain([0]).collect()
}
unsafe fn shortcut(path: &Path) -> windows::core::Result<()> {
    let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
    link.SetPath(PCWSTR(wide(path).as_ptr()))?;
    link.SetWorkingDirectory(PCWSTR(wide(path.parent().unwrap()).as_ptr()))?;
    let persist: IPersistFile = link.cast()?;
    persist.Save(PCWSTR(wide(&programs()).as_ptr()), true)
}
unsafe fn registry(name: &str, value: &str) -> bool {
    let b = w(value);
    RegSetKeyValueW(
        HKEY_CURRENT_USER,
        w(KEY).as_ptr(),
        w(name).as_ptr(),
        REG_SZ,
        b.as_ptr().cast(),
        (b.len() * 2) as u32,
    ) == 0
}
unsafe fn message(s: &str, flags: u32) -> i32 {
    MessageBoxW(
        nil(),
        w(s).as_ptr(),
        w("Glimmer setup").as_ptr(),
        flags | MB_TOPMOST,
    )
}
unsafe fn busy() -> bool {
    !FindWindowW(w("GlimmerOverlay01").as_ptr(), nil()).is_null()
}
unsafe fn install(c: Config) -> Result<(), String> {
    if busy() {
        return Err("Quit Glimmer before installing, then try again.".into());
    }
    let app = destination();
    let root = app.parent().unwrap();
    let err = |e: std::io::Error| e.to_string();
    fs::create_dir_all(root.join("assets")).map_err(err)?;
    let tmp = root.join("glimmer.new");
    fs::copy(std::env::current_exe().map_err(err)?, &tmp).map_err(err)?;
    fs::rename(tmp, &app).map_err(err)?;
    for (name, bytes) in [
        (
            "AppxManifest.xml",
            include_bytes!("../AppxManifest.xml").as_slice(),
        ),
        ("Register.cmd", include_bytes!("../Register.cmd").as_slice()),
        (
            "assets/Logo44.png",
            include_bytes!("../assets/Logo44.png").as_slice(),
        ),
        (
            "assets/Logo50.png",
            include_bytes!("../assets/Logo50.png").as_slice(),
        ),
        (
            "assets/Logo150.png",
            include_bytes!("../assets/Logo150.png").as_slice(),
        ),
        (
            "assets/OFL.txt",
            include_bytes!("../assets/OFL.txt").as_slice(),
        ),
        ("README.md", include_bytes!("../README.md").as_slice()),
    ] {
        fs::write(root.join(name), bytes).map_err(err)?;
    }
    if !data("desktop.bin").exists() {
        let mut old = crate::skin::decode(&fs::read(data("settings")).unwrap_or_default());
        old[15] = 0;
        fs::write(data("settings"), old).map_err(err)?;
    }
    fs::write(data("desktop.bin"), c.bytes()).map_err(err)?;
    fs::create_dir_all(programs().parent().unwrap()).map_err(err)?;
    shortcut(&app).map_err(|e| e.to_string())?;
    if !registry("DisplayName", "Glimmer Desktop")
        || !registry("DisplayVersion", env!("CARGO_PKG_VERSION"))
        || !registry("DisplayIcon", &app.to_string_lossy())
        || !registry(
            "UninstallString",
            &format!("\"{}\" --uninstall", app.display()),
        )
    {
        return Err("Could not register Glimmer in Windows Settings.".into());
    }

    Ok(())
}
unsafe fn remove() {
    if busy() {
        message(
            "Quit Glimmer in Settings first, then uninstall again.",
            MB_ICONINFORMATION,
        );
        return;
    }
    if message(
        "Remove Glimmer and its shortcut? Personal settings, notes and lyrics will be kept.",
        MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2,
    ) != IDYES
    {
        return;
    }
    let exe = destination();
    let root = exe.parent().unwrap();
    // A running image cannot be deleted. Move it out of the installation folder.
    let target = std::env::temp_dir().join(format!("Glimmer-removed-{}.exe", std::process::id()));
    if fs::rename(&exe, &target).is_err() {
        message(
            "Could not move the program to your temporary folder. Close Glimmer and retry.",
            MB_ICONERROR,
        );
        return;
    }
    for file in [
        "AppxManifest.xml",
        "Register.cmd",
        "assets/Logo44.png",
        "assets/Logo50.png",
        "assets/Logo150.png",
        "assets/OFL.txt",
        "README.md",
    ] {
        let _ = fs::remove_file(root.join(file));
    }
    let _ = fs::remove_file(programs());
    let _ = fs::remove_dir(root.join("assets"));
    let _ = fs::remove_dir(root);
    RegDeleteKeyW(HKEY_CURRENT_USER, w(KEY).as_ptr());
}
struct Wizard {
    c: Config,
    k: f32,
    hover: i32,
    hits: Vec<Hit>,
    working: bool,
    done: bool,
    upgrade: bool,
    job: Option<std::thread::JoinHandle<Result<(), String>>>,
}
thread_local! {static STATE:RefCell<Wizard>=RefCell::new(Wizard{c:Config::default(),k:1.,hover:0,hits:vec![],working:false,done:false,upgrade:false,job:None});}
unsafe extern "system" fn proc(h: HWND, m: u32, wp: usize, lp: isize) -> isize {
    if m == WM_ERASEBKGND {
        return 1;
    }
    if m == WM_CLOSE {
        if !STATE.with(|s| s.borrow().working) {
            PostQuitMessage(0);
        }
        return 0;
    }
    if m == WM_TIMER && wp == 8 {
        let finished = STATE.with(|s| s.borrow().job.as_ref().is_some_and(|job| job.is_finished()));
        if finished {
            KillTimer(h, 8);
            let result =
                STATE.with(|s| {
                    let mut a = s.borrow_mut();
                    let r =
                        a.job.take().unwrap().join().unwrap_or_else(|_| {
                            Err("Installation interrupted. Please retry.".into())
                        });
                    a.working = false;
                    a.done = r.is_ok();
                    a.hover = 0;
                    a.hits.clear();
                    r
                });
            InvalidateRect(h, nil(), 0);
            if let Err(e) = result {
                message(&e, MB_ICONERROR);
            }
        }
        return 0;
    }
    if m == WM_APP {
        if STATE.with(|s| s.borrow().done) {
            match Command::new(destination()).spawn() {
                Ok(_) => PostQuitMessage(0),
                Err(e) => {
                    message(&e.to_string(), MB_ICONERROR);
                }
            }
        }
        return 0;
    }
    let result = STATE.with(|s| {
        let mut a = s.try_borrow_mut().ok()?;
        let (x, y) = (
            (lp as i16 as f32 / a.k) as i32,
            ((lp >> 16) as i16 as f32 / a.k) as i32,
        );
        let id = a
            .hits
            .iter()
            .find(|&&(_, l, t, w, b)| x >= l && x < l + w && y >= t && y < t + b)
            .map_or(0, |r| r.0);
        match m {
            WM_PAINT => {
                let mut ps = zeroed();
                let dc = BeginPaint(h, &mut ps);
                let (img, hits) =
                    studio::installer(a.c, a.hover, a.k, a.working, a.upgrade, a.done);
                a.hits = hits;
                blit(dc, img, 0, 0);
                EndPaint(h, &ps);
            }
            WM_MOUSEMOVE => {
                if a.hover != id {
                    a.hover = id;
                    InvalidateRect(h, nil(), 0);
                }
                if id > 0 {
                    SetCursor(LoadCursorW(nil(), IDC_HAND));
                }
            }
            WM_LBUTTONDOWN if id == 0 && y < 54 => {
                ReleaseCapture();
                SendMessageW(h, WM_NCLBUTTONDOWN, HTCAPTION as _, lp);
            }
            WM_LBUTTONUP | WM_KEYDOWN if !a.working => {
                if m == WM_KEYDOWN && lp & (1 << 30) != 0 {
                    return Some(0);
                }
                let action = if m == WM_KEYDOWN {
                    match wp {
                        27 => 7,
                        49..=51 => wp as i32 + 271,
                        13 => 399,
                        32 => 332,
                        _ => 0,
                    }
                } else {
                    id
                };
                match action {
                    7 => PostQuitMessage(0),
                    399 if a.done => {
                        PostMessageW(h, WM_APP, 0, 0);
                    }
                    399 => {
                        a.working = true;
                        let cfg = a.c;
                        a.job = Some(std::thread::spawn(move || {
                            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
                            let result = install(cfg);
                            CoUninitialize();
                            result
                        }));
                        SetTimer(h, 8, 50, None);
                    }
                    _ if !a.done => a.c.change(action),
                    _ => {}
                }
                InvalidateRect(h, nil(), 0);
            }
            _ => return None,
        }
        Some(0)
    });
    result.unwrap_or_else(|| DefWindowProcW(h, m, wp, lp))
}
pub unsafe fn dispatch() -> bool {
    let arg = std::env::args_os().nth(1);
    if arg.as_deref() == Some(std::ffi::OsStr::new("--taskbar-guard")) {
        if let Some(pid) = std::env::args().nth(2).and_then(|v| v.parse().ok()) {
            crate::wm::guard(pid);
        }
        return true;
    }
    if std::env::var_os("LOCALAPPDATA").is_none() || std::env::var_os("APPDATA").is_none() {
        message("Windows user folders are unavailable.", MB_ICONERROR);
        return true;
    }
    let installed = std::env::current_exe()
        .and_then(fs::canonicalize)
        .is_ok_and(|p| {
            fs::canonicalize(destination()).is_ok_and(|other| {
                p == other
                    || p.to_string_lossy()
                        .eq_ignore_ascii_case(&other.to_string_lossy())
            })
        });
    if installed && arg.as_deref() == Some(std::ffi::OsStr::new("--uninstall")) {
        remove();
        return true;
    }
    if installed || !cfg!(feature = "installer") {
        return false;
    }
    SetProcessDPIAware();
    let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    let class = w("GlimmerSetup7");
    let inst = GetModuleHandleW(nil());
    let wc = WNDCLASSW {
        lpfnWndProc: Some(proc),
        hInstance: inst,
        lpszClassName: class.as_ptr(),
        hCursor: LoadCursorW(nil(), IDC_ARROW),
        hIcon: LoadIconW(inst, 1 as _),
        ..zeroed()
    };
    RegisterClassW(&wc);
    let (sw, sh) = (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
    let k = (windows_sys::Win32::UI::HiDpi::GetDpiForSystem() as f32 / 96.)
        .min((sw - 30) as f32 / 900.)
        .min((sh - 72) as f32 / 600.);
    let (width, height) = ((900. * k).round() as i32, (600. * k).round() as i32);
    STATE.with(|s| {
        let mut a = s.borrow_mut();
        a.k = k;
        a.upgrade = destination().is_file();
        if let Ok(bytes) = fs::read(data("desktop.bin")) {
            a.c = Config::load(&bytes);
        }
    });
    let h = CreateWindowExW(
        WS_EX_APPWINDOW,
        class.as_ptr(),
        w("Glimmer setup").as_ptr(),
        WS_POPUP | WS_SYSMENU,
        (sw - width) / 2,
        (sh - height) / 2,
        width,
        height,
        nil(),
        nil(),
        inst,
        nil(),
    );
    if h.is_null() {
        message("Could not open setup.", MB_ICONERROR);
        return true;
    }
    SetWindowRgn(
        h,
        CreateRoundRectRgn(
            0,
            0,
            width + 1,
            height + 1,
            (38. * k) as i32,
            (38. * k) as i32,
        ),
        0,
    );
    ShowWindow(h, SW_SHOW);
    let mut msg = zeroed();
    while GetMessageW(&mut msg, nil(), 0, 0) > 0 {
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }
    DestroyWindow(h);
    true
}
