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
    input: String,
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
        if !event::poll(Duration::from_millis(if busy { 40 } else { 1000 }))? {
            return Ok(Action::Tick);
        }
        match event::read()? {
            Event::Paste(s) => {
                u.input.push_str(&tropical_core::limit(
                    &clean(&s),
                    8192usize.saturating_sub(u.input.len()),
                ));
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
                    Key::End => u.offset = 0,
                    Key::Esc if busy => return Ok(Action::Cancel),
                    Key::Esc => u.input.clear(),
                    Key::Up | Key::Down if !u.history.is_empty() => {
                        u.index = if k.code == Key::Up {
                            u.index.saturating_sub(1)
                        } else {
                            (u.index + 1).min(u.history.len())
                        };
                        u.input = u.history.get(u.index).cloned().unwrap_or_default();
                    }
                    Key::Backspace => {
                        u.input.pop();
                    }
                    Key::Char('j') if ctrl => u.input.push('\n'),
                    Key::Enter if !k.modifiers.is_empty() => u.input.push('\n'),
                    Key::Enter if !busy && !u.input.trim().is_empty() => {
                        let text = std::mem::take(&mut u.input);
                        u.history.push(clean(&text));
                        u.index = u.history.len();
                        u.offset = 0;
                        return Ok(Action::Submit(text));
                    }
                    Key::Char(c) if !ctrl && u.input.len() < 8192 => u.input.push(c),
                    _ => (),
                }
            }
            _ => (),
        }
        Ok(Action::Tick)
    }
}
impl Screen {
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
            self.lines.push((tool, line.into()))
        }
        if self.lines.len() > 3000 {
            self.lines.drain(..self.lines.len() - 3000);
        }
        self.offset = 0;
        self.refresh()
    }
}
