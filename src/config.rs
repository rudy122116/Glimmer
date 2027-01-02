#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Config {
    pub wallpaper: bool,
    pub glass: bool,
    pub motion: bool,
    pub low: bool,
    pub clocks: bool,
    pub frames: bool,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            wallpaper: false,
            glass: false,
            motion: true,
            low: false,
            clocks: true,
            frames: false,
        }
    }
}
impl Config {
    pub fn bytes(self) -> [u8; 7] {
        [
            11,
            self.wallpaper as _,
            self.glass as _,
            self.motion as _,
            self.low as _,
            self.clocks as _,
            self.frames as _,
        ]
    }
    pub fn load(b: &[u8]) -> Self {
        let x = match b {
            [11, a, b, c, d, e, f] => [*a, *b, *c, *d, *e, *f],
            v if matches!(v.len(), 16 | 17) => [v[2], v[3], v[4], v[5], v[14], v[15]],
            _ => return Self::default(),
        };
        Self {
            wallpaper: x[0] == 1,
            glass: x[1] == 1,
            motion: x[2] == 1,
            low: x[3] == 1,
            clocks: x[4] == 1,
            frames: x[5] == 1,
        }
    }
    pub fn change(&mut self, id: i32) {
        match id {
            331 => {
                self.wallpaper ^= true;
                if !self.wallpaper {
                    self.frames = false;
                }
            }
            332 => self.glass ^= true,
            333 => self.motion ^= true,
            334 => self.low ^= true,
            338 => {
                self.frames ^= true;
                if self.frames {
                    self.wallpaper = true;
                }
            }
            339 => self.clocks ^= true,
            _ => {}
        }
    }
}
use std::path::PathBuf;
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
    Document(PathBuf),
    Link(String),
    Copy(String),
    Translate(String),
    Hint,
}
#[derive(Clone, Debug)]
pub struct Entry(pub String, pub Target);

pub fn matches(entries: &[Entry], query: &str, scope: usize) -> Vec<usize> {
    let query = query.to_lowercase();
    let q = query.trim();
    let mut out = entries
        .iter()
        .enumerate()
        .filter_map(|(i, e)| {
            if scope != 0
                && scope
                    != match e.1 {
                        Target::File(_) => 1,
                        Target::Window(_) => 2,
                        Target::Action(_) => 3,
                        _ => 4,
                    }
            {
                return None;
            }
            let name = e.0.to_lowercase();
            let score = if q.is_empty() || name == q {
                (0, 0)
            } else if name.starts_with(q) {
                (1, name.len())
            } else if let Some(pos) = name.find(q) {
                (2, pos)
            } else if q.split_whitespace().all(|word| name.contains(word)) {
                (3, name.len())
            } else if name
                .split_whitespace()
                .filter_map(|w| w.chars().next())
                .collect::<String>()
                .starts_with(q)
            {
                (4, name.len())
            } else {
                return None;
            };
            Some((score, i))
        })
        .collect::<Vec<_>>();
    out.sort_unstable();
    out.into_iter().map(|p| p.1).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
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
        assert_eq!(matches(&entries, "NoT", 0), [1, 0]);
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
    let ids = matches(&entries, "edit", 0);
    assert!(matches!(&entries[ids[0]].1,Target::Window(t) if *t==45));
    assert!(matches!(&entries[ids[1]].1,Target::File(path) if path.ends_with("Editor.lnk")));
    assert!(matches!(&entries[ids[2]].1,Target::Action(t) if *t==4));
}

pub fn ease(ms: f32) -> f32 {
    let t = (ms / 180.).clamp(0., 1.);
    1. - (1. - t).powi(4)
}
#[test]
fn motion_endpoints() {
    assert_eq!(ease(0.), 0.);
    assert_eq!(ease(200.), 1.);
    for t in 0..180 {
        assert!(ease(t as f32) <= ease((t + 1) as f32));
    }
}
pub fn transition(ms: f32, duration: i32) -> f32 {
    if duration <= 0 {
        1.
    } else {
        ease(ms * 180. / duration as f32)
    }
}
#[test]
fn categories_and_search() {
    let e = [
        Entry("Visual Studio Code".into(), Target::File("code.lnk".into())),
        Entry("Code".into(), Target::Window(1)),
        Entry("Code tools".into(), Target::Action(1)),
    ];
    assert_eq!(matches(&e, "code", 0), [1, 2, 0]);
    assert_eq!(matches(&e, "vsc", 1), [0]);
    assert_eq!(matches(&e, "code studio", 1), [0]);
    assert_eq!(matches(&e, "", 2), [1]);
    assert_eq!(matches(&e, "", 3), [2]);
}
#[test]
fn migration() {
    let c = Config::load(&[3, 1, 1, 1, 0, 0, 1, 1, 1, 8, 16, 56, 0, 44, 1, 1, 1]);
    assert!(c.wallpaper && c.glass && c.frames && !c.motion);
    assert_eq!(c, Config::load(&c.bytes()));
}
