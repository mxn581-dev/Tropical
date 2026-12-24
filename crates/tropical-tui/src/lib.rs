mod render;
use anyhow::Result;
use crossterm::event::{self, Event, KeyCode as Key, KeyEventKind, KeyModifiers as Mod};
use ratatui::DefaultTerminal;
use std::time::Duration;
use tropical_core::clean;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Mood {
    #[default]
    Idle,
    Working,
    Thinking,
    Switching,
    Success,
    Error,
    Sleeping,
}
#[derive(Default)]
pub struct Screen {
    pub cwd: String,
    pub route: String,
    pub providers: String,
    pub active: String,
    pub usage: String,
    pub balance: String,
    pub recent: Vec<String>,
    pub lines: Vec<(bool, String)>,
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
    Exit,
    Cancel,
    Tick,
}
pub struct Terminal(DefaultTerminal);
impl Drop for Terminal {
    fn drop(&mut self) {
        let _ = crossterm::execute!(std::io::stdout(), event::DisableBracketedPaste);
        ratatui::restore()
    }
}
impl Terminal {
    pub fn start() -> Self {
        let term = Self(ratatui::init());
        let _ = crossterm::execute!(std::io::stdout(), event::EnableBracketedPaste);
        term
    }
    pub fn read(&mut self, u: &mut Screen, busy: bool) -> Result<Action> {
        if u.dirty {
            self.0.draw(|frame| render::draw(frame, u))?;
            u.dirty = false
        }
        if !event::poll(Duration::from_millis(if busy { 20 } else { 1000 }))? {
            return Ok(Action::Tick);
        }
        match event::read()? {
            Event::Paste(s) => {
                u.insert(&clean(&s.replace("\r\n", "\n").replace('\r', "\n")));
                u.dirty = true;
            }
            Event::Resize(..) => u.dirty = true,
            Event::Key(k) if k.kind != KeyEventKind::Release => {
                u.dirty = true;
                let ctrl = k.modifiers.contains(Mod::CONTROL);
                match k.code {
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
                        u.input.clear();
                        u.cursor = 0;
                        u.index = u.history.len()
                    }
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
                        if u.history.len() >= 200 {
                            u.history.remove(0);
                        }
                        u.history.push(clean(&text));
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
impl Screen {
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
            self.say("! Input truncated at 8192 bytes")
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
        for line in clean(text).lines() {
            if self.offset > 0 && (!tool || self.tools) {
                self.offset += 1;
            }
            self.lines.push((tool, line.into()))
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
