use super::*;
#[path = "panels.rs"]
mod panels;
#[path = "studio.rs"]
pub mod studio;
pub use studio::{SETTINGS, SPOT};
pub const POWER: i32 = 156;
pub const CLIPS: i32 = 157;
pub const WIDGETS: i32 = 311;
pub const DASH: i32 = 25;
pub const MEDIA: i32 = 26;
pub const PERF: i32 = 27;
pub const CTRL: i32 = 28;
pub const CITY: i32 = 29;
pub const H: i32 = 446;
#[derive(Default)]
pub struct Motion {
    pub id: i32,
    pub from: i32,
    pub amount: f32,
}
impl Motion {
    pub fn progress(&self, id: i32) -> f32 {
        if id == self.id {
            self.amount
        } else {
            1.
        }
    }
    pub fn offset(&self, id: i32, distance: i32) -> i32 {
        (distance as f32 * (1. - self.progress(id))).round() as i32
    }
}
#[derive(Default)]
pub struct System {
    pub motion: Motion,
    pub personal: crate::personal::Personal,
    pub registered: [bool; 4],
    pub recording: Option<usize>,
    pub track_ms: i32,
    pub calibrating: bool,
    pub config: crate::config::Config,
    pub section: usize,
    pub color: Option<u32>,
    pub notice: String,
    pub entries: Vec<crate::config::Entry>,
    pub scope: usize,
    pub catalog: usize,
    pub files: Option<Vec<std::path::PathBuf>>,
    pub translation: Option<Result<String, String>>,
    pub icons: std::collections::HashMap<std::path::PathBuf, usize>,
    pub query: String,
    pub results: Vec<usize>,
    pub selected: usize,
    pub windows: Vec<String>,
    pub layout: crate::features::Layout,
    pub clips: crate::features::Clips,
    pub network: String,
    pub os_light: bool,
    pub second: u16,
    pub pending: Option<i32>,
    pub problem: String,
    pub weather_error: String,
    pub matched: String,
    pub screen: (i32, i32),
    pub album: String,
    pub name: String,
    pub computer: String,
    pub uptime: u64,
    pub weather: String,
    pub city: String,
    pub condition: String,
    pub vol: Option<u32>,
    pub muted: bool,
    pub battery: Option<u8>,
    pub brightness: Option<u32>,
    pub free: u64,
    pub disk: u64,
    pub light: bool,
}
impl System {
    pub fn first_result(&self) -> usize {
        self.selected / 7 * 7
    }
    pub fn timing(&self) -> i32 {
        self.layout.offset + self.track_ms
    }
}
pub fn extent(page: i32) -> (i32, i32) {
    match page {
        SETTINGS => (960, 620),
        SPOT => (600, 490),
        CTRL => (366, 496),

        CLIPS => (484, 480),
        POWER => (960, 660),
        CITY => (400, 250),
        _ => (768, H),
    }
}
pub fn bar_h(p: &[u8; 16]) -> i32 {
    34 + p[11] as i32
}
struct Style {
    bg: u32,
    card: u32,
    fg: u32,
    dim: u32,
    accent: u32,
    soft: u32,
}
fn style(v: &View, s: &System) -> Style {
    let (bg, card, _) = palette(&v.prefs);
    let a = if v.prefs[8] == 0 && v.prefs[1] == 5 && v.art.is_empty() {
        0xb5dcfc
    } else {
        accent(&v.prefs, v.art)
    };
    let wall = s.color.filter(|_| s.config.wallpaper);
    let a = wall.map_or(a, |rgb| mix(rgb, 0xffffff, 51));
    if s.light {
        Style {
            bg: 0xfcf7f3,
            card: 0xf1ebe8,
            fg: 0x322527,
            dim: 0x715e5c,
            accent: wall.map_or(0x794f50, |rgb| mix(rgb, 0, 49)),
            soft: 0xe9d9d5,
        }
    } else {
        let (bg, card) = if v.prefs[8] == 0 && v.prefs[9] == 0 {
            (0x101417, 0x1b2125)
        } else {
            (bg, card)
        };
        Style {
            bg: if v.prefs[9] == 1 {
                0
            } else if wall.is_some() || s.config.glass {
                mix(bg, a, 9)
            } else {
                bg
            },
            card: if wall.is_some() || s.config.glass {
                mix(card, a, 12)
            } else {
                card
            },
            fg: 0xf1f5fa,
            dim: 0xb4bfcb,
            accent: a,
            soft: mix(card, a, 17),
        }
    }
}
fn canvas(w: i32, h: i32, k: f32, c: &Style, hover: i32) -> Canvas {
    let mut p = Pixmap::new((w as f32 * k).round() as u32, (h as f32 * k).round() as u32).unwrap();
    p.fill(color(c.bg));
    Canvas {
        p,
        s: k,
        fonts: fonts(),
        a: c.accent,
        hover,
        hits: vec![],
        sweep: None,
    }
}
fn progress(v: &View) -> f32 {
    if v.len <= 0 {
        0.
    } else {
        (v.pos as f32 / v.len as f32).clamp(0., 1.)
    }
}
fn arc(d: &mut Canvas, x: i32, y: i32, r: f32, start: f32, span: f32, thick: f32, col: u32) {
    if span.abs() < 0.01 {
        return;
    }
    let mut b = PathBuilder::new();
    let steps = (span.abs() * r / 3.).ceil().max(2.) as i32;
    for i in 0..=steps {
        let a = start + span * i as f32 / steps as f32;
        let px = x as f32 + r * a.cos();
        let py = y as f32 + r * a.sin();
        if i == 0 {
            b.move_to(px, py)
        } else {
            b.line_to(px, py)
        }
    }
    d.p.stroke_path(
        &b.finish().unwrap(),
        &paint(col),
        &Stroke {
            width: thick,
            line_cap: LineCap::Round,
            ..Default::default()
        },
        d.tr(),
        None,
    );
}
fn disc(d: &mut Canvas, v: &View, x: i32, y: i32, r: i32) {
    d.cover_radius(x - r, y - r, r * 2, r, v.art);
}
fn pct(n: Option<u32>) -> String {
    n.map(|x| format!("{x}%")).unwrap_or("—".into())
}
fn disk(s: &System) -> Option<u32> {
    (s.disk > 0).then(|| ((s.disk.saturating_sub(s.free)) as f64 * 100. / s.disk as f64) as u32)
}
fn key(
    d: &mut Canvas,
    c: &Style,
    id: i32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    icon: i32,
    label: &str,
    on: bool,
) {
    d.hit(id, x, y, w, h);
    d.boxy(
        x,
        y,
        w,
        h,
        (h / 2).min(16),
        if on {
            c.accent
        } else if d.hover == id {
            c.soft
        } else {
            c.card
        },
    );
    let ink = if on { c.bg } else { c.fg };
    if icon >= 0 {
        d.icon(
            icon,
            x + if label.is_empty() { w / 2 } else { 22 },
            y + h / 2,
            20,
            ink,
        )
    }
    if !label.is_empty() {
        let l = if icon >= 0 { 41 } else { 4 };
        d.text(x + l, y + h / 2, w - l - 4, 14, ink, true, icon < 0, label);
    }
}
const MONTH: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
fn date(v: &View) -> String {
    let (y, m, day) = v.date;
    let weekday = (crate::month(y, m).0 + day - 1) % 7;
    format!(
        "{}, {} {}",
        ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"][weekday as usize],
        &MONTH[(m - 1) as usize][..3],
        day
    )
}
pub fn bar(v: &View, sys: &System, w: i32, k: f32) -> (Pixmap, Vec<Hit>) {
    let c = style(v, sys);
    let h = bar_h(&v.prefs);
    let mut d = canvas(w, h, k, &c, v.hover);
    let y = h / 2;
    let mid = w / 2;
    let highlight = |id, base| {
        if v.page == id {
            c.soft
        } else {
            mix(base, c.soft, (100. * sys.motion.progress(999)) as u32)
        }
    };
    let cfg = &sys.layout;
    let show_date = cfg.date && w >= 740;
    let time_w = 76 + if cfg.seconds { 24 } else { 0 } + if cfg.twelve { 30 } else { 0 };
    let clock_w = time_w + if show_date { 108 } else { 0 };
    let l = mid - clock_w / 2;
    d.boxy(0, h - 1, w, 1, 0, mix(c.bg, c.fg, 10));
    d.hit(POWER, 0, 0, 48, h);
    if v.hover == POWER {
        d.boxy(5, 3, 38, h - 6, 13, highlight(POWER, c.bg));
    }
    d.icon(0, 24, y, 23, c.accent);
    let start = 50;
    let space = l - start - 10;
    if cfg.media && space >= 58 {
        let end = space.min(176 + v.prefs[10] as i32 * 6);
        d.hit(MEDIA, start, 0, end, h);
        if !v.title.is_empty() {
            disc(&mut d, v, start + 16, y, 12);
            d.text(
                start + 38,
                y,
                end - 44,
                14,
                c.fg,
                true,
                false,
                &if v.artist.is_empty() {
                    v.title.into()
                } else {
                    format!("{}  ·  {}", v.title, v.artist)
                },
            );
        } else {
            d.icon(1, start + 15, y, 18, c.dim);
            d.text(start + 34, y, end - 42, 14, c.dim, true, false, "Media");
        }
        if cfg.buttons && space - end >= 90 {
            for (i, id) in [10, 11, 12].into_iter().enumerate() {
                let x = start + end + i as i32 * 30;
                d.hit(id, x, 0, 30, h);
                d.icon(
                    if id == 11 && v.playing { 13 } else { id },
                    x + 15,
                    y,
                    17,
                    if id == 11 { c.accent } else { c.dim },
                );
            }
        }
    }
    d.hit(DASH, l, 0, clock_w, h);
    if cfg.chips || v.hover == DASH || v.page == DASH {
        d.boxy(
            l,
            y - 14,
            clock_w,
            28,
            14,
            if v.hover == DASH || v.page == DASH {
                highlight(DASH, if cfg.chips { c.card } else { c.bg })
            } else {
                c.card
            },
        );
    }
    if show_date {
        d.text(l + 6, y, 94, 13, c.dim, true, true, &date(v));
        d.boxy(l + 105, y - 7, 1, 14, 0, c.dim);
    }
    d.text(
        l + clock_w - time_w,
        y,
        time_w,
        15,
        c.fg,
        true,
        true,
        &cfg.clock(v.now, sys.second),
    );
    let mut right = w - 8;
    let min = l + clock_w + 8;
    for idx in [10u8, 11].into_iter().chain(cfg.order) {
        if idx < 10 && !cfg.show[idx as usize] {
            continue;
        }
        let (id, icon, label, extra) = match idx {
            10 => (CTRL, 6, String::new(), 0),
            11 => (SETTINGS, 310, String::new(), 0),
            0 => (2, 2, String::new(), 0),
            1 => (4, 4, String::new(), 0),
            2 if v.running => (3, 3, clock(v.time + 999), 57),
            2 => (3, 3, String::new(), 0),
            3 => (
                CTRL,
                if sys.muted { 134 } else { 130 },
                if sys.muted {
                    "Off".into()
                } else {
                    pct(sys.vol)
                },
                44,
            ),
            4 => {
                if let Some(b) = sys.battery {
                    (CTRL, 135, format!("{b}%"), 43)
                } else {
                    continue;
                }
            }
            5 => (PERF, 16, pct(v.metrics.ram), 44),
            6 => (
                140,
                137,
                sys.network.clone(),
                if cfg.dense { 0 } else { 99 },
            ),
            7 => (
                CITY,
                if sys.condition == "Clear" { 132 } else { 131 },
                if sys.weather.is_empty() {
                    "City".into()
                } else {
                    sys.weather.clone()
                },
                51,
            ),
            8 => (CLIPS, 167, String::new(), 0),
            _ => (
                DASH,
                154,
                format!("{}h {:02}m", sys.uptime / 60, sys.uptime % 60),
                72,
            ),
        };
        let base = if cfg.dense { 32 } else { 39 };
        let ww = if right - base - extra >= min {
            base + extra
        } else if right - base >= min {
            base
        } else {
            continue;
        };
        right -= ww;
        d.hit(id, right, 0, ww, h);
        let hot = v.hover == id || v.page == id;
        if hot || (cfg.chips && ww > base) {
            d.boxy(
                right + 2,
                y - 14,
                ww - 4,
                28,
                14,
                if hot {
                    highlight(id, if cfg.chips && ww > base { c.card } else { c.bg })
                } else {
                    c.card
                },
            );
        }
        d.icon(
            icon,
            right + base / 2,
            y,
            18,
            if idx == 10 || ww > base || hot {
                c.accent
            } else {
                c.fg
            },
        );
        if ww > base {
            d.text(
                right + base - 3,
                y,
                extra - 4,
                13,
                c.fg,
                true,
                false,
                &label,
            );
        }
        if (id == 2 && !v.history.is_empty()) || ((id == CLIPS || idx == 10) && sys.clips.enabled) {
            d.boxy(right + base / 2 + 5, y - 10, 7, 7, 4, c.accent);
        }
    }
    if let Some((src, msg)) = v.banner {
        let n = (w - 96).min(510);
        d.boxy(46, 2, n, h - 4, 14, c.soft);
        d.text(
            60,
            y,
            n - 28,
            14,
            c.fg,
            true,
            false,
            &format!("{src}   ·   {msg}"),
        );
        d.hit(2, 46, 0, n, h - 2);
    }
    (d.p, d.hits)
}
fn calendar(d: &mut Canvas, c: &Style, v: &View) {
    let (y, m, day) = v.date;
    let t = y * 12 + m - 1 + v.month;
    let yr = t / 12;
    let mo = t % 12 + 1;
    let (start, days) = crate::month(yr, mo);
    d.boxy(137, 206, 270, 222, 21, c.card);
    d.text(
        170,
        227,
        204,
        14,
        c.fg,
        true,
        true,
        &format!("{}  {}", MONTH[(mo - 1) as usize], yr),
    );
    d.icon(22, 157, 227, 16, c.dim);
    d.icon(23, 387, 227, 16, c.dim);
    d.hit(50, 138, 209, 36, 33);
    d.hit(52, 370, 209, 36, 33);
    d.hit(51, 174, 209, 196, 33);
    for (i, s) in ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"]
        .iter()
        .enumerate()
    {
        d.text(150 + 35 * i as i32, 252, 35, 12, c.dim, true, true, s);
    }
    for n in 1..=days {
        let i = start + n - 1;
        let x = 150 + i % 7 * 35;
        let y = 276 + i / 7 * 25;
        let active = n == day && v.month == 0;
        if active {
            d.boxy(x + 6, y - 11, 23, 23, 12, c.accent);
        }
        d.text(
            x,
            y,
            35,
            13,
            if active { c.bg } else { c.fg },
            active,
            true,
            &n.to_string(),
        );
    }
}
fn dashboard(d: &mut Canvas, c: &Style, v: &View, sys: &System) {
    let m = v.metrics;
    d.boxy(18, 76, 184, 118, 22, c.card);
    d.hit(CITY, 18, 76, 184, 118);
    d.icon(
        if sys.condition == "Clear" { 132 } else { 131 },
        59,
        128,
        45,
        c.accent,
    );
    d.text(
        87,
        120,
        110,
        if sys.weather.is_empty() || !sys.weather_error.is_empty() {
            18
        } else {
            23
        },
        c.fg,
        true,
        false,
        if sys.weather.is_empty() {
            "Weather"
        } else {
            &sys.weather
        },
    );
    d.text(
        87,
        151,
        108,
        13,
        c.dim,
        false,
        false,
        if !sys.weather_error.is_empty() {
            "Tap to retry"
        } else if sys.city.is_empty() {
            "Set city"
        } else {
            &sys.city
        },
    );
    d.boxy(214, 76, 345, 118, 22, c.card);
    d.boxy(228, 92, 86, 86, 21, c.soft);
    d.icon(133, 271, 135, 49, c.accent);
    d.text(332, 105, 207, 16, c.fg, true, false, &sys.name);
    d.text(332, 134, 207, 14, c.dim, false, false, &sys.computer);
    d.text(
        332,
        162,
        210,
        14,
        c.dim,
        false,
        false,
        &format!("Up {} h  {} min", sys.uptime / 60, sys.uptime % 60),
    );
    d.boxy(18, 206, 107, 222, 21, c.card);
    d.hit(3, 18, 206, 107, 222);
    let (hr, min) = v.now.split_once(':').unwrap_or(("--", "--"));
    d.text(18, 264, 107, 43, c.fg, true, true, hr);
    for x in [59, 69, 79] {
        d.boxy(x, 298, 5, 5, 3, c.accent);
    }
    d.text(18, 334, 107, 43, c.fg, true, true, min);
    d.text(21, 393, 101, 13, c.dim, true, true, &date(v));
    calendar(d, c, v);
    d.boxy(419, 206, 140, 222, 21, c.card);
    d.hit(PERF, 419, 206, 140, 222);
    for (i, (name, metric)) in [("CPU", m.cpu), ("RAM", m.ram), ("Disk", disk(sys))]
        .into_iter()
        .enumerate()
    {
        let x = 424 + i as i32 * 43;
        d.text(x, 230, 43, 12, c.dim, true, true, name);
        d.boxy(x + 17, 251, 9, 119, 5, c.soft);
        let n = metric.unwrap_or_default().min(100) as i32 * 119 / 100;
        if n > 0 {
            d.boxy(x + 17, 370 - n, 9, n, 5, c.accent);
        }
        d.text(x, 397, 43, 12, c.fg, true, true, &pct(metric));
    }
    d.boxy(571, 76, 179, 352, 23, c.card);
    d.hit(MEDIA, 571, 76, 179, 352);
    disc(d, v, 660, 164, 61);
    let tau = std::f32::consts::TAU;
    arc(d, 660, 164, 68., -1.57, tau, 4., c.soft);
    arc(d, 660, 164, 68., -1.57, tau * progress(v), 4., c.accent);
    d.text(
        582,
        260,
        157,
        17,
        c.fg,
        true,
        true,
        if v.title.is_empty() {
            "No playback"
        } else {
            v.title
        },
    );
    d.text(583, 285, 156, 14, c.dim, false, true, v.artist);
    for (i, id) in [10, 11, 12].into_iter().enumerate() {
        key(
            d,
            c,
            id,
            593 + i as i32 * 47,
            306,
            41,
            40,
            if id == 11 && v.playing { 13 } else { id },
            "",
            id == 11,
        );
    }
    d.text(
        582,
        384,
        157,
        13,
        c.accent,
        true,
        true,
        if v.spotify { "Spotify" } else { "Open media" },
    );
}

