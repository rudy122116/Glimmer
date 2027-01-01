use std::path::PathBuf;
pub const PROFILES: [&str; 3] = ["Top bar", "Tiling desktop", "Full desktop"];
pub const LAYOUTS: [&str; 3] = ["Master", "Grid", "Columns"];
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Config {
    pub profile: u8,
    pub tile: bool,
    pub wallpaper: bool,
    pub glass: bool,
    pub motion: bool,
    pub low: bool,
    pub hide: bool,
    pub dock: bool,
    pub spot: bool,
    pub gap: u8,
    pub pad: u8,
    pub split: u8,
    pub layout: u8,
    pub size: u8,
    pub clocks: bool,
    pub frames: bool,
}
impl Default for Config {
    fn default() -> Self {
        Self::profile(1)
    }
}
impl Config {
    pub fn profile(n: u8) -> Self {
        let profile = n.clamp(1, 3);
        Self {
            profile,
            tile: false,
            wallpaper: profile >= 2,
            glass: false,
            motion: true,
            low: false,
            hide: profile == 3,
            dock: profile == 3,
            spot: profile == 3,
            gap: 8,
            pad: 16,
            split: 56,
            layout: 0,
            size: 44,
            clocks: true,
            frames: profile >= 2,
        }
    }
    pub fn bytes(self) -> [u8; 17] {
        [
            self.profile,
            self.tile as _,
            self.wallpaper as _,
            self.glass as _,
            self.motion as _,
            self.low as _,
            self.hide as _,
            self.dock as _,
            self.spot as _,
            self.gap,
            self.pad,
            self.split,
            self.layout,
            self.size,
            self.clocks as _,
            self.frames as _,
            1, // v1.0 makes automatic arrangement opt-in
        ]
    }
    pub fn load(b: &[u8]) -> Self {
        if !matches!(b.len(), 16 | 17) || !(1..=3).contains(&b[0]) {
            return Self::default();
        }
        let mut c = Self::profile(b[0]);
        c.tile = b.get(16) == Some(&1) && b[1] == 1;
        c.wallpaper = b[2] == 1;
        c.glass = b[3] == 1;
        c.motion = b[4] == 1;
        c.low = b[5] == 1;
        c.hide = b[6] == 1;
        c.dock = b[7] == 1;
        c.spot = b[8] == 1;
        c.gap = b[9].min(40);
        c.pad = b[10].min(60);
        c.split = b[11].clamp(35, 75);
        c.layout = b[12] % 3;
        c.size = b[13].clamp(32, 64);
        c.clocks = b[14] == 1;
        c.frames = b[15] == 1;
        c
    }
    pub fn change(&mut self, id: i32) {
        let bump = |v: u8, min, max, amt| {
            (if id % 2 == 0 {
                v.saturating_sub(amt)
            } else {
                v.saturating_add(amt)
            })
            .clamp(min, max)
        };
        match id {
            320..=322 => {
                if self.profile as i32 == id - 319 {
                    return;
                }
                let mut c = Self::profile((id - 319) as u8);
                c.pad = self.pad;
                c.gap = self.gap;
                c.layout = self.layout;
                c.split = self.split;
                c.size = self.size;
                c.clocks = self.clocks;
                c.glass = self.glass;
                c.motion = self.motion;
                c.low = self.low;
                *self = c;
            }
            330 => self.tile ^= true,
            331 => {
                self.wallpaper ^= true;
                if !self.wallpaper {
                    self.frames = false;
                }
            }
            332 => self.glass ^= true,
            333 => self.motion ^= true,
            334 => self.low ^= true,
            335 => self.hide ^= true,
            336 => self.dock ^= true,
            337 => self.spot ^= true,
            338 => {
                self.frames ^= true;
                if self.frames {
                    self.wallpaper = true;
                }
            }
            339 => self.clocks ^= true,
            340 | 341 => self.gap = bump(self.gap, 0, 40, 2),
            342 | 343 => self.pad = bump(self.pad, 0, 60, 2),
            344 | 345 => self.split = bump(self.split, 35, 75, 2),
            346 | 347 => self.size = bump(self.size, 32, 64, 4),
            348 => self.layout = (self.layout + 1) % 3,
            _ => {}
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area(pub i32, pub i32, pub i32, pub i32);
pub fn tiles(c: Config, area: Area, n: usize, dpi: i32) -> Vec<Area> {
    if n == 0 || n > 12 {
        return vec![];
    }
    let px = |n: u8| (n as i32 * dpi + 48) / 96;
    let g = px(c.gap);
    let p = px(c.pad);
    let Area(x, y, w, h) = area;
    let (x, y, w, h) = (x + p, y + p, w - p * 2, h - p * 2);
    let mut out = vec![];
    let part = |len: i32, i: i32, count: i32| {
        let a = (len + g) * i / count;
        let b = (len + g) * (i + 1) / count;
        (a, b - a - g)
    };
    let n = n as i32;
    if n > 1 && c.layout == 0 {
        let left = (w - g) * c.split as i32 / 100;
        out.push(Area(x, y, left, h));
        for i in 0..n - 1 {
            let (t, b) = part(h, i, n - 1);
            out.push(Area(x + left + g, y + t, w - left - g, b));
        }
    } else {
        let cols = if c.layout == 2 {
            n
        } else {
            (n as f32).sqrt().ceil() as i32
        };
        let rows = (n + cols - 1) / cols;
        for i in 0..n {
            let row = i / cols;
            let (t, b) = part(h, row, rows);
            let (l, a) = part(w, i % cols, cols.min(n - row * cols));
            out.push(Area(x + l, y + t, a, b));
        }
    }
    if out.iter().any(|a| a.2 < px(220) || a.3 < px(120)) {
        if c.layout != 1 {
            return tiles(Config { layout: 1, ..c }, area, n as usize, dpi);
        }
        return vec![];
    }
    out
}
pub fn dominant(pixels: &[u8]) -> Option<u32> {
    let mut bins = [[0u32; 4]; 512];
    for p in pixels.chunks_exact(4).take(65536) {
        let (r, g, b) = (p[2] as usize, p[1] as usize, p[0] as usize);
        let k = (r >> 5) * 64 + (g >> 5) * 8 + (b >> 5);
        let bin = &mut bins[k];
        bin[0] += 1;
        bin[1] += r as u32;
        bin[2] += g as u32;
        bin[3] += b as u32;
    }
    let &[n, r, g, b] = bins.iter().max_by_key(|v| v[0])?;
    (n > 0).then(|| ((r / n) << 16) | ((g / n) << 8) | (b / n))
}
#[derive(Clone, Debug)]
pub enum Target {
    Action(i32),
    File(PathBuf),
    Window(isize),
}
#[derive(Clone, Debug)]
pub struct Entry(pub String, pub Target);
pub fn matches(entries: &[Entry], query: &str) -> Vec<usize> {
    let query = query.to_lowercase();
    let q = query.trim();
    let mut out = entries
        .iter()
        .enumerate()
        .filter_map(|(i, e)| e.0.to_lowercase().find(q).map(|pos| (pos, i)))
        .collect::<Vec<_>>();
    out.sort_unstable();
    out.into_iter().take(7).map(|(_, i)| i).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn config_roundtrip() {
        for n in 1..=3 {
            let c = Config::profile(n);
            assert_eq!(c, Config::load(&c.bytes()));
            assert!(!c.tile);
            assert_eq!(c.dock && c.hide && c.spot, n == 3);
        }
        assert_eq!(Config::load(&[]), Config::profile(1));
        let mut c = Config::profile(3);
        c.change(320);
        assert!(!c.dock && !c.hide && !c.tile);
    }
    #[test]
    fn layout_geometry() {
        for l in 0..3 {
            for n in 1..=12 {
                for dpi in [96, 120, 144, 192] {
                    let mut c = Config::profile(2);
                    c.layout = l;
                    let boxes = tiles(c, Area(0, 42, 2560, 1300), n, dpi);
                    assert_eq!(boxes.len(), n);
                    for (i, &Area(x, y, w, h)) in boxes.iter().enumerate() {
                        assert!(x >= 0 && y >= 42 && x + w <= 2560 && y + h <= 1342);
                        for &Area(a, b, r, s) in &boxes[..i] {
                            assert!(x + w <= a || a + r <= x || y + h <= b || b + s <= y);
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn wallpaper_bgra() {
        assert_eq!(
            dominant(&[1, 2, 255, 255, 0, 0, 0, 255, 1, 2, 255, 255]),
            Some(0xff0201)
        );
        assert_eq!(dominant(&[]), None);
    }
    #[test]
    fn search_priority() {
        let entries = [
            Entry("Start Notes".into(), Target::Action(1)),
            Entry("Notes".into(), Target::Action(2)),
        ];
        assert_eq!(matches(&entries, "NoT"), [1, 0]);
    }
}

#[cfg(test)]
#[test]
fn search_actions_keep_their_targets() {
    let entries = [
        Entry("Editor".into(), Target::Window(45)),
        Entry("Editor app".into(), Target::File("Editor.lnk".into())),
        Entry("Edit notes".into(), Target::Action(4)),
    ];
    let ids = matches(&entries, "edit");
    assert!(matches!(&entries[ids[0]].1,Target::Window(t) if *t==45));
    assert!(matches!(&entries[ids[1]].1,Target::File(path) if path.ends_with("Editor.lnk")));
    assert!(matches!(&entries[ids[2]].1,Target::Action(t) if *t==4));
}

pub fn ease(ms: f32) -> f32 {
    let t = (ms / 180.).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
#[test]
fn motion_endpoints() {
    assert_eq!(ease(0.), 0.);
    assert_eq!(ease(200.), 1.);
    for t in 0..180 {
        assert!(ease(t as f32) <= ease((t + 1) as f32));
    }
}
#[test]
fn reselect_preserves_edits() {
    let mut c = Config::profile(3);
    for id in [341, 348, 346, 336, 332] {
        c.change(id);
    }
    let copy = c;
    c.change(322);
    assert_eq!(copy, c);
    c.change(320);
    assert!(!c.dock);
    c.change(322);
    assert_eq!(c.gap, copy.gap);
    assert_eq!(c.size, copy.size);
}

// Interpolate all four edges from a single clock so adjacent tiles settle together.
impl Area {
    pub fn tween(self, to: Self, t: f32) -> Self {
        let at = |a: i32, b: i32| a + ((b - a) as f32 * t.clamp(0., 1.)).round() as i32;
        let x = at(self.0, to.0);
        let y = at(self.1, to.1);
        Self(
            x,
            y,
            at(self.0 + self.2, to.0 + to.2) - x,
            at(self.1 + self.3, to.1 + to.3) - y,
        )
    }
}
pub fn transition(ms: f32, duration: i32) -> f32 {
    if duration <= 0 {
        1.
    } else {
        ease(ms * 180. / duration as f32)
    }
}
pub fn plan(c: Config, area: Area, count: usize, dpi: i32, titles: bool) -> Vec<Area> {
    let caption = if titles { (32 * dpi + 48) / 96 } else { 0 };
    let mut out = tiles(c, area, count, dpi);
    if out.iter().any(|a| a.3 - caption < 120 * dpi / 96) {
        if c.layout != 1 {
            return plan(Config { layout: 1, ..c }, area, count, dpi, titles);
        }
        return vec![];
    }
    for a in &mut out {
        a.1 += caption;
        a.3 -= caption;
    }
    out
}
#[test]
fn old_profiles_open_in_manual_mode() {
    let mut c = Config::profile(1);
    for id in [330, 335, 336, 337] {
        c.change(id);
    }
    assert!(c.tile && c.spot && c.dock && c.hide);
    assert_eq!(Config::load(&c.bytes()), c);
    assert!(!Config::load(&c.bytes()[..16]).tile);
}
#[test]
fn smooth_geometry() {
    let a = Area(4, 22, 510, 400);
    let b = Area(330, 44, 732, 390);
    assert_eq!(a.tween(b, transition(0., 180)), a);
    assert_eq!(a.tween(b, transition(200., 180)), b);
    assert_eq!(a.tween(b, transition(0., 0)), b);
    for dpi in [96, 120, 144, 192] {
        let c = Config::default();
        let area = Area(0, 40, 1920, 920);
        let plain = plan(c, area, 2, dpi, false);
        let decorated = plan(c, area, 2, dpi, true);
        assert_eq!(decorated.len(), 2);
        for (x, y) in plain.iter().zip(decorated) {
            assert_eq!(x.1 + x.3, y.1 + y.3);
            assert_eq!(y.1 - x.1, 32 * dpi / 96);
        }
    }
}
