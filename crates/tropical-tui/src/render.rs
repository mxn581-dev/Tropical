use super::{Kind, Mood, Screen, coco, picker::Picker, theme::*};
use ratatui::{
    Frame,
    layout::{Margin, Rect},
    style::Stylize,
    text::Line,
    widgets::{Block, Paragraph, Wrap},
};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

fn band(r: Rect, y: u16, h: u16) -> Rect {
    Rect::new(
        r.x,
        r.y + y.min(r.height),
        r.width,
        h.min(r.height.saturating_sub(y)),
    )
}
fn center(r: Rect, w: u16, h: u16) -> Rect {
    Rect::new(
        r.x + r.width.saturating_sub(w) / 2,
        r.y + r.height.saturating_sub(h) / 2,
        w.min(r.width),
        h.min(r.height),
    )
}
fn fit(s: &str, w: u16) -> String {
    if s.width() <= w as usize {
        return s.into();
    }
    let mut out = String::new();
    let mut width = 1;
    for g in s.graphemes(true) {
        width += g.width();
        if width > w as usize {
            break;
        }
        out.push_str(g);
    }
    out.push('…');
    out
}
fn pair(f: &mut Frame, r: Rect, left: impl Into<Line<'static>>, right: &str) {
    let left = left.into();
    let n = r.width.saturating_sub(left.width() as u16 + 2);
    if n > 2 {
        f.render_widget(Line::from(span(fit(right, n), MUTED)).right_aligned(), r);
    }
    f.render_widget(left, r);
}
const MARK: [&str; 5] = [
    "█████ ████▄ ▄███▄ ████▄ █ ▄███▀ ▄███▄ █",
    "  █   █   █ █   █ █   █ █ █     █   █ █",
    "  █   ████▀ █   █ ████▀ █ █     █████ █",
    "  █   █  █  █   █ █     █ █     █   █ █",
    "  █   █  ▀█ ▀███▀ █     █ ▀███▄ █   █ ████",
];
fn hero(f: &mut Frame, r: Rect) {
    let compact = r.height < 11 || r.width < 69;
    if r.width < 54 || r.height < 5 {
        f.render_widget(
            Line::from(span("T R O P I C A L", MINT).bold()).centered(),
            band(r, r.height / 2, 1),
        );
        return;
    }
    let zone = center(r, if compact { 54 } else { 69 }, r.height);
    let art = coco::art(coco::SELECTED, compact);
    f.render_widget(Paragraph::new(art), zone);
    let x = if compact { 12 } else { 27 };
    let mark = Rect::new(zone.x + x, zone.y, zone.width - x, zone.height);
    let y = if compact { 0 } else { 2 };
    for (i, line) in MARK.iter().enumerate() {
        f.render_widget(Line::from(span(*line, MINT)), band(mark, y + i as u16, 1));
    }
    f.render_widget(
        Line::from(span("Welcome. What shall we build?", PAPER)),
        band(mark, y + 6, 1),
    );
}

