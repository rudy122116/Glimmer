use super::*;
use crate::config::{Config, Entry, Target, LAYOUTS, PROFILES};
pub const SETTINGS: i32 = 300;
pub const SPOT: i32 = 301;
const MINT: u32 = 0x9fe0d4;
fn base() -> Style {
    Style {
        bg: 0x222a2e,
        card: 0x2c3539,
        fg: 0xf0f6f7,
        dim: 0xb1bfc3,
        accent: MINT,
        soft: 0x39464a,
    }
}
fn switch(d: &mut Canvas, c: &Style, x: i32, y: i32, on: bool) {
    d.boxy(
        x,
        y - 11,
        42,
        22,
        11,
        if on { c.accent } else { mix(c.dim, c.bg, 45) },
    );
    d.boxy(x + if on { 23 } else { 3 }, y - 8, 16, 16, 8, c.bg);
}
fn brand(d: &mut Canvas, c: &Style) {
    d.icon(0, 39, 39, 29, c.accent);
    d.text(65, 39, 152, 21, c.fg, true, false, "Glimmer");
}
// Small procedural landscape shared by all three profile illustrations.
fn scene(d: &mut Canvas, x: i32, y: i32, w: i32, h: i32) {
    for j in 0..h {
        d.boxy(
            x,
            y + j,
            w,
            1,
            0,
            mix(0x35626d, 0xc0ebe0, (j * 135 / h).min(100) as u32),
        );
    }
    d.boxy(x + w * 57 / 100, y + h / 5, w / 5, w / 5, w / 10, 0xf4f8d7);
    for i in 0..4 {
        let mut b = PathBuilder::new();
        b.move_to(x as f32, (y + h) as f32);
        for j in 0..=w {
            let f = j as f32 / w as f32;
            let t = i as f32;
            let v = 0.46
                + t * 0.132
                + 0.082 * (f * 7. + t * 2.).sin()
                + 0.055 * (f * 14. + t * 1.1).cos()
                + 0.011 * (f * 65. + t).sin();
            b.line_to((x + j) as f32, y as f32 + h as f32 * v);
        }
        b.line_to((x + w) as f32, (y + h) as f32);
        b.close();
        d.p.fill_path(
            &b.finish().unwrap(),
            &paint([0x6daaa6, 0x478085, 0x2b5a65, 0x1b3741][i]),
            FillRule::Winding,
            d.tr(),
            None,
        );
    }
}
fn miniature(d: &mut Canvas, n: u8) {
    let (x, y) = (28, 176);
    d.boxy(x - 5, y - 5, 236, 158, 13, 0x47575b);
    scene(d, x, y, 226, 148);
    d.boxy(x, y, 226, 13, 0, 0x142125);
    d.icon(0, x + 9, y + 6, 10, MINT);
    d.boxy(x + 18, y + 5, 37, 3, 1, 0xa2c7c3);
    d.boxy(x + 101, y + 4, 24, 5, 2, MINT);
    for j in 0..4 {
        d.boxy(x + 187 + j * 9, y + 4, 5, 5, 2, 0xa0c9c7);
    }
    if n >= 2 {
        for (l, t, w, h) in [
            (9, 22, 115, if n == 2 { 116 } else { 95 }),
            (130, 22, 87, 44),
            (130, 72, 87, if n == 2 { 66 } else { 45 }),
        ] {
            d.boxy(x + l, y + t, w, h, 7, 0x1e2e33);
            d.boxy(x + l + 1, y + t + 1, w - 2, 10, 5, 0x446366);
            for k in 0..3 {
                d.boxy(x + l + 6 + k * 5, y + t + 5, 3, 3, 2, MINT);
            }
            for k in 0..(h - 20) / 8 {
                d.boxy(
                    x + l + 10,
                    y + t + 18 + k * 8,
                    if k % 2 == 0 { w - 35 } else { w / 3 },
                    3,
                    1,
                    if k % 3 == 0 { 0x9accbf } else { 0x516467 },
                );
            }
        }
    }
    if n == 3 {
        d.boxy(x + 74, y + 124, 78, 19, 9, 0x172327);
        for i in 0..5 {
            d.boxy(
                x + 80 + i * 14,
                y + 128,
                10,
                10,
                3,
                [MINT, 0xb6c4fc, 0xc8e29e, 0xffcb9d, 0xf8bac8][i as usize],
            );
        }
    }
}
pub fn installer(
    cfg: Config,
    hover: i32,
    k: f32,
    working: bool,
    upgrade: bool,
    done: bool,
) -> (Pixmap, Vec<Hit>) {
    let c = base();
    let mut d = canvas(900, 600, k, &c, hover);
    d.boxy(0, 0, 282, 600, 0, 0x1c2428);
    brand(&mut d, &c);
    d.text(30, 132, 215, 12, c.accent, true, false, "DESKTOP PREVIEW");
    miniature(&mut d, cfg.profile);
    d.text(
        29,
        367,
        229,
        22,
        c.fg,
        true,
        false,
        PROFILES[cfg.profile as usize - 1],
    );
    d.text(
        29,
        405,
        232,
        14,
        c.dim,
        false,
        false,
        match cfg.profile {
            1 => "Keep your existing window layout.",
            2 => "Arrange windows automatically.",
            _ if cfg.dock && cfg.hide => "The dock hides the taskbar.",
            _ => "Your custom desktop layout.",
        },
    );
    d.text(
        29,
        431,
        232,
        14,
        c.dim,
        false,
        false,
        if cfg.profile == 3 && cfg.hide && cfg.dock {
            "Quit Glimmer to bring it back."
        } else {
            "Keep the Windows taskbar."
        },
    );
    d.text(
        29,
        550,
        220,
        13,
        c.dim,
        true,
        false,
        "Windows x64    /    v0.9.0",
    );
    if done {
        d.boxy(547, 100, 88, 88, 44, c.accent);
        d.icon(0, 591, 144, 46, c.bg);
        d.text(315, 239, 550, 30, c.fg, true, true, "Glimmer is ready");
        d.text(
            315,
            288,
            550,
            16,
            c.dim,
            false,
            true,
            "Open it now or find Glimmer in the Start menu.",
        );
        d.boxy(329, 347, 524, 82, 17, c.card);
        d.text(
            350,
            373,
            483,
            15,
            c.fg,
            true,
            true,
            "Right-click the top bar to open Settings",
        );
        d.text(
            350,
            402,
            483,
            14,
            c.dim,
            false,
            true,
            if cfg.spot {
                "See Shortcuts for the active Spotlight key."
            } else {
                "Change your desktop profile any time under Profiles."
            },
        );
        key(&mut d, &c, 7, 367, 501, 184, 50, -1, "Close", false);
        key(
            &mut d,
            &c,
            399,
            569,
            501,
            244,
            50,
            0,
            "Launch Glimmer",
            true,
        );
        return (d.p, d.hits);
    }
    d.text(
        319,
        56,
        496,
        28,
        c.fg,
        true,
        false,
        if upgrade {
            "Update Glimmer"
        } else {
            "Choose your desktop"
        },
    );
    d.text(
        320,
        94,
        550,
        15,
        c.dim,
        false,
        false,
        if upgrade {
            "Your current profile is selected. Notes and bar settings are kept."
        } else {
            "Switch profiles any time in Glimmer Settings."
        },
    );
    key(&mut d, &c, 7, 842, 18, 38, 38, 15, "", false);
    for i in 0..3 {
        let y = 127 + i * 93;
        let on = cfg.profile == i as u8 + 1;
        let id = 320 + i;
        d.hit(id, 318, y, 546, 82);
        if on {
            d.boxy(318, y, 546, 82, 16, c.accent);
        }
        d.boxy(
            319,
            y + 1,
            544,
            80,
            15,
            if on {
                0x304747
            } else if hover == id {
                c.soft
            } else {
                c.card
            },
        );
        d.boxy(335, y + 18, 46, 46, 13, if on { c.accent } else { c.soft });
        d.icon(
            [154, 303, 152][i as usize],
            358,
            y + 41,
            25,
            if on { c.bg } else { c.fg },
        );
        d.text(
            400,
            y + 28,
            386,
            17,
            c.fg,
            true,
            false,
            &format!("{}   {}", i + 1, PROFILES[i as usize]),
        );
        d.text(
            400,
            y + 55,
            408,
            14,
            c.dim,
            false,
            false,
            [
                "Bar, media, dashboard and controls",
                "Top bar, window tiling and wallpaper colors",
                "Tiling desktop, app dock and Spotlight search",
            ][i as usize],
        );
        d.boxy(819, y + 31, 20, 20, 10, if on { c.accent } else { c.dim });
        d.boxy(821, y + 33, 16, 16, 8, c.card);
        if on {
            d.boxy(825, y + 37, 8, 8, 4, c.accent);
        }
    }
    d.hit(332, 318, 419, 546, 53);
    d.icon(304, 340, 446, 22, c.accent);
    d.text(368, 445, 354, 16, c.fg, true, false, "Frosted glass");
    switch(&mut d, &c, 806, 445, cfg.glass);
    d.boxy(318, 487, 546, 1, 0, c.soft);
    d.text(
        320,
        527,
        315,
        14,
        c.fg,
        true,
        false,
        "Install for this Windows account",
    );
    d.text(
        320,
        551,
        320,
        12,
        c.dim,
        false,
        false,
        r"%LOCALAPPDATA%\Glimmer\Desktop",
    );
    key(
        &mut d,
        &c,
        399,
        661,
        514,
        203,
        51,
        if working { -1 } else { 0 },
        if working {
            "Installing…"
        } else if upgrade {
            "Update Glimmer"
        } else {
            "Install Glimmer"
        },
        true,
    );
    (d.p, d.hits)
}
enum Control {
    Toggle(bool),
    Step(i32, String),
    Go(&'static str),
}
fn row(d: &mut Canvas, c: &Style, y: i32, id: i32, title: &str, hint: &str, ctl: Control) {
    let hot = d.hover == id;
    d.boxy(258, y, 650, 63, 12, if hot { c.soft } else { c.card });
    d.text(277, y + 21, 407, 15, c.fg, true, false, title);
    d.text(277, y + 44, 425, 13, c.dim, false, false, hint);
    match ctl {
        Control::Toggle(on) => {
            d.hit(id, 258, y, 650, 63);
            switch(d, c, 843, y + 31, on);
        }
        Control::Go(label) => {
            d.hit(id, 258, y, 650, 63);
            d.text(709, y + 31, 152, 14, c.accent, true, true, label);
            d.icon(23, 879, y + 31, 17, c.dim);
        }
        Control::Step(base, value) => {
            d.boxy(730, y + 13, 158, 37, 12, c.soft);
            d.text(736, y + 31, 73, 14, c.fg, true, true, &value);
            for i in 0..2 {
                let l = 809 + i * 39;
                d.hit(base + i, l, y + 8, 39, 47);
                d.icon(
                    36 + i,
                    l + 19,
                    y + 31,
                    19,
                    if d.hover == base + i { c.accent } else { c.fg },
                );
            }
        }
    }
}
pub(super) fn settings(d: &mut Canvas, theme: &Style, s: &System, v: &View) {
    let mut c = base();
    if s.light || v.prefs[9] == 1 || v.prefs[1] == 6 && !s.config.wallpaper {
        c = style(v, s);
    } else if s.config.wallpaper && s.color.is_some() {
        c.accent = theme.accent;
        c.card = mix(c.card, c.accent, 4);
    }
    d.p.fill(color(c.bg));
    d.boxy(
        0,
        0,
        218,
        620,
        0,
        mix(c.bg, if s.light { 0xbbacab } else { 0x09181b }, 23),
    );
    brand(d, &c);
    for (t, y) in [("DESKTOP", 100), ("PERSONALIZATION", 262), ("SYSTEM", 425)] {
        d.text(23, y, 180, 11, c.dim, true, false, t);
    }
    let names = [
        "General",
        "Window tiling",
        "Dock & Spotlight",
        "Appearance",
        "Top bar",
        "Motion",
        "Shortcuts",
        "Preferences",
        "Profiles",
    ];
    for (i, &name) in names.iter().enumerate() {
        let y = [119, 161, 203, 281, 323, 365, 444, 486, 528][i];
        let id = 310 + i as i32;
        let on = s.section == i;
        d.hit(id, 11, y, 196, 38);
        if on || d.hover == id {
            d.boxy(
                11,
                y,
                196,
                38,
                10,
                if on {
                    mix(c.card, c.accent, 12)
                } else {
                    c.card
                },
            );
        }
        d.icon(
            [6, 303, 305, 304, 154, 306, 307, 16, 152][i],
            33,
            y + 19,
            18,
            if on { c.accent } else { c.dim },
        );
        d.text(
            54,
            y + 19,
            149,
            14,
            if on { c.accent } else { c.fg },
            true,
            false,
            name,
        );
    }
    d.text(23, 593, 182, 12, c.dim, true, false, "GLIMMER    /    0.9");
    d.text(258, 44, 432, 25, c.fg, true, false, names[s.section]);
    d.text(
        643,
        44,
        207,
        14,
        c.accent,
        true,
        true,
        PROFILES[s.config.profile as usize - 1],
    );
    key(d, &c, 7, 892, 23, 41, 40, 15, "", false);
    let f = s.config;
    use Control::*;
    let group = |d: &mut Canvas, y, label: &str| d.text(260, y, 578, 15, c.fg, true, false, label);
    let r =
        |d: &mut Canvas, y, id, title: &str, desc: &str, ctl| row(d, &c, y, id, title, desc, ctl);
    if s.section == 1 && f.profile == 1 {
        group(d, 103, "Window tiling is off");
        r(
            d,
            126,
            318,
            "Switch desktop profile",
            "Select Tiling desktop or Full desktop to arrange windows",
            Go("Profiles"),
        );
        return;
    }
    match s.section {
        0 => {
            group(d, 103, "Top bar");
            r(
                d,
                126,
                92,
                "Bar height",
                "Adjust the height of the desktop bar",
                Step(92, format!("{} px", bar_h(&v.prefs))),
            );
            r(
                d,
                192,
                90,
                "Media width",
                "Maximum space for track and artist",
                Step(90, format!("{} px", 176 + v.prefs[10] as i32 * 6)),
            );
            r(
                d,
                258,
                CUSTOM,
                "Widgets",
                "Reorder or hide items on the bar",
                Go("Customize"),
            );
            group(d, 355, "Desktop");
            r(
                d,
                378,
                318,
                "Profile",
                "Choose a desktop layout",
                Go(PROFILES[f.profile as usize - 1]),
            );
            r(
                d,
                444,
                332,
                "Frosted glass",
                "Use acrylic on supported Windows desktops",
                Toggle(f.glass),
            );
            r(
                d,
                510,
                333,
                "Animations",
                "Fade in panels and animate dock icons",
                Toggle(f.motion),
            );
        }
        1 => {
            group(d, 101, "Choose a layout");
            for i in 0..3 {
                let x = 258 + i * 219;
                let on = f.layout == i as u8;
                let id = 480 + i;
                d.hit(id, x, 124, 212, 105);
                d.boxy(x, 124, 212, 105, 14, if on { c.soft } else { c.card });
                let preview = Config {
                    layout: i as u8,
                    gap: 20,
                    pad: 0,
                    ..f
                };
                for crate::config::Area(l, t, w, h) in
                    crate::config::tiles(preview, crate::config::Area(0, 0, 960, 420), 3, 96)
                {
                    d.boxy(
                        x + 40 + l * 132 / 960,
                        136 + t * 54 / 420,
                        w * 132 / 960,
                        h * 54 / 420,
                        4,
                        if on { c.accent } else { c.dim },
                    );
                }
                d.text(
                    x,
                    208,
                    212,
                    14,
                    if on { c.accent } else { c.fg },
                    true,
                    true,
                    LAYOUTS[i as usize],
                );
            }
            r(
                d,
                243,
                330,
                "Automatic tiling",
                "Pause to restore your original window positions",
                Toggle(f.tile),
            );
            r(
                d,
                310,
                483,
                "Expand a single window",
                "Off keeps a lone window at its original size",
                Toggle(s.solo),
            );
            for (i, (id, name, value)) in [
                (340, "Inner gap", format!("{} px", f.gap)),
                (342, "Outer gap", format!("{} px", f.pad)),
                (344, "Master width", format!("{}%", f.split)),
            ]
            .into_iter()
            .enumerate()
            {
                let x = 258 + i as i32 * 219;
                d.boxy(x, 385, 212, 81, 12, c.card);
                d.text(x + 4, 405, 204, 14, c.fg, true, true, name);
                d.text(x + 53, 441, 106, 14, c.accent, true, true, &value);
                for j in 0..2 {
                    let l = x + 10 + j * 150;
                    d.hit(id + j, l, 420, 42, 40);
                    d.icon(36 + j, l + 21, 440, 18, c.fg);
                }
            }
            d.text(260,497,645,14,c.dim,false,false,"Ctrl + Alt + F   Float focused window             Ctrl + Alt + M   Make first tile");
            key(
                d,
                &c,
                if f.tile { 349 } else { 330 },
                258,
                526,
                314,
                46,
                -1,
                if f.tile {
                    "Retile now"
                } else {
                    "Enable tiling"
                },
                true,
            );
            key(
                d,
                &c,
                484,
                582,
                526,
                326,
                46,
                -1,
                "Clear floating exceptions",
                false,
            );
            if s.notice.is_empty() {
                d.text(
                    258,
                    596,
                    640,
                    13,
                    c.dim,
                    false,
                    false,
                    &format!("{} windows tiled on your main display", s.tiles_count),
                );
            }
        }
        2 => {
            group(d, 103, "Launcher");
            if f.profile == 3 {
                r(
                    d,
                    126,
                    336,
                    "Show dock",
                    "Quick launchers and running windows",
                    Toggle(f.dock),
                );
                r(
                    d,
                    192,
                    if f.dock { 335 } else { 336 },
                    "Hide Windows taskbar",
                    "Only while the dock is active",
                    if f.dock {
                        Toggle(f.hide)
                    } else {
                        Go("Enable dock")
                    },
                );
                r(
                    d,
                    258,
                    346,
                    "Icon size",
                    "Scale dock buttons independently of the bar",
                    Step(346, format!("{} px", f.size)),
                );
                r(d, 324, 337, "Spotlight", s.shortcut(), Toggle(f.spot));
                group(d, 416, "Pinned shortcuts");
                for (i, name) in ["Search", "Explorer", "Media", "Notes", "Settings"]
                    .iter()
                    .enumerate()
                {
                    key(
                        d,
                        &c,
                        460 + i as i32,
                        258 + i as i32 * 131,
                        443,
                        124,
                        44,
                        -1,
                        name,
                        s.removed & (1 << i) == 0,
                    );
                }
                d.text(
                    260,
                    519,
                    644,
                    14,
                    c.dim,
                    false,
                    false,
                    "Click to pin or unpin. Right-click a dock shortcut for more options.",
                );
                key(d, &c, 465, 258, 541, 205, 36, -1, "Restore all pins", false);
            } else {
                r(
                    d,
                    126,
                    318,
                    "Dock and Spotlight",
                    "Available with the Full desktop profile",
                    Go("Choose profile"),
                );
            }
        }
        3 => {
            group(d, 103, "Surfaces");
            r(
                d,
                126,
                332,
                "Frosted glass",
                "Translucent panels with a tinted fallback",
                Toggle(f.glass),
            );
            r(
                d,
                192,
                155,
                "Light Glimmer",
                "Use light colors for shell panels",
                Toggle(s.light),
            );
            r(
                d,
                258,
                331,
                "Wallpaper colors",
                "Refresh automatically when your background changes",
                Toggle(f.wallpaper),
            );
            r(
                d,
                324,
                338,
                "App window accents",
                "Tint supported borders and captions with wallpaper colors",
                Toggle(f.frames),
            );
            group(d, 417, "Palette");
            for (i, (name, _, _, tint)) in THEMES.iter().enumerate() {
                let x = 258 + (i as i32 % 4) * 164;
                let y = 436 + (i as i32 / 4) * 47;
                let on = v.prefs[8] == i as u8 && !s.light && !f.wallpaper;
                let id = 80 + i as i32;
                d.hit(id, x, y, 158, 42);
                d.boxy(
                    x,
                    y,
                    158,
                    42,
                    12,
                    if on {
                        c.accent
                    } else if d.hover == id {
                        c.soft
                    } else {
                        c.card
                    },
                );
                d.boxy(x + 13, y + 13, 16, 16, 8, *tint);
                d.text(
                    x + 39,
                    y + 21,
                    112,
                    14,
                    if on { c.bg } else { c.fg },
                    true,
                    false,
                    name,
                );
            }
            key(
                d,
                &c,
                88,
                258,
                538,
                202,
                38,
                -1,
                "Pitch black",
                v.prefs[9] == 1,
            );
            key(d, &c, 6, 467, 538, 207, 38, -1, "Accent and island", false);
            key(d, &c, 17, 681, 538, 226, 38, -1, "Size controls", false);
        }
        4 => {
            group(d, 103, "Widgets");
            r(
                d,
                126,
                CUSTOM,
                "Top bar editor",
                "Visibility, order, presets and lyric timing",
                Go("Customize"),
            );
            for (i, (a, b, on)) in [
                ("Date", "Show the date next to the clock", s.layout.date),
                ("Seconds", "Show seconds in the bar clock", s.layout.seconds),
                ("12-hour time", "Show AM or PM", s.layout.twelve),
                ("Media", "Show the current track and artist", s.layout.media),
                (
                    "Playback buttons",
                    "Previous, play and next",
                    s.layout.buttons,
                ),
            ]
            .iter()
            .enumerate()
            {
                r(d, 192 + i as i32 * 66, 230 + i as i32, a, b, Toggle(*on));
            }
        }
        5 => {
            group(d, 103, "Performance");
            r(
                d,
                126,
                333,
                "Panel animations",
                "Animate panels when Windows animation is enabled",
                Toggle(f.motion),
            );
            r(
                d,
                192,
                334,
                "Efficiency mode",
                "Reduce animation speed and background updates",
                Toggle(f.low),
            );
            r(
                d,
                258,
                339,
                "Live visualizer",
                "Animate the album ring and mini player wave",
                Toggle(f.clocks),
            );
        }
        6 => {
            group(d, 103, "Keyboard shortcuts");
            for (i, (title, keys)) in [
                ("Settings", "Ctrl + Alt + G"),
                ("Spotlight", s.shortcut()),
                ("Reapply tiling", "Ctrl + Alt + T"),
                ("Float focused window", "Ctrl + Alt + F"),
                ("Make first tile", "Ctrl + Alt + M"),
                ("Dismiss panel", "Esc"),
            ]
            .iter()
            .enumerate()
            {
                let y = 126 + i as i32 * 68;
                d.boxy(258, y, 650, 60, 12, c.card);
                d.text(277, y + 30, 345, 15, c.fg, true, false, title);
                let enabled = match i {
                    1 => f.spot,
                    2..=4 => f.tile,
                    _ => true,
                };
                d.text(
                    549,
                    y + 30,
                    344,
                    14,
                    if enabled { c.accent } else { c.dim },
                    true,
                    true,
                    if enabled {
                        keys
                    } else if i == 1 {
                        "Spotlight off"
                    } else {
                        "Tiling off"
                    },
                );
            }
            if f.spot {
                r(
                    d,
                    539,
                    485,
                    "Request Win + Space",
                    if s.win_space {
                        "Registered. Disable to leave it to Windows."
                    } else if s.prefer_alt {
                        "Only request Ctrl + Alt + Space"
                    } else {
                        "Windows reserved it. Use the shortcut shown above."
                    },
                    Toggle(!s.prefer_alt),
                );
            }
        }
        7 => {
            group(d, 103, "Playback and notifications");
            for (i, (id, name, hint, n)) in [
                (62, "Stay on top", "Keep Glimmer above other apps", 2),
                (
                    67,
                    "Spotify first",
                    "Prefer Spotify to other media sessions",
                    7,
                ),
                (65, "Banners", "Show incoming alerts on the bar", 5),
                (
                    66,
                    "Timer chime",
                    "Play a sound when your timer finishes",
                    6,
                ),
                (
                    89,
                    "Automatic lyrics",
                    "Send title and artist to LRCLIB for timed lyrics",
                    14,
                ),
                (
                    20,
                    "Windows notifications",
                    "Requires registration and permission",
                    3,
                ),
            ]
            .into_iter()
            .enumerate()
            {
                r(
                    d,
                    126 + i as i32 * 66,
                    id,
                    name,
                    hint,
                    Toggle(v.prefs[n] == u8::from(n == 3)),
                );
            }
            for (i, (id, name)) in [
                (CTRL, "Control center"),
                (CLIPS, "Clipboard"),
                (9, "Quit Glimmer"),
            ]
            .into_iter()
            .enumerate()
            {
                key(
                    d,
                    &c,
                    id,
                    258 + i as i32 * 219,
                    536,
                    212,
                    42,
                    -1,
                    name,
                    false,
                );
            }
        }
        _ => {
            group(d, 103, "Choose a desktop");
            for (i, (name, desc)) in PROFILES
                .iter()
                .zip([
                    "Top bar with the original Windows desktop",
                    "Top bar, automatic tiling and wallpaper colors",
                    "All features, Spotlight and a dock replacing the taskbar",
                ])
                .enumerate()
            {
                r(
                    d,
                    126 + i as i32 * 66,
                    320 + i as i32,
                    name,
                    desc,
                    Go(if f.profile as usize == i + 1 {
                        "Active"
                    } else {
                        "Switch"
                    }),
                );
            }
            group(d, 368, "Session");
            r(
                d,
                392,
                9,
                "Quit Glimmer",
                "Keep settings and restore the Windows desktop",
                Go("Quit"),
            );
        }
    }
    d.text(
        259,
        597,
        649,
        13,
        c.accent,
        true,
        false,
        if s.section == 7 && !v.status.is_empty() {
            v.status
        } else {
            &s.notice
        },
    );
}

pub(super) fn spotlight(d: &mut Canvas, c: &Style, s: &System) {
    d.icon(305, 37, 42, 23, c.accent);
    let q = if s.query.is_empty() {
        "Search apps, windows and Glimmer…".to_string()
    } else {
        format!("{}|", s.query)
    };
    d.text(
        65,
        42,
        462,
        20,
        if s.query.is_empty() { c.dim } else { c.fg },
        true,
        false,
        &q,
    );
    key(d, c, 7, 548, 23, 39, 37, 15, "", false);
    d.boxy(20, 81, 560, 1, 1, c.soft);
    if s.results.is_empty() {
        d.text(30, 248, 540, 17, c.dim, true, true, "No matches");
    }
    for (i, &n) in s.results.iter().enumerate() {
        let Entry(name, kind) = &s.entries[n];
        let y = 96 + i as i32 * 49;
        let (ic, label) = match kind {
            Target::File(_) => (152, "App"),
            Target::Action(_) => (0, "Glimmer"),
            Target::Window(_) => (154, "Window"),
        };
        let id = 400 + i as i32;
        d.hit(id, 14, y, 572, 46);
        if i == s.selected || id == d.hover {
            d.boxy(14, y, 572, 46, 13, c.soft);
        }
        d.icon(ic, 41, y + 23, 19, c.accent);
        d.text(66, y + 23, 390, 15, c.fg, true, false, name);
        d.text(472, y + 23, 102, 13, c.dim, false, true, label);
    }
    d.text(
        24,
        465,
        552,
        13,
        c.dim,
        false,
        true,
        "↑  ↓   Navigate           Enter   Open           Esc   Close",
    );
}
pub fn dock_width(s: &System) -> i32 {
    (s.config.size as i32 + 6) * (s.pins() as i32 + s.windows.len().min(7) as i32)
        + 26
        + if s.windows.len() > 7 { 64 } else { 0 }
}
pub fn shelf(v: &View, s: &System, k: f32) -> (Pixmap, Vec<Hit>) {
    let c = style(v, s);
    let w = dock_width(s);
    let h = s.config.size as i32 + 20;
    let mut d = canvas(w, h, k, &c, v.hover);
    let stride = s.config.size as i32 + 6;
    let more = s.windows.len() > 7;
    if more {
        for (id, x, icon) in [(428, 17 + s.pins() as i32 * stride, 22), (429, w - 39, 23)] {
            d.hit(id, x, 4, 30, h - 8);
            d.icon(
                icon,
                x + 15,
                h / 2,
                19,
                if v.hover == id { c.accent } else { c.dim },
            );
        }
    }
    for (i, (id, ic)) in [
        (
            if s.config.spot { SPOT } else { DASH },
            if s.config.spot { 305 } else { 0 },
        ),
        (450, 308),
        (MEDIA, 1),
        (4, 4),
        (SETTINGS, 6),
    ]
    .into_iter()
    .enumerate()
    {
        if s.removed & (1 << i) != 0 {
            continue;
        }
        let slot = i - (s.removed & ((1 << i) - 1)).count_ones() as usize;
        let x = 9 + slot as i32 * stride;
        d.hit(id, x, 4, stride, h - 8);
        let lift = s.lift[i];
        d.boxy(
            x + 3,
            10 - (lift * 5.).round() as i32,
            stride - 6,
            h - 20,
            13,
            mix(c.card, c.accent, (lift * 100.) as u32),
        );
        d.icon(
            ic,
            x + stride / 2,
            h / 2 - (lift * 5.).round() as i32,
            (stride - 6).min(24 + (lift * 5.) as i32),
            if lift > 0.5 {
                c.bg
            } else {
                [c.accent, 0xe0b86d, 0xa698f5, 0x68b6c4, c.dim][i]
            },
        );
    }
    if !s.windows.is_empty() && s.pins() > 0 {
        d.boxy(13 + stride * s.pins() as i32, 14, 1, h - 28, 0, c.soft);
    }
    for (i, name) in s.windows.iter().skip(s.first).take(7).enumerate() {
        let x = 17 + (i as i32 + s.pins() as i32) * stride + if more { 32 } else { 0 };
        let id = 420 + i as i32;
        d.hit(id, x, 4, stride, h - 8);
        let lift = s.lift[5 + i];
        let dy = (lift * 5.).round() as i32;
        d.boxy(
            x + 3,
            10 - dy,
            stride - 6,
            h - 20,
            13,
            mix(c.card, c.accent, (lift * 26.) as u32),
        );
        if s.icons.get(i + s.first).copied().unwrap_or(0) == 0 {
            d.text(
                x + 3,
                h / 2 - dy,
                stride - 6,
                17,
                c.fg,
                true,
                true,
                &name.chars().take(2).collect::<String>().to_uppercase(),
            );
        }
        let active = s.active == Some(i + s.first);
        let n = if active { 18 } else { 6 };
        d.boxy(
            x + stride / 2 - n / 2,
            h - 7,
            n,
            3,
            1,
            if active { c.accent } else { c.dim },
        );
    }
    (d.p, d.hits)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn desktop_screens() {
        let mut s = System {
            config: Config::profile(3),
            color: Some(0x55ad9e),
            fallback: true,
            win_space: true,
            tiles_count: 3,
            windows: vec!["Files".into(), "Studio".into()],
            ..Default::default()
        };
        let mut v = View {
            prefs: defaults(),
            page: SETTINGS,
            ..Default::default()
        };
        let export = std::env::var_os("GLIMMER_DESKTOP_PREVIEW").is_some();
        for i in 0..9 {
            s.section = i;
            let (img, hits) = panel(&v, &s, 1.);
            assert!(hits
                .iter()
                .all(|&(_, x, y, w, h)| x >= 0 && y >= 0 && x + w <= 960 && y + h <= 620));
            if export && i == 1 {
                img.save_png("../Glimmer-09-Tiling.png").unwrap();
            }
            if export && i == 2 {
                img.save_png("../Glimmer-09-Dock.png").unwrap();
            }
            if export && i == 3 {
                img.save_png("../Glimmer-09-Appearance.png").unwrap();
            }
            if export && i == 0 {
                img.save_png("../Glimmer-09-Settings.png").unwrap();
            }
        }
        for n in 1..=3 {
            let (img, hits) = installer(Config::profile(n), 0, 1., false, false, false);
            assert_eq!(hits.len(), 6);
            if export && n == 3 {
                img.save_png("../Glimmer-09-Setup.png").unwrap();
            }
        }
        s.entries = vec![Entry("Files".into(), Target::Action(1))];
        s.results = vec![0];
        v.page = SPOT;
        assert!(panel(&v, &s, 1.).1.iter().any(|e| e.0 == 400));
        let (img, hits) = shelf(&v, &s, 1.);
        assert_eq!(img.width(), dock_width(&s) as u32);
        assert_eq!(hits.len(), 7);
    }
}
#[cfg(test)]
#[test]
fn desktop_preview() {
    let mut s = System {
        config: Config::profile(3),
        color: Some(0x5ca7a1),
        name: "Alex".into(),
        vol: Some(65),
        battery: Some(84),
        weather: "6°C".into(),
        network: "Studio".into(),
        windows: vec!["Files".into(), "Studio".into()],
        ..Default::default()
    };
    s.layout.dense = true;
    let mut v = View {
        page: SPOT,
        prefs: defaults(),
        title: "Blue Hour",
        artist: "Violet Coast",
        playing: true,
        now: "18:42",
        date: (2026, 12, 31),
        metrics: Metrics {
            ram: Some(52),
            ..Default::default()
        },
        ..Default::default()
    };
    s.entries = vec![
        Entry("Studio notes".into(), Target::Window(0)),
        Entry("Studio".into(), Target::File("Studio.lnk".into())),
        Entry("Settings".into(), Target::Action(SETTINGS)),
        Entry(
            "System information".into(),
            Target::File("System.lnk".into()),
        ),
        Entry("Sound settings".into(), Target::Action(CTRL)),
        Entry(
            "Snipping Tool".into(),
            Target::File("Snipping Tool.lnk".into()),
        ),
        Entry("Services".into(), Target::File("Services.lnk".into())),
    ];
    s.query = "s".into();
    s.results = crate::config::matches(&s.entries, &s.query);
    s.selected = 1;
    let (search, hits) = panel(&v, &s, 1.);
    assert_eq!(hits.iter().filter(|e| e.0 >= 400).count(), 7);
    if std::env::var_os("GLIMMER_DESKTOP_PREVIEW").is_none() {
        return;
    }
    let mut d = canvas(1360, 768, 1., &base(), 0);
    scene(&mut d, 0, 0, 1360, 768);
    let (bar, _) = bar(&v, &s, 1360, 1.);
    v.hover = SPOT;
    let (shelf, _) = shelf(&v, &s, 1.);
    let x = (1360 - shelf.width() as i32) / 2;
    for (img, x, y, r) in [
        (&bar, 0, 0, 0),
        (&search, 380, 139, 26),
        (&shelf, x, 695, 32),
    ] {
        let mut mask = Mask::new(1360, 768).unwrap();
        mask.fill_path(
            &round(x, y, img.width() as i32, img.height() as i32, r),
            FillRule::Winding,
            true,
            Transform::identity(),
        );
        d.p.draw_pixmap(
            x,
            y,
            img.as_ref(),
            &PixmapPaint::default(),
            Transform::identity(),
            Some(&mask),
        );
    }
    d.p.save_png("../Glimmer-09-Desktop.png").unwrap();
}

// Premultiply the surface pixels for the system backdrop. Preserve foreground text.
pub fn tint(image: &mut Pixmap, light: bool) {
    for p in image.data_mut().chunks_exact_mut(4) {
        if p[3] == 255
            && if light {
                p[0].min(p[1]).min(p[2]) > 215
            } else {
                p[0].max(p[1]).max(p[2]) < 100
            }
        {
            for pixel in &mut p[..3] {
                *pixel = (*pixel as u16 * 2 / 3) as u8;
            }
            p[3] = 170;
        }
    }
}
#[cfg(test)]
#[test]
fn glass_alpha() {
    for light in [false, true] {
        let mut img = Pixmap::new(1, 1).unwrap();
        img.fill(color(if light { 0xffffff } else { 0x333333 }));
        tint(&mut img, light);
        assert_eq!(img.data()[3], 170);
        assert_eq!(img.data()[0], if light { 170 } else { 34 });
    }
}

pub fn tooltip(s: &System, v: &View, id: i32, k: f32) -> Pixmap {
    let c = style(v, s);
    let label = match id {
        SPOT => "Spotlight",
        DASH => "Dashboard",
        450 => "File Explorer",
        MEDIA => "Media",
        4 => "Notes",
        SETTINGS => "Glimmer settings",
        420..=426 => s
            .windows
            .get(s.first + (id - 420) as usize)
            .map_or("Window", String::as_str),
        428 => "Previous windows",
        429 => "More windows",
        _ => "",
    };
    let width = (label.chars().count() as i32 * 9 + 36).clamp(92, 336);
    let mut d = canvas(width, 36, k, &c, 0);
    d.text(9, 18, width - 18, 14, c.fg, true, true, label);
    d.p
}
#[test]
fn dock_and_preferences() {
    let mut s = System {
        config: Config::profile(3),
        windows: (0..16).map(|i| format!("Editor {i}")).collect(),
        ..Default::default()
    };
    let v = View {
        prefs: defaults(),
        page: SETTINGS,
        ..Default::default()
    };
    for first in [0, 7, 9] {
        s.first = first;
        for size in [32, 44, 64] {
            s.config.size = size;
            let (_, hits) = shelf(&v, &s, 1.25);
            assert_eq!(hits.len(), 14);
            for (i, &(id, x, _, w, _)) in hits.iter().enumerate() {
                assert!(x >= 0 && x + w <= dock_width(&s));
                assert!(hits[..i]
                    .iter()
                    .all(|&(_, a, _, b, _)| a + b <= x || x + w <= a));
                assert!(tooltip(&s, &v, id, 1.).width() >= 92);
            }
        }
    }
    s.section = 7;
    let (_, hits) = panel(&v, &s, 1.);
    for id in [62, 67, 65, 66, 89, 20, 9] {
        assert!(hits.iter().any(|e| e.0 == id));
    }
    let (_, hits) = installer(s.config, 0, 1., false, true, true);
    assert_eq!(hits.iter().map(|h| h.0).collect::<Vec<_>>(), [7, 399]);
}

#[test]
fn pin_combinations_and_shortcuts() {
    let mut s = System {
        config: Config::profile(3),
        windows: (0..10).map(|i| i.to_string()).collect(),
        ..Default::default()
    };
    let v = View {
        prefs: defaults(),
        ..Default::default()
    };
    for mask in 0..32 {
        s.removed = mask;
        let (img, hits) = shelf(&v, &s, 1.);
        assert_eq!(hits.len(), s.pins() + 9);
        for (i, &(_, x, _, w, _)) in hits.iter().enumerate() {
            assert!(x >= 0 && x + w <= img.width() as i32);
            assert!(hits[..i]
                .iter()
                .all(|&(_, a, _, b, _)| a + b <= x || x + w <= a));
        }
    }
    s.fallback = true;
    assert_eq!(s.shortcut(), "Ctrl + Alt + Space");
    s.win_space = true;
    assert!(s.shortcut().contains("Win + Space"));
}
