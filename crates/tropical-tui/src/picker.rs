use super::{Action, Key, Screen};
const COMMANDS: &str = "/help /new /clear /provider /models /route /settings /sessions /usage /resume /switch /status /checkpoint /diff /handoff /context /compact /memory /history /exit";

pub(crate) struct Picker {
    pub title: &'static str,
    pub query: String,
    pub index: usize,
    items: Vec<(String, String)>,
    replace: Option<usize>,
}
impl Picker {
    pub fn matches(&self) -> Vec<&(String, String)> {
        let query = self.query.to_lowercase();
        self.items
            .iter()
            .filter(|(label, _)| label.to_lowercase().contains(&query))
            .collect()
    }
}
impl Screen {
    pub fn pick(&mut self, title: &'static str, items: Vec<(String, String)>) {
        self.picker = Some(Picker {
            title,
            items,
            query: String::new(),
            index: 0,
            replace: None,
        });
        self.refresh()
    }
    pub(super) fn complete(&mut self) {
        let prefix = &self.input[..self.cursor];
        let word = prefix.split_whitespace().next_back().unwrap_or("");
        let (start, choices): (usize, Vec<String>) =
            if prefix.starts_with('/') && !prefix.contains(char::is_whitespace) {
                (
                    0,
                    COMMANDS
                        .split_whitespace()
                        .filter(|s| s.starts_with(prefix))
                        .map(String::from)
                        .collect(),
                )
            } else {
                let word = if prefix.ends_with(char::is_whitespace) {
                    ""
                } else {
                    word
                };
                let name = word.strip_prefix('@').unwrap_or(word);
                (
                    prefix.len() - name.len(),
                    self.paths
                        .iter()
                        .filter(|s| s.starts_with(name))
                        .cloned()
                        .collect(),
                )
            };
        if choices.is_empty() {
            return;
        }
        self.pick(
            "Complete",
            choices.into_iter().map(|s| (s.clone(), s)).collect(),
        );
        self.picker.as_mut().unwrap().replace = Some(start);
        if self.picker.as_ref().unwrap().items.len() == 1 {
            self.pick_key(Key::Enter);
        }
    }
    pub(super) fn pick_key(&mut self, key: Key) -> Action {
        let picker = self.picker.as_mut().unwrap();
        match key {
            Key::Esc => self.picker = None,
            Key::Up | Key::BackTab => picker.index = picker.index.saturating_sub(1),
            Key::Down | Key::Tab => {
                picker.index = (picker.index + 1).min(picker.matches().len().saturating_sub(1))
            }
            Key::Backspace => {
                picker.query.pop();
                picker.index = 0;
            }
            Key::Char(ch) if picker.query.len() < 120 => {
                picker.query.push(ch);
                picker.index = 0;
            }
            Key::Enter => {
                if let Some((_, value)) = picker.matches().get(picker.index) {
                    let value = value.clone();
                    let replace = picker.replace;
                    self.picker = None;
                    if let Some(start) = replace {
                        self.input.drain(start..self.cursor);
                        self.cursor = start;
                        self.insert(&value);
                    } else {
                        return Action::Submit(value);
                    }
                }
            }
            _ => (),
        }
        Action::Tick
    }
}

#[test]
fn completion_and_filter() {
    let mut u = Screen::default();
    u.insert("/comp");
    u.complete();
    assert_eq!(u.input, "/compact");
    u.insert(" @src/");
    u.paths = vec!["src/a".into(), "src/b".into()];
    u.complete();
    u.pick_key(Key::Down);
    u.pick_key(Key::Enter);
    assert_eq!(u.input, "/compact @src/b");
    u.pick(
        "Providers",
        vec![("Claude".into(), "a".into()), ("Codex".into(), "b".into())],
    );
    u.pick_key(Key::Char('x'));
    assert!(matches!(u.pick_key(Key::Enter),Action::Submit(line) if line=="b"));
}
