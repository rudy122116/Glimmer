//! User choices independent of desktop presets. No Windows handles are persisted.
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
pub const MAX_PINS: usize = 12;
pub const ACTIONS: [&str; 7] = [
    "Settings",
    "Spotlight",
    "Arrange now",
    "Float / tile window",
    "Make first tile",
    "Restore positions",
    "Next layout",
];
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Chord(pub u32, pub u32);
pub const DEFAULTS: [Chord; 7] = [
    Chord(3, 71),
    Chord(3, 32),
    Chord(3, 84),
    Chord(3, 70),
    Chord(3, 77),
    Chord(3, 82),
    Chord(7, 76),
];
impl Chord {
    pub fn valid(self) -> bool {
        self.0 < 16 && self.0 & 11 != 0 && matches!(self.1,32|48..=57|65..=90|112..=122)
    }
    pub fn label(self) -> String {
        let mut names = vec![];
        for (mask, label) in [(8, "Win"), (2, "Ctrl"), (1, "Alt"), (4, "Shift")] {
            if self.0 & mask != 0 {
                names.push(label.to_string());
            }
        }
        names.push(match self.1 {
            32 => "Space".into(),
            112..=122 => format!("F{}", self.1 - 111),
            k => char::from_u32(k).unwrap_or('?').to_string(),
        });
        names.join(" + ")
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Personal {
    pub apps: Vec<PathBuf>,
    pub keys: [Chord; 7],
    pub align: usize,
    pub spacing: i32,
    pub running: bool,
    pub titles: bool,
    pub speed: i32,
    pub include_max: bool,
    pub drag_free: bool,
}
impl Default for Personal {
    fn default() -> Self {
        Self {
            apps: vec![],
            keys: DEFAULTS,
            align: 1,
            spacing: 6,
            running: true,
            titles: true,
            speed: 180,
            include_max: true,
            drag_free: true,
        }
    }
}
pub fn name(path: &Path) -> &str {
    path.file_stem().and_then(|v| v.to_str()).unwrap_or("App")
}
impl Personal {
    pub fn find(&self, path: &Path) -> Option<usize> {
        let target = path.to_string_lossy().to_lowercase();
        self.apps
            .iter()
            .position(|v| v.to_string_lossy().to_lowercase() == target)
    }
    pub fn pin(&mut self, path: PathBuf) -> Result<(), &'static str> {
        if !path.is_absolute()
            || !path
                .extension()
                .is_some_and(|x| x.eq_ignore_ascii_case("exe") || x.eq_ignore_ascii_case("lnk"))
            || path.to_string_lossy().contains('\0')
        {
            return Err("Choose an application (.exe) or shortcut (.lnk).");
        }
        if self.find(&path).is_some() {
            return Err("Already pinned.");
        }
        if self.apps.len() >= MAX_PINS {
            return Err("All 12 app slots are in use. Remove a pin first.");
        }
        self.apps.push(path);
        Ok(())
    }
    pub fn assign(&mut self, i: usize, key: Chord) -> Result<(), &'static str> {
        if i >= self.keys.len() || !key.valid() {
            return Err("Use Ctrl, Alt or Win with A–Z, 0–9, F1–F11 or Space.");
        }
        if self
            .keys
            .iter()
            .enumerate()
            .any(|(j, &k)| j != i && k == key)
        {
            return Err("Another Glimmer action uses that shortcut.");
        }
        self.keys[i] = key;
        Ok(())
    }
    // A user-triggered repair only replaces chords the OS rejected.
    pub fn repair(
        &mut self,
        active: &mut [bool; 7],
        spot: bool,
        mut register: impl FnMut(usize, Chord) -> bool,
    ) -> usize {
        let mut count = 0;
        for (i, on) in active.iter_mut().enumerate() {
            if *on || (i == 1 && !spot) {
                continue;
            }
            for key in [
                Chord(7, self.keys[i].1),
                Chord(6, self.keys[i].1),
                Chord(7, 112 + i as u32),
            ] {
                if !self.keys.contains(&key) && register(i, key) {
                    self.keys[i] = key;
                    *on = true;
                    count += 1;
                    break;
                }
            }
        }
        count
    }
    pub fn encode(&self) -> String {
        json!({"apps":self.apps,"bindings":self.keys.map(|k|[k.0,k.1]),"align":self.align,"spacing":self.spacing,"running":self.running,"titles":self.titles,"speed":self.speed,"includeMax":self.include_max,"dragFree":self.drag_free}).to_string()
    }
    pub fn load(b: &[u8]) -> Self {
        let mut p = Self::default();
        let Ok(v) = serde_json::from_slice::<Value>(b) else {
            return p;
        };
        if let Some(paths) = v["apps"].as_array() {
            for path in paths.iter().filter_map(Value::as_str).take(100) {
                let _ = p.pin(path.into());
            }
        }
        if let Ok(pairs) = serde_json::from_value::<[[u32; 2]; 7]>(v["bindings"].clone()) {
            let keys = pairs.map(|[m, k]| Chord(m, k));
            if keys
                .iter()
                .enumerate()
                .all(|(i, k)| k.valid() && !keys[..i].contains(k))
            {
                p.keys = keys;
            }
        }
        p.align = v["align"].as_u64().unwrap_or(1).min(2) as usize;
        p.spacing = v["spacing"].as_i64().unwrap_or(6).clamp(0, 20) as i32;
        p.running = v["running"].as_bool().unwrap_or(true);
        p.titles = v["titles"].as_bool().unwrap_or(true);
        p.speed = v["speed"].as_i64().unwrap_or(180).clamp(0, 400) as i32;
        p.include_max = v["includeMax"].as_bool().unwrap_or(true);
        p.drag_free = v["dragFree"].as_bool().unwrap_or(true);
        p
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn persistence() {
        let mut p = Personal::default();
        let base = std::env::current_dir().unwrap();
        p.pin(base.join("Música.lnk")).unwrap();
        assert!(p.pin(base.join("MÚSICA.LNK")).is_err());
        assert!(p.pin(base.join("bad.cmd")).is_err());
        assert!(p.pin("relative.exe".into()).is_err());
        p.assign(2, Chord(6, 89)).unwrap();
        assert!(p.assign(3, Chord(6, 89)).is_err());
        assert!(p.assign(3, Chord(0, 89)).is_err());
        assert_eq!(p.keys[2].label(), "Ctrl + Shift + Y");
        p.align = 2;
        p.speed = 0;
        p.titles = false;
        p.running = false;
        p.include_max = true;
        assert_eq!(Personal::load(p.encode().as_bytes()), p);
        assert_eq!(Personal::load(b"oops"), Personal::default());
    }
    #[test]
    fn pin_limits() {
        let mut p = Personal::default();
        for i in 0..MAX_PINS {
            p.pin(std::env::current_dir().unwrap().join(format!("{i}.exe")))
                .unwrap();
        }
        assert!(p
            .pin(std::env::current_dir().unwrap().join("overflow.exe"))
            .is_err());
    }
}

#[test]
fn repair_only_conflicts() {
    let mut p = Personal::default();
    let mut flags = [true, false, false, false, true, true, true];
    assert_eq!(
        p.repair(&mut flags, false, |i, key| i == 2 && key.0 == 6),
        1
    );
    assert_eq!(flags, [true, false, true, false, true, true, true]);
    assert_eq!(p.keys[1], DEFAULTS[1]);
    assert_eq!(p.keys[2], Chord(6, 84));
    assert_eq!(p.keys[3], DEFAULTS[3]);
    assert_eq!(p.repair(&mut flags, true, |_, _| true), 2);
    assert!(flags.iter().all(|v| *v));
    assert_eq!(p, Personal::load(p.encode().as_bytes()));
}