fn editor(f: &mut Frame, r: Rect, u: &Screen) {
    f.render_widget(Block::new().bg(color(PANEL)), r);
    let inner = r.inner(Margin {
        horizontal: 2,
        vertical: 1,
    });
    f.render_widget(Line::from(span("❯", MINT).bold()), inner);
    let field = Rect::new(
        inner.x + 3,
        inner.y,
        inner.width.saturating_sub(3),
        inner.height,
    );
    let (left, right) = u.input.split_at(u.cursor);
    let mut text = format!("{left}▏{right}");
    if u.input.is_empty() {
        text.push_str(if u.session {
            "Continue the conversation…"
        } else {
            "Ask a question or describe a task…"
        });
    }
    let top = rows(&format!("{left}▏"), field.width).saturating_sub(field.height);
    f.render_widget(
        Paragraph::new(text)
            .wrap(Wrap { trim: false })
            .scroll((top, 0))
            .fg(color(if u.input.is_empty() { MUTED } else { PAPER })),
        field,
    )
}
fn rows(s: &str, w: u16) -> u16 {
    Paragraph::new(s)
        .wrap(Wrap { trim: false })
        .line_count(w)
        .min(u16::MAX as usize) as u16
}
fn palette(f: &mut Frame, r: Rect, u: &Screen) {
    let items = u.commands();
    let n = items.len().min(7).min(r.height.saturating_sub(1) as usize);
    let top = r.height.saturating_sub(n as u16 + 1);
    let start = (u.command_index + 1).saturating_sub(n);
    for (i, (cmd, desc)) in items.into_iter().enumerate().skip(start).take(n) {
        let active = i == u.command_index;
        let row = band(r, top + (i - start) as u16, 1);
        if active {
            f.render_widget(Block::new().bg(color(PANEL)), row);
        }
        f.render_widget(
            Line::from(vec![
                span(if active { "  ›  " } else { "     " }, MINT),
                span(format!("{cmd:16}"), if active { MINT } else { PAPER }).bold(),
                span(desc, MUTED),
            ]),
            row,
        );
    }
}
fn overlay(f: &mut Frame, r: Rect, p: &Picker) {
    let items = p.matches();
    let providers = p.providers;
    let height = if providers {
        (items.len() as u16).clamp(4, 7) * 3 + 8
    } else {
        (items.len() as u16).clamp(5, 12) + 7
    };
    let r = center(r, 74, height);
    f.render_widget(Block::new().bg(color(PANEL)), r);
    let r = r.inner(Margin {
        horizontal: 2,
        vertical: 1,
    });
    pair(
        f,
        band(r, 0, 1),
        span(p.title, MINT).bold(),
        if providers {
            "F5  sign-ins & quota"
        } else {
            "Esc  close"
        },
    );
    let mut y = 1;
    if p.setup {
        f.render_widget(
            Line::from(span(
                "Choose a subscription for this project. API keys are blocked.",
                MUTED,
            )),
            band(r, y, 1),
        );
        y += 1;
    }
    let hint = if p.query.is_empty() {
        "Search"
    } else {
        &p.query
    };
    f.render_widget(
        Line::from(vec![
            span("⌕  ", MINT),
            span(hint, if p.query.is_empty() { MUTED } else { PAPER }),
            span("▏", MINT),
        ]),
        band(r, y + 1, 1),
    );
    y += 3;
    let stride = if providers { 3 } else { 1 };
    let n = r.height.saturating_sub(y + 1) / stride;
    if items.is_empty() {
        f.render_widget(
            Line::from(span(
                if p.query.is_empty() {
                    "No saved conversations yet"
                } else {
                    "No matches"
                },
                MUTED,
            )),
            band(r, y, 1),
        )
    }
    let start = (p.index + 1).saturating_sub(n as usize);
    let mut last = "";
    for (i, item) in items.iter().enumerate().skip(start).take(n as usize) {
        let selected = i == p.index;
        let row = band(r, y, 1);
        let mut line = vec![span(if selected { "› " } else { "  " }, MINT).bold()];
        if providers {
            let name = if last == item.group { "" } else { &item.group };
            last = &item.group;
            line.push(span(format!("{name:14}"), if selected { MINT } else { PAPER }).bold());
        }
        let label = fit(
            &item.label,
            r.width.saturating_sub(if providers { 19 } else { 2 }),
        );
        line.push(span(
            label,
            if let Some(mode) = item
                .command
                .strip_prefix("/permissions ")
                .and_then(|m| m.parse().ok())
            {
                permission_color(mode)
            } else if selected {
                MINT
            } else if item.blocked {
                MUTED
            } else {
                PAPER
            },
        ));
        if item.current {
            line.push(span("  ✓", MINT));
        }
        f.render_widget(Line::from(line), row);
        if providers {
            let detail = if item.detail.is_empty() {
                String::new()
            } else {
                format!(
                    "{}  ·  ",
                    fit(
                        &item.detail,
                        r.width.saturating_sub(item.status.width() as u16 + 7)
                    )
                )
            };
            let tint = if item.blocked {
                CORAL
            } else if item.status == "Ready" {
                GREEN
            } else {
                MANGO
            };
            f.render_widget(
                Line::from(vec![
                    span(format!("  {detail}"), MUTED),
                    span(&item.status, tint),
                ]),
                band(r, y + 1, 1),
            );
        }
        y += stride;
    }
    f.render_widget(
        Line::from(span("↑↓  move    Enter  select    Esc  close", MUTED)),
        band(r, r.height.saturating_sub(1), 1),
    );
}
pub(super) fn confirmation_fits(area: Rect, body: &str) -> bool {
    if area.width < 44 || area.height < 12 {
        return false;
    }
    rows(body, area.width.saturating_sub(8).min(68)) + 4 <= area.height.saturating_sub(4).min(18)
}
fn confirm(f: &mut Frame, area: Rect, body: &str) {
    if !confirmation_fits(f.area(), body) {
        f.render_widget(
            Line::from(span("Enlarge to review · Esc cancel", MANGO)),
            area,
        );
        return;
    }
    let r = center(area, 72, 20);
    f.render_widget(Block::new().bg(color(PANEL)), r);
    let r = r.inner(Margin {
        horizontal: 2,
        vertical: 1,
    });
    let size = rows(body, r.width);
    let extra = r.height.saturating_sub(size + 3);
    let mut y = 0;
    if extra >= 5 {
        f.render_widget(Paragraph::new(coco::art(coco::SELECTED, true)), r);
        y = 2;
    }
    let mut title = band(r, y, 1);
    if y > 0 {
        title.x += 13;
        title.width -= 13;
    }
    f.render_widget(Line::from(span("Project permission", MINT).bold()), title);
    y = if y > 0 { 6 } else { 2 };
    f.render_widget(
        Paragraph::new(body).wrap(Wrap { trim: false }),
        band(r, y, size),
    );
    f.render_widget(
        Line::from(span("Y  confirm     Esc  cancel", MANGO).bold()),
        band(r, r.height.saturating_sub(1), 1),
    );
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
fn permission_color(mode: tropical_core::Permission) -> ratatui::style::Color {
    use tropical_core::Permission::*;
    match mode {
        Plan => BLUE,
        Ask => PAPER,
        AutoEdit => MINT,
        Auto => MANGO,
        Full => CORAL,
    }
}
fn status(u: &Screen, width: u16) -> Line<'static> {
    let tint = permission_color(u.permission);
    let mode = u.permission.to_string();
    let suffix = format!(" · {}", u.route);
    let effort = format!(" · {} effort · ", u.effort);
    let reserved = effort.width() + mode.width() + suffix.width();
    if width as usize <= reserved + 6 {
        return Line::from(span(mode, tint).bold());
    }
    Line::from(vec![
        span(fit(&u.active, width - reserved as u16), MINT),
        span(effort, MUTED),
        span(mode, tint).bold(),
        span(suffix, MUTED),
    ])
}
pub(super) fn review_scroll(w: u16, h: u16, text: &str) -> u16 {
    rows(text, w.saturating_sub(8).max(1)).saturating_sub(h.saturating_sub(10))
}
fn review(f: &mut Frame, r: Rect, u: &Screen, text: &str) {
    if r.width < 52 || r.height < 13 {
        f.render_widget(Line::from(span("Enlarge to review · Esc cancel", MANGO)), r);
        return;
    }
    f.render_widget(Block::new().bg(color(PANEL)), r);
    let r = r.inner(Margin {
        horizontal: 2,
        vertical: 1,
    });
    f.render_widget(
        Line::from(span("Review operation", MINT).bold()),
        band(r, 0, 1),
    );
    let top = review_scroll(f.area().width, f.area().height, text);
    let body = band(r, 2, r.height.saturating_sub(6));
    let lines = text
        .split('\n')
        .map(|s| {
            Line::from(span(
                s,
                if s.starts_with('+') {
                    MINT
                } else if s.starts_with('-') {
                    CORAL
                } else {
                    PAPER
                },
            ))
        })
        .collect::<Vec<_>>();
    f.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .scroll((u.review_top.min(top), 0)),
        body,
    );
    let y = r.height - 3;
    if let Some(t) = &u.instructions {
        f.render_widget(
            Line::from(span(
                "Reject with instructions · Enter send · Esc cancel",
                CORAL,
            )),
            band(r, y, 1),
        );
        f.render_widget(
            Paragraph::new(format!("{t}▏")).wrap(Wrap { trim: false }),
            band(r, y + 1, 2),
        );
    } else {
        let scroll = if u.review_top < top {
            "↓  Read to end to allow · PgUp/Dn scroll"
        } else {
            "1  Allow once    2  Session    3  Workspace"
        };
        f.render_widget(Line::from(span(scroll, MANGO).bold()), band(r, y, 1));
        f.render_widget(
            Line::from(span("4  Reject    5  Reject with instructions", CORAL)),
            band(r, y + 1, 1),
        );
        f.render_widget(
            Line::from(span("Exact matches only    Esc  defer", MUTED)),
            band(r, y + 2, 1),
        );
    }
}
fn conversation(f: &mut Frame, r: Rect, u: &Screen) {
    pair(
        f,
        band(r, 0, 1),
        Line::from(vec![span("Tropical", MINT).bold(), span("    ", PAPER)]),
        &u.cwd,
    );
    f.render_widget(status(u, r.width), band(r, 1, 1));
    let body = band(r, 3, r.height.saturating_sub(3));
    let mut visible = u
        .lines
        .iter()
        .rev()
        .filter(|(kind, _)| *kind != Kind::Tool || u.tools);
    let tail = visible
        .by_ref()
        .take(u.offset.saturating_add(body.height as usize + 2))
        .collect::<Vec<_>>();
    let mut code = visible
        .filter(|(k, s)| {
            matches!(k, Kind::Reply | Kind::Text)
                && (s.trim_start().starts_with("```") || s.trim_start().starts_with("~~~"))
        })
        .count()
        % 2
        == 1;
    let mut lines = vec![];
    for (kind, text) in tail.into_iter().rev() {
        let line = match kind {
            Kind::User => {
                code = false;
                Line::from(vec![
                    span("▌ ", MINT),
                    span(format!("{text} "), MINT).bold().bg(color(PANEL)),
                ])
            }
            Kind::Info => Line::from(span(format!("  ◇  {text}"), MANGO)),
            Kind::Tool => Line::from(span(format!("     {text}"), MUTED)),
            _ => markdown(text, &mut code),
        };
        lines.push(line)
    }
    let preview = tropical_core::clean(&u.preview);
    if !preview.is_empty() {
        lines.push(Line::default());
        lines.extend(preview.lines().map(|l| markdown(l, &mut code)));
    }
    let para = Paragraph::new(lines).wrap(Wrap { trim: false });
    let top = para
        .line_count(body.width)
        .saturating_sub(body.height as usize + u.offset);
    f.render_widget(para.scroll((top.min(65535) as u16, 0)), body);
}
pub fn draw(f: &mut Frame, u: &Screen) {
    let area = f.area();
    f.render_widget(Block::new().bg(color(BG)).fg(color(PAPER)), area);
    if area.width < 28 || area.height < 10 {
        f.render_widget(status(u, area.width), area);
        return;
    }
    let area = area.inner(Margin {
        horizontal: 2,
        vertical: 1,
    });
    if u.confirmation.is_some() || u.review.is_some() || u.picker.is_some() {
        f.render_widget(
            status(u, area.width),
            Rect::new(area.x, f.area().height - 1, area.width, 1),
        );
    }
    if let Some(text) = &u.review {
        review(f, area, u, text);
        return;
    }
    if let Some(body) = &u.confirmation {
        confirm(f, area, body);
        return;
    }
    if let Some(p) = &u.picker {
        overlay(f, area, p);
        return;
    }
    let welcome = !u.session && u.lines.is_empty() && u.preview.is_empty();
    let w = area.width.min(if welcome { 82 } else { 92 });
    let edit = rows(&format!("{}▏", u.input), w - 7)
        .clamp(1, 5)
        .min(area.height.saturating_sub(7))
        + 2;
    let recent = u.recent.len() as u16;
    let extra = if recent == 0 { 0 } else { recent + 2 };
    let hero_h = if area.height >= 11 + edit + 5 + extra && w >= 69 {
        11
    } else {
        7
    };
    let h = if welcome {
        hero_h + edit + 5 + extra
    } else {
        area.height
    };
    let r = center(area, w, h);
    let prompt = if welcome {
        (hero_h + 1).min(r.height.saturating_sub(edit + 3))
    } else {
        r.height.saturating_sub(edit + 1)
    };
    let commands = !u.commands().is_empty();
    if welcome {
        if commands {
            palette(f, band(r, 0, prompt), u)
        } else {
            hero(f, band(r, 0, prompt.saturating_sub(1)))
        }
    } else {
        conversation(f, band(r, 0, prompt.saturating_sub(1)), u);
        if commands {
            let pop = band(r, prompt.saturating_sub(9), 9);
            f.render_widget(ratatui::widgets::Clear, pop);
            f.render_widget(Block::new().bg(color(BG)), pop);
            palette(f, pop, u)
        }
    }
    editor(f, band(r, prompt, edit), u);
    let y = prompt + edit;
    let busy = matches!(
        u.mood,
        Mood::Thinking | Mood::Working | Mood::Switching | Mood::Tool
    );
    let keys = if u.active == "Checking sign-ins…" {
        ""
    } else if commands {
        "↑↓ move    Tab complete    Enter run    Esc close"
    } else if busy {
        "Esc cancel    Ctrl-T tools"
    } else if welcome {
        "Ctrl-P  models     Ctrl-R  sessions     /help"
    } else {
        "Ctrl-P models    Ctrl-T tools    /help"
    };
    if welcome {
        pair(f, band(r, y, 1), status(u, w), &u.cwd);
        if extra > 0 {
            f.render_widget(
                Line::from(span("  Recent", MUTED).bold()),
                band(r, y + 2, 1),
            );
            for (i, entry) in u.recent.iter().enumerate() {
                let (status, name) = entry.split_once(' ').unwrap_or(("", entry));
                pair(
                    f,
                    band(r, y + 3 + i as u16, 1),
                    span(
                        format!("  {}", fit(name.trim(), w.saturating_sub(16))),
                        PAPER,
                    ),
                    status,
                );
            }
        }
        let note = if u.notice.is_empty() { keys } else { &u.notice };
        if !u.notice.is_empty() && r.height > y + 2 {
            f.render_widget(
                Line::from(span(keys, MUTED)).centered(),
                band(r, r.height - 1, 1),
            );
        }
        f.render_widget(
            Line::from(span(note, if u.notice.is_empty() { MUTED } else { MANGO })).centered(),
            band(r, r.height - 1 - u16::from(!u.notice.is_empty()), 1),
        );
    } else {
        let (label, tint) = match u.mood {
            Mood::Tool => ("Working…", MANGO),
            Mood::Thinking => ("Thinking…", MANGO),
            Mood::Working => ("Writing…", MANGO),
            Mood::Switching => ("Switching…", MANGO),
            Mood::Error => (&*u.notice, CORAL),
            _ if u.offset > 0 => ("Scrolled · Ctrl-End to follow", BLUE),
            _ if u.tools => ("Tools expanded", MANGO),
            _ if !u.notice.is_empty() => (&*u.notice, MINT),
            _ => (&*u.usage, MUTED),
        };
        let hints = if label.width() + keys.width() + 3 > w as usize {
            ""
        } else {
            keys
        };
        pair(f, band(r, y, 1), span(fit(label, w), tint), hints);
    }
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

#[test]
fn burst_rendering() {
    use ratatui::{Terminal, backend::TestBackend};
    use std::time::Instant;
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

#[test]
fn welcome_and_permission_limits() {
    use ratatui::{Terminal, backend::TestBackend};
    for (w, h) in [(80, 24), (100, 30), (120, 40), (160, 50)] {
        let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
        let mut screen = Screen {
            active: "codex · Native default".into(),
            cwd: "/work/🌴".into(),
            recent: vec![
                "complete   Query".into(),
                "complete   Review".into(),
                "complete   Tests".into(),
            ],
            ..Default::default()
        };
        term.draw(|f| draw(f, &screen)).unwrap();
        let text = term
            .backend()
            .buffer()
            .content
            .iter()
            .map(|s| s.symbol())
            .collect::<String>();
        for word in [
            "Welcome.",
            "Native default",
            "Query",
            "Review",
            "Tests",
            "/help",
        ] {
            assert!(text.contains(word), "{word} at {w}");
        }
        screen.confirm("a long permission ".repeat(100));
        assert!(!confirmation_fits(
            Rect::new(0, 0, w, h),
            screen.confirmation.as_ref().unwrap()
        ));
    }
}
