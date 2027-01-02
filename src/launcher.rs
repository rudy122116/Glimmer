use crate::{
    config::{self, Entry, Target},
    lookup::encode,
    skin::shell::System,
};
use std::path::PathBuf;

// A bounded expression parser. No shell, scripting engine or network access.
struct Parser<'a>(&'a [u8]);
impl Parser<'_> {
    fn eat(&mut self, c: u8) -> bool {
        self.0 = self.0.trim_ascii_start();
        if self.0.first() == Some(&c) {
            self.0 = &self.0[1..];
            true
        } else {
            false
        }
    }
    fn expr(&mut self, min: u8, depth: u8) -> Option<f64> {
        if depth > 40 {
            return None;
        }
        let mut x = if self.eat(b'(') {
            let x = self.expr(0, depth + 1)?;
            if !self.eat(b')') {
                return None;
            }
            x
        } else if self.eat(b'-') {
            -self.expr(3, depth + 1)?
        } else if self.eat(b'+') {
            self.expr(3, depth + 1)?
        } else if let Some(rest) = self.0.strip_prefix(b"pi") {
            self.0 = rest;
            std::f64::consts::PI
        } else if let Some(rest) = self.0.strip_prefix(b"sqrt") {
            self.0 = rest;
            if !self.eat(b'(') {
                return None;
            }
            let v = self.expr(0, depth + 1)?;
            if !self.eat(b')') {
                return None;
            }
            v.sqrt()
        } else {
            let n = self
                .0
                .iter()
                .take_while(|c| c.is_ascii_digit() || **c == b'.')
                .count();
            let num = std::str::from_utf8(&self.0[..n])
                .ok()?
                .parse::<f64>()
                .ok()?;
            self.0 = &self.0[n..];
            num
        };
        if self.eat(b'%') {
            x /= 100.;
        }
        while let Some(&op) = self.0.trim_ascii_start().first() {
            let prec = match op {
                b'+' | b'-' => 1,
                b'*' | b'/' => 2,
                b'^' => 4,
                _ => break,
            };
            if prec < min {
                break;
            }
            self.eat(op);
            let y = self.expr(prec + u8::from(op != b'^'), depth + 1)?;
            x = match op {
                b'+' => x + y,
                b'-' => x - y,
                b'*' => x * y,
                b'/' => x / y,
                _ => x.powf(y),
            };
            if !x.is_finite() {
                return None;
            }
        }
        x.is_finite().then_some(x)
    }
}
fn calc(q: &str) -> Option<String> {
    let q = q
        .trim()
        .trim_start_matches('=')
        .trim_end_matches('=')
        .replace('×', "*")
        .replace('÷', "/")
        .replace('−', "-")
        .replace(',', ".");
    let mut p = Parser(q.as_bytes());
    let x = p.expr(0, 0)?;
    if !p.0.trim_ascii().is_empty() {
        return None;
    }
    Some(if x == 0. {
        "0".into()
    } else if x.abs() < 1e-9 || x.abs() >= 1e14 {
        format!("{x:e}")
    } else {
        format!("{x:.10}")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .into()
    })
}
fn split(s: &str) -> (&str, &str) {
    s.split_once(char::is_whitespace)
        .map(|(a, b)| (a, b.trim()))
        .unwrap_or((s, ""))
}
fn translation(q: &str) -> Option<(String, String)> {
    let (pair, text) = split(q);
    let (from, to) = pair.split_once(':').unwrap_or(("en", pair));
    if text.is_empty()
        || text.len() > 500
        || ![from, to]
            .iter()
            .all(|l| (2..=3).contains(&l.len()) && l.bytes().all(|c| c.is_ascii_alphabetic()))
    {
        return None;
    }
    let text = encode(text);
    Some((
        format!("https://api.mymemory.translated.net/get?q={text}&langpair={from}%7C{to}"),
        format!("https://translate.google.com/?sl={from}&tl={to}&text={text}&op=translate"),
    ))
}
pub fn translated(body: &str) -> Option<String> {
    let data: serde_json::Value = serde_json::from_str(body).ok()?;
    if data["responseStatus"].as_u64() != Some(200) {
        return None;
    }
    let t = data["responseData"]["translatedText"].as_str()?.trim();
    (!t.is_empty()).then(|| t.to_owned())
}
fn web(q: &str, video: bool) -> Entry {
    let (title, base) = if video {
        ("YouTube", "https://www.youtube.com/results?search_query=")
    } else {
        ("Google", "https://www.google.com/search?q=")
    };
    Entry(
        format!("Search {title} for “{q}”"),
        Target::Link(format!("{base}{}", encode(q))),
    )
}
pub fn file_query(s: &System) -> Option<&str> {
    let q = s.query.trim();
    let (cmd, tail) = split(q);
    let term = if s.scope == 4 {
        q
    } else if s.scope == 0 && matches!(cmd, "file" | "files") {
        tail
    } else {
        return None;
    };
    (term.chars().count() >= 2).then_some(term)
}
pub fn refresh(s: &mut System) {
    s.entries.truncate(s.catalog);
    s.results.clear();
    let q = s.query.trim();
    let (cmd, tail) = split(q);
    let mut extra = Vec::new();
    let result = if s.scope == 0
        && (q.starts_with('=')
            || q.starts_with("sqrt(")
            || q == "pi"
            || q.contains(['+', '-', '/', '*', '%', '^', '×', '÷', '−']))
    {
        calc(q)
    } else {
        None
    };
    if s.scope == 4 || s.scope == 0 && !tail.is_empty() && matches!(cmd, "file" | "files") {
        if file_query(s).is_none() {
            extra.push(Entry(
                "Type at least two characters to find a file".into(),
                Target::Hint,
            ));
        } else if let Some(files) = &s.files {
            extra.extend(files.iter().map(|p| {
                Entry(
                    p.file_name().unwrap_or_default().to_string_lossy().into(),
                    Target::Document(p.clone()),
                )
            }));
        } else {
            extra.push(Entry("Looking for files…".into(), Target::Hint));
        }
    } else if s.scope == 0 && matches!(cmd, "tr" | "translate") {
        if let Some((url, fallback)) = translation(tail) {
            if let Some(result) = &s.translation {
                extra.push(match result {
                    Ok(text) => Entry(text.clone(), Target::Copy(text.clone())),
                    Err(msg) => Entry(msg.clone(), Target::Hint),
                });
            } else {
                extra.push(Entry(
                    "Translate with MyMemory".into(),
                    Target::Translate(url),
                ));
            }
            extra.push(Entry(
                "Open in Google Translate".into(),
                Target::Link(fallback),
            ));
        } else {
            extra.push(Entry(
                "Try  tr en:pl good morning  or  tr fr hello".into(),
                Target::Hint,
            ));
        }
    } else if s.scope == 0 && !tail.is_empty() && matches!(cmd, "yt" | "youtube" | "web" | "google")
    {
        extra.push(web(tail, matches!(cmd, "yt" | "youtube")));
    } else if let Some(value) = result {
        extra.push(Entry(format!("= {value}"), Target::Copy(value)));
    } else if s.scope == 0 && q.starts_with('=') {
        extra.push(Entry(
            "Check the expression or division by zero".into(),
            Target::Hint,
        ));
    } else {
        s.results = config::matches(&s.entries, q, s.scope);
        if s.scope == 0 && !q.is_empty() {
            extra.push(web(q, false));
            extra.push(web(q, true));
        }
    }
    let offset = s.entries.len();
    s.entries.extend(extra);
    let at = s.results.len().min(5);
    s.results.splice(at..at, offset..s.entries.len());
    s.selected = s.selected.min(s.results.len().saturating_sub(1));
}

