use crate::lookup::encode;
use serde_json::Value;

pub const ITEMS: [&str; 10] = [
    "Inbox",
    "Notes",
    "Timer",
    "Volume",
    "Battery",
    "Memory",
    "Network",
    "Weather",
    "Clipboard",
    "Uptime",
];
#[derive(Clone)]
pub struct Layout {
    pub order: [u8; 10],
    pub show: [bool; 10],
    pub date: bool,
    pub seconds: bool,
    pub twelve: bool,
    pub media: bool,
    pub buttons: bool,
    pub chips: bool,
    pub dense: bool,
    pub offset: i32,
}
impl Default for Layout {
    fn default() -> Self {
        Self {
            order: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
            show: [true, true, true, true, true, true, true, true, false, false],
            date: true,
            seconds: false,
            twelve: false,
            media: true,
            buttons: true,
            chips: true,
            dense: false,
            offset: 0,
        }
    }
}
impl Layout {
    pub fn encode(&self) -> Vec<u8> {
        let mut out = self.order.to_vec();
        out.extend(self.show.map(u8::from));
        out.extend(
            [
                self.date,
                self.seconds,
                self.twelve,
                self.media,
                self.buttons,
                self.chips,
                self.dense,
            ]
            .map(u8::from),
        );
        out.push((self.offset / 100 + 30) as u8);
        out
    }
    pub fn load(b: &[u8]) -> Self {
        if b.len() != 28 || !(0..10).all(|n| b[..10].contains(&n)) {
            return Self::default();
        }
        Self {
            order: b[..10].try_into().unwrap(),
            show: std::array::from_fn(|i| b[i + 10] == 1),
            date: b[20] == 1,
            seconds: b[21] == 1,
            twelve: b[22] == 1,
            media: b[23] == 1,
            buttons: b[24] == 1,
            chips: b[25] == 1,
            dense: b[26] == 1,
            offset: (b[27].min(60) as i32 - 30) * 100,
        }
    }
    pub fn change(&mut self, id: i32) {
        match id {
            200..=209 => self.show[(id - 200) as usize] ^= true,
            210..=219 => {
                let i = (id - 210) as usize;
                if i > 0 {
                    self.order.swap(i, i - 1)
                }
            }
            220..=229 => {
                let i = (id - 220) as usize;
                if i < 9 {
                    self.order.swap(i, i + 1)
                }
            }
            230 => self.date ^= true,
            231 => self.seconds ^= true,
            232 => self.twelve ^= true,
            233 => self.media ^= true,
            234 => self.buttons ^= true,
            235 => self.chips ^= true,
            236 => self.dense ^= true,
            237..=239 => {
                let off = self.offset;
                *self = Self::default();
                self.offset = off;
                if id == 237 {
                    self.dense = true;
                    self.chips = false;
                    self.buttons = false;
                    self.show = [
                        true, false, false, true, true, false, false, false, false, false,
                    ];
                }
                if id == 239 {
                    self.show = [true; 10];
                    self.seconds = true;
                    self.dense = true;
                }
            }
            240 => self.offset = (self.offset - 100).max(-3000),
            241 => self.offset = (self.offset + 100).min(3000),
            242 => self.offset = 0,
            _ => {}
        }
    }
    pub fn clock(&self, now: &str, second: u16) -> String {
        let hour = now
            .get(0..2)
            .and_then(|x| x.parse::<u16>().ok())
            .unwrap_or(0);
        let suffix = if self.twelve {
            if hour < 12 {
                " AM"
            } else {
                " PM"
            }
        } else {
            ""
        };
        let mut s = if self.twelve {
            format!("{}:{}", (hour + 11) % 12 + 1, now.get(3..5).unwrap_or("00"))
        } else {
            now.to_string()
        };
        if self.seconds {
            s.push_str(&format!(":{second:02}"))
        }
        s + suffix
    }
}
pub fn align(line: i64, position: i64, global: i32) -> i32 {
    (line - position - global as i64).clamp(-60000, 60000) as i32
}
#[test]
fn calibration() {
    for (line, pos, offset) in [(21000, 19100, 300), (21000, 23300, -100)] {
        assert_eq!(pos + offset as i64 + align(line, pos, offset) as i64, line);
    }
}
pub fn reconcile(projected: i64, reported: i64) -> i64 {
    let error = reported - projected;
    if error.abs() > 450 {
        reported
    } else {
        projected + (error / 5).clamp(-35, 35)
    }
}