pub fn radial(v: &View, s: &System, k: f32) -> Pixmap {
    let c = style(v, s);
    let mut d = canvas(248, 248, k, &c, 0);
    disc(&mut d, v, 124, 124, 81);
    let mut strokes = [PathBuilder::new(), PathBuilder::new()];
    let played = progress(v) * 88.;
    for i in 0..88 {
        let angle = std::f32::consts::TAU * i as f32 / 88.;
        let n = if v.playing {
            6. + (0.5
                + 0.28 * (angle * 5. + v.phase).sin()
                + 0.22 * (angle * 13. - v.phase * 1.3).sin())
                * 26.
                * v.level
        } else {
            6.
        };
        let p = &mut strokes[((i as f32) < played) as usize];
        p.move_to(124. + angle.cos() * 89., 124. + angle.sin() * 89.);
        p.line_to(
            124. + angle.cos() * (89. + n),
            124. + angle.sin() * (89. + n),
        );
    }
    for (p, col) in strokes.into_iter().zip([mix(c.bg, c.accent, 52), c.accent]) {
        let Some(path) = p.finish() else { continue };
        d.p.stroke_path(
            &path,
            &paint(col),
            &Stroke {
                width: 3.7,
                line_cap: LineCap::Round,
                ..Default::default()
            },
            d.tr(),
            None,
        );
    }
    d.p
}
pub fn lyric_strip(v: &View, s: &System, scale: f32) -> Pixmap {
    let c = style(v, s);
    let mut d = canvas(217, 34, scale, &c, 0);
    d.p.fill(color(c.card));
    d.boxy(0, 0, 217, 34, 13, c.soft);
    if let Some(i) = v
        .lines
        .partition_point(|x| x.0 <= v.pos + v.sync as i64)
        .checked_sub(1)
    {
        d.sweep = Some(line_progress(v.lines, i, v.pos + v.sync as i64, v.len));
        d.text(6, 17, 205, 15, c.accent, true, true, &v.lines[i].1);
    }
    d.p
}
fn media(d: &mut Canvas, c: &Style, v: &View, s: &System) {
    let img = radial(v, s, d.s);
    d.p.draw_pixmap(
        (17. * d.s).round() as i32,
        (120. * d.s).round() as i32,
        img.as_ref(),
        &PixmapPaint::default(),
        Transform::identity(),
        None,
    );
    d.hit(1, 17, 120, 248, 248);
    d.text(
        270,
        131,
        232,
        23,
        c.fg,
        true,
        true,
        if v.title.is_empty() {
            "Nothing playing"
        } else {
            v.title
        },
    );
    d.text(270, 164, 232, 14, c.dim, false, true, &s.album);
    d.text(270, 190, 232, 16, c.accent, true, true, v.artist);
    for (i, id) in [10, 11, 12].into_iter().enumerate() {
        key(
            d,
            c,
            id,
            293 + i as i32 * 67,
            220,
            53,
            51,
            if id == 11 && v.playing { 13 } else { id },
            "",
            id == 11,
        );
    }
    d.boxy(277, 300, 218, 6, 3, c.soft);
    if v.len > 0 {
        let n = (218 * v.pos / v.len).clamp(0, 218) as i32;
        d.boxy(277, 300, n, 6, 3, c.accent);
        d.boxy(272 + n, 294, 10, 18, 5, c.accent);
        d.hit(136, 270, 285, 232, 30);
    }
    d.text(275, 326, 72, 13, c.dim, false, false, &clock(v.pos));
    d.text(436, 326, 65, 13, c.dim, false, true, &clock(v.len));
    key(
        d,
        c,
        67,
        302,
        355,
        168,
        39,
        1,
        if v.prefs[7] == 0 {
            "Spotify first"
        } else {
            "Active player"
        },
        false,
    );
    d.boxy(519, 76, 231, 350, 23, c.card);
    if v.lines.is_empty() {
        d.text(535, 106, 199, 16, c.fg, true, true, "Lyrics");
    } else {
        key(d, c, 470, 527, 85, 36, 32, 36, "", false);
        key(d, c, 471, 707, 85, 36, 32, 37, "", false);
        key(
            d,
            c,
            472,
            566,
            85,
            138,
            32,
            -1,
            &format!("{:+} ms  ·  Reset", v.sync),
            false,
        );
    }
    if v.lines.is_empty() {
        d.text(
            529,
            216,
            211,
            14,
            c.dim,
            false,
            true,
            if !v.status.is_empty() {
                v.status
            } else if !v.lookup.is_empty() {
                v.lookup
            } else {
                "No timed lyrics"
            },
        );
        if !v.title.is_empty() {
            key(d, c, 19, 553, 252, 163, 39, -1, "Search LRCLIB", true);
            key(d, c, 14, 553, 302, 163, 39, -1, "Open .lrc", false);
        }
    } else {
        let k = v.lines.partition_point(|x| x.0 <= v.pos + v.sync as i64) as i32 - 1;
        for i in -3..=3 {
            if let Some((_, line)) = v.lines.get((k + i) as usize) {
                let y = 256 + i * 37;
                if i == 0 {
                    let img = lyric_strip(v, s, d.s);
                    d.p.draw_pixmap(
                        (526. * d.s).round() as i32,
                        (239. * d.s).round() as i32,
                        img.as_ref(),
                        &PixmapPaint::default(),
                        Transform::identity(),
                        None,
                    );
                } else {
                    d.text(532, y, 205, 13, c.dim, false, true, line);
                }
                d.hit(110 + i, 526, y - 17, 217, 34);
            }
        }
        key(
            d,
            c,
            473,
            528,
            384,
            107,
            34,
            -1,
            if s.calibrating { "Cancel" } else { "Sync line" },
            s.calibrating,
        );
        key(d, c, 24, 639, 384, 102, 34, -1, "Expand", false);
        d.text(
            258,
            410,
            257,
            12,
            c.accent,
            true,
            true,
            if s.calibrating {
                "Tap a line when you hear it start"
            } else {
                "− later    /    + earlier    ·    100 ms"
            },
        );
    }
}
fn perf(d: &mut Canvas, c: &Style, v: &View, s: &System) {
    let m = v.metrics;
    let temp = |n: Option<u32>| n.map(|t| format!("{t}°C")).unwrap_or("N/A".into());
    let ram = if m.total == 0 {
        "N/A".into()
    } else {
        format!("{:.1} GB", m.used as f64 / 1073741824.)
    };
    let storage = if s.disk == 0 {
        "Storage unavailable".into()
    } else {
        format!("{:.1} GB free", s.free as f64 / 1073741824.)
    };
    for (i, (name, reading, load, caption)) in [
        (
            "GPU temperature",
            temp(m.gt),
            m.gpu,
            format!("{}  usage", pct(m.gpu)),
        ),
        (
            "CPU temperature",
            temp(m.ct),
            m.cpu,
            format!("{}  usage", pct(m.cpu)),
        ),
        ("Memory", ram, m.ram, storage),
    ]
    .into_iter()
    .enumerate()
    {
        let x = 138 + i as i32 * 246;
        let angle = 2.23;
        let span = 4.96;
        arc(d, x, 224, 102., angle, span, 10., c.soft);
        arc(
            d,
            x,
            224,
            102.,
            angle,
            span * load.unwrap_or(0) as f32 / 100.,
            10.,
            c.accent,
        );
        d.text(x - 96, 202, 192, 32, c.fg, true, true, &reading);
        d.text(x - 98, 242, 196, 16, c.accent, true, true, name);
        d.text(x - 95, 271, 190, 14, c.dim, false, true, &caption);
        d.text(x - 55, 318, 110, 15, c.fg, true, true, &pct(load));
        d.hit(16, x - 110, 113, 220, 227);
    }
    d.text(
        21,
        389,
        726,
        14,
        c.dim,
        false,
        true,
        if m.ct.is_none() || m.gt.is_none() {
            "For temperature sensors, start LibreHardwareMonitor and reopen this panel"
        } else {
            "Live usage   ·   Click a gauge for details"
        },
    );
}
fn controls(d: &mut Canvas, c: &Style, v: &View, s: &System) {
    d.text(20, 33, 210, 21, c.fg, true, false, "Control center");
    key(d, c, SETTINGS, 266, 14, 38, 38, 6, "", false);
    key(d, c, 7, 312, 14, 38, 38, 15, "", false);
    for (i, (id, ic, title, detail)) in [
        (140, 137, "Network", s.network.as_str()),
        (141, 138, "Bluetooth", "Devices"),
        (
            142,
            132,
            "Windows mode",
            if s.os_light {
                "Light  ·  Go dark"
            } else {
                "Dark  ·  Go light"
            },
        ),
        (143, 154, "Display", "Windows settings"),
    ]
    .into_iter()
    .enumerate()
    {
        let x = 16 + i as i32 % 2 * 171;
        let y = 70 + i as i32 / 2 * 72;
        d.hit(id, x, y, 163, 63);
        d.boxy(
            x,
            y,
            163,
            63,
            18,
            if v.hover == id { c.soft } else { c.card },
        );
        d.icon(ic, x + 24, y + 31, 21, c.accent);
        d.text(x + 44, y + 22, 117, 14, c.fg, true, false, title);
        d.text(x + 44, y + 43, 117, 12, c.dim, false, false, detail);
    }
    for (i, (id, ic, level)) in [
        (144, if s.muted { 134 } else { 130 }, s.vol),
        (145, 132, s.brightness),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 216 + i as i32 * 62;
        d.boxy(16, y, 334, 54, 18, c.card);
        d.icon(ic, 43, y + 27, 21, c.accent);
        d.hit(if i == 0 { 146 } else { 143 }, 17, y, 48, 54);
        if let Some(n) = level {
            d.boxy(74, y + 24, 203, 6, 3, c.soft);
            let w = (203 * n / 100) as i32;
            d.boxy(74, y + 24, w, 6, 3, c.accent);
            d.boxy(68 + w, y + 18, 12, 18, 6, c.accent);
            d.text(282, y + 27, 64, 14, c.fg, true, true, &format!("{n}%"));
            d.hit(id, 66, y, 220, 54);
        } else {
            d.hit(if i == 0 { 147 } else { 143 }, 65, y, 279, 54);
            d.text(
                74,
                y + 27,
                240,
                14,
                c.dim,
                true,
                false,
                if i == 0 {
                    "Open sound settings"
                } else {
                    "Open display settings"
                },
            );
        }
    }
    key(d, c, 148, 16, 346, 162, 49, 2, "Notifications", false);
    key(
        d,
        c,
        CLIPS,
        187,
        346,
        163,
        49,
        167,
        "Clipboard",
        s.clips.enabled,
    );
    key(d, c, SETTINGS, 16, 405, 162, 49, 152, "Settings", false);
    key(
        d,
        c,
        155,
        187,
        405,
        163,
        49,
        if s.light { 161 } else { 132 },
        if s.light {
            "Dark Glimmer"
        } else {
            "Light Glimmer"
        },
        false,
    );
    d.text(
        14,
        474,
        338,
        12,
        c.dim,
        false,
        true,
        if !s.problem.is_empty() {
            &s.problem
        } else if s.clips.enabled {
            "Clipboard history on   ·   Local session"
        } else {
            "Windows mode changes system and app colors"
        },
    );
}
pub fn panel(v: &View, sys: &System, k: f32) -> (Pixmap, Vec<Hit>) {
    let c = style(v, sys);
    let (w, h) = if v.page == POWER && sys.screen.0 > 0 {
        sys.screen
    } else {
        extent(v.page)
    };
    let mut d = canvas(w, h, k, &c, v.hover);
    if v.page == POWER {
        panels::power(&mut d, &c, v, sys, w, h);
        return (d.p, d.hits);
    }
    d.p.data_mut().fill(0);
    d.boxy(0, 0, w, h, 26, c.bg);
    if v.page == SETTINGS {
        studio::settings(&mut d, &c, sys, v);
    } else if v.page == SPOT {
        studio::spotlight(&mut d, &c, sys);
    } else if v.page == CLIPS {
        panels::clipboard(&mut d, &c, sys);
    } else if v.page == CTRL {
        controls(&mut d, &c, v, sys)
    } else if v.page == CITY {
        d.text(22, 31, 293, 20, c.fg, true, false, "Weather location");
        d.text(
            22,
            63,
            362,
            13,
            c.dim,
            false,
            false,
            "Your city is sent to Open-Meteo for the forecast.",
        );
        key(&mut d, &c, 7, 342, 13, 38, 36, 15, "", false);
        key(
            &mut d,
            &c,
            150,
            22,
            151,
            170,
            44,
            -1,
            "Clear weather",
            false,
        );
        key(&mut d, &c, 151, 201, 151, 176, 44, -1, "Save city", true);
        d.text(
            22,
            220,
            356,
            14,
            c.accent,
            true,
            true,
            if !sys.weather_error.is_empty() {
                &sys.weather_error
            } else if sys.matched.is_empty() {
                "Try a city and country code, e.g. Łódź, PL"
            } else {
                &sys.matched
            },
        );
    } else {
        d.boxy(19, 61, 730, 1, 0, c.soft);
        for (i, (id, ic, label)) in [
            (DASH, 152, "Dashboard"),
            (MEDIA, 1, "Media"),
            (PERF, 16, "Performance"),
        ]
        .into_iter()
        .enumerate()
        {
            let x = 18 + i as i32 * 210;
            let on = id == v.page;
            d.hit(id, x, 5, 210, 57);
            if v.hover == id {
                d.boxy(x + 4, 7, 202, 49, 15, c.card);
            }
            let ink = if on { c.accent } else { c.dim };
            d.icon(ic, x + 105, 20, 17, ink);
            d.text(x, 43, 210, 14, ink, true, true, label);
            if on {
                d.boxy(
                    x + 44 + sys.motion.offset(id, (sys.motion.from - id) * 210),
                    59,
                    122,
                    3,
                    2,
                    ink,
                );
            }
        }
        key(&mut d, &c, SETTINGS, 659, 13, 39, 37, 6, "", false);
        key(&mut d, &c, 7, 708, 13, 39, 37, 15, "", false);
        match v.page {
            DASH => dashboard(&mut d, &c, v, sys),
            MEDIA => media(&mut d, &c, v, sys),
            _ => perf(&mut d, &c, v, sys),
        }
    }
    (d.p, d.hits)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn panels_and_routes() {
        let mut v = View {
            prefs: defaults(),
            date: (2026, 12, 31),
            now: "18:42",
            ..Default::default()
        };
        let mut sys = System::default();
        for page in [DASH, MEDIA, PERF, CTRL, CITY, SETTINGS, CLIPS, POWER] {
            v.page = page;
            for k in [0.75, 1., 1.25, 1.5, 2.] {
                sys.light = k > 1.;
                let (img, hits) = panel(&v, &sys, k);
                let (w, h) = extent(page);
                assert_eq!(
                    (img.width(), img.height()),
                    ((w as f32 * k).round() as u32, (h as f32 * k).round() as u32)
                );
                assert!(hits
                    .iter()
                    .all(|&(_, x, y, a, b)| x >= 0 && y >= 0 && x + a <= w && y + b <= h));
                if page <= PERF {
                    let nav: Vec<_> = hits.iter().filter(|e| e.2 == 5).map(|e| e.0).collect();
                    assert_eq!(nav, [DASH, MEDIA, PERF]);
                }
            }
        }
    }
    #[test]
    fn clock_and_controls_fit() {
        let mut v = View {
            prefs: defaults(),
            date: (2026, 1, 1),
            now: "12:00",
            title: "Example",
            artist: "Artist",
            running: true,
            ..Default::default()
        };
        let sys = System {
            battery: Some(50),
            ..Default::default()
        };
        for width in [480, 640, 768, 1024, 1366, 1920, 3440] {
            for size in [0, 5, 26] {
                v.prefs[11] = size;
                let (_, hits) = bar(&v, &sys, width, 1.);
                assert!(hits
                    .iter()
                    .any(|&(id, x, _, w, _)| id == DASH && x + w / 2 == width / 2));
                assert!(hits.iter().any(|e| e.0 == CTRL));
                for (i, &(_, x, _, w, _)) in hits.iter().enumerate() {
                    assert!(x >= 0 && x + w <= width);
                    for &(_, l, _, b, _) in &hits[i + 1..] {
                        assert!(l + b <= x || x + w <= l, "{width} {hits:?}");
                    }
                }
            }
        }
    }
    #[test]
    fn confirm_is_a_separate_target() {
        let v = View {
            page: POWER,
            date: (2026, 1, 1),
            now: "18:00",
            prefs: defaults(),
            ..Default::default()
        };
        let mut s = System::default();
        let (_, choices) = panel(&v, &s, 1.);
        assert!(!choices.iter().any(|e| e.0 == 165));
        for i in 0..5 {
            let &(_, _, y, _, h) = choices.iter().find(|e| e.0 == 160 + i).unwrap();
            s.pending = Some(i);
            let (_, hits) = panel(&v, &s, 1.);
            assert!(hits.iter().any(|e| e.0 == 165 && e.2 >= y + h));
            assert!(hits.iter().any(|e| e.0 == 166));
            assert!(!hits.iter().any(|e| (160..165).contains(&e.0)));
        }
    }
    #[test]
    fn fast_lyric_layer_matches_panel() {
        let lines = vec![(0, "First line".into()), (1500, "Next line".into())];
        let v = View {
            page: MEDIA,
            lines: &lines,
            pos: 1200,
            sync: 500,
            len: 3100,
            prefs: defaults(),
            ..Default::default()
        };
        for k in [0.75, 1., 1.25, 1.5, 2.] {
            let s = System {
                light: k > 1.,
                ..Default::default()
            };
            let (full, hits) = panel(&v, &s, k);
            assert!(hits.iter().any(|e| e.0 == 109));
            for id in [470, 471, 472, 473, 24] {
                assert!(hits.iter().any(|e| e.0 == id), "missing {id}");
            }
            let layer = lyric_strip(&v, &s, k);
            let x = (526. * k).round() as u32;
            let y = (239. * k).round() as u32;
            let rect =
                IntRect::from_xywh(x as i32, y as i32, layer.width(), layer.height()).unwrap();
            assert!(full.clone_rect(rect).unwrap().data() == layer.data());
        }
    }
    #[test]
    fn bar_presets_and_priorities() {
        let v = View {
            date: (2026, 1, 1),
            now: "17:42",
            prefs: defaults(),
            ..Default::default()
        };
        let mut s = System::default();
        for preset in [237, 238, 239] {
            s.layout.change(preset);
            s.layout.seconds = true;
            s.layout.twelve = true;
            for width in [360, 480, 740, 960, 1920, 3840] {
                let (_, mut hits) = bar(&v, &s, width, 1.);
                assert!(hits.iter().any(|a| a.0 == POWER));
                assert!(hits.iter().any(|a| a.0 == CTRL));
                hits.sort_by_key(|h| h.1);
                assert!(hits.windows(2).all(|a| a[0].1 + a[0].3 <= a[1].1));
            }
        }
        s.layout.order.swap(0, 8);
        let (_, hits) = bar(&v, &s, 480, 1.);
        assert!(hits.iter().any(|a| a.0 == CLIPS));
        s.layout.change(208);
        assert!(!bar(&v, &s, 480, 1.).1.iter().any(|a| a.0 == CLIPS));
    }
    #[test]
    fn stream_without_duration_has_no_progress_ring() {
        let mut v = View {
            pos: 10_000_000,
            len: 0,
            ..Default::default()
        };
        assert_eq!(progress(&v), 0.);
        v.len = 5000;
        assert_eq!(progress(&v), 1.);
    }
}
