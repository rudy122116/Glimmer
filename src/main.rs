#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg(windows)]
mod actions;
#[cfg(windows)]
mod bridge;
mod config;
#[cfg(windows)]
mod desktop;
mod features;
mod launcher;
mod lookup;
#[cfg(windows)]
mod meter;
mod personal;
#[cfg(windows)]
mod sensors;
#[cfg(windows)]
mod setup;
mod skin;
#[cfg(windows)]
mod ui;
#[cfg(windows)]
mod wm;
fn main() {
    #[cfg(windows)]
    unsafe {
        if !setup::dispatch() {
            ui::run()
        }
    }
    #[cfg(not(windows))]
    eprintln!("Glimmer requires Windows.")
}

fn lyrics(input: &str) -> Vec<(i64, String)> {
    let mut out = vec![];
    let mut offset = 0;
    for line in input.trim_start_matches('\u{feff}').lines() {
        let mut rest = line.trim();
        let mut stamps = vec![];
        while let Some((tag, next)) = rest.strip_prefix('[').and_then(|s| s.split_once(']')) {
            if let Some((m, s)) = tag.split_once(':') {
                if m == "offset" {
                    offset = s.parse::<i32>().unwrap_or(0) as i64;
                } else if let (Ok(m), Ok(s)) = (m.parse::<u32>(), s.parse::<f64>()) {
                    if (0.0..60.0).contains(&s) {
                        stamps.push(m as i64 * 60000 + (s * 1000.).round() as i64);
                    }
                } else {
                    break;
                }
            } else {
                break;
            }
            rest = next;
        }
        for t in stamps {
            out.push((t, rest.trim().to_owned()))
        }
    }
    for (t, _) in &mut out {
        *t -= offset;
    }
    out.sort_by_key(|l| l.0);
    out
}
fn month(y: i32, m: i32) -> (i32, i32) {
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    let days = [
        31,
        if leap { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    let a = y - 1;
    let i = (m - 1) as usize;
    (
        (365 * a + a / 4 - a / 100 + a / 400 + days[..i].iter().sum::<i32>()) % 7,
        days[i],
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn calendar() {
        assert_eq!(month(2024, 1), (0, 31));
        assert_eq!(month(2000, 2), (1, 29));
        assert_eq!(month(2100, 2).1, 28);
        assert_eq!(month(2026, 12), (1, 31))
    }
    #[test]
    fn lrc() {
        assert_eq!(
            lyrics("[ar:X]\n[01:00][00:01.25] Hi\n[offset:+100]"),
            vec![(1150, "Hi".into()), (59900, "Hi".into())]
        );
        assert!(lyrics("[00:99]bad").is_empty())
    }
}
