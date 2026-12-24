pub mod coco;
mod picker;
mod render;
mod theme;
use anyhow::Result;
use crossterm::event::{self, Event, KeyCode as Key, KeyEventKind, KeyModifiers as Mod};
pub use picker::{COMMANDS, Choice};
use ratatui::DefaultTerminal;
use std::time::Duration;
use tropical_core::{Appearance, Edition, clean};
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Mood {
    #[default]
    Idle,
    Working,
    Thinking,
    Switching,
    Success,
    Error,
    Tool,
}
#[derive(PartialEq, Clone, Copy)]
enum Kind {
    User,
    Reply,
    Tool,
    Info,
    Text,
}
#[derive(Default)]
pub struct Screen {
    picker: Option<picker::Picker>,
    pub paths: Vec<String>,
    pub model: Option<String>,
    pub cwd: String,
    pub route: String,
    pub permission: tropical_core::Permission,
    pub effort: tropical_core::Effort,
    appearance: Appearance,
    edition: Edition,
    season_preview: bool,
    effect_frame: u16,
    effects_stopped: bool,
    review: Option<String>,
    review_top: u16,
    instructions: Option<String>,
    pub notice: String,
    confirmation: Option<String>,
    command_index: usize,
    pub last_provider: Option<tropical_core::Provider>,
    pub session: bool,
    pub active: String,
    pub usage: String,

