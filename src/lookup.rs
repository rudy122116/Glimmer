use serde_json::Value;
pub type Lines = Vec<(i64, String)>;
pub fn encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            out.push(b as char)
        } else {
            out.push_str(&format!("%{b:02X}"))
        }
    }
    out
}
fn normal(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}
fn pick(body: &str, title: &str, artist: &str, len: i64) -> Option<Lines> {
    let data: Value = serde_json::from_str(body).ok()?;
    let t = normal(title);
    let a = normal(artist);
    data.as_array()?
        .iter()
        .filter_map(|row| {
            if normal(row["trackName"].as_str()?) != t || normal(row["artistName"].as_str()?) != a {
                return None;
            }
            let delta = if len > 0 {
                ((row["duration"].as_f64()? * 1000.) as i64).abs_diff(len)
            } else {
                0
            };
            if delta > 4500 {
                return None;
            }
            let text = row["syncedLyrics"].as_str()?;
            if text.len() > 256000 {
                return None;
            }
            let lines = crate::lyrics(text);
            (!lines.is_empty()).then_some((delta, lines))
        })
        .min_by_key(|v| v.0)
        .map(|v| v.1)
}
#[cfg(windows)]
pub mod network {
    use super::*;
    use std::sync::mpsc::*;
    use windows::{core::HSTRING, Foundation::Uri, Web::Http::HttpClient, Win32::System::WinRT::*};
    pub struct Query(pub u64, pub String, pub String, pub i64);
    pub type Reply = (u64, Result<Lines, &'static str>);
    fn get(t: &str, a: &str) -> windows::core::Result<String> {
        fetch(&format!(
            "https://lrclib.net/api/search?track_name={}&artist_name={}",
            encode(t),
            encode(a)
        ))
    }
    pub fn fetch(url: &str) -> windows::core::Result<String> {
        let client = HttpClient::new()?;
        client.DefaultRequestHeaders()?.TryAppendWithoutValidation(
            &HSTRING::from("User-Agent"),
            &HSTRING::from("Glimmer/0.7 (Windows desktop lyrics)"),
        )?;
        let uri = Uri::CreateUri(&HSTRING::from(url))?;
        let op = client.GetStringAsync(&uri)?;
        for _ in 0..120 {
            if op.Status()? != windows::Foundation::AsyncStatus::Started {
                return Ok(op.GetResults()?.to_string());
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        op.Cancel()?;
        Err(windows::core::Error::from_hresult(windows::core::HRESULT(
            -1,
        )))
    }
    pub fn start() -> (Sender<Query>, Receiver<Reply>) {
        let (tx, rx) = channel::<Query>();
        let (post, events) = channel();
        std::thread::spawn(move || {
            unsafe {
                let _ = RoInitialize(RO_INIT_MULTITHREADED);
            }
            while let Ok(job) = rx.recv() {
                let Query(token, t, a, len) = rx.try_iter().last().unwrap_or(job);
                let res = get(&t, &a)
                    .map_err(|_| "Lookup unavailable")
                    .and_then(|b| pick(&b, &t, &a, len).ok_or("No timed match"));
                if post.send((token, res)).is_err() {
                    break;
                }
            }
        });
        (tx, events)
    }
}
#[test]
fn matching() {
    assert_eq!(encode("a & b/ą"), "a%20%26%20b%2F%C4%85");
    let fixture = r#"[{"trackName":"X","artistName":"Z","duration":120,"syncedLyrics":"[00:00]wrong"},{"trackName":"X","artistName":"A","duration":140,"syncedLyrics":"[00:00]long"},{"trackName":"X","artistName":"A","duration":121,"syncedLyrics":"[00:02.30]ok"}]"#;
    assert_eq!(
        pick(fixture, "x", "a", 120000).unwrap(),
        vec![(2300, "ok".into())]
    );
    assert!(pick(fixture, "x", "a", 200000).is_none());
}
