use super::*;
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
