use super::*;
use crate::config::{Config, Entry, Target};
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
    d.boxy(x + w * 73 / 100, y + h / 6, 62, 62, 31, 0xf4f8d7);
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

pub fn installer(
    cfg: Config,
    hover: i32,
    k: f32,
    working: bool,
    upgrade: bool,
    done: bool,
) -> (Pixmap, Vec<Hit>) {
    let c = base();
    let mut d = canvas(640, 444, k, &c, hover);
    scene(&mut d, 0, 0, 640, 154);
    d.boxy(26, 24, 588, 34, 17, 0x151d22);
    d.icon(0, 49, 41, 20, MINT);
    d.icon(305, 85, 41, 16, c.dim);
    d.text(105, 41, 101, 13, c.fg, true, false, "Spotlight");
    d.text(230, 41, 180, 13, c.fg, true, true, "Fri, Jan 8    18:42");
    for (i, ic) in [137, 130, 135, 310].into_iter().enumerate() {
        d.icon(ic, 492 + i as i32 * 32, 41, 16, c.fg);
    }
    d.icon(0, 46, 196, 31, MINT);
    d.text(
        75,
        196,
        316,
        26,
        c.fg,
        true,
        false,
        if done { "Glimmer is ready" } else { "Glimmer" },
    );
    d.text(
        435,
        196,
        170,
        13,
        c.dim,
        true,
        true,
        "1.1   /   Windows x64",
    );
    d.text(
        34,
        243,
        576,
        16,
        c.fg,
        true,
        false,
        if done {
            "Launch Glimmer and open Settings from the gear on your bar."
        } else {
            "A status bar for your desktop and a quick launcher for your apps."
        },
    );
    d.text(
        34,
        275,
        576,
        14,
        c.dim,
        false,
        false,
        if upgrade {
            "Your notes, themes and bar preferences are kept."
        } else {
            "Installs for your Windows account. Open Spotlight with Alt + Space."
        },
    );
    if !done {
        d.boxy(32, 302, 576, 51, 13, c.card);
        d.text(
            50,
            327,
            420,
            14,
            c.fg,
            true,
            false,
            "Use frosted glass on supported Windows versions",
        );
        switch(&mut d, &c, 544, 327, cfg.glass);
        d.hit(332, 32, 302, 576, 51);
    }
    key(
        &mut d,
        &c,
        7,
        32,
        377,
        135,
        44,
        -1,
        if done { "Close" } else { "Cancel" },
        false,
    );
    key(
        &mut d,
        &c,
        399,
        383,
        377,
        225,
        44,
        -1,
        if working {
            "Installing…"
        } else if done {
            "Launch Glimmer"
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
    let c = style(v, s);
    let _ = theme;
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

    let mut heading = "General";
    for (i, (section, name, icon)) in [
        (0, "General", 6),
        (4, "Status bar", 154),
        (6, "Spotlight & keys", 305),
        (3, "Appearance", 304),
        (5, "Motion", 306),
        (7, "Preferences", 310),
    ]
    .into_iter()
    .enumerate()
    {
        let id = 310 + section;
        let y = 106 + i as i32 * 51;
        let on = section as usize == s.section;
        if on {
            heading = name;
        }
        d.hit(id, 12, y, 194, 44);
        if on || d.hover == id {
            d.boxy(12, y, 194, 44, 12, if on { c.soft } else { c.card });
        }
        d.icon(icon, 35, y + 22, 18, if on { c.accent } else { c.dim });
        d.text(
            56,
            y + 22,
            148,
            14,
            if on { c.accent } else { c.fg },
            true,
            false,
            name,
        );
    }
    key(d, &c, SPOT, 16, 521, 186, 42, 305, "Open Spotlight", false);
    d.text(26, 590, 170, 12, c.dim, true, false, "GLIMMER    /    1.1");
    d.text(258, 44, 500, 25, c.fg, true, false, heading);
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
                316,
                "Spotlight & shortcuts",
                "Change global shortcuts or check availability",
                Go("Configure"),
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
                "Fade panels in when they open",
                Toggle(f.motion),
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
                "Animate panels when they open",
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
                "Set the panel fade time. Zero opens instantly.",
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
                338,
                SPOT,
                "Open Spotlight",
                "Search apps, windows and Glimmer tools",
                Go("Launch"),
            );
            d.text(
                260,
                435,
                640,
                14,
                c.dim,
                false,
                false,
                "Alt + Space is the default. If another app uses it, pick a different combination.",
            );
            d.text(
                260,
                466,
                640,
                14,
                c.dim,
                false,
                false,
                "Use Tab in Spotlight to switch between search categories.",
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
        _ => {}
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
    d.boxy(16, 16, 568, 59, 18, c.card);
    d.icon(305, 44, 45, 24, c.accent);
    let empty = s.query.is_empty();
    d.text(
        70,
        45,
        406,
        19,
        if empty { c.dim } else { c.fg },
        true,
        false,
        if empty {
            "Search apps, windows and tools"
        } else {
            &s.query
        },
    );
    key(d, c, SETTINGS, 490, 25, 42, 40, 310, "", false);
    key(d, c, 7, 535, 25, 39, 40, 15, "", false);
    for (i, name) in ["All", "Apps", "Windows", "Glimmer"]
        .into_iter()
        .enumerate()
    {
        key(
            d,
            c,
            550 + i as i32,
            18 + i as i32 * 143,
            87,
            135,
            33,
            -1,
            name,
            s.scope == i,
        );
    }
    for (i, &n) in s.results.iter().skip(s.first_result()).take(7).enumerate() {
        let Entry(name, kind) = &s.entries[n];
        let (icon, label) = match kind {
            Target::File(_) => (152, "App"),
            Target::Window(_) => (154, "Window"),
            Target::Action(id) => (
                match *id {
                    SETTINGS => 310,
                    450 => 308,
                    MEDIA => 1,
                    4 => 4,
                    3 => 3,
                    CLIPS => 167,
                    CTRL => 6,
                    PERF => 16,
                    _ => 0,
                },
                "Glimmer",
            ),
        };
        let id = 400 + i as i32;
        let y = 133 + i as i32 * 44;
        let on = s.selected == s.first_result() + i;
        d.hit(id, 16, y, 568, 42);
        if on || d.hover == id {
            d.boxy(16, y, 568, 42, 12, if on { c.soft } else { c.card });
        }
        if on {
            d.boxy(18, y + 11, 3, 20, 1, c.accent);
        }
        d.icon(icon, 43, y + 21, 18, if on { c.accent } else { c.dim });
        d.text(68, y + 21, 372, 15, c.fg, true, false, name);
        d.text(449, y + 21, 94, 12, c.dim, true, true, label);
        if on {
            d.icon(23, 559, y + 21, 16, c.accent);
        }
    }
    if s.results.is_empty() {
        d.text(20, 250, 560, 18, c.fg, true, true, "No results");
        d.text(
            20,
            285,
            560,
            14,
            c.dim,
            false,
            true,
            "Try another name or switch to All.",
        );
    }
    if s.results.len() > 7 {
        let n = s.results.len() as i32;
        let h = (306 * 7 / n).max(16);
        d.boxy(
            590,
            133 + (306 - h) * s.selected as i32 / (n - 1),
            3,
            h,
            1,
            c.accent,
        );
    }
    d.boxy(20, 449, 560, 1, 0, c.soft);
    d.text(
        25,
        469,
        545,
        13,
        c.dim,
        true,
        true,
        "Tab   Category        ↑ ↓   Select        Enter   Open        Esc   Close",
    );
}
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
#[test]
fn launcher_and_setup() {
    let mut s = System {
        registered: [true; 4],
        vol: Some(62),
        weather: "12°C".into(),
        network: "Home".into(),
        ..Default::default()
    };
    let mut v = View {
        prefs: defaults(),
        now: "16:32",
        date: (2027, 1, 2),
        title: "Evening light",
        artist: "Juniper",
        playing: true,
        page: SPOT,
        ..Default::default()
    };
    s.entries = vec![
        Entry("Firefox".into(), Target::File("Firefox.lnk".into())),
        Entry("File Explorer".into(), Target::Action(450)),
        Entry("Files — Documents".into(), Target::Window(1)),
        Entry("Find my device".into(), Target::File("Find.lnk".into())),
        Entry("Focus timer".into(), Target::Action(3)),
        Entry("Glimmer Settings".into(), Target::Action(SETTINGS)),
        Entry("Dashboard".into(), Target::Action(DASH)),
    ];
    s.results = crate::config::matches(&s.entries, "", 0);
    let (search, hits) = panel(&v, &s, 1.);
    for id in [SETTINGS, 550, 551, 552, 553, 400, 406] {
        assert!(hits.iter().any(|e| e.0 == id));
    }
    let (setup, hits) = installer(s.config, 0, 1., false, false, false);
    assert_eq!(hits.len(), 3);
    let (status, hits) = bar(&v, &s, 1360, 1.);
    for id in [SETTINGS, SPOT, MEDIA, CTRL, POWER] {
        assert!(hits.iter().any(|e| e.0 == id));
    }
    assert_eq!(search.data()[1200..1204], status.data()[..4]);
    v.page = SETTINGS;
    for i in [0, 3, 4, 5, 6, 7] {
        s.section = i;
        let (_, hits) = panel(&v, &s, 1.);
        assert!(hits
            .iter()
            .all(|&(_, x, y, w, h)| x >= 0 && y >= 0 && x + w <= 960 && y + h <= 620));
    }
    if std::env::var_os("GLIMMER_DESKTOP_PREVIEW").is_none() {
        return;
    }
    setup.save_png("../Glimmer-11-Setup.png").unwrap();
    let mut d = canvas(1360, 674, 1., &base(), 0);
    scene(&mut d, 0, 0, 1360, 674);
    for (img, x, y, r) in [(&status, 0, 0, 0), (&search, 380, 106, 26)] {
        let mut mask = Mask::new(1360, 674).unwrap();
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
    d.p.save_png("../Glimmer-11-Spotlight.png").unwrap();
}

#[test]
fn long_result_list() {
    let mut s = System::default();
    s.entries = (0..23)
        .map(|i| Entry(format!("Editor {i}"), Target::Window(i)))
        .collect();
    s.results = crate::config::matches(&s.entries, "", 2);
    assert_eq!(s.results.len(), 23);
    let v = View {
        page: SPOT,
        prefs: defaults(),
        ..Default::default()
    };
    for i in [0, 6, 7, 13, 14, 22] {
        s.selected = i;
        let (_, hits) = panel(&v, &s, 1.);
        assert!(hits.iter().any(|e| e.0 == 400 + (i % 7) as i32));
        assert_eq!(s.results[s.first_result() + i % 7], i);
    }
}