    pub recent: Vec<String>,
    lines: Vec<(Kind, String)>,
    pub mood: Mood,
    pub preview: String,
    pub last_answer: String,
    draft: String,
    input: String,
    cursor: usize,
    offset: usize,
    tools: bool,
    dirty: bool,
    history: Vec<String>,
    index: usize,
}
pub enum Action {
    Submit(String),
    Setup(String),
    Confirm,
    Decision(&'static str, String),
    Refresh(bool),
    Exit,
    Cancel,
    Tick,
}
pub struct Terminal(DefaultTerminal);
impl Drop for Terminal {
    fn drop(&mut self) {
        let _ = crossterm::execute!(
            std::io::stdout(),
            event::DisableBracketedPaste,
            event::DisableMouseCapture
        );
        ratatui::restore()
    }
}
impl Terminal {
    pub fn start() -> Self {
        let term = Self(ratatui::init());
        let _ = crossterm::execute!(
            std::io::stdout(),
            event::EnableBracketedPaste,
            event::EnableMouseCapture
        );
        term
    }
    pub fn paint(&mut self, u: &mut Screen) -> Result<()> {
        if u.dirty {
            self.0.draw(|frame| render::draw(frame, u))?;
            u.dirty = false
        }
        Ok(())
    }
    pub fn read(&mut self, u: &mut Screen, busy: bool) -> Result<Action> {
        self.paint(u)?;
        if !event::poll(Duration::from_millis(if busy { 20 } else { 1000 }))? {
            if !busy {
                u.welcome_tick();
            }
            return Ok(Action::Tick);
        }
        match event::read()? {
            Event::Mouse(e) => {
                use event::MouseEventKind::*;
                match e.kind {
                    ScrollUp => u.offset = u.offset.saturating_add(3),
                    ScrollDown => u.offset = u.offset.saturating_sub(3),
                    _ => return Ok(Action::Tick),
                }
                u.refresh();
            }
            Event::Paste(s)
                if u.picker.is_none() && u.confirmation.is_none() && u.review.is_none() =>
            {
                u.stop_effects();
                u.command_index = 0;
                u.insert(&clean(&s.replace("\r\n", "\n").replace('\r', "\n")));
                u.dirty = true;
            }
            Event::Resize(..) => u.dirty = true,
            Event::Key(k) if k.kind != KeyEventKind::Release => {
                u.dirty = true;
                if u.picker.is_none() && u.confirmation.is_none() && u.review.is_none() {
                    u.stop_effects();
                }
                let ctrl = k.modifiers.contains(Mod::CONTROL);
                if u.review.is_some() {
                    if k.code == Key::Esc || (ctrl && k.code == Key::Char('c')) {
                        u.review = None;
                        u.instructions = None;
                        return Ok(Action::Tick);
                    }
                    if let Some(t) = u.instructions.as_mut() {
                        match k.code {
                            Key::Char(c) if !ctrl && t.len() < 512 => t.push(c),
                            Key::Backspace => {
                                t.pop();
                            }
                            Key::Enter if !t.trim().is_empty() => {
                                u.review = None;
                                return Ok(Action::Decision(
                                    "reject",
                                    u.instructions.take().unwrap(),
                                ));
                            }
                            _ => (),
                        }
                        return Ok(Action::Tick);
                    }
                    let size = self.0.size()?;
                    let max = render::review_scroll(
                        size.width,
                        size.height,
                        u.review.as_deref().unwrap(),
                    );
                    let choice = match k.code {
                        Key::Char('1') => "once",
                        Key::Char('2') => "session",
                        Key::Char('3') => "workspace",
                        Key::Char('4') => "reject",
                        _ => {
                            match k.code {
                                Key::Char('5') => u.instructions = Some(String::new()),
                                Key::PageUp | Key::Up => {
                                    u.review_top = u.review_top.saturating_sub(5)
                                }
                                Key::PageDown | Key::Down => {
                                    u.review_top = u.review_top.saturating_add(5).min(max)
                                }
                                _ => (),
                            }
                            return Ok(Action::Tick);
                        }
                    };
                    if choice == "reject"
                        || (u.review_top >= max && size.width >= 56 && size.height >= 15)
                    {
                        u.review = None;
                        return Ok(Action::Decision(choice, String::new()));
                    }
                    return Ok(Action::Tick);
                }
                if u.confirmation.is_some() {
                    match k.code {
                        Key::Char('y' | 'Y')
                            if !ctrl
                                && render::confirmation_fits(
                                    (ratatui::layout::Position::default(), self.0.size()?).into(),
                                    u.confirmation.as_ref().unwrap(),
                                ) =>
                        {
                            u.confirmation = None;
                            return Ok(Action::Confirm);
                        }
                        Key::Esc | Key::Char('n' | 'N' | 'c') => u.confirmation = None,
                        _ => (),
                    }
                    return Ok(Action::Tick);
                }
                if k.code == Key::BackTab && !busy && u.picker.is_none() {
                    return Ok(Action::Submit("/permissions cycle".into()));
                }
                if u.picker.is_some() {
                    if ctrl
                        && k.code == Key::Char('c')
                        && u.picker.as_ref().is_some_and(|p| p.setup)
                    {
                        return Ok(Action::Exit);
                    }
                    if ctrl && k.code == Key::Char('p') && !busy {
                        return Ok(Action::Submit("/provider".into()));
                    }
                    if ctrl && k.code != Key::Char('c') {
                        return Ok(Action::Tick);
                    }
                    return Ok(u.pick_key(if ctrl && k.code == Key::Char('c') {
                        Key::Esc
                    } else {
                        k.code
                    }));
                }
                if !ctrl && matches!(k.code, Key::Char(_)) {
                    u.notice.clear();
                }
                let commands = u.commands();
                if !commands.is_empty() {
                    match k.code {
                        Key::Up | Key::BackTab => {
                            u.command_index = u.command_index.saturating_sub(1);
                            return Ok(Action::Tick);
                        }
                        Key::Down => {
                            u.command_index = (u.command_index + 1).min(commands.len() - 1);
                            return Ok(Action::Tick);
                        }
                        Key::Enter if !busy && k.modifiers.is_empty() => u.complete(),
                        Key::Esc => {
                            u.input.clear();
                            u.cursor = 0;
                            u.command_index = 0;
                            return Ok(Action::Tick);
                        }
                        Key::Tab => (),
                        _ => u.command_index = 0,
                    }
                }
                match k.code {
                    Key::Tab => u.complete(),
                    Key::Char('p') if ctrl && !busy => {
                        return Ok(Action::Submit("/provider".into()));
                    }
                    Key::Char('r') if ctrl && !busy => {
                        return Ok(Action::Submit("/sessions".into()));
                    }
                    Key::Char('g') if ctrl && !u.last_answer.is_empty() => {
                        use base64::{Engine, engine::general_purpose::STANDARD};
                        use std::io::Write;
                        write!(
                            std::io::stdout(),
                            "\x1b]52;c;{}\x07",
                            STANDARD.encode(&u.last_answer)
                        )?;
                        std::io::stdout().flush()?;
                        u.notice("Clipboard copy requested · requires OSC 52 support")
                    }
                    Key::Char('c') if ctrl => {
                        return Ok(if busy { Action::Cancel } else { Action::Exit });
                    }
                    Key::Char('t') if ctrl => u.tools = !u.tools,
                    Key::Char('l') if ctrl => u.clear(),
                    Key::PageUp => u.offset = u.offset.saturating_add(8),
                    Key::PageDown => u.offset = u.offset.saturating_sub(8),
                    Key::End if ctrl || u.input.is_empty() => u.offset = 0,
                    Key::Char('y') if ctrl => u.insert(&u.last_answer.clone()),
                    Key::Home | Key::Char('a') if ctrl || k.code == Key::Home => {
                        u.cursor = u.input[..u.cursor].rfind('\n').map_or(0, |n| n + 1)
                    }
                    Key::End | Key::Char('e') if ctrl || k.code == Key::End => {
                        u.cursor += u.input[u.cursor..]
                            .find('\n')
                            .unwrap_or(u.input.len() - u.cursor)
                    }
                    Key::Char('w') if ctrl => {
                        let before = u.input[..u.cursor].trim_end();
                        let start = before
                            .rfind(char::is_whitespace)
                            .map_or(0, |n| before.ceil_char_boundary(n + 1));
                        u.input.drain(start..u.cursor);
                        u.cursor = start;
                    }
                    Key::Left => u.cursor = u.previous(),
                    Key::Right => {
                        u.cursor = u
                            .input
                            .ceil_char_boundary((u.cursor + 1).min(u.input.len()))
                    }
                    Key::Delete if u.cursor < u.input.len() => {
                        u.input.remove(u.cursor);
                    }
                    Key::Esc if busy => return Ok(Action::Cancel),
                    Key::Esc => {
                        u.notice.clear();
                        u.input.clear();
                        u.cursor = 0;
                        u.index = u.history.len()
                    }
                    Key::Up if u.input[..u.cursor].contains('\n') => u.vertical(true),
                    Key::Down if u.input[u.cursor..].contains('\n') => u.vertical(false),
                    Key::Up | Key::Down if !u.history.is_empty() => {
                        if u.index == u.history.len() {
                            u.draft = u.input.clone()
                        }
                        u.index = if k.code == Key::Up {
                            u.index.saturating_sub(1)
                        } else {
                            (u.index + 1).min(u.history.len())
                        };
                        u.input = u.history.get(u.index).unwrap_or(&u.draft).clone();
                        u.cursor = u.input.len();
                    }
                    Key::Backspace if u.cursor > 0 => {
                        u.cursor = u.previous();
                        u.input.remove(u.cursor);
                    }
                    Key::Char('j') if ctrl => u.insert("\n"),
                    Key::Enter if !k.modifiers.is_empty() => u.insert("\n"),
                    Key::Enter if !busy && !u.input.trim().is_empty() => {
                        let text = std::mem::take(&mut u.input);
                        u.cursor = 0;
                        if !text.starts_with('/') {
                            if u.history.len() >= 200 {
                                u.history.remove(0);
                            }
                            u.history.push(clean(&text));
                        }
                        u.command_index = 0;
                        u.index = u.history.len();
                        u.offset = 0;
                        return Ok(Action::Submit(text));
                    }
                    Key::Char(c) if !ctrl => u.insert(c.encode_utf8(&mut [0; 4])),
                    _ => (),
                }
            }
            _ => (),
        }
        Ok(Action::Tick)
    }
}
const LAST_FRAME: u16 = 8;

impl Screen {
    pub fn appearance(&mut self, settings: Appearance) {
        let edition = settings.season.today();
        if self.appearance != settings || self.edition != edition {
            self.appearance = settings;
            self.edition = edition;
            self.effect_frame = 0;
            self.effects_stopped = false;
            self.refresh();
        }
    }

