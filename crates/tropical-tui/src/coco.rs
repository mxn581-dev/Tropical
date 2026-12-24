//! Fixed cell art. Each row is at most 25 columns.
use crate::theme::*;
use ratatui::{style::Stylize, text::Line};

pub const SELECTED: usize = 1;
pub const NAMES: [&str; 5] = ["Breeze", "Lagoon", "Sprout", "Cabana", "Sunset"];

const CROWNS: [[&str; 4]; 5] = [
    [
        "     ▄████▄   ▄▄",
        "   ▄▀▀  ▀██▄▄█████▄",
        " ▄██████▄▄███▀   ▀▀█",
        "▀▀  ▄██▀▀██████▄▄   ▀",
    ],
    [
        "      ▄▄▄      ▄▄▄",
        "    ▄█████▄  ▄█████▄",
        "  ▄▄▄▄ ▀██████▀ ▄▄▄▄",
        "▄████████████████████▄",
    ],
    [
        "          ▄█▄",
        "    ▄▄▄  ▐███▌  ▄▄▄",
        "  ▄██████▄███▄██████▄",
        " ▀▀  ▄███████████▄  ▀▀",
    ],
    [
        "   ▄▄▄▄▄        ▄▄",
        "  ▀▀▀████▄   ▄██████▄",
        " ▄████▄▀███▄███▀ ▀▀▀▀",
        "▀▀  ▀██████████████▄",
    ],
    [
        "         ▄▄  ▄███▄",
        "    ▄██████▄██▀  ▀█",
        "  ▄▀▀  ▄█████████▄",
        "    ▄█████▀▀▀██████▄",
    ],
];
const FRONDS: [(&str, &str); 5] = [
    ("   ▄██▀", "▀██▄"),
    ("▀  ▄██▀", "▀██▄  ▀"),
    (" ▄██▀  ", "  ▀██▄"),
    ("  ▄██▀ ", " ▀█▄ ▀█"),
    ("   ██▀ ", " ▀███"),
];
const GLASSES: [&str; 5] = [
    "▜██▛━▜██▛",
    "▜███▀███▛",
    "▀██▛━▜██▀",
    "▜██▛▀▜██▛",
    "◥███━███◤",
];
const TRUNKS: [[&str; 3]; 5] = [
    ["         ▐██▌", "         ██▌", "        ▐██▌"],
    ["          ███", "         ▐██▌", "        ▄██▀"],
    ["          ███", "          ▀██▄", "           ▐██▌"],
    ["        ▄███", "       ▐██▌", "        ▀██▄"],
    ["          ███▄", "            ██▌", "          ▄██▀"],
];
pub fn art(i: usize, compact: bool) -> Vec<Line<'static>> {
    if compact {
        let top = ["  ▄█▄▄█▄", " ▄██▄██▄", " ▄▄███▄▄", "▄█▄▄▄██▄", " ▄▄█▄██▄"][i];
        return vec![
            Line::from(span(top, GREEN)),
            Line::from(vec![
                span("▄█", GREEN),
                span("▜█▀█▛", INK).bg(color(SAND)),
                span("█▄", GREEN),
            ]),
            Line::from(span("   ╰◡╯", MANGO)),
            Line::from(span("   ▄█▀", BARK)),
            Line::from(span(" ▄▄▀▀▄▄", SAND)),
        ];
    }
    let mut lines = CROWNS[i]
        .iter()
        .map(|l| Line::from(span(*l, GREEN)))
        .collect::<Vec<_>>();
    let (left, right) = FRONDS[i];
    lines.push(Line::from(vec![
        span(left, GREEN),
        span(GLASSES[i], INK).bg(color(SAND)),
        span(right, GREEN),
    ]));
    lines.push(Line::from(vec![
        span("       ▝", MANGO),
        span("  ╰─╯  ", INK).bg(color(SAND)),
        span("▘", MANGO),
    ]));
    lines.extend(TRUNKS[i].iter().map(|l| Line::from(span(*l, BARK))));
    lines.push(Line::from(span("     ▄▄████████▄▄", SAND)));
    lines.push(Line::from(vec![
        span("  ∼ ", BLUE),
        span("▀▀▀▀▀▀▀▀▀▀▀▀▀▀", MANGO),
        span(" ∼", BLUE),
    ]));
    lines
}

pub(crate) mod seasonal;
