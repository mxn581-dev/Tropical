//! Transparent accessories on Lagoon's original terminal-cell grid.
//! Each pair of pixel rows occupies a single terminal row.
use super::{SELECTED, art};
use crate::theme::*;
use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Stylize},
    text::Line,
    widgets::Paragraph,
};
use tropical_core::Edition;

const SANTA: &[&str] = &[
    "      rrrrr",
    "    rhrrrrrrrr",
    "   rhrrrrrsrrrr",
    "  rhrrrrrss  rr",
    " rrrrrrrrss  WW",
    " WWWWWWWWWW WWWW",
    "WWWWWWWWWWWW WW",
    " bbWWbbWWbb",
];
const PARTY: &[&str] = &[
    "     GG",
    "     GG",
    "    GKKG",
    "   GKKKKG",
    "   GKKGGG",
    "  GGGGKKKG",
    "  GKKKKKKG",
    " GKKKKKKKKG",
    "GGGGGGGGGGGG",
    " gGgGggGgGg",
];
const SMALL_SANTA: &[&str] = &["   rrr", "  hrrsr", " rrrrs W", "WWWWWW W"];
const SMALL_PARTY: &[&str] = &["  G", " GKG", " GKG", "GGGGG"];
const PRESENT: &[&str] = &[" G G ", "rrGrr", "hhGhh", "rrGss"];

fn ink(pixel: u8) -> Option<Color> {
    Some(match pixel {
        b'r' => SCARLET,
        b'h' => CORAL,
        b's' => CRANBERRY,
        b'W' => SNOW,
        b'b' => FROST,
        b'G' => GOLD,
        b'g' => AMBER,
        b'K' => VELVET,
        _ => return None,
    })
}

fn sprite(f: &mut Frame, x: u16, y: u16, rows: &[&str]) {
    for (dy, pair) in rows.as_chunks::<2>().0.iter().enumerate() {
        for dx in 0..pair[0].len().max(pair[1].len()) {
            let pixel = |row: &str| row.as_bytes().get(dx).copied().and_then(ink);
            let block = match (pixel(pair[0]), pixel(pair[1])) {
                (Some(a), Some(b)) if a == b => span("█", a),
                (Some(a), Some(b)) => span("▀", a).bg(color(b)),
                (Some(a), None) => span("▀", a),
                (None, Some(b)) => span("▄", b),
                _ => continue,
            };
            f.render_widget(block, Rect::new(x + dx as u16, y + dy as u16, 1, 1));
        }
    }
}

pub(crate) fn height(edition: Edition, compact: bool) -> u16 {
    match (edition, compact) {
        (Edition::Lagoon, true) => 5,
        (_, true) => 7,
        (Edition::Lagoon, false) => 11,
        (Edition::Christmas, false) => 14,
        (Edition::NewYear { .. }, false) => 15,
    }
}

// The caller reserves a 24 × 15 or 10 × 7 box, bottom aligned on the shoreline.
pub(crate) fn draw(f: &mut Frame, r: Rect, edition: Edition, compact: bool, effects: Option<u16>) {
    let x = r.x;
    let y = r.bottom() - height(edition, compact);
    let base = r.bottom() - if compact { 5 } else { 11 };
    f.render_widget(
        Paragraph::new(art(SELECTED, compact)),
        Rect::new(x, base, r.width, r.bottom() - base),
    );
    let dot = |f: &mut Frame, dx, dy, glyph, tint| {
        f.render_widget(span(glyph, tint), Rect::new(x + dx, y + dy, 1, 1));
    };
    match edition {
        Edition::Lagoon => return,
        Edition::Christmas if compact => {
            sprite(f, x + 1, y, SMALL_SANTA);
            sprite(f, x + 6, y + 5, &[" G ", "rGr"]);
        }
        Edition::Christmas => {
            sprite(f, x + 5, y, SANTA);
            sprite(f, x + 13, base + 7, PRESENT);
            for (dx, dy, tint) in [(13, 6, MINT), (9, 6, CORAL), (8, 7, BLUE), (12, 8, CORAL)] {
                dot(f, dx, dy + 3, "•", tint);
            }
            for (dx, dy, tint) in [(11, 6, GOLD), (10, 7, MINT), (11, 7, CORAL)] {
                f.render_widget(
                    span("•", tint).bg(color(BARK)),
                    Rect::new(x + dx, base + dy, 1, 1),
                );
            }
        }
        Edition::NewYear { .. } if compact => {
            sprite(f, x + 2, y, SMALL_PARTY);
            dot(f, 8, 0, "✦", GOLD);
        }
        Edition::NewYear { year, .. } => {
            sprite(f, x + 6, y, PARTY);
            f.render_widget(
                Line::from(span(year.to_string(), GOLD).bg(color(VELVET)).bold()),
                Rect::new(x + 10, y + 3, 4, 1),
            );
            for (dx, dy) in [(5, 2), (17, 1), (20, 3), (16, 11)] {
                dot(f, dx, dy, "✦", GOLD);
            }
        }
    }
    if let Some(tick) = effects.filter(|_| !compact) {
        // Sparse tracks in the negative space on either side of the canopy.
        for (i, (dx, start)) in [(1, 0), (3, 2), (21, 1), (23, 5), (2, 9)]
            .into_iter()
            .enumerate()
        {
            let dy = (start + tick) % 12;
            if !(3..9).contains(&dy) || dx == 23 {
                let (mark, tint) = if edition == Edition::Christmas {
                    ("·", SNOW)
                } else {
                    ("▪", [GOLD, MINT, CORAL][i % 3])
                };
                dot(f, dx, dy, mark, tint);
            }
        }
    }
}