#[derive(Default)]
pub struct Clips {
    pub enabled: bool,
    pub items: Vec<String>,
    pub first: usize,
    pub message: String,
}
impl Clips {
    pub fn push(&mut self, s: String) {
        if !self.enabled || s.trim().is_empty() || s.len() > 65536 {
            return;
        }
        self.items.retain(|v| v != &s);
        self.items.insert(0, s);
        self.items.truncate(30);
        self.first = 0;
        self.message.clear()
    }
    pub fn remove(&mut self, n: usize) {
        if n < self.items.len() {
            self.items.remove(n);
        }
        if self.first >= self.items.len() {
            self.first = self.first.saturating_sub(5);
        }
    }
}
pub type Forecast = Result<(String, String, String), &'static str>;
pub fn forecast(city: &str, fetch: impl Fn(&str) -> Option<String>) -> Forecast {
    let mut parts = city.split(',').map(str::trim);
    let name = parts.next().unwrap_or_default();
    let country = parts.next().unwrap_or_default().to_lowercase();
    if name.chars().count() < 2 {
        return Err("Enter a city name");
    }
    let filter = if country.len() == 2 && country.bytes().all(|b| b.is_ascii_alphabetic()) {
        format!("&countryCode={}", country.to_ascii_uppercase())
    } else {
        String::new()
    };
    let geo = fetch(&format!(
        "https://geocoding-api.open-meteo.com/v1/search?name={}&count=10&language=en{filter}",
        encode(name)
    ))
    .ok_or("City service offline")?;
    let data: Value = serde_json::from_str(&geo).map_err(|_| "City service error")?;
    let rows = data["results"].as_array().ok_or("City not found")?;
    let row = rows
        .iter()
        .find(|r| {
            country.is_empty()
                || ["country_code", "country", "admin1"]
                    .iter()
                    .any(|key| r[key].as_str().unwrap_or("").to_lowercase() == country)
        })
        .ok_or("Check city or country")?;
    let lat = row["latitude"].as_f64().ok_or("Missing coordinates")?;
    let lon = row["longitude"].as_f64().ok_or("Missing coordinates")?;
    let url=format!("https://api.open-meteo.com/v1/forecast?latitude={lat:.3}&longitude={lon:.3}&current=temperature_2m,weather_code");
    let mut last = "Forecast offline";
    for resource in [
        url.clone(),
        url.replace(
            "current=temperature_2m,weather_code",
            "current_weather=true",
        ),
    ] {
        let Some(body) = fetch(&resource) else {
            continue;
        };
        let Ok(result) = serde_json::from_str::<Value>(&body) else {
            continue;
        };
        let now = &result["current"];
        let old = &result["current_weather"];
        let Some(temp) = now["temperature_2m"]
            .as_f64()
            .or_else(|| old["temperature"].as_f64())
        else {
            last = "Forecast unavailable";
            continue;
        };
        let code = now["weather_code"]
            .as_i64()
            .or_else(|| old["weathercode"].as_i64())
            .unwrap_or(-1);
        let desc = match code {
            0 | 1 => "Clear",
            2 | 3 => "Cloudy",
            45 | 48 => "Fog",
            51..=67 | 80..=82 => "Rain",
            71..=77 | 85 | 86 => "Snow",
            95..=99 => "Storm",
            _ => "Current",
        };
        return Ok((
            format!("{temp:.0}°C"),
            desc.into(),
            format!(
                "{}, {}",
                row["name"].as_str().unwrap_or(name),
                row["country_code"].as_str().unwrap_or("")
            ),
        ));
    }
    Err(last)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settings() {
        let mut x = Layout::default();
        for id in [211, 201, 232, 231, 241] {
            x.change(id)
        }
        let y = Layout::load(&x.encode());
        assert_eq!(y.order[0], 1);
        assert!(!y.show[1]);
        assert_eq!(y.clock("00:01", 4), "12:01:04 AM");
        assert_eq!(y.offset, 100);
        assert_eq!(Layout::load(&[0; 28]).order[1], 1)
    }
    #[test]
    fn clip_limits() {
        let mut c = Clips::default();
        c.push("a".into());
        assert!(c.items.is_empty());
        c.enabled = true;
        for i in 0..50 {
            c.push(i.to_string())
        }
        c.push("42".into());
        assert_eq!(c.items.len(), 30);
        assert_eq!(c.items[0], "42");
        c.remove(0);
        assert_eq!(c.items[0], "49");
        c.first = 25;
        for _ in 0..4 {
            c.remove(25);
        }
        assert_eq!(c.first, 20);
        c.enabled = false;
        c.push("not captured".into());
        assert_eq!(c.items.len(), 25);
    }
    #[test]
    fn seek_and_drift() {
        assert_eq!(reconcile(1000, 1010), 1002);
        assert_eq!(reconcile(4000, 800), 800);
        assert!(reconcile(1050, 900) > 1000);
    }
    #[test]
    fn city() {
        let f = |url: &str| {
            Some(if url.contains("geocoding"){assert!(url.contains("%C5%81%C3%B3d%C5%BA"));r#"{"results":[{"latitude":51.7,"longitude":19.4,"name":"Lodz","country_code":"PL"}]}"#}else if url.contains("current_weather=true"){r#"{"current_weather":{"temperature":3,"weathercode":1}}"#}else{"{}"}.into())
        };
        assert_eq!(forecast(" Łódź, PL ", f).unwrap().0, "3°C");
        assert!(forecast("Paris", |_| Some("{}".into())).is_err());
        if let Ok(dir) = std::env::var("GLIMMER_WEATHER_FIXTURE") {
            let value = forecast("Łódź, PL", |url| {
                std::fs::read_to_string(format!(
                    "{dir}/{}",
                    if url.contains("geocoding") {
                        "geo6"
                    } else {
                        "temp6"
                    }
                ))
                .ok()
            })
            .unwrap();
            assert!(value.0.ends_with("°C"));
            assert!(value.2.ends_with("PL"));
        }
    }
}
