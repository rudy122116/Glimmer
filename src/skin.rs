#[path = "shell.rs"]
pub mod shell;
use ab_glyph::{point, Font, FontRef, ScaleFont, VariableFont};
use svgtypes::{SimplePathSegment::*, SimplifyingPathParser};
use tiny_skia::*;

const BG: u32 = 0x14141d;
const PANEL: u32 = 0x21212e;
const RAISED: u32 = 0x30303f;
const INK: u32 = 0xf5f2ff;
const SUB: u32 = 0xbcbace;
const ACC: [u32; 5] = [0xc8b6ff, 0x93e2cd, 0xffb7cd, 0x9acfff, 0xffcd95];
pub type Hit = (i32, i32, i32, i32, i32);
#[derive(Default)]
pub struct View<'a> {
    pub sync: i32,
    pub page: i32,
    pub hover: i32,
    pub prefs: [u8; 16],
    pub metrics: Metrics,
    pub lookup: &'a str,
    pub title: &'a str,
    pub artist: &'a str,
    pub art: &'a [u8],
    pub spotify: bool,
    pub playing: bool,
    pub pos: i64,
    pub len: i64,
    pub lines: &'a [(i64, String)],
    pub history: &'a [(String, String)],
    pub scroll: usize,
    pub banner: Option<(&'a str, &'a str)>,
    pub status: &'a str,
    pub time: i64,
    pub running: bool,
    pub preset: i64,
    pub date: (i32, i32, i32),
    pub month: i32,
    pub now: &'a str,
    pub phase: f32,
    pub level: f32,
}

