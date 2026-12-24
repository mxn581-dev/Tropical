use super::{Mood, Screen};
use ratatui::{
    Frame,
    layout::{Constraint as C, Layout, Margin, Rect},
    style::{Color, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, Paragraph, Wrap},
};
use std::sync::LazyLock;
const MINT: Color = Color::Rgb(104, 231, 184);
const MANGO: Color = Color::Rgb(255, 182, 79);
const CORAL: Color = Color::Rgb(255, 123, 117);
const MUTED: Color = Color::Rgb(158, 170, 176);
const PAPER: Color = Color::Rgb(230, 238, 235);
const BG: Color = Color::Rgb(23, 28, 31);
const PANEL: Color = Color::Rgb(32, 39, 43);
fn color(c: Color) -> Color {
    static MONO: LazyLock<bool> = LazyLock::new(|| {
        std::env::var_os("NO_COLOR").is_some() || std::env::var("TERM").is_ok_and(|v| v == "dumb")
    });
    if *MONO { Color::Reset } else { c }
}
fn span(s: impl Into<String>, c: Color) -> Span<'static> {
    Span::styled(s.into(), Style::default().fg(color(c)))
}
fn coco(m: Mood, small: bool) -> Vec<Line<'static>> {
    let (mouth, tag) = match m {
        Mood::Sleeping => (" - ", " zZ"),
        Mood::Working => (" u ", " .."),
        Mood::Thinking => (" o ", " ?"),
        Mood::Switching => (" v ", " >>"),
        Mood::Success => (" U ", " *"),
        Mood::Error => (" ^ ", " !"),
        Mood::Idle => (" u ", ""),
    };
    let mut lines = vec![];
    let leaves = if small {
        vec![r"    _\|/_", r"   / /|\ \"]
    } else {
        vec![
            r"        __   __",
            r"    _.-'  \ /  '-._",
            r"  .'__  .-\Y/-.  __'.",
            r"   / .-' / | \ '-. \",
            r"  /_/   /_/ \_\   \_\",
        ]
    };
    for l in leaves {
        lines.push(Line::from(span(l, MINT)))
    }
    let pad = if small { "   " } else { "       " };
    lines.push(Line::from(vec![
        span(format!("{pad}("), MANGO),
        span("##-##", Color::Black).bg(color(MANGO)).bold(),
        span(format!("){tag}"), MANGO),
    ]));
    lines.push(Line::from(span(format!("{pad} \\{mouth}/"), MANGO)));
    if !small {
        for trunk in [r"         / /", r"        | |", r"         \ \"] {
            lines.push(Line::from(span(trunk, MANGO)))
        }
    }
    lines.push(Line::from(span(
        if small {
            " ~-.__|__.-~"
        } else {
            "    ~-.____|____.-~"
        },
        MINT,
    )));
    lines
}
fn markdown(line: &str, code: &mut bool) -> Line<'static> {
    if line.starts_with("```") {
        *code = !*code;
        return Line::from(span(line, MUTED));
    }
    if *code {
        return Line::from(
            line.split_inclusive(' ')
                .map(|word| {
                    span(
                        word,
                        match word.trim() {
                            "fn" | "pub" | "impl" | "struct" | "def" | "if" | "for" | "let"
                            | "mut" | "return" | "use" | "class" | "const" | "import" | "match" => {
                                MANGO
                            }
                            w if w.starts_with('"') || w.starts_with('\'') => MINT,
                            _ => PAPER,
                        },
                    )
                })
                .collect::<Vec<_>>(),
        );
    }
    if line.starts_with('#') {
        return Line::from(span(line.trim_start_matches('#').trim(), MINT).bold());
    }
    if line.starts_with('+') || line.starts_with('>') {
        return Line::from(span(line, MINT));
    }
    if line.starts_with('!') || line.starts_with('-') {
        return Line::from(span(line, CORAL));
    }
    if line.starts_with('@') {
        return Line::from(span(line, MANGO));
    }
    Line::from(
        line.split("**")
            .enumerate()
            .map(|(i, s)| {
                if i % 2 == 1 {
                    span(s, PAPER).bold()
                } else {
                    span(s, PAPER)
                }
            })
            .collect::<Vec<_>>(),
    )
}
fn panel(f: &mut Frame, r: Rect, lines: Vec<Line<'static>>) {
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), r)
}
fn scroll(f: &mut Frame, r: Rect, p: Paragraph, offset: usize) {
    let p = p.wrap(Wrap { trim: false });
    let top = p
        .line_count(r.width)
        .saturating_sub(r.height as usize + offset);
    f.render_widget(p.scroll((top.min(65535) as u16, 0)), r)
}
pub fn draw(f: &mut Frame, u: &Screen) {
    let area = f.area();
    f.render_widget(Block::new().bg(color(BG)).fg(color(PAPER)), area);
    if area.width < 28 || area.height < 10 {
        panel(f, area, vec![Line::from("Tropical · enlarge terminal")]);
        return;
    }
    let area = area.inner(Margin {
        horizontal: 2,
        vertical: 1,
    });
    let input_rows = (u.input.lines().count().max(1) as u16 + 2).min(6);
    let [head, body, bar, input, footer] = Layout::vertical([
        C::Length(2),
        C::Min(1),
        C::Length(1),
        C::Length(input_rows),
        C::Length(1),
    ])
    .areas(area);
    let accent = match u.mood {
        Mood::Error => CORAL,
        Mood::Idle | Mood::Success => MINT,
        _ => MANGO,
    };
    f.render_widget(
        Line::from(vec![
            span("T R O P I C A L", MINT).bold(),
            span("   /   ", MUTED),
            span(&u.route, MANGO),
            span(format!("   {}   ", u.active), PAPER),
            span(format!("{:?}", u.mood), accent),
        ]),
        head,
    );
    if u.lines.is_empty() {
        let small = body.width < 70 || body.height < 13;
        let [a, b] =
            Layout::horizontal([C::Length(if small { 15 } else { 27 }), C::Min(8)]).areas(body);
        panel(f, a, coco(u.mood, small));
        let mut lines = vec![
            Line::from(span("WORKSPACE", MINT).bold()),
            Line::from(span(&u.cwd, PAPER)),
            Line::default(),
            Line::from(span("PROVIDERS", MINT).bold()),
            Line::from(span(&u.providers, PAPER)),
            Line::from(span(format!("Codex · {}", u.balance), MUTED)),
            Line::default(),
            Line::from(span("RECENT SESSIONS", MINT).bold()),
        ];
        for recent in u.recent.iter().take(4) {
            lines.push(Line::from(span(recent, PAPER)))
        }
        if u.recent.is_empty() {
            lines.push(Line::from(span(
                "No sessions yet. Type /help to begin.",
                MUTED,
            )))
        }
        panel(f, b, lines);
    } else {
        let mut code = false;
        let lines = u
            .lines
            .iter()
            .filter(|(tool, _)| !*tool || u.tools)
            .map(|(_, text)| markdown(text, &mut code))
            .collect::<Vec<_>>();
        let body = if body.width > 96 && body.height > 8 {
            let [a, b] = Layout::horizontal([C::Length(15), C::Min(20)]).areas(body);
            panel(f, a, coco(u.mood, true));
            b
        } else {
            body
        };
        scroll(f, body, Paragraph::new(lines), u.offset);
    }
    f.render_widget(
        Line::from(vec![
            span(&u.usage, MUTED),
            span(
                if u.tools {
                    "   tools shown"
                } else {
                    "   tools folded"
                },
                MUTED,
            ),
        ]),
        bar,
    );
    f.render_widget(Block::new().bg(color(PANEL)), input);
    let hint = if u.input.is_empty() {
        "Ask a question or type /help"
    } else {
        &u.input
    };
    let inner = input.inner(Margin {
        horizontal: 1,
        vertical: 1,
    });
    scroll(
        f,
        inner,
        Paragraph::new(format!("> {hint} ▏"))
            .style(Style::default().fg(color(if u.input.is_empty() { MUTED } else { MINT }))),
        0,
    );
    f.render_widget(
        Line::from(span(
            "Enter send   Ctrl-J newline   PgUp/Dn scroll   Ctrl-T tools   Ctrl-C stop   /exit",
            MUTED,
        )),
        footer,
    );
}
#[test]
fn resize() {
    let mut screen = Screen::default();
    for (w, h) in [(20, 5), (44, 12), (90, 26), (120, 27)] {
        let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(w, h)).unwrap();
        term.draw(|f| draw(f, &screen)).unwrap();
        screen.say("## heading\n**strong**");
    }
}