pub fn files(roots: Vec<PathBuf>, query: &str, cancel: impl Fn() -> bool) -> Vec<PathBuf> {
    let terms = query.to_lowercase();
    let mut queue = std::collections::VecDeque::from(roots);
    let mut out = vec![];
    let mut total = 0;
    while let Some(dir) = queue.pop_front() {
        if cancel() {
            return vec![];
        }
        let Ok(items) = std::fs::read_dir(dir) else {
            continue;
        };
        for item in items.flatten() {
            total += 1;
            if total > 40000 || cancel() {
                return out;
            }
            let Ok(ty) = item.file_type() else { continue };
            let name = item.file_name().to_string_lossy().to_lowercase();
            if ty.is_symlink()
                || name.starts_with('.')
                || matches!(name.as_str(), "node_modules" | "target")
            {
                continue;
            }
            #[cfg(windows)]
            {
                use std::os::windows::fs::MetadataExt;
                if item
                    .metadata()
                    .is_ok_and(|m| m.file_attributes() & 0x406 != 0)
                {
                    continue;
                }
            }
            if ty.is_dir() {
                queue.push_back(item.path());
            } else if ty.is_file() && terms.split_whitespace().all(|t| name.contains(t)) {
                out.push(item.path());
                if out.len() >= 100 {
                    return out;
                }
            }
        }
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn expressions() {
        for (input, expected) in [
            ("= 2+3*4", "14"),
            ("20% * 350", "70"),
            ("sqrt(144)", "12"),
            ("2^3^2", "512"),
            ("-2^2", "-4"),
            ("2,5 × (3+1)", "10"),
        ] {
            assert_eq!(calc(input).as_deref(), Some(expected));
        }
        for bad in ["1/0", "sqrt(-1)", "2 +", "1;2", "2foo", "(3"] {
            assert!(calc(bad).is_none());
        }
    }
    #[test]
    fn search_and_translation() {
        let mut s = System::default();
        for q in [
            "yt rock & roll",
            "web ą + b",
            "tr en:pl good morning",
            "=2+2",
            "file doc",
        ] {
            s.query = q.into();
            refresh(&mut s);
            let t = &s.entries[s.results[0]].1;
            match q {
                "yt rock & roll" => {
                    assert!(matches!(t,Target::Link(u) if u.ends_with("rock%20%26%20roll")))
                }
                "web ą + b" => {
                    assert!(matches!(t,Target::Link(u) if u.ends_with("%C4%85%20%2B%20b")))
                }
                "tr en:pl good morning" => {
                    assert!(matches!(t,Target::Translate(u) if u.ends_with("en%7Cpl")))
                }
                "=2+2" => assert!(matches!(t,Target::Copy(v) if v=="4")),
                _ => assert!(matches!(t, Target::Hint)),
            }
        }
        assert_eq!(
            translated(r#"{"responseStatus":200,"responseData":{"translatedText":"Dzień dobry"}}"#)
                .unwrap(),
            "Dzień dobry"
        );
        assert!(translated("{}").is_none());
    }
    #[test]
    fn scopes_keep_commands_separate() {
        let mut s = System::default();
        s.entries
            .push(Entry("File Explorer".into(), Target::Action(450)));
        s.catalog = 1;
        s.query = "file".into();
        refresh(&mut s);
        assert!(matches!(s.entries[s.results[0]].1, Target::Action(450)));
        s.scope = 4;
        s.query = "yt video".into();
        s.files = Some(vec!["yt video.mp4".into()]);
        refresh(&mut s);
        assert_eq!(s.results.len(), 1);
        assert!(matches!(s.entries[s.results[0]].1, Target::Document(_)));
        s.scope = 1;
        refresh(&mut s);
        assert!(s.results.is_empty());
        assert_eq!(s.entries.len(), 1);
    }
    #[test]
    fn translator_validates_inputs() {
        assert!(translation("en:pl").is_none());
        assert!(translation("en:pl&a x").is_none());
        assert!(translation(&format!("en:pl {}", "ą".repeat(251))).is_none());
        let (url, web) = translation("pl dzień & noc").unwrap();
        assert!(url.contains("dzie%C5%84%20%26%20noc&langpair=en%7Cpl"));
        assert!(web.starts_with("https://translate.google.com/"));
        assert!(
            translated(r#"{"responseStatus":429,"responseData":{"translatedText":"quota"}}"#)
                .is_none()
        );
    }
    #[test]
    fn local_names() {
        let paths = files(vec!["src".into()], "LAUNCH rs", || false);
        assert!(paths.iter().any(|p| p.ends_with("launcher.rs")));
        assert!(files(vec!["src".into()], "rs", || true).is_empty());
    }
}
