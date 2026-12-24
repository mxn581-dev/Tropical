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
        span("▰▰━▰▰", Color::Black).bg(color(MANGO)).bold(),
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
    if line.trim_start().starts_with("```") || line.trim_start().starts_with("~~~") {
        *code = !*code;
        return Line::from(span(line, MUTED));
    }
    if *code {
        if line.trim_start().starts_with('#') || line.trim_start().starts_with("//") {
            return Line::from(span(line, MUTED).italic());
        }
        return Line::from(
            line.split_inclusive([' ', '(', ')', ':', ',', '='])
                .map(|word| {
                    span(
                        word,
                        match word.trim().trim_end_matches(['(', ')', ',', ':', '=']) {
                            "fn" | "pub" | "impl" | "struct" | "def" | "if" | "for" | "let"
                            | "mut" | "return" | "use" | "class" | "const" | "import" | "match"
                            | "async" | "await" | "else" | "from" | "function" | "export"
                            | "while" | "true" | "false" | "None" => MANGO,
                            w if w.parse::<f64>().is_ok() => CORAL,
                            w if w.starts_with('"') || w.starts_with('\'') => MINT,
                            _ => PAPER,
                        },
                    )
                })
                .collect::<Vec<_>>(),
        );
    }
    if line.starts_with("- ") {
        // Preserve the first column of unified diffs even on indented removals.
        return Line::from(span(line, CORAL));
    }
    if line.starts_with('#') {
        return Line::from(span(line.trim_start_matches('#').trim(), MINT).bold());
    }
    if line.starts_with('+') || line.starts_with('>') {
        return Line::from(span(line, MINT));
    }
    if line.starts_with('!') || (line.starts_with('-') && !line.starts_with("- ")) {
        return Line::from(span(line, CORAL));
    }
    if line.starts_with('@') {
        return Line::from(span(line, MANGO));
    }
    let mut spans = vec![];
    let mut rest = line;
    while !rest.is_empty() {
        let code = rest.find('`').unwrap_or(usize::MAX);
        let strong = rest.find("**").unwrap_or(usize::MAX);
        let start = code.min(strong);
        if start == usize::MAX {
            spans.push(span(rest, PAPER));
            break;
        }
        let delim = if code < strong { "`" } else { "**" };
        let tail = &rest[start + delim.len()..];
        let Some((inner, next)) = tail.split_once(delim) else {
            spans.push(span(rest, PAPER));
            break;
        };
        spans.push(span(&rest[..start], PAPER));
        spans.push(if code < strong {
            span(inner, MANGO).bg(color(PANEL))
        } else {
            span(inner, PAPER).bold()
        });
        rest = next;
    }
    Line::from(spans)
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
    let before = format!("> {}▏", &u.input[..u.cursor]);
    let editor = format!("{before}{}", &u.input[u.cursor..]);
    let width = area.width.saturating_sub(2);
    let rows = |text: &str| {
        Paragraph::new(text)
            .wrap(Wrap { trim: false })
            .line_count(width)
    };
    let input_rows = (rows(&editor) as u16 + 2)
        .min(7)
        .min(area.height.saturating_sub(5));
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
    if let Some(picker) = &u.picker {
        let items = picker.matches();
        let [title, options] = Layout::vertical([C::Length(2), C::Min(1)]).areas(body);
        let n = options.height as usize;
        let start = (picker.index + 1).saturating_sub(n);
        f.render_widget(
            Line::from(vec![
                span(picker.title, MINT).bold(),
                span(
                    format!("    / {}▏   {} matches", picker.query, items.len()),
                    MUTED,
                ),
            ]),
            title,
        );
        for (row, (name, _)) in items.into_iter().skip(start).take(n).enumerate() {
            let selected = start + row == picker.index;
            let content = if selected {
                Line::from(span(format!(" ›  {name}"), MANGO).bold()).bg(color(PANEL))
            } else {
                Line::from(span(format!("    {name}"), PAPER))
            };
            f.render_widget(
                content,
                Rect::new(options.x, options.y + row as u16, options.width, 1),
            );
        }
    } else if u.lines.is_empty() && u.preview.is_empty() {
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
            let compact = recent
                .split_once("  ")
                .filter(|(id, _)| id.len() == 36)
                .map(|(id, summary)| format!("{}  {summary}", &id[..8]))
                .unwrap_or_else(|| recent.clone());
            lines.push(Line::from(span(compact, PAPER)))
        }
        if u.recent.is_empty() {
            lines.push(Line::from(span(
                "No sessions yet. Type /help to begin.",
                MUTED,
            )))
        }
        panel(f, b, lines);
    } else {
        // Work backwards from the visible tail. Reparse only enough history to
        // cover the viewport and scroll offset. Account for earlier open fences.
        let mut visible = u.lines.iter().rev().filter(|(tool, _)| !*tool || u.tools);
        let tail = visible
            .by_ref()
            .take(u.offset.saturating_add(body.height as usize + 2))
            .collect::<Vec<_>>();
        let mut code = visible
            .filter(|(_, s)| s.trim_start().starts_with("```") || s.trim_start().starts_with("~~~"))
            .count()
            % 2
            == 1;
        let mut lines = tail
            .into_iter()
            .rev()
            .map(|(_, text)| markdown(text, &mut code))
            .collect::<Vec<_>>();
        let preview = tropical_core::clean(&u.preview);
        lines.extend(preview.lines().map(|line| markdown(line, &mut code)));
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
    let inner = input.inner(Margin {
        horizontal: 1,
        vertical: 1,
    });
    let top = rows(&before).saturating_sub(inner.height as usize);
    let (hint, tint) = if u.input.is_empty() {
        ("> Ask a question or type /help", MUTED)
    } else {
        (editor.as_str(), MINT)
    };
    f.render_widget(
        Paragraph::new(hint)
            .wrap(Wrap { trim: false })
            .scroll((top as u16, 0))
            .style(Style::default().fg(color(tint))),
        inner,
    );
    f.render_widget(
        Line::from(span(
            if u.picker.is_some() {"Type to filter   ↑ ↓ move   Enter select   Esc close"} else if matches!(u.mood,Mood::Thinking|Mood::Working|Mood::Switching) {"Esc cancel   PgUp/Dn scroll   Ctrl-T tools   Ctrl-End follow"} else {"Enter send   Tab complete   Ctrl-P models   Ctrl-R sessions   Ctrl-J newline   /help"},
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

#[cfg(test)]
mod previews {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend};
    use std::time::Instant;

    fn capture(doc: &mut String, title: &str, u: &Screen) {
        let mut term = Terminal::new(TestBackend::new(104, 24)).unwrap();
        term.draw(|f| draw(f, u)).unwrap();
        let buffer = term.backend().buffer();
        doc.push_str(&format!("\n## {title}\n\n```text\n"));
        for row in buffer.content.chunks(104) {
            let line: String = row.iter().map(|cell| cell.symbol()).collect();
            doc.push_str(line.trim_end());
            doc.push('\n');
        }
        doc.push_str("```\n");
    }

    #[test]
    fn snapshots() {
        let mut doc = String::from(
            "# Tropical 0.3 terminal previews\n\nRatatui TestBackend at 104 × 24 with synthetic sessions. Plain text omits terminal colors. Regenerate with `UPDATE_TROPICAL_SNAPSHOTS=1 cargo test -p tropical-tui snapshots`.\n",
        );
        let mut u = Screen {
            cwd: "~/work/helpers".into(),
            route: "Auto".into(),
            active: "no active provider".into(),
            providers: "claude enabled  codex enabled  antigravity off  qwen enabled".into(),
            balance: "balance unknown".into(),
            usage: "Local session  /  /help".into(),
            recent: vec![
                "0d96d4ac  complete    Check the bounds".into(),
                "17c12256  waiting     Implement double(n)".into(),
            ],
            ..Default::default()
        };
        capture(&mut doc, "Workspace", &u);
        u.pick(
            "Provider and model",
            [
                "claude        ·  enabled    ·  native default",
                "codex         ·  enabled    ·  native default",
                "codex         ·  enabled    ·  example-model",
                "antigravity   ·  off        ·  native default",
                "qwen          ·  cooldown   ·  native default",
            ]
            .map(|s| (s.into(), String::new()))
            .to_vec(),
        );
        u.picker.as_mut().unwrap().index = 2;
        capture(&mut doc, "Provider and model", &u);
        u.pick(
            "Session history",
            u.recent
                .iter()
                .map(|line| (line.clone(), String::new()))
                .collect(),
        );
        capture(&mut doc, "Session history", &u);
        u.picker = None;
        u.active = "claude".into();
        u.mood = Mood::Working;
        u.usage = "Token counts unknown".into();
        u.say("> Explain how to clamp a value\n@ provider · claude");
        u.stream("## Bounds\nStart with a **lower bound** and apply `min` last.\n```python\ndef clamp(x, low, high):\n    return min(high, max(low, x))\n```");
        capture(&mut doc, "Active generation", &u);
        u.clear();
        u.preview.clear();
        u.active = "qwen · qwen4-max".into();
        u.mood = Mood::Switching;
        u.usage = "Tokens 0 in · 0 out".into();
        u.say("> Implement double(n)\n@ provider · qwen\n! Weekly limit · reset unknown · provider on cooldown\n@ Checkpoint saved");
        capture(&mut doc, "Automatic failover", &u);
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/terminal.md");
        if std::env::var_os("UPDATE_TROPICAL_SNAPSHOTS").is_some() {
            std::fs::write(&path, &doc).unwrap();
        }
        assert_eq!(doc, std::fs::read_to_string(path).unwrap());
    }

    #[test]
    fn burst_rendering() {
        let mut term = Terminal::new(TestBackend::new(110, 30)).unwrap();
        let mut u = Screen::default();
        let start = Instant::now();
        for i in 0..10000 {
            u.stream("delta ");
            u.say(format!("**event** {i}"));
            if i % 100 == 99 {
                term.draw(|f| draw(f, &u)).unwrap();
            }
        }
        println!(
            "10k messages + 10k deltas, 100 frames in {:?}",
            start.elapsed()
        );
        assert_eq!(u.lines.len(), 3000);
        assert!(u.preview.len() <= 16384);
        u.preview.clear();
        term.draw(|f| draw(f, &u)).unwrap();
        let frame: String = term
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(frame.contains("9999"));
    }
}