    pub fn preview_seasons(&mut self) {
        self.season_preview = true;
        self.notice("Season preview · Esc to close");
    }

    fn welcome(&self) -> bool {
        !self.session && self.lines.is_empty() && self.preview.is_empty()
    }

    fn stop_effects(&mut self) {
        self.effects_stopped = true;
        if self.season_preview {
            self.season_preview = false;
            self.notice("");
        }
    }

    fn welcome_tick(&mut self) {
        if !self.welcome()
            || self.season_preview
            || !self.input.is_empty()
            || self.picker.is_some()
            || self.review.is_some()
            || self.confirmation.is_some()
        {
            return;
        }
        // Reuse the terminal's existing idle poll to catch local midnight.
        self.appearance(self.appearance);
        if self.edition != Edition::Lagoon
            && self.appearance.seasonal_effects
            && !self.appearance.reduced_motion
            && !self.effects_stopped
            && self.effect_frame < LAST_FRAME
        {
            self.effect_frame += 1;
            self.refresh();
        }
    }

    pub fn review(&mut self, text: String) {
        self.review = Some(clean(&text));
        self.review_top = 0;
        self.instructions = None;
        self.refresh()
    }
    pub fn confirm(&mut self, text: String) {
        self.confirmation = Some(text);
        self.refresh()
    }
    pub fn notice(&mut self, text: impl AsRef<str>) {
        self.notice = clean(text.as_ref()).replace('\n', " ");
        self.refresh()
    }
    pub fn restore(&mut self, text: &str) {
        if self.input.is_empty() {
            self.insert(text);
        }
    }
    pub fn recall(&mut self, messages: impl Iterator<Item = String>) {
        self.history = messages.take(200).collect();
        self.index = self.history.len();
        self.draft.clear();
    }
    fn vertical(&mut self, up: bool) {
        let start = self.input[..self.cursor].rfind('\n').map_or(0, |n| n + 1);
        let col = self.input[start..self.cursor].chars().count();
        let adjacent = if up {
            self.input[..start - 1].rfind('\n').map_or(0, |n| n + 1)
        } else {
            self.cursor + self.input[self.cursor..].find('\n').unwrap() + 1
        };
        let line = self.input[adjacent..].split('\n').next().unwrap();
        self.cursor = adjacent + line.char_indices().nth(col).map_or(line.len(), |(n, _)| n)
    }
    pub fn stream(&mut self, delta: &str) {
        self.preview.push_str(delta);
        if self.preview.len() > 16384 {
            self.preview
                .drain(..self.preview.ceil_char_boundary(self.preview.len() - 8192));
        }
        self.refresh();
    }
    fn previous(&self) -> usize {
        self.input
            .floor_char_boundary(self.cursor.saturating_sub(1))
    }
    fn insert(&mut self, text: &str) {
        let len =
            text.floor_char_boundary(8192usize.saturating_sub(self.input.len()).min(text.len()));
        self.input.insert_str(self.cursor, &text[..len]);
        self.cursor += len;
        if len < text.len() {
            self.notice("Input truncated at 8192 bytes")
        }
    }
    pub fn refresh(&mut self) {
        self.dirty = true
    }
    pub fn clear(&mut self) {
        self.lines.clear();
        self.offset = 0;
        self.refresh()
    }
    pub fn say(&mut self, text: impl AsRef<str>) {
        self.add(false, text.as_ref())
    }
    pub fn add(&mut self, tool: bool, text: &str) {
        self.push(if tool { Kind::Tool } else { Kind::Text }, text)
    }
    pub fn info(&mut self, text: impl AsRef<str>) {
        self.push(Kind::Info, text.as_ref())
    }
    pub fn tool(&mut self, id: &str, done: bool) {
        if !done {
            self.info("Running tool")
        } else if let Some((_, label)) = self
            .lines
            .iter_mut()
            .rev()
            .find(|(kind, label)| *kind == Kind::Info && label == "Running tool")
        {
            *label = "Tool finished".into()
        } else {
            self.info("Tool finished")
        }
        self.add(
            true,
            &format!("{}   {}", if done { "Finished" } else { "Started" }, id),
        )
    }
    pub fn message(&mut self, user: bool, text: &str) {
        if !self.lines.is_empty() {
            self.push(Kind::Text, "")
        }
        self.push(if user { Kind::User } else { Kind::Reply }, text)
    }
    fn push(&mut self, kind: Kind, text: &str) {
        for line in clean(text).split('\n') {
            if self.offset > 0 && (kind != Kind::Tool || self.tools) {
                self.offset += 1;
            }
            self.lines.push((kind, line.into()))
        }
        if self.lines.len() > 3000 {
            self.lines.drain(..self.lines.len() - 3000);
        }
        self.refresh()
    }
}

#[test]
fn bounded_editor() {
    let mut u = Screen::default();
    u.insert("a🌴b");
    u.cursor = u.previous();
    u.cursor = u.previous();
    u.insert("π");
    assert_eq!(u.input, "aπ🌴b");
    u.insert(&"🌴".repeat(3000));
    assert!(u.input.len() <= 8192);
    u.offset = 4;
    u.say("more");
    assert_eq!(u.offset, 5);
}