pub const THEMES: [(&str, u32, u32, u32); 8] = [
    ("Moon", 0x12131a, 0x1e202b, 0xc0bcff),
    ("OLED", 0, 0x101010, 0xfafafa),
    ("Lagoon", 0x081b20, 0x102c32, 0x6ce1dc),
    ("Rose", 0x22131c, 0x34202d, 0xffaccc),
    ("Moss", 0x101b15, 0x1e3024, 0xbce99b),
    ("Ember", 0x211710, 0x36251b, 0xffb779),
    ("Glacier", 0x101925, 0x192a40, 0x87c9ff),
    ("Plum", 0x1c1225, 0x301c3e, 0xe3adff),
];
pub fn defaults() -> [u8; 16] {
    [0, 5, 0, 0, 0, 0, 0, 0, 0, 0, 18, 5, 6, 6, 0, 0]
}
pub fn decode(bytes: &[u8]) -> [u8; 16] {
    let mut p = defaults();
    for (i, &v) in bytes.iter().take(16).enumerate() {
        p[i] = v.min([1, 6, 1, 1, 1, 1, 1, 1, 7, 1, 42, 26, 24, 19, 1, 1][i]);
    }
    if bytes.len() == 8 && p[4] == 1 {
        p[10] = 0;
        p[11] = 2;
    }
    p
}
pub fn size(page: i32, banner: bool, p: &[u8; 16]) -> (i32, i32) {
    if page != 0 {
        (432 + p[12] as i32 * 12, 358 + p[13] as i32 * 10)
    } else if banner {
        (384, 66)
    } else {
        (184 + 8 * p[10] as i32, 44 + 2 * p[11] as i32)
    }
}
pub fn transform(p: &[u8; 16]) -> (f32, i32, i32) {
    let (w, h) = size(1, false, p);
    let k = (w as f32 / 504.).min(h as f32 / 418.);
    (
        k,
        (w - (504. * k).round() as i32) / 2,
        (h - (418. * k).round() as i32) / 2,
    )
}
pub fn palette(p: &[u8; 16]) -> (u32, u32, u32) {
    let (_, bg, panel, accent) = THEMES[p[8] as usize];
    if p[9] == 1 {
        (0, 0x101010, accent)
    } else {
        (bg, panel, accent)
    }
}
fn color(c: u32) -> Color {
    Color::from_rgba8((c >> 16) as u8, (c >> 8) as u8, c as u8, 255)
}
fn paint(c: u32) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color(color(c));
    p
}
fn mix(a: u32, b: u32, t: u32) -> u32 {
    let channel = |i: u32| ((((a >> i) & 255) * (100 - t) + ((b >> i) & 255) * t) / 100) << i;
    channel(0) | channel(8) | channel(16)
}
fn round(x: i32, y: i32, w: i32, h: i32, r: i32) -> Path {
    let r = r.min(w / 2).min(h / 2) as f32;
    let k = r * 0.552285;
    let (l, t, b, e) = (x as f32, y as f32, (y + h) as f32, (x + w) as f32);
    let mut p = PathBuilder::new();
    p.move_to(l + r, t);
    p.line_to(e - r, t);
    p.cubic_to(e - r + k, t, e, t + r - k, e, t + r);
    p.line_to(e, b - r);
    p.cubic_to(e, b - r + k, e - r + k, b, e - r, b);
    p.line_to(l + r, b);
    p.cubic_to(l + r - k, b, l, b - r + k, l, b - r);
    p.line_to(l, t + r);
    p.cubic_to(l, t + r - k, l + r - k, t, l + r, t);
    p.close();
    p.finish().unwrap()
}
fn fonts() -> [FontRef<'static>; 2] {
    thread_local! {static FONTS:[FontRef<'static>;2]=[font(520.),font(720.)];}
    FONTS.with(Clone::clone)
}
fn font(weight: f32) -> FontRef<'static> {
    let mut f = FontRef::try_from_slice(include_bytes!("../assets/Manrope.ttf")).unwrap();
    f.set_variation(b"wght", weight);
    f
}
struct Canvas {
    sweep: Option<f32>,
    p: Pixmap,
    s: f32,
    fonts: [FontRef<'static>; 2],
    a: u32,
    hover: i32,
    hits: Vec<Hit>,
}
impl Canvas {
    fn tr(&self) -> Transform {
        Transform::from_scale(self.s, self.s)
    }
    fn boxy(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, c: u32) {
        if w > 0 && h > 0 {
            self.p.fill_path(
                &round(x, y, w, h, r),
                &paint(c),
                FillRule::Winding,
                self.tr(),
                None,
            );
        }
    }
    fn text(
        &mut self,
        x: i32,
        cy: i32,
        w: i32,
        sz: i32,
        c: u32,
        bold: bool,
        center: bool,
        txt: &str,
    ) {
        let f = &self.fonts[bold as usize];
        let scale = sz as f32 * self.s * f.height_unscaled() / f.units_per_em().unwrap();
        let sf = f.as_scaled(scale);
        let mut width = 0.;
        let mut row: Vec<(ab_glyph::GlyphId, f32)> = vec![];
        let max = w as f32 * self.s;
        for ch in txt.chars() {
            let id = sf.glyph_id(if ch.is_control() { ' ' } else { ch });
            let adv = sf.h_advance(id);
            if width + adv > max {
                let dots = sf.glyph_id('…');
                let dw = sf.h_advance(dots);
                while width + dw > max && !row.is_empty() {
                    width = row.pop().unwrap().1;
                }
                row.push((dots, width));
                width += dw;
                break;
            }
            row.push((id, width));
            width += adv;
        }
        let start = (x as f32 * self.s + if center { (max - width) / 2. } else { 0. }).round();
        let base = (cy as f32 * self.s + (sf.ascent() + sf.descent()) / 2.).round();
        let pw = self.p.width() as i32;
        let ph = self.p.height() as i32;
        let sweep = self.sweep.take().map(|t| start + width * t);
        let accent = self.a;
        let bytes = self.p.data_mut();
        let rgb = [(c >> 16) as u8, (c >> 8) as u8, c as u8];
        for (id, dx) in row {
            if let Some(g) =
                sf.outline_glyph(id.with_scale_and_position(scale, point(start + dx, base)))
            {
                let b = g.px_bounds();
                g.draw(|i, j, v| {
                    let x = b.min.x as i32 + i as i32;
                    let y = b.min.y as i32 + j as i32;
                    if x >= 0 && y >= 0 && x < pw && y < ph {
                        let offset = ((y * pw + x) * 4) as usize;
                        let rgb = if let Some(edge) = sweep {
                            let delta = (edge - x as f32) / scale;
                            let tint = mix(
                                mix(accent, INK, 8),
                                0xffffff,
                                ((1. - delta.abs()).clamp(0., 1.) * 100.) as u32,
                            );
                            let col = if accent == 0x794f50 {
                                mix(
                                    0x826967,
                                    0x331214,
                                    ((delta + 0.38).clamp(0., 1.) * 100.) as u32,
                                )
                            } else {
                                mix(0xbab9cc, tint, ((delta + 0.38).clamp(0., 1.) * 100.) as u32)
                            };
                            [(col >> 16) as u8, (col >> 8) as u8, col as u8]
                        } else {
                            rgb
                        };
                        for k in 0..3 {
                            let d = &mut bytes[offset + k];
                            *d = (*d as f32 * (1. - v) + rgb[k] as f32 * v).round() as u8;
                        }
                    }
                });
            }
        }
    }
    fn icon(&mut self, id: i32, cx: i32, cy: i32, n: i32, c: u32) {
        let path=match id{
303=>"M3 4H21V20H3Z M12 4V20 M12 12H21",
304=>"M2 8L12 3L22 8L12 13Z M2 12L12 17L22 12 M2 16L12 21L22 16",
305=>"M17 10a7 7 0 1 1-14 0a7 7 0 1 1 14 0 M15 15L22 22",
306=>"M2 12H7L10 3L14 21L17 12H22",
307=>"M2 5H22V19H2Z M6 9H7 M10 9H11 M14 9H15 M18 9H19 M7 14H17",
308=>"M2 6H10L12 9H22V20H2Z",
311=>"M22 12a10 10 0 1 1-20 0a10 10 0 1 1 20 0 M2 12H22 M12 2Q3 12 12 22Q21 12 12 2",
312=>"M5 5H19Q22 5 22 9V15Q22 19 19 19H5Q2 19 2 15V9Q2 5 5 5 M10 9L15 12L10 15Z",
310=>"M10 2H14L15 5L18 6L21 5L23 10L20 12L21 15L22 17L18 21L15 20L13 22H10L9 19L6 18L3 19L1 14L4 12L3 9L2 7L6 3L9 4Z M16 12a4 4 0 1 1-8 0a4 4 0 1 1 8 0",
309=>"M5 5H19V19H5Z",
160=>"M6 10V7a6 6 0 0 1 12 0V10 M4 10H20V22H4Z M12 14V17",
161=>"M20.9 14A9 9 0 0 1 10 3A9.2 9.2 0 1 0 20.9 14Z",
162=>"M10 4H4V20H10 M9 12H22 M17 7L22 12L17 17",
163=>"M20 10A8.5 8.5 0 1 0 19 17 M20 4V10H14",
164=>"M12 2V12 M6 6A9 9 0 1 0 18 6",
167=>"M8 5H5V22H19V5H16 M8 3H16V7H8Z M9 12H15 M9 16H13",
168=>"M6 14L12 8L18 14",169=>"M6 10L12 16L18 10",
130=>"M3 9H7L12 5V19L7 15H3Z M16 9Q19 12 16 15 M19 6Q25 12 19 18",
134=>"M3 9H7L12 5V19L7 15H3Z M16 9L22 15 M16 15L22 9",
131=>"M6 19A5 5 0 0 1 5 9A7 7 0 0 1 18 10A4.5 4.5 0 0 1 18 19Z",
132=>"M17 12a5 5 0 1 1-10 0a5 5 0 1 1 10 0 M12 2V4M12 20V22M2 12H4M20 12H22M5 5L6 6M18 18L19 19M5 19L6 18M18 6L19 5",
133=>"M16 7a4 4 0 1 1-8 0a4 4 0 1 1 8 0 M4 20Q4 14 12 14Q20 14 20 20Z",
135=>"M2 6H20V18H2Z M23 10V14 M6 10V14 M10 10V14",
137=>"M2 8Q12 0 22 8 M5 12Q12 6 19 12 M8 16Q12 12 16 16 M12 19V20",
138=>"M6 6L18 17L11 22V2L18 7L6 18",
139=>"M3 9V3H9 M15 3H21V9 M21 15V21H15 M9 21H3V15 M8 8H16V16H8Z",
154=>"M3 4H21V17H3Z M12 17V21 M7 21H17",
152=>"M3 3H10V10H3Z M14 3H21V10H14Z M3 14H10V21H3Z M14 14H21V21H14Z",
0=>"M10 1 Q11 11 21 13 Q11 14 10 24 Q9 14 0 13 Q9 11 10 1Z M19 0 Q20 4 24 5 Q20 6 19 10 Q18 6 14 5 Q18 4 19 0Z",
1=>"M9 17V5L21 3V15 M9 9L21 7 M9 17a3.5 3 0 1 1-7 0a3.5 3 0 1 1 7 0 M21 15a3.5 3 0 1 1-7 0a3.5 3 0 1 1 7 0",
2=>"M4 17Q2 17 4 14Q5 13 5 9A7 7 0 0 1 19 9Q19 13 20 14Q22 17 20 17Z M10 20Q12 23 14 20",
3=>"M20 14a8 8 0 1 1-16 0a8 8 0 1 1 16 0 M10 2H14 M12 14L15 10 M18 8L20 6",
4=>"M20 14L13 21H6Q3 21 3 18V6Q3 3 6 3H17Q20 3 20 6Z M13 21V16Q13 14 15 14H20 M7 8H16 M7 12H11",
5=>"M5 5H19Q21 5 21 7V19Q21 21 19 21H5Q3 21 3 19V7Q3 5 5 5Z M3 10H21 M8 3V7 M16 3V7 M8 15H9 M14 15H15",
6=>"M3 6H7 M11 6H21 M7 6a2 2 0 1 0 4 0a2 2 0 1 0-4 0 M3 17H13 M17 17H21 M13 17a2 2 0 1 0 4 0a2 2 0 1 0-4 0",
16=>"M5 5H19V19H5Z M9 9H15V15H9Z M9 2V5 M15 2V5 M9 19V22 M15 19V22 M2 9H5 M2 15H5 M19 9H22 M19 15H22",
7=>"M5 9L12 16L19 9",
10=>"M4 5H7V19H4Z M19 5Q20 4 20 6V18Q20 20 18 19L8 13Q7 12 8 11Z",
11=>"M6 4Q6 1 9 3L21 10Q24 12 21 14L9 21Q6 23 6 20Z",
12=>"M17 5H20V19H17Z M5 5Q4 4 4 6V18Q4 20 6 19L16 13Q17 12 16 11Z",
13=>"M6 4H10V20H6Z M14 4H18V20H14Z",
15=>"M6 6L18 18 M18 6L6 18",
22=>"M15 5L8 12L15 19",23=>"M9 5L16 12L9 19",
36=>"M5 12H19",37=>"M5 12H19 M12 5V19",
_=>"M5 12L10 17L19 7"};
        let mut p = PathBuilder::new();
        for seg in SimplifyingPathParser::from(path) {
            match seg.unwrap() {
                MoveTo { x, y } => p.move_to(x as _, y as _),
                LineTo { x, y } => p.line_to(x as _, y as _),
                CurveTo {
                    x1,
                    y1,
                    x2,
                    y2,
                    x,
                    y,
                } => p.cubic_to(x1 as _, y1 as _, x2 as _, y2 as _, x as _, y as _),
                Quadratic { x1, y1, x, y } => p.quad_to(x1 as _, y1 as _, x as _, y as _),
                ClosePath => p.close(),
            }
        }
        let k = self.s * n as f32 / 24.;
        let tr = Transform::from_row(
            k,
            0.,
            0.,
            k,
            self.s * (cx as f32 - n as f32 / 2.),
            self.s * (cy as f32 - n as f32 / 2.),
        );
        let p = p.finish().unwrap();
        if matches!(id, 0 | 10..=13) {
            self.p.fill_path(&p, &paint(c), FillRule::Winding, tr, None)
        } else {
            self.p.stroke_path(
                &p,
                &paint(c),
                &Stroke {
                    width: 2.1,
                    line_cap: LineCap::Round,
                    line_join: LineJoin::Round,
                    ..Default::default()
                },
                tr,
                None,
            )
        }
    }
    fn hit(&mut self, id: i32, x: i32, y: i32, w: i32, h: i32) {
        self.hits.push((id, x, y, w, h))
    }
    fn btn(&mut self, id: i32, x: i32, y: i32, w: i32, h: i32, title: &str, icon: i32, on: bool) {
        self.hit(id, x, y, w, h);
        let c = if on { self.a } else { RAISED };
        self.boxy(
            x,
            y,
            w,
            h,
            h / 2,
            if id == self.hover { mix(c, INK, 16) } else { c },
        );
        let fg = if on { BG } else { INK };
        if icon >= 0 {
            self.icon(
                icon,
                x + w / 2,
                y + h / 2,
                if h >= 44 { 24 } else { 20 },
                fg,
            )
        } else {
            self.text(x + 4, y + h / 2, w - 8, 14, fg, true, true, title)
        }
    }
    fn cover(&mut self, x: i32, y: i32, n: i32, art: &[u8]) {
        self.cover_radius(x, y, n, n / 4, art);
    }
    fn cover_radius(&mut self, x: i32, y: i32, n: i32, r: i32, art: &[u8]) {
        if art.len() == 65536 {
            let mut mask = Mask::new(self.p.width(), self.p.height()).unwrap();
            mask.fill_path(&round(x, y, n, n, r), FillRule::Winding, true, self.tr());
            let mut img = Pixmap::new(128, 128).unwrap();
            for (d, s) in img.data_mut().chunks_exact_mut(4).zip(art.chunks_exact(4)) {
                d.copy_from_slice(&[s[2], s[1], s[0], 255]);
            }
            let k = n as f32 * self.s / 128.;
            self.p.draw_pixmap(
                0,
                0,
                img.as_ref(),
                &PixmapPaint {
                    quality: FilterQuality::Bilinear,
                    ..Default::default()
                },
                Transform::from_row(k, 0., 0., k, x as f32 * self.s, y as f32 * self.s),
                Some(&mask),
            );
        } else {
            self.boxy(x, y, n, n, r, mix(PANEL, self.a, 21));
            self.icon(0, x + n / 2, y + n / 2, n * 3 / 5, self.a);
        }
    }
}

fn clock(t: i64) -> String {
    let s = t.max(0) / 1000;
    format!("{:02}:{:02}", s / 60, s % 60)
}
// Prefer chromatic pixels, then lift the result for contrast on dark backgrounds.
fn adaptive(art: &[u8]) -> u32 {
    let mut sum = [0u64; 3];
    let mut total = 0;
    for px in art.chunks_exact(4).step_by(7) {
        let hi = *px[..3].iter().max().unwrap();
        let lo = *px[..3].iter().min().unwrap();
        if hi < 50 || hi - lo < 24 {
            continue;
        }
        let wt = ((hi - lo) as u64).pow(2);
        total += wt;
        for i in 0..3 {
            sum[i] += wt * px[2 - i] as u64;
        }
    }
    if total == 0 {
        return ACC[0];
    }
    let high = *sum.iter().max().unwrap();
    let low = *sum.iter().min().unwrap();
    if high - low < total * 10 {
        return ACC[0];
    }
    let val = |i: usize| (155 + 100 * (sum[i] - low) / (high - low)) as u32;
    val(0) << 16 | val(1) << 8 | val(2)
}
pub fn accent(p: &[u8; 16], art: &[u8]) -> u32 {
    match p[1] {
        5 if !art.is_empty() => adaptive(art),
        5 | 6 => palette(p).2,
        i => ACC[i as usize],
    }
}
// All phase coefficients are tenths so the shared phase wraps without a seam.
pub fn wave(width: u32, height: u32, phase: f32, level: f32, a: u32, bg: u32) -> Pixmap {
    let mut image = Pixmap::new(width, height).unwrap();
    image.fill(color(bg));
    let w = width as f32;
    let h = height as f32;
    let amp = h * (0.05 + 0.40 * level.clamp(0., 1.));
    let small = w / h < 2.;
    for layer in 0..3 {
        let mut path = PathBuilder::new();
        let j = layer as f32;
        let f = if small { 8.8 } else { 12.2 };
        for n in 0..=64 {
            let u = n as f32 / 64.;
            let ease = (u * std::f32::consts::PI).sin().max(0.).powf(0.8);
            let carrier = (u * f - phase + j * 1.35).sin();
            let ripple = (u * (f * 1.75) + phase * 1.3 - j * 0.8).sin();
            let drift = (u * 5. + phase * 0.7 - j * 2.).cos();
            let y = h * 0.5 + amp * ease * (0.64 * carrier + 0.25 * ripple + 0.18 * drift);
            let x = (0.045 + 0.91 * u) * w;
            if n == 0 {
                path.move_to(x, y)
            } else {
                path.line_to(x, y)
            }
        }
        let path = path.finish().unwrap();
        let tint = match layer {
            0 => mix(bg, a, 46),
            1 => mix(bg, a, 73),
            _ => mix(a, INK, 23),
        };
        for (size, opacity) in [(0.23, 0.07), (0.115, 0.13), (0.052, 1.)] {
            let mut brush = paint(tint);
            brush.set_color_rgba8(
                (tint >> 16) as u8,
                (tint >> 8) as u8,
                tint as u8,
                (255. * opacity) as u8,
            );
            image.stroke_path(
                &path,
                &brush,
                &Stroke {
                    width: (h * size).max(1.45),
                    line_join: LineJoin::Round,
                    line_cap: LineCap::Round,
                    ..Default::default()
                },
                Transform::identity(),
                None,
            );
        }
    }
    image
}
pub fn wave_rect(page: i32, p: &[u8; 16], s: f32) -> (i32, i32, u32, u32) {
    let (w, h) = size(page, false, p);
    let (x, y, ww, hh) = if page == 0 {
        ((w - 107) as f32, (h / 2 - 16) as f32, 56., 32.)
    } else {
        let (k, x, y) = transform(p);
        (x as f32 + k * 365., y as f32 + k * 158., 113. * k, 44. * k)
    };
    (
        (x * s).round() as i32,
        (y * s).round() as i32,
        (ww * s).round() as u32,
        (hh * s).round() as u32,
    )
}
fn line_progress(lines: &[(i64, String)], i: usize, pos: i64, len: i64) -> f32 {
    let Some((start, _)) = lines.get(i) else {
        return 0.;
    };
    let end =
        lines
            .get(i + 1)
            .map(|l| l.0)
            .unwrap_or_else(|| if len > *start { len } else { start + 4500 });
    ((pos - *start) as f32 / (end - *start).max(1) as f32).clamp(0., 1.)
}

fn draw_wave(d: &mut Canvas, v: &View, bg: u32) {
    let (x, y, w, h) = if v.page == 0 {
        let (w, h) = size(0, false, &v.prefs);
        (w - 107, h / 2 - 16, 56, 32)
    } else {
        (365, 158, 113, 44)
    };
    let p = |i: i32| (i as f32 * d.s).round() as i32;
    let layer = wave(
        p(w) as u32,
        p(h) as u32,
        v.phase,
        if v.playing { v.level } else { 0. },
        d.a,
        bg,
    );
    d.p.draw_pixmap(
        p(x),
        p(y),
        layer.as_ref(),
        &PixmapPaint::default(),
        Transform::identity(),
        None,
    );
}
fn active_bounds(page: i32) -> (i32, i32, i32, i32) {
    if page == 1 {
        (25, 267, 410, 35)
    } else {
        (25, 196, 454, 44)
    }
}
pub fn active_layer(
    page: i32,
    lines: &[(i64, String)],
    k: i32,
    pos: i64,
    len: i64,
    s: f32,
    a: u32,
    panel: u32,
) -> Option<Pixmap> {
    let (ms, line) = lines.get(k as usize)?;
    let (_, _, w, h) = active_bounds(page);
    let mut d = Canvas {
        sweep: None,
        p: Pixmap::new((w as f32 * s).round() as u32, (h as f32 * s).round() as u32)?,
        s,
        fonts: fonts(),
        a,
        hover: 0,
        hits: vec![],
    };
    d.p.fill(color(panel));
    let y = h / 2;
    let progress = line_progress(lines, k as usize, pos, len);
    d.boxy(0, 0, w, h, 13, mix(panel, a, 14));
    d.boxy(1, 7, 4, h - 14, 2, a);
    if page == 1 {
        d.sweep = Some(progress);
        d.text(14, y, 385, 18, INK, true, true, line);
    } else {
        d.text(5, y, 56, 12, a, true, true, &clock(*ms));
        d.sweep = Some(progress);
        if line.chars().count() > 43 {
            let mid = line.chars().count() / 2;
            let j = line
                .char_indices()
                .enumerate()
                .filter(|(_, (_, c))| c.is_whitespace())
                .min_by_key(|(i, _)| i.abs_diff(mid))
                .map(|(_, (j, _))| j)
                .unwrap_or_else(|| line.char_indices().nth(mid).unwrap().0);
            let split = line[..j].chars().count() as f32 / line.chars().count() as f32;
            d.sweep = Some((progress / split.max(0.01)).clamp(0., 1.));
            d.text(69, y - 10, 376, 14, a, true, false, &line[..j]);
            d.sweep = Some(((progress - split) / (1. - split).max(0.01)).clamp(0., 1.));
            d.text(69, y + 10, 376, 14, a, true, false, line[j..].trim());
        } else {
            d.text(69, y, 376, 17, INK, true, false, line);
        }
    }
    Some(d.p)
}
fn draw_active(d: &mut Canvas, v: &View, k: i32, panel: u32) {
    let (x, y, _, _) = active_bounds(v.page);
    if let Some(img) = active_layer(
        v.page,
        v.lines,
        k,
        v.pos + v.sync as i64,
        v.len,
        d.s,
        d.a,
        panel,
    ) {
        d.p.draw_pixmap(
            (x as f32 * d.s).round() as i32,
            (y as f32 * d.s).round() as i32,
            img.as_ref(),
            &PixmapPaint::default(),
            Transform::identity(),
            None,
        );
    }
}
pub fn active_origin(page: i32, p: &[u8; 16], scale: f32) -> (i32, i32, f32) {
    let (k, dx, dy) = transform(p);
    let (x, y, _, _) = active_bounds(page);
    (
        (dx as f32 * scale).round() as i32 + (x as f32 * scale * k).round() as i32,
        (dy as f32 * scale).round() as i32 + (y as f32 * scale * k).round() as i32,
        scale * k,
    )
}
pub fn render(v: &View, s: f32) -> (Pixmap, Vec<Hit>) {
    let (outer_w, outer_h) = size(v.page, v.banner.is_some(), &v.prefs);
    let scale = s;
    let (k, dx, dy) = if v.page == 0 {
        (1., 0, 0)
    } else {
        transform(&v.prefs)
    };
    let (w, h) = if v.page == 0 {
        (outer_w, outer_h)
    } else {
        (504, 418)
    };
    let s = s * k;
    let (bg, panel, _) = palette(&v.prefs);
    let raised = mix(panel, INK, 9);
    let a = accent(&v.prefs, v.art);
    let mut d = Canvas {
        sweep: None,
        p: Pixmap::new((w as f32 * s).round() as u32, (h as f32 * s).round() as u32).unwrap(),
        s,
        fonts: fonts(),
        a,
        hover: v.hover,
        hits: vec![],
    };
    let r = if v.page == 0 { h / 2 } else { 30 };
    let y = if v.prefs[0] == 1 { -r } else { 0 };
    d.boxy(
        0,
        y,
        w,
        h - y,
        r,
        if v.page == 0 { mix(bg, a, 18) } else { bg },
    );
    d.boxy(1, y + 1, w - 2, h - y - 2, r - 1, bg);
    let play = if v.playing { 13 } else { 11 };
    let empty = v.title.is_empty();
    let timer = clock(v.time + 999);
    if v.page == 0 {
        d.hit(8, 0, 0, w, h);
        if let Some((app, msg)) = v.banner {
            d.icon(2, 34, 33, 24, a);
            d.text(60, 21, 298, 14, a, true, false, app);
            d.text(60, 44, 298, 16, INK, true, false, msg);
        } else {
            let cover = (h - 14).min(60);
            let left = (h - cover) / 2;
            d.cover(left, left, cover, v.art);
            let tx = left + cover + 12;
            let avail = w - tx - 112;
            if avail >= 85 {
                d.text(
                    tx,
                    h / 2 - 9,
                    avail,
                    15,
                    INK,
                    true,
                    false,
                    if empty { "Glimmer" } else { v.title },
                );
                d.text(
                    tx,
                    h / 2 + 10,
                    avail,
                    13,
                    SUB,
                    false,
                    false,
                    if empty { "Ready to play" } else { v.artist },
                );
            }
            if v.running || empty {
                d.text(
                    w - 110,
                    h / 2,
                    100,
                    19,
                    a,
                    true,
                    true,
                    if v.running { &timer } else { v.now },
                );
            } else {
                draw_wave(&mut d, v, bg);
                d.btn(11, w - 45, (h - 36) / 2, 36, 36, "", play, true);
            }
        }
        return (d.p, d.hits);
    }
    if let Some((src, msg)) = v.banner {
        d.hit(2, 18, 10, 366, 44);
        d.icon(2, 34, 32, 22, a);
        d.text(56, 20, 325, 13, a, true, false, src);
        d.text(56, 41, 325, 15, INK, true, false, msg);
    } else {
        d.icon(0, 34, 32, 25, a);
        d.text(56, 32, 170, 20, INK, true, false, "Glimmer");
        d.text(310, 32, 74, 16, SUB, true, true, v.now);
    }
    d.btn(6, 394, 13, 40, 38, "", 6, matches!(v.page, 6 | 17 | 18));
    d.btn(7, 444, 13, 40, 38, "", 7, false);
    for (i, (id, name)) in [
        (1, "Music"),
        (2, "Inbox"),
        (3, "Timer"),
        (4, "Notes"),
        (5, "Calendar"),
        (16, "Hardware"),
    ]
    .into_iter()
    .enumerate()
    {
        let x = 18 + 78 * i as i32;
        let selected = id == v.page || (v.page == 24 && id == 1);
        d.hit(id, x, 339, 78, 66);
        if selected || v.hover == id {
            d.boxy(
                x + 10,
                340,
                58,
                34,
                17,
                if selected { mix(panel, a, 24) } else { raised },
            );
        }
        let c = if selected { a } else { SUB };
        d.icon(id, x + 39, 357, 21, c);
        d.text(x, 389, 78, 13, c, true, true, name);
        if (id == 2 && !v.history.is_empty() || id == 3 && v.running) && !selected {
            d.boxy(x + 52, 347, 7, 7, 4, a);
        }
    }
    match v.page {
        1 => {
            for n in (1..=8).rev() {
                d.boxy(
                    24 - n,
                    70 - n,
                    126 + 2 * n,
                    126 + 2 * n,
                    32 + n,
                    mix(bg, a, ((9 - n) * 2) as u32),
                );
            }
            d.cover(24, 70, 126, v.art);
            d.text(
                170,
                81,
                302,
                13,
                a,
                true,
                false,
                if v.spotify { "SPOTIFY" } else { "NOW PLAYING" },
            );
            d.text(
                169,
                113,
                313,
                25,
                INK,
                true,
                false,
                if empty { "Nothing playing" } else { v.title },
            );
            d.text(
                170,
                143,
                300,
                15,
                SUB,
                false,
                false,
                if empty {
                    "Open a player to get started"
                } else {
                    v.artist
                },
            );
            if !empty {
                d.btn(10, 169, 161, 46, 38, "", 10, false);
                d.btn(11, 223, 159, 74, 42, "", play, true);
                d.btn(12, 305, 161, 46, 38, "", 12, false);
                draw_wave(&mut d, v, bg);
            }
            d.text(19, 220, 53, 12, SUB, true, true, &clock(v.pos));
            d.text(432, 220, 53, 12, SUB, true, true, &clock(v.len));
            d.boxy(84, 218, 336, 5, 3, raised);
            if v.len > 0 {
                let played = (336 * v.pos / v.len).clamp(0, 336) as i32;
                d.boxy(84, 218, played, 5, 3, a);
                d.boxy(78 + played, 214, 12, 13, 6, a);
                d.hit(13, 78, 209, 348, 24);
            }
            d.boxy(16, 239, 472, 91, 23, panel);
            if v.lines.is_empty() {
                d.text(33, 269, 266, 16, INK, true, false, "Synced lyrics");
                d.text(
                    33,
                    298,
                    246,
                    13,
                    SUB,
                    false,
                    false,
                    if empty {
                        "Waiting for a track"
                    } else if !v.status.is_empty() {
                        v.status
                    } else if !v.lookup.is_empty() {
                        v.lookup
                    } else {
                        "Search LRCLIB or open a file"
                    },
                );
                if !empty {
                    d.btn(19, 278, 266, 102, 38, "Search", -1, true);
                    d.btn(14, 388, 266, 84, 38, ".lrc file", -1, false);
                }
            } else {
                let k = v.lines.partition_point(|x| x.0 <= v.pos + v.sync as i64) as i32 - 1;
                draw_active(&mut d, v, k, panel);
                for i in -1..=1 {
                    if let Some((_, line)) = v.lines.get((k + i) as usize) {
                        if i == 0 {
                            continue;
                        }
                        d.text(
                            39,
                            284 + i * 30,
                            385,
                            if i == 0 { 18 } else { 13 },
                            if i == 0 { INK } else { mix(panel, INK, 60) },
                            i == 0,
                            true,
                            line,
                        );
                    }
                }
                d.hit(24, 16, 242, 424, 85);
                d.btn(15, 444, 267, 34, 34, "", 15, false);
            }
        }
        24 => {
            d.text(25, 84, 334, 18, INK, true, false, v.title);
            d.btn(1, 370, 66, 108, 36, "Player", -1, false);
            d.boxy(16, 111, 472, 214, 24, panel);
            let k = v.lines.partition_point(|x| x.0 <= v.pos + v.sync as i64) as i32 - 1;
            draw_active(&mut d, v, k, panel);
            for i in -2..=2 {
                let Some((ms, line)) = v.lines.get((k + i) as usize) else {
                    continue;
                };
                let y = 218 + 42 * i;
                if i != 0 {
                    if v.hover == 110 + i {
                        d.boxy(25, y - 18, 454, 36, 13, raised);
                    }
                    d.text(30, y, 56, 12, SUB, true, true, &clock(*ms));
                    d.text(94, y, 376, 14, SUB, false, false, line);
                }
                d.hit(110 + i, 25, y - 20, 454, 40);
            }
        }
        2 => {
            d.boxy(16, 64, 472, 203, 26, panel);
            if v.history.is_empty() {
                d.icon(2, 252, 117, 34, a);
                d.text(32, 163, 440, 22, INK, true, true, "All caught up");
                d.text(
                    32,
                    197,
                    440,
                    15,
                    SUB,
                    false,
                    true,
                    if v.status.is_empty() {
                        "Your recent notifications will appear here"
                    } else {
                        v.status
                    },
                );
            }
            for (i, (app, msg)) in v.history.iter().skip(v.scroll).take(4).enumerate() {
                let y = 90 + i as i32 * 50;
                d.text(34, y, 112, 14, a, true, false, app);
                d.text(155, y, 310, 15, INK, false, false, msg);
                if i > 0 {
                    d.boxy(35, y - 25, 434, 1, 0, raised);
                }
            }
            d.btn(
                20,
                18,
                278,
                180,
                42,
                if v.prefs[3] == 1 {
                    "Stop listening"
                } else {
                    "Allow notifications"
                },
                -1,
                v.prefs[3] == 0,
            );
            d.btn(21, 208, 278, 130, 42, "Clear history", -1, false);
            d.btn(22, 392, 278, 42, 42, "", 22, false);
            d.btn(23, 444, 278, 42, 42, "", 23, false);
        }
        3 => {
            d.boxy(16, 64, 472, 202, 26, panel);
            d.text(
                30,
                90,
                444,
                15,
                a,
                true,
                true,
                if v.running {
                    "Focus session"
                } else {
                    "Focus timer"
                },
            );
            d.text(66, 145, 372, 70, INK, true, true, &timer);
            d.btn(36, 38, 124, 42, 42, "", 36, false);
            d.btn(37, 424, 124, 42, 42, "", 37, false);
            d.boxy(58, 194, 388, 6, 3, raised);
            d.boxy(58, 194, (388 * v.time / v.preset.max(1)) as i32, 6, 3, a);
            for (i, m) in [5, 15, 25, 60].iter().enumerate() {
                d.btn(
                    30 + i as i32,
                    56 + i as i32 * 100,
                    214,
                    92,
                    36,
                    &format!("{m} min"),
                    -1,
                    v.preset == m * 60000,
                );
            }
            d.btn(
                34,
                80,
                278,
                166,
                44,
                if v.running {
                    "Pause"
                } else if v.time < v.preset {
                    "Resume"
                } else {
                    "Start"
                },
                -1,
                true,
            );
            d.btn(35, 256, 278, 166, 44, "Reset", -1, false);
        }
        4 => {
            d.boxy(16, 64, 472, 260, 26, panel);
            d.text(36, 92, 200, 19, INK, true, false, "Quick note");
            d.text(
                241,
                92,
                226,
                14,
                a,
                false,
                true,
                if v.status.is_empty() {
                    "Autosaved on this PC"
                } else {
                    v.status
                },
            );
            d.boxy(36, 112, 432, 1, 0, raised);
        }
        5 => {
            d.boxy(16, 64, 472, 260, 26, panel);
            let (year, mo, day) = v.date;
            let z = year * 12 + mo - 1 + v.month;
            let (y, m) = (z / 12, z % 12 + 1);
            let (start, n) = crate::month(y, m);
            d.btn(50, 32, 74, 38, 34, "", 22, false);
            d.btn(52, 434, 74, 38, 34, "", 23, false);
            d.hit(51, 80, 73, 344, 36);
            d.text(
                80,
                91,
                344,
                18,
                INK,
                true,
                true,
                &format!(
                    "{}  {y}",
                    [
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
                        "December"
                    ][m as usize - 1]
                ),
            );
            for (i, name) in ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"]
                .iter()
                .enumerate()
            {
                d.text(35 + i as i32 * 62, 125, 62, 13, a, true, true, name)
            }
            for num in 1..=n {
                let k = start + num - 1;
                let x = 35 + k % 7 * 62;
                let y = 153 + k / 7 * 30;
                let on = num == day && v.month == 0;
                if on {
                    d.boxy(x + 17, y - 14, 28, 28, 14, a)
                }
                d.text(
                    x,
                    y,
                    62,
                    15,
                    if on { BG } else { INK },
                    on,
                    true,
                    &num.to_string(),
                )
            }
        }
        16 => {
            let m = v.metrics;
            let temp = |n: Option<u32>| {
                n.map(|v| format!("{v} °C"))
                    .unwrap_or_else(|| "No sensor".into())
            };
            let ram = if m.total == 0 {
                "Unavailable".into()
            } else {
                format!(
                    "{:.1} / {:.1} GiB",
                    m.used as f64 / 1073741824.,
                    m.total as f64 / 1073741824.
                )
            };
            for (i, (name, metric, detail)) in [
                ("CPU", m.cpu, temp(m.ct)),
                ("GPU", m.gpu, temp(m.gt)),
                ("Memory", m.ram, ram),
            ]
            .into_iter()
            .enumerate()
            {
                let y = 64 + i as i32 * 76;
                d.boxy(16, y, 472, 68, 19, panel);
                d.text(34, y + 24, 104, 17, INK, true, false, name);
                d.text(
                    136,
                    y + 24,
                    130,
                    17,
                    a,
                    true,
                    false,
                    &metric
                        .map(|n| format!("{n}%"))
                        .unwrap_or_else(|| "—".into()),
                );
                d.text(302, y + 24, 174, 14, SUB, false, true, &detail);
                d.boxy(34, y + 47, 434, 6, 3, raised);
                if let Some(n) = metric {
                    d.boxy(34, y + 47, 434 * n as i32 / 100, 6, 3, a);
                }
            }
            d.text(
                16,
                310,
                472,
                13,
                SUB,
                false,
                true,
                if m.ct.is_none() || m.gt.is_none() {
                    "Temperatures need LibreHardwareMonitor running"
                } else {
                    "Live usage   /   Peak sensor temperatures"
                },
            );
        }
        _ => {
            for (i, (id, name)) in [(6, "Appearance"), (17, "Size"), (18, "Preferences")]
                .into_iter()
                .enumerate()
            {
                d.btn(id, 21 + i as i32 * 155, 65, 150, 36, name, -1, v.page == id);
            }
            match v.page {
                6 => {
                    for (i, (name, _, surface, tint)) in THEMES.iter().enumerate() {
                        let x = 22 + (i % 4) as i32 * 116;
                        let y = 116 + (i / 4) as i32 * 49;
                        d.hit(80 + i as i32, x, y, 111, 42);
                        d.boxy(
                            x,
                            y,
                            111,
                            42,
                            14,
                            if i == v.prefs[8] as usize {
                                *tint
                            } else {
                                raised
                            },
                        );
                        d.boxy(x + 1, y + 1, 109, 40, 13, *surface);
                        d.boxy(x + 11, y + 15, 12, 12, 6, *tint);
                        d.text(x + 29, y + 21, 80, 14, INK, true, false, name);
                    }
                    d.text(25, 239, 75, 14, SUB, true, false, "Accent");
                    for (i, c) in ACC.iter().enumerate() {
                        let x = 96 + i as i32 * 36;
                        d.hit(70 + i as i32, x, 222, 34, 34);
                        d.boxy(x + 2, 224, 30, 30, 15, *c);
                        if v.prefs[1] == i as u8 {
                            d.icon(100, x + 17, 239, 19, BG)
                        }
                    }
                    d.btn(75, 290, 222, 89, 34, "Cover", -1, v.prefs[1] == 5);
                    d.btn(76, 386, 222, 94, 34, "Theme", -1, v.prefs[1] == 6);
                    d.btn(
                        153,
                        22,
                        277,
                        220,
                        40,
                        if v.prefs[15] == 0 {
                            "Mode  /  Top bar"
                        } else {
                            "Mode  /  Island"
                        },
                        -1,
                        false,
                    );
                    d.btn(
                        88,
                        252,
                        277,
                        229,
                        40,
                        if v.prefs[9] == 1 {
                            "Pitch black  /  On"
                        } else {
                            "Pitch black  /  Off"
                        },
                        -1,
                        v.prefs[9] == 1,
                    );
                }
                17 => {
                    let (cw, ch) = size(0, false, &v.prefs);
                    let (ew, eh) = size(1, false, &v.prefs);
                    for (i, (name, n)) in [
                        (
                            if v.prefs[15] == 0 {
                                "Media width"
                            } else {
                                "Island width"
                            },
                            if v.prefs[15] == 0 {
                                176 + v.prefs[10] as i32 * 6
                            } else {
                                cw
                            },
                        ),
                        (
                            if v.prefs[15] == 0 {
                                "Bar height"
                            } else {
                                "Island height"
                            },
                            if v.prefs[15] == 0 {
                                shell::bar_h(&v.prefs)
                            } else {
                                ch
                            },
                        ),
                        ("Panel width", ew),
                        ("Panel height", eh),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let y = 114 + i as i32 * 43;
                        d.text(33, y + 16, 184, 15, INK, true, false, name);
                        d.btn(90 + i as i32 * 2, 247, y, 40, 33, "", 36, false);
                        d.text(289, y + 16, 126, 15, a, true, true, &format!("{n} px"));
                        d.btn(91 + i as i32 * 2, 416, y, 40, 33, "", 37, false);
                    }
                    d.btn(98, 22, 289, 145, 35, "Mini", -1, false);
                    d.btn(99, 178, 289, 145, 35, "Default", -1, false);
                    d.btn(101, 334, 289, 145, 35, "Large", -1, false);
                }
                _ => {
                    for (i, (id, name, n)) in [
                        (62, "Stay on top", 2),
                        (67, "Spotify first", 7),
                        (65, "Banners", 5),
                        (66, "Timer chime", 6),
                        (89, "Auto lyrics", 14),
                        (20, "Notifications", 3),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let x = 22 + (i % 2) as i32 * 235;
                        let y = 116 + (i / 2) as i32 * 48;
                        let on = if n == 3 {
                            v.prefs[n] == 1
                        } else {
                            v.prefs[n] == 0
                        };
                        d.hit(id, x, y, 224, 42);
                        d.boxy(x, y, 224, 42, 14, panel);
                        d.text(x + 13, y + 21, 158, 14, INK, true, false, name);
                        d.boxy(x + 169, y + 10, 41, 22, 11, if on { a } else { raised });
                        d.boxy(
                            x + if on { 191 } else { 172 },
                            y + 13,
                            16,
                            16,
                            8,
                            if on { BG } else { SUB },
                        );
                    }
                    d.text(
                        23,
                        272,
                        459,
                        13,
                        SUB,
                        false,
                        true,
                        if v.status.is_empty() {
                            "Auto lyrics sends the track title and artist to LRCLIB"
                        } else {
                            v.status
                        },
                    );
                    d.btn(9, 172, 291, 160, 35, "Quit Glimmer", -1, false);
                }
            }
        }
    }
    if v.page != 0
        && (d.p.width() != (outer_w as f32 * scale).round() as u32
            || d.p.height() != (outer_h as f32 * scale).round() as u32)
    {
        let mut outer = Pixmap::new(
            (outer_w as f32 * scale).round() as u32,
            (outer_h as f32 * scale).round() as u32,
        )
        .unwrap();
        outer.fill(color(bg));
        outer.draw_pixmap(
            (dx as f32 * scale).round() as i32,
            (dy as f32 * scale).round() as i32,
            d.p.as_ref(),
            &PixmapPaint::default(),
            Transform::identity(),
            None,
        );
        d.p = outer;
    }
    (d.p, d.hits)
}

#[test]
fn sheets() {
    let mut art = vec![];
    for y in 0..128 {
        for x in 0..128 {
            let mut c = mix(0x5e57ae, 0xffbd9c, (y * 100 / 96).min(100));
            if (x - 82i32).pow(2) + (y as i32 - 51).pow(2) < 19 * 19 {
                c = 0xffe6c6
            }
            for (i, col) in [0xb37caa, 0x775699, 0x493878, 0x272146].iter().enumerate() {
                if y as f32
                    > 60.
                        + 12. * i as f32
                        + 12. * (x as f32 * 0.047 + i as f32 * 1.6).sin()
                        + 4. * (x as f32 * 0.084 + i as f32).sin()
                {
                    c = *col;
                }
            }
            art.extend([c as u8, (c >> 8) as u8, (c >> 16) as u8, 255]);
        }
    }
    let demo = crate::lyrics(
        "[01:09]The river bends beneath the train
[01:12]Little sparks along the rails
[01:16]We follow silver into blue
[01:20]Where the city meets the tide
[01:24]Tomorrow takes the long way home",
    );
    let mut v = View {
        lines: &demo,
        metrics: Metrics {
            cpu: Some(27),
            gpu: Some(42),
            ram: Some(56),
            ct: Some(52),
            gt: Some(61),
            total: 32 << 30,
            used: 18 << 30,
        },
        prefs: defaults(),
        title: "Blue Hour",
        artist: "Violet Coast",
        spotify: true,
        playing: true,
        pos: 78200,
        len: 216000,
        date: (2026, 12, 31),
        now: "18:42",
        time: 1500000,
        preset: 1500000,
        art: &art,
        phase: 2.2,
        level: 0.91,
        ..Default::default()
    };
    for page in [0, 1, 2, 3, 4, 5, 6, 16, 17, 18, 24] {
        v.page = page;
        for scale in [1., 1.25, 1.5, 2.] {
            let (p, hits) = render(&v, scale);
            let (w, h) = size(page, false, &v.prefs);
            for &(id, x, y, b, c) in &hits {
                assert!(x >= 0 && y >= 0 && x + b <= w && y + c <= h, "{page}: {id}");
            }
            assert_eq!(p.width(), (w as f32 * scale).round() as u32);
            if std::env::var_os("GLIMMER_PREVIEW").is_some() && (scale == 1. || scale == 2.) {
                p.save_png(format!("screen-{page}-{scale}.png")).unwrap();
            }
        }
    }
    if std::env::var_os("GLIMMER_PREVIEW").is_some() {
        let mut sys = shell::System {
            name: "Alex".into(),
            computer: "Studio PC".into(),
            album: "Daybreak".into(),
            uptime: 745,
            weather: "6°C".into(),
            city: "Portland".into(),
            condition: "Cloudy".into(),
            vol: Some(78),
            brightness: Some(52),
            battery: Some(89),
            disk: 512 << 30,
            free: 188 << 30,
            ..Default::default()
        };
        v.prefs = defaults();
        v.prefs[1] = 6;
        v.prefs[8] = 6;
        sys.network = "Studio Wi-Fi".into();
        sys.layout.change(239);
        sys.second = 27;
        sys.screen = (960, 700);
        sys.clips.enabled = true;
        for t in [
            "Plan the weekend trip",
            "Glimmer • top bar",
            "https://www.rust-lang.org",
            "Bring the camera",
            "Meet at the station at 18:30",
        ] {
            sys.clips.push(t.into());
        }
        let mut shell_sheet = Pixmap::new(1560, 1084).unwrap();
        shell_sheet.fill(color(0x2a3644));
        for (page, x, y) in [
            (shell::SETTINGS, 8, 66),
            (26, 784, 66),
            (28, 8, 576),
            (shell::CLIPS, 387, 576),
            (shell::POWER, 883, 576),
        ] {
            v.page = page;
            sys.light = page == shell::CLIPS;
            let (img, _) = shell::panel(&v, &sys, if page == shell::POWER { 0.696 } else { 1. });
            shell_sheet.draw_pixmap(
                x,
                y,
                img.as_ref(),
                &PixmapPaint::default(),
                Transform::identity(),
                None,
            );
        }
        sys.light = false;
        v.page = 0;
        let (img, _) = shell::bar(&v, &sys, 1560, 1.);
        shell_sheet.draw_pixmap(
            0,
            0,
            img.as_ref(),
            &PixmapPaint::default(),
            Transform::identity(),
            None,
        );
        shell_sheet.save_png("Glimmer-0.6.png").unwrap();
        if std::env::var_os("GLIMMER_MOTION").is_some() {
            let folder = std::env::var("GLIMMER_MOTION").unwrap();
            std::fs::create_dir_all(&folder).unwrap();
            sys.screen = (1152, 648);
            for i in 0..840 {
                let (page, start) = match i {
                    0..=139 => (shell::SETTINGS, 0),
                    140..=379 => (shell::MEDIA, 140),
                    380..=489 => (shell::DASH, 380),
                    490..=599 => (shell::CTRL, 490),
                    600..=709 => (shell::CLIPS, 600),
                    _ => (shell::POWER, 710),
                };
                v.page = page;
                sys.second = 27 + (i / 60) as u16;
                sys.light = (600..710).contains(&i);
                v.hover = match i {
                    50..=114 => 208,
                    518..=580 => shell::CLIPS,
                    652..=688 => 182,
                    752..=797 => 161,
                    _ => 0,
                };
                let time = i as f32 / 60.;
                v.pos = 74800 + (i * 1000 / 60) as i64;
                v.phase = time * 4.4;
                v.level = 0.61 + 0.18 * (time * 6.).sin() + 0.12 * (time * 12.).cos();
                let mut frame = Pixmap::new(1440, 810).unwrap();
                frame.fill(color(if sys.light { 0xdbcdc4 } else { 0x283644 }));
                let (bar, _) = shell::bar(&v, &sys, 1152, 1.25);
                let (img, _) = shell::panel(&v, &sys, 1.25);
                let x = if matches!(v.page, shell::CTRL | shell::CLIPS) {
                    1440 - img.width() as i32 - 14
                } else {
                    (1440 - img.width() as i32) / 2
                };
                if v.page == shell::POWER {
                    img.save_png(format!("{folder}/{i:03}.png")).unwrap();
                    continue;
                }
                let up = (1. - (i - start) as f32 / 12.).clamp(0., 1.).powi(3);
                frame.draw_pixmap(
                    x,
                    58 - (up * 48.) as i32,
                    img.as_ref(),
                    &PixmapPaint {
                        opacity: 1. - up,
                        ..Default::default()
                    },
                    Transform::identity(),
                    None,
                );
                frame.draw_pixmap(
                    0,
                    0,
                    bar.as_ref(),
                    &PixmapPaint::default(),
                    Transform::identity(),
                    None,
                );
                frame.save_png(format!("{folder}/{i:03}.png")).unwrap();
            }
        }
        for n in [44, 50, 150, 256] {
            let mut d = Canvas {
                sweep: None,
                p: Pixmap::new(n, n).unwrap(),
                s: n as f32 / 64.,
                fonts: fonts(),
                a: ACC[0],
                hover: 0,
                hits: vec![],
            };
            d.boxy(0, 0, 64, 64, 18, BG);
            d.icon(0, 33, 32, 44, ACC[0]);
            d.p.save_png(format!("assets/Logo{n}.png")).unwrap();
        }
    }
}
#[test]
fn compact_states() {
    let mut v = View::default();
    v.prefs[4] = 1;
    v.prefs[1] = 5;
    v.prefs[0] = 1;
    let (mini, hits) = render(&v, 1.);
    assert_eq!(mini.width(), 184);
    assert_eq!(hits[0].0, 8);
    v.banner = Some(("Mail", "New message"));
    let (banner, _) = render(&v, 1.5);
    assert_eq!(banner.width(), 576);
    assert_eq!(adaptive(&[0, 0, 255, 255]), 0xff9b9b);
    assert_eq!(adaptive(&[0, 0, 0, 255]), ACC[0]);
}
#[derive(Default, Copy, Clone)]
pub struct Metrics {
    pub cpu: Option<u32>,
    pub gpu: Option<u32>,
    pub ram: Option<u32>,
    pub ct: Option<u32>,
    pub gt: Option<u32>,
    pub total: u64,
    pub used: u64,
}
#[test]
fn resize_and_migrate() {
    let old = decode(&[0, 5, 0, 0, 1, 1, 0, 0]);
    assert_eq!(size(0, false, &old), (184, 48));
    let mut p = decode(&[255; 16]);
    assert_eq!(size(0, false, &p), (520, 96));
    assert_eq!(size(1, false, &p), (720, 548));
    assert_eq!(palette(&p).0, 0);
    for (i, j) in [(0, 0), (24, 0), (0, 19), (24, 19), (6, 6)] {
        p[12] = i;
        p[13] = j;
        for scale in [1., 1.25, 1.5, 2.] {
            let v = View {
                prefs: p,
                page: 17,
                ..Default::default()
            };
            let (w, h) = size(17, false, &p);
            let (img, hits) = render(&v, scale);
            assert_eq!(
                (img.width(), img.height()),
                (
                    (w as f32 * scale).round() as u32,
                    (h as f32 * scale).round() as u32
                )
            );
            let (k, dx, dy) = transform(&p);
            for (_, x, y, b, c) in hits {
                assert!(
                    (x + b) as f32 * k + dx as f32 <= w as f32
                        && (y + c) as f32 * k + dy as f32 <= h as f32
                );
            }
        }
    }
}
#[test]
fn timed_view() {
    let lines = crate::lyrics("[00:00]first\n[00:02.30]second\n[00:05]third");
    for (pos, active) in [(0, 0), (2299, 0), (2300, 1), (5000, 2), (1200, 0)] {
        assert_eq!(lines.partition_point(|x| x.0 <= pos) - 1, active);
        let v = View {
            prefs: defaults(),
            page: 24,
            lines: &lines,
            pos,
            ..Default::default()
        };
        assert!(render(&v, 1.).1.iter().any(|h| h.0 == 110));
    }
}
#[test]
fn sweep_follows_clock() {
    let rows = crate::lyrics("[00:01]a\n[00:04]b");
    assert_eq!(line_progress(&rows, 0, 2500, 5300), 0.5);
    assert_eq!(line_progress(&rows, 0, 0, 5300), 0.);
    assert_eq!(line_progress(&rows, 1, 5800, 5300), 1.);
    assert_eq!(line_progress(&rows, usize::MAX, 0, 0), 0.);
}
#[test]
fn wave_responds_without_jumps() {
    let p = defaults();
    let (w, h) = size(0, false, &p);
    let (x, y, ww, hh) = wave_rect(0, &p, 1.);
    assert!(x + (ww as i32) < w && y + (hh as i32) < h);
    let img = |t, l| wave(113, 44, t, l, ACC[0], BG);
    let start = img(0., 0.8);
    let diff = |other: Pixmap| {
        start
            .data()
            .iter()
            .zip(other.data())
            .map(|(a, b)| a.abs_diff(*b) as usize)
            .sum::<usize>()
    };
    assert!(diff(img(0.04, 0.8)) < diff(img(0.9, 0.8)));
    assert!(diff(img(0., 0.1)) > 0);
}
#[test]
fn active_row_stays_aligned() {
    let lines = crate::lyrics("[00:00]an example line\n[00:04]next");
    for page in [1, 24] {
        for (w, h) in [(0, 19), (24, 0), (6, 6), (24, 19)] {
            let mut prefs = defaults();
            prefs[12] = w;
            prefs[13] = h;
            for scale in [1., 1.25, 1.5, 2.] {
                let v = View {
                    page,
                    prefs,
                    lines: &lines,
                    pos: 1300,
                    len: 9000,
                    ..Default::default()
                };
                let (image, _) = render(&v, scale);
                let (x, y, s) = active_origin(page, &prefs, scale);
                let layer = active_layer(
                    page,
                    &lines,
                    0,
                    v.pos,
                    v.len,
                    s,
                    accent(&prefs, &[]),
                    palette(&prefs).1,
                )
                .unwrap();
                for j in 0..layer.height() {
                    let offset = ((y as u32 + j) * image.width() + x as u32) as usize;
                    let row = j as usize * layer.width() as usize;
                    assert!(
                        image.pixels()[offset..offset + layer.width() as usize]
                            == layer.pixels()[row..row + layer.width() as usize]
                    );
                }
            }
        }
    }
}
