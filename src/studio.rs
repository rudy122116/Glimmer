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
            2 => "Arrange windows on demand.",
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
        "Windows x64    /    v1.0.0",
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
    if s.light || v.prefs[9] == 1 || (v.prefs[8] != 0 || v.prefs[1] == 6) && !s.config.wallpaper {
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
    for (t, y) in [("DESKTOP", 86), ("PERSONALIZATION", 312), ("SYSTEM", 456)] {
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
        "Pinned apps",
        "Window behavior",
    ];
    for (i, &name) in names.iter().enumerate() {
        let y = [101, 140, 218, 329, 368, 407, 470, 509, 548, 257, 179][i];
        let id = if i == 10 { 500 } else { 310 + i as i32 };
        let on = s.section == i || s.section == 11 && i == 1;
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
            [6, 303, 305, 304, 154, 306, 307, 16, 152, 308, 154][i],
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
    d.text(23, 603, 182, 11, c.dim, true, false, "GLIMMER    /    1.0");
    d.text(
        258,
        44,
        432,
        25,
        c.fg,
        true,
        false,
        if s.section == 11 {
            "Choose windows"
        } else {
            names[s.section]
        },
    );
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
                "Off keeps windows where you put them until Arrange now",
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
            d.text(
                260,
                495,
                645,
                14,
                c.dim,
                false,
                false,
                if s.tile_info.is_empty() {
                    "Choose a layout, then arrange your open windows."
                } else {
                    &s.tile_info
                },
            );
            key(d, &c, 349, 258, 526, 212, 46, -1, "Arrange now", true);
            key(
                d,
                &c,
                501,
                477,
                526,
                212,
                46,
                -1,
                "Restore positions",
                false,
            );
            key(d, &c, 527, 696, 526, 212, 46, -1, "Choose windows", false);
        }
        2 => {
            group(d, 96, "Launcher");
            r(
                d,
                115,
                336,
                "Show dock",
                "Show pinned launchers along the bottom",
                Toggle(f.dock),
            );
            r(
                d,
                181,
                335,
                "Hide Windows taskbar",
                "Only while the dock is visible",
                Toggle(f.hide),
            );
            r(
                d,
                247,
                502,
                "Running windows",
                "Show open windows to the right of your pins",
                Toggle(s.personal.running),
            );
            r(d, 313, 337, "Spotlight", &s.shortcut(), Toggle(f.spot));
            for (i, (id, name, value)) in [
                (346, "Icon size", f.size as i32),
                (503, "Spacing", s.personal.spacing),
            ]
            .into_iter()
            .enumerate()
            {
                let x = 258 + i as i32 * 328;
                d.boxy(x, 386, 322, 62, 12, c.card);
                d.text(x + 17, 417, 123, 15, c.fg, true, false, name);
                d.text(
                    x + 174,
                    417,
                    80,
                    14,
                    c.accent,
                    true,
                    true,
                    &format!("{value} px"),
                );
                for j in 0..2 {
                    let l = x + 144 + j * 104;
                    d.hit(id + j, l, 394, 42, 46);
                    d.icon(
                        36 + j,
                        l + 21,
                        417,
                        19,
                        if d.hover == id + j { c.accent } else { c.fg },
                    );
                }
            }
            d.text(275, 488, 142, 15, c.fg, true, false, "Alignment");
            for (i, label) in ["Left", "Center", "Right"].into_iter().enumerate() {
                key(
                    d,
                    &c,
                    505 + i as i32,
                    432 + i as i32 * 160,
                    467,
                    154,
                    42,
                    -1,
                    label,
                    i == s.personal.align,
                );
            }
            key(
                d,
                &c,
                319,
                258,
                531,
                322,
                44,
                -1,
                &format!("Manage pins   ·   {}", s.pins()),
                false,
            );
            key(
                d,
                &c,
                508,
                586,
                531,
                322,
                44,
                37,
                "Pin an application",
                true,
            );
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
                "Animations",
                "Animate tiles, panels and dock icons",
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
            r(
                d,
                324,
                520,
                "Transition duration",
                "Window movement and panel fades. Set to 0 for instant.",
                Step(520, format!("{} ms", s.personal.speed)),
            );
        }
        6 => {
            let recording = s.recording;
            d.text(259,89,646,14,c.dim,false,false,if recording.is_some(){"Press a combination. Esc cancels. Use Ctrl, Alt or Win with a letter, number, Space or F1–F11."}else{"Select an action to change its shortcut. Esc closes an open panel."});
            for (i, title) in crate::personal::ACTIONS.iter().enumerate() {
                let id = 510 + i as i32;
                let y = 110 + i as i32 * 52;
                let rec = recording == Some(i);
                d.hit(id, 258, y, 650, 48);
                d.boxy(
                    258,
                    y,
                    650,
                    48,
                    11,
                    if d.hover == id || rec { c.soft } else { c.card },
                );
                d.text(276, y + 24, 205, 15, c.fg, true, false, title);
                let (state, col) = if rec {
                    ("Listening", c.accent)
                } else if i == 1 && !f.spot {
                    ("Spotlight off", c.dim)
                } else if s.registered[i] {
                    ("Active", c.accent)
                } else {
                    ("Unavailable", if s.light { 0xac4131 } else { 0xffb7a3 })
                };
                d.boxy(488, y + 21, 7, 7, 3, col);
                d.text(504, y + 24, 114, 13, col, true, false, state);
                let label = s.personal.keys[i].label();
                d.text(
                    618,
                    y + 24,
                    243,
                    14,
                    c.fg,
                    true,
                    true,
                    if rec { "Press keys…" } else { &label },
                );
                d.icon(23, 883, y + 24, 16, c.dim);
            }
            r(
                d,
                479,
                485,
                "Also request Win + Space",
                if !f.spot {
                    "Enable Spotlight in Dock & Spotlight"
                } else if s.prefer_alt {
                    "Leave this combination to Windows"
                } else if s.win_space {
                    "Active alongside your Spotlight shortcut"
                } else {
                    "Unavailable or already assigned. Use the key above."
                },
                Toggle(!s.prefer_alt),
            );
            key(d, &c, 517, 258, 550, 212, 35, -1, "Retry keys", false);
            key(d, &c, 519, 477, 550, 212, 35, -1, "Fix conflicts", false);
            key(d, &c, 518, 696, 550, 212, 35, -1, "Restore defaults", false);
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
        11 => {
            d.text(
                260,
                94,
                640,
                14,
                c.dim,
                false,
                false,
                "Click an eligible app to include or exclude it for this session.",
            );
            let start = s.window_page * 6;
            for (i, (name, &state)) in s
                .windows
                .iter()
                .zip(&s.choices)
                .skip(start)
                .take(6)
                .enumerate()
            {
                let y = 120 + i as i32 * 56;
                let id = 530 + i as i32;
                let available = matches!(state, "Included" | "Floating" | "Restore & tile");
                d.boxy(
                    258,
                    y,
                    650,
                    52,
                    10,
                    if available && d.hover == id {
                        c.soft
                    } else {
                        c.card
                    },
                );
                d.icon(
                    154,
                    286,
                    y + 26,
                    18,
                    if available { c.accent } else { c.dim },
                );
                d.text(311, y + 26, 351, 14, c.fg, true, false, name);
                d.text(672, y + 26, 142, 13, c.dim, false, true, state);
                if available {
                    d.hit(id, 258, y, 650, 52);
                    switch(d, &c, 843, y + 26, state != "Floating");
                }
            }
            if s.windows.is_empty() {
                d.text(
                    259,
                    262,
                    645,
                    16,
                    c.dim,
                    false,
                    true,
                    "Open two resizable apps on your main display to get started.",
                );
            }
            if start > 0 {
                key(d, &c, 536, 753, 463, 46, 40, 22, "", false);
            }
            if s.windows.len() > 6 {
                d.text(
                    803,
                    483,
                    55,
                    14,
                    c.dim,
                    true,
                    true,
                    &format!("{}/{}", s.window_page + 1, s.windows.len().div_ceil(6)),
                );
            }
            if start + 6 < s.windows.len() {
                key(d, &c, 537, 862, 463, 46, 40, 23, "", false);
            }
            key(d, &c, 349, 258, 526, 212, 46, -1, "Arrange now", true);
            key(d, &c, 311, 477, 526, 212, 46, -1, "Layouts", false);
            key(d, &c, 500, 696, 526, 212, 46, -1, "Window behavior", false);
            if s.notice.is_empty() {
                d.text(259, 597, 649, 13, c.dim, true, false, &s.tile_info);
            }
        }
        9 => {
            group(d, 95, "Built-in shortcuts");
            for (i, name) in [
                if f.spot { "Spotlight" } else { "Dashboard" },
                "Explorer",
                "Media",
                "Notes",
                "Settings",
            ]
            .iter()
            .enumerate()
            {
                key(
                    d,
                    &c,
                    460 + i as i32,
                    258 + i as i32 * 131,
                    116,
                    124,
                    39,
                    -1,
                    name,
                    s.removed & (1 << i) == 0,
                );
            }
            group(
                d,
                197,
                &format!("Applications   ·   {} / 12", s.personal.apps.len()),
            );
            key(d, &c, 508, 718, 176, 190, 40, 37, "Pin application", true);
            let start = s.pin_page * 5;
            if s.personal.apps.is_empty() {
                d.boxy(258, 233, 650, 265, 18, c.card);
                d.icon(308, 582, 299, 38, c.accent);
                d.text(
                    270,
                    351,
                    625,
                    18,
                    c.fg,
                    true,
                    true,
                    "Add your favorite apps",
                );
                d.text(
                    270,
                    391,
                    625,
                    14,
                    c.dim,
                    false,
                    true,
                    "Choose an .exe or .lnk, or right-click a running app in the dock.",
                );
                d.text(
                    270,
                    418,
                    625,
                    14,
                    c.dim,
                    false,
                    true,
                    "You can also pin Start menu results from Spotlight.",
                );
            }
            for (i, path) in s.personal.apps.iter().enumerate().skip(start).take(5) {
                let y = 230 + ((i - start) * 56) as i32;
                d.boxy(258, y, 650, 52, 10, c.card);
                d.text(
                    270,
                    y + 26,
                    32,
                    14,
                    c.accent,
                    true,
                    true,
                    &format!("{:02}", i + 1),
                );
                d.text(
                    317,
                    y + 17,
                    380,
                    15,
                    c.fg,
                    true,
                    false,
                    crate::personal::name(path),
                );
                d.text(
                    317,
                    y + 36,
                    380,
                    12,
                    c.dim,
                    false,
                    false,
                    &path.to_string_lossy(),
                );
                if i > 0 {
                    key(d, &c, 620 + i as i32, 705, y + 6, 42, 40, 168, "", false);
                }
                if i + 1 < s.personal.apps.len() {
                    key(d, &c, 640 + i as i32, 751, y + 6, 42, 40, 169, "", false);
                }
                key(
                    d,
                    &c,
                    660 + i as i32,
                    797,
                    y + 6,
                    99,
                    40,
                    -1,
                    "Unpin",
                    false,
                );
            }
            key(
                d,
                &c,
                465,
                258,
                529,
                212,
                43,
                -1,
                "Restore built-ins",
                false,
            );
            if start > 0 {
                key(d, &c, 522, 695, 529, 48, 43, 22, "", false);
            }
            if s.personal.apps.len() > 5 {
                d.text(
                    751,
                    550,
                    96,
                    13,
                    c.dim,
                    true,
                    true,
                    &format!("{} / {}", s.pin_page + 1, s.personal.apps.len().div_ceil(5)),
                );
            }
            if s.personal.apps.len() > start + 5 {
                key(d, &c, 523, 860, 529, 48, 43, 23, "", false);
            }
        }
        10 => {
            group(d, 98, "During arrangement");
            r(
                d,
                120,
                524,
                "Tile title bars",
                "Show the app title and window controls above each tile",
                Toggle(s.personal.titles),
            );
            r(
                d,
                186,
                525,
                "Include maximized windows",
                "Restore them to tile only when you choose Arrange now",
                Toggle(s.personal.include_max),
            );
            r(
                d,
                252,
                526,
                "Drag to float",
                "Keep a tile out of future layouts after a manual move",
                Toggle(s.personal.drag_free),
            );
            r(
                d,
                318,
                484,
                "Floating windows",
                "Clear session exceptions and arrange again",
                Go("Include all"),
            );
            r(
                d,
                384,
                520,
                "Transition duration",
                "Also applies to panel fades. Set to 0 for instant.",
                Step(520, format!("{} ms", s.personal.speed)),
            );
            key(d, &c, 311, 258, 485, 322, 46, -1, "Layout settings", false);
            key(d, &c, 316, 586, 485, 322, 46, -1, "Edit shortcuts", false);
            d.text(259,559,647,13,c.dim,false,false,"Native title bars are preserved. Full-screen and fixed-size apps stay outside layouts.");
        }
        _ => {
            group(d, 103, "Choose a desktop");
            for (i, (name, desc)) in PROFILES
                .iter()
                .zip([
                    "Top bar with the original Windows desktop",
                    "Top bar, on-demand tiling and wallpaper colors",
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
        if let Target::File(path) = kind {
            let pinned = s.personal.find(path).is_some();
            key(
                d,
                c,
                680 + i as i32,
                467,
                y + 5,
                103,
                36,
                -1,
                if pinned { "Unpin" } else { "Pin to dock" },
                pinned,
            );
        } else {
            d.text(472, y + 23, 102, 13, c.dim, false, true, label);
        }
    }
    d.text(
        24,
        465,
        552,
        13,
        c.dim,
        false,
        true,
        if s.notice.is_empty() {
            "↑  ↓   Navigate           Enter   Open           Esc   Close"
        } else {
            &s.notice
        },
    );
}
pub fn dock_width(s: &System) -> i32 {
    s.stride() * (s.pins() as i32 + s.running().min(7) as i32)
        + 26
        + if s.running() > 7 { 64 } else { 0 }
}
pub fn shelf(v: &View, s: &System, k: f32) -> (Pixmap, Vec<Hit>) {
    let c = style(v, s);
    let w = dock_width(s);
    let h = s.config.size as i32 + 20;
    let mut d = canvas(w, h, k, &c, v.hover);
    let stride = s.stride();
    let more = s.running() > 7;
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
    for (i, path) in s.personal.apps.iter().enumerate() {
        let x = 9 + (s.pins() - s.personal.apps.len() + i) as i32 * stride;
        let lift = s.lift[12 + i];
        let dy = (lift * 5.).round() as i32;
        d.hit(600 + i as i32, x, 4, stride, h - 8);
        d.boxy(
            x + 3,
            10 - dy,
            stride - 6,
            h - 20,
            13,
            mix(c.card, c.accent, (lift * 26.) as u32),
        );
        if s.pin_icons.get(i).copied().unwrap_or(0) == 0 {
            d.text(
                x + 3,
                h / 2 - dy,
                stride - 6,
                17,
                c.fg,
                true,
                true,
                &crate::personal::name(path)
                    .chars()
                    .take(2)
                    .collect::<String>()
                    .to_uppercase(),
            );
        }
    }
    if s.running() == 0 {
        return (d.p, d.hits);
    }
    if s.pins() > 0 {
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
            registered: [true; 7],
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
        s.tile_info = "Choose a layout, then arrange your open windows.".into();
        s.personal.apps = ["Firefox", "Visual Studio Code", "Spotify", "File Explorer"]
            .map(|n| std::path::PathBuf::from(format!("C:/Apps/{n}.exe")))
            .to_vec();
        s.choices = vec!["Included", "Floating"];
        for i in 0..12 {
            s.section = i;
            let (img, hits) = panel(&v, &s, 1.);
            assert!(hits
                .iter()
                .all(|&(_, x, y, w, h)| x >= 0 && y >= 0 && x + w <= 960 && y + h <= 620));
            if export && i == 11 {
                img.save_png("../Glimmer-10-Windows.png").unwrap();
            }
            if export && matches!(i, 6 | 9 | 10) {
                img.save_png(format!(
                    "../Glimmer-10-{}.png",
                    match i {
                        6 => "Keys",
                        9 => "Pins",
                        _ => "Behavior",
                    }
                ))
                .unwrap();
            }
            if export && i == 1 {
                img.save_png("../Glimmer-10-Tiling.png").unwrap();
            }
            if export && i == 2 {
                img.save_png("../Glimmer-10-Dock.png").unwrap();
            }
            if export && i == 3 {
                img.save_png("../Glimmer-10-Appearance.png").unwrap();
            }
            if export && i == 0 {
                img.save_png("../Glimmer-10-Settings.png").unwrap();
            }
        }
        for n in 1..=3 {
            let (img, hits) = installer(Config::profile(n), 0, 1., false, false, false);
            assert_eq!(hits.len(), 6);
            if export && n == 3 {
                img.save_png("../Glimmer-10-Setup.png").unwrap();
            }
        }
        s.entries = vec![Entry("Files".into(), Target::Action(1))];
        s.results = vec![0];
        v.page = SPOT;
        assert!(panel(&v, &s, 1.).1.iter().any(|e| e.0 == 400));
        let (img, hits) = shelf(&v, &s, 1.);
        assert_eq!(img.width(), dock_width(&s) as u32);
        assert_eq!(hits.len(), s.pins() + 2);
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
    assert_eq!(
        hits.iter().filter(|e| (400..=406).contains(&e.0)).count(),
        7
    );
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
    d.p.save_png("../Glimmer-10-Desktop.png").unwrap();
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
        600..=611 => s
            .personal
            .apps
            .get((id - 600) as usize)
            .map_or("App", |p| crate::personal::name(p)),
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
    s.registered[1] = true;
    assert_eq!(s.shortcut(), "Ctrl + Alt + Space");
    s.win_space = true;
    assert!(s.shortcut().contains("Win + Space"));
}

pub fn caption_hit(width: i32, x: i32) -> i32 {
    if x < width - 132 || x >= width {
        0
    } else {
        (x - width + 132) / 33 + 1
    }
}
pub fn caption(v: &View, s: &System, title: &str, width: i32, k: f32, active: bool) -> Pixmap {
    let c = style(v, s);
    let mut d = canvas(width, 32, k, &c, 0);
    d.p.fill(color(if active {
        mix(c.card, c.accent, 13)
    } else {
        c.card
    }));
    d.boxy(10, 11, 7, 7, 3, if active { c.accent } else { c.dim });
    d.text(26, 15, width - 162, 13, c.fg, true, false, title);
    for (i, id) in [139, 36, 309, 15].iter().enumerate() {
        d.icon(
            *id,
            width - 116 + i as i32 * 33,
            15,
            16,
            if i == 3 && !s.light { 0xffb7ac } else { c.fg },
        );
    }
    d.p
}

#[test]
fn dock_apps_layout_and_pagination() {
    let v = View {
        prefs: defaults(),
        page: SETTINGS,
        ..Default::default()
    };
    let mut s = System {
        config: Config::profile(3),
        windows: (0..15).map(|i| format!("App {i}")).collect(),
        section: 9,
        ..Default::default()
    };
    s.personal.apps = (0..12)
        .map(|i| format!("C:/Tools/Test {i}.exe").into())
        .collect();
    for page in 0..3 {
        s.pin_page = page;
        let (_, hits) = panel(&v, &s, 1.);
        for i in 0..12 {
            assert_eq!(hits.iter().any(|e| e.0 == 660 + i as i32), i / 5 == page);
        }
        assert_eq!(hits.iter().any(|e| e.0 == 522), page != 0);
        assert_eq!(hits.iter().any(|e| e.0 == 523), page != 2);
    }
    for spacing in [0, 6, 20] {
        s.personal.spacing = spacing;
        for mask in [0, 1, 24, 31] {
            s.removed = mask;
            for running in [false, true] {
                s.personal.running = running;
                let (img, hits) = shelf(&v, &s, 1.);
                assert_eq!(hits.len(), s.pins() + if running { 9 } else { 0 });
                for (i, &(id, x, _, w, _)) in hits.iter().enumerate() {
                    assert!(x >= 0 && x + w <= img.width() as i32);
                    assert!(hits[..i]
                        .iter()
                        .all(|&(other, l, _, r, _)| id != other && (l + r <= x || x + w <= l)));
                }
                for i in 600..=611 {
                    assert!(hits.iter().any(|e| e.0 == i));
                }
            }
        }
    }
}
#[test]
fn shortcuts_picker_and_spotlight_targets() {
    let mut v = View {
        prefs: defaults(),
        page: SETTINGS,
        ..Default::default()
    };
    for n in 1..=3 {
        let mut s = System {
            config: Config::profile(n),
            ..Default::default()
        };
        for (page, ids) in [
            (1, &[349, 501, 527, 330, 480, 481, 482][..]),
            (2, &[319, 336, 337, 502, 503, 504, 505, 506, 507, 508]),
            (6, &[510, 511, 512, 513, 514, 515, 516, 517, 518, 519]),
            (10, &[524, 525, 526, 520, 521, 484]),
        ] {
            s.section = page;
            let (_, hits) = panel(&v, &s, 1.);
            for &id in ids {
                assert!(hits.iter().any(|e| e.0 == id), "missing {id}");
            }
        }
        s.section = 11;
        s.windows = vec!["One".into(), "Two".into(), "Three".into()];
        s.choices = vec!["Included", "Minimized", "Floating"];
        let (_, hits) = panel(&v, &s, 1.);
        assert!(hits.iter().any(|e| e.0 == 530));
        assert!(!hits.iter().any(|e| e.0 == 531));
        assert!(hits.iter().any(|e| e.0 == 532));
    }
    v.page = SPOT;
    let s = System {
        entries: vec![Entry("Editor".into(), Target::File("Editor.lnk".into()))],
        results: vec![0],
        ..Default::default()
    };
    let (_, hits) = panel(&v, &s, 1.);
    let at = |x| {
        hits.iter()
            .rev()
            .find(|&&(_, l, t, w, h)| x >= l && x < l + w && 115 >= t && 115 < t + h)
            .unwrap()
            .0
    };
    assert_eq!(at(300), 400);
    assert_eq!(at(520), 680);
}
#[test]
fn title_controls() {
    let v = View {
        prefs: defaults(),
        ..Default::default()
    };
    let s = System::default();
    for width in [190, 400, 1280] {
        assert_eq!(caption_hit(width, 34), 0);
        for i in 0..4 {
            assert_eq!(caption_hit(width, width - 116 + i * 33), i + 1);
        }
        let img = caption(&v, &s, "Files", width, 1.5, true);
        assert_eq!(img.height(), 48);
    }
}
