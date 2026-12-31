use super::*;
pub(super) fn custom(d: &mut Canvas, c: &Style, s: &System) {
    let l = &s.layout;
    d.icon(152, 36, 33, 23, c.accent);
    d.text(59, 33, 184, 22, c.fg, true, false, "Top bar");
    for (i, t) in ["Minimal", "Balanced", "Full"].iter().enumerate() {
        key(
            d,
            c,
            237 + i as i32,
            265 + 98 * i as i32,
            15,
            91,
            36,
            -1,
            t,
            false,
        );
    }
    key(d, c, SETTINGS, 575, 15, 116, 36, 6, "Settings", false);
    key(d, c, 7, 702, 15, 42, 36, 15, "", false);
    d.text(25, 84, 290, 16, c.fg, true, false, "Widgets");
    d.text(
        145,
        84,
        568,
        13,
        c.dim,
        false,
        false,
        "Earlier slots stay visible first when space is tight. Slot 1 sits on the right.",
    );
    for (i, &item) in l.order.iter().enumerate() {
        let x = 22 + (i as i32 / 5) * 368;
        let y = 107 + (i as i32 % 5) * 44;
        let id = item as usize;
        let on = l.show[id];
        let target = 200 + item as i32;
        d.boxy(
            x,
            y,
            350,
            38,
            13,
            if d.hover == target { c.soft } else { c.card },
        );
        d.text(
            x + 6,
            y + 19,
            39,
            13,
            if on { c.accent } else { c.dim },
            true,
            true,
            &format!("{:02}", i + 1),
        );
        d.hit(target, x, y, 259, 38);
        d.icon(
            [2, 4, 3, 130, 135, 16, 137, 131, 167, 154][id],
            x + 62,
            y + 19,
            18,
            if on { c.accent } else { c.dim },
        );
        d.text(
            x + 84,
            y + 19,
            114,
            14,
            if on { c.fg } else { c.dim },
            true,
            false,
            crate::features::ITEMS[id],
        );
        d.boxy(
            x + 203,
            y + 9,
            37,
            20,
            10,
            if on { c.accent } else { c.soft },
        );
        d.boxy(
            x + if on { 222 } else { 206 },
            y + 12,
            14,
            14,
            7,
            if on { c.bg } else { c.dim },
        );
        for (j, a) in [210, 220].iter().enumerate() {
            let at = x + 279 + j as i32 * 42;
            let muted = (j == 0 && i == 0) || (j == 1 && i == 9);
            if !muted {
                d.hit(a + i as i32, at - 19, y, 38, 38);
            }
            if d.hover == a + i as i32 {
                d.boxy(at - 16, y + 3, 32, 32, 14, c.soft);
            }
            d.icon(
                168 + j as i32,
                at,
                y + 19,
                17,
                if muted { c.soft } else { c.fg },
            );
        }
    }
    for (i, (label, on)) in [
        ("Date", l.date),
        ("Seconds", l.seconds),
        ("12-hour", l.twelve),
        ("Media", l.media),
        ("Playback", l.buttons),
        ("Pills", l.chips),
        ("Compact", l.dense),
    ]
    .into_iter()
    .enumerate()
    {
        key(
            d,
            c,
            230 + i as i32,
            22 + 104 * i as i32,
            343,
            96,
            39,
            -1,
            label,
            on,
        );
    }
    d.boxy(22, 400, 720, 75, 18, c.card);
    d.text(40, 422, 310, 16, c.fg, true, false, "Lyric timing");
    d.text(
        40,
        450,
        349,
        13,
        c.dim,
        false,
        false,
        "Use + to bring the highlight forward.",
    );
    key(d, c, 240, 394, 416, 46, 42, 36, "", false);
    d.text(
        442,
        437,
        119,
        16,
        c.accent,
        true,
        true,
        &format!("{:+} ms", l.offset),
    );
    key(d, c, 241, 563, 416, 46, 42, 37, "", false);
    key(d, c, 242, 625, 416, 100, 42, -1, "Reset", false);
}
pub(super) fn clipboard(d: &mut Canvas, c: &Style, s: &System) {
    let clips = &s.clips;
    d.icon(167, 35, 34, 23, c.accent);
    d.text(56, 34, 205, 21, c.fg, true, false, "Clipboard");
    key(
        d,
        c,
        170,
        281,
        15,
        126,
        37,
        -1,
        if clips.enabled {
            "Pause"
        } else {
            "Start history"
        },
        !clips.enabled,
    );
    key(d, c, 7, 424, 15, 40, 37, 15, "", false);
    d.text(
        22,
        81,
        440,
        14,
        c.accent,
        true,
        false,
        if !clips.message.is_empty() {
            &clips.message
        } else if clips.enabled {
            "Recording text   •   Click an entry to copy"
        } else {
            "History is off   •   Only new copies are tracked"
        },
    );
    d.text(
        22,
        107,
        444,
        13,
        c.dim,
        false,
        false,
        "Last 30 texts in memory until exit. May include private text.",
    );
    if clips.items.is_empty() {
        d.boxy(20, 137, 444, 252, 22, c.card);
        d.icon(167, 242, 221, 45, c.accent);
        d.text(26, 277, 432, 18, c.fg, true, true, "No copied text yet");
        d.text(
            26,
            309,
            432,
            14,
            c.dim,
            false,
            true,
            if clips.enabled {
                "Try copying a line of text."
            } else {
                "Start history to collect copied text."
            },
        );
    }
    for (i, item) in clips.items.iter().skip(clips.first).take(5).enumerate() {
        let y = 132 + i as i32 * 54;
        let id = 180 + i as i32;
        d.boxy(
            20,
            y,
            444,
            48,
            15,
            if d.hover == id { c.soft } else { c.card },
        );
        d.hit(id, 20, y, 392, 48);
        d.text(
            29,
            y + 24,
            32,
            13,
            c.accent,
            true,
            true,
            &format!("{:02}", clips.first + i + 1),
        );
        d.text(
            70,
            y + 24,
            332,
            14,
            c.fg,
            false,
            false,
            &item
                .chars()
                .take(115)
                .map(|a| if a.is_control() { ' ' } else { a })
                .collect::<String>(),
        );
        key(d, c, id + 5, 414, y + 5, 42, 38, 15, "", false);
    }
    key(d, c, 171, 20, 420, 104, 39, -1, "Clear all", false);
    d.text(
        127,
        439,
        229,
        14,
        c.dim,
        true,
        true,
        &format!(
            "{} – {}   /   {}",
            (clips.first + 1).min(clips.items.len()),
            (clips.first + 5).min(clips.items.len()),
            clips.items.len()
        ),
    );
    if clips.first > 0 {
        key(d, c, 172, 361, 420, 46, 39, 22, "", false);
    }
    if clips.first + 5 < clips.items.len() {
        key(d, c, 173, 418, 420, 46, 39, 23, "", false);
    }
}
pub(super) fn power(d: &mut Canvas, c: &Style, v: &View, s: &System, w: i32, h: i32) {
    let cx = w / 2;
    let cy = h / 2;
    d.icon(0, cx, cy - 212, 32, c.accent);
    d.text(
        cx - 340,
        cy - 144,
        680,
        68,
        c.fg,
        true,
        true,
        &s.layout.clock(v.now, s.second),
    );
    d.text(
        cx - 300,
        cy - 80,
        600,
        18,
        c.dim,
        false,
        true,
        &format!("{}    •    {}", date(v), s.name),
    );
    let labels = ["Lock", "Sleep", "Sign out", "Restart", "Shut down"];
    if let Some(i) = s.pending {
        let label = labels[i as usize];
        d.boxy(cx - 249, cy - 24, 498, 226, 30, c.card);
        d.text(
            cx - 225,
            cy + 36,
            450,
            25,
            c.fg,
            true,
            true,
            &format!("{label}?"),
        );
        d.text(
            cx - 230,
            cy + 82,
            460,
            15,
            c.dim,
            false,
            true,
            if i >= 2 {
                "Save your work before continuing."
            } else {
                "Confirm to continue."
            },
        );
        key(d, c, 166, cx - 204, cy + 141, 192, 48, -1, "Cancel", false);
        key(d, c, 165, cx + 12, cy + 141, 192, 48, 160 + i, label, true);
    } else {
        for (i, label) in labels.iter().enumerate() {
            let x = cx - 380 + 155 * i as i32;
            let id = 160 + i as i32;
            let on = d.hover == id;
            d.boxy(x, cy - 17, 140, 146, 29, if on { c.accent } else { c.card });
            d.hit(id, x, cy - 17, 140, 146);
            d.icon(id, x + 70, cy + 36, 39, if on { c.bg } else { c.accent });
            d.text(
                x + 4,
                cy + 91,
                132,
                17,
                if on { c.bg } else { c.fg },
                true,
                true,
                label,
            );
        }
    }
    d.text(cx - 300, cy + 185, 600, 14, c.dim, true, true, &s.problem);
    key(
        d,
        c,
        7,
        cx - 83,
        cy + 210,
        166,
        43,
        15,
        "Close   ·   Esc",
        false,
    );
}
