//! User choices independent of desktop presets. No Windows handles are persisted.
use serde_json::{json, Value};
pub const ACTIONS: [&str; 4] = ["Settings", "Spotlight", "Media", "Control center"];
pub const DEFAULTS: [Chord; 4] = [Chord(3, 71), Chord(1, 32), Chord(7, 77), Chord(7, 67)];
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Chord(pub u32, pub u32);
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
#[derive(Debug, PartialEq, Eq)]
pub struct Personal {
    pub speed: i32,
    pub keys: [Chord; 4],
}
impl Default for Personal {
    fn default() -> Self {
        Self {
            speed: 180,
            keys: DEFAULTS,
        }
    }
}
impl Personal {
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
        active: &mut [bool; 4],
        mut register: impl FnMut(usize, Chord) -> bool,
    ) -> usize {
        let mut count = 0;
        for (i, on) in active.iter_mut().enumerate() {
            if *on {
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
        json!({"speed":self.speed,"keys":self.keys.map(|k|[k.0,k.1])}).to_string()
    }
    pub fn load(b: &[u8]) -> Self {
        let mut p = Self::default();
        if let Ok(v) = serde_json::from_slice::<Value>(b) {
            p.speed = v["speed"].as_i64().unwrap_or(180).clamp(0, 400) as i32;
            if let Ok(keys) = serde_json::from_value::<[[u32; 2]; 4]>(v["keys"].clone()) {
                let keys = keys.map(|[a, b]| Chord(a, b));
                if keys
                    .iter()
                    .enumerate()
                    .all(|(i, k)| k.valid() && !keys[..i].contains(k))
                {
                    p.keys = keys;
                }
            }
        }
        p
    }
}
#[test]
fn shortcut_migration() {
    let mut p = Personal::load(br#"{"bindings":[[3,71],[3,32]],"speed":240}"#);
    assert_eq!(p.keys[1].label(), "Alt + Space");
    assert_eq!(p.speed, 240);
    p.assign(1, Chord(6, 32)).unwrap();
    assert_eq!(Personal::load(p.encode().as_bytes()), p);
}
