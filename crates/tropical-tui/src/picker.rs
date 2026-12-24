use super::{Action, Key, Screen};

pub const COMMANDS: &[(&str, &str)] = &[
    ("/help", "Commands and keyboard shortcuts"),
    ("/provider", "Choose a provider and model"),
    ("/sessions", "Find a recent conversation"),
    ("/new", "Start a fresh conversation"),
    ("/setup", "Review project access and manual default"),
    ("/usage", "See quota and token reports"),
    ("/models", "Browse allowed models"),
    ("/season", "Choose or preview seasonal Coco"),
    ("/effort", "Choose reasoning effort for this session"),
    ("/status", "Show the current session or project"),
    ("/permissions", "Choose permissions · Shift-Tab cycles"),
    ("/plan", "Inspect without edits or commands"),
    ("/auto", "Authorized edits and configured tasks"),
    ("/approve", "Review a request or select Ask"),
    ("/diff", "Review staged and applied edits"),
    ("/changes", "List staged and applied edits"),
    ("/undo", "Undo the last Tropical edit"),
    ("/restore", "Restore Tropical edits · optional path"),
    ("/context", "Inspect context size"),
    ("/history", "Inspect recent session events"),
    ("/memory", "Read or add session notes"),
    ("/checkpoint", "Save a checkpoint"),
    ("/handoff", "Preview the continuation prompt"),
    ("/compact", "Fold older messages into excerpts"),
    ("/resume", "Continue unfinished work or load a session"),
    ("/switch", "Open a saved session"),
    ("/route", "Inspect or set the routing policy"),
    ("/settings", "Inspect project settings"),
    ("/clear", "Clear the visible transcript"),
    ("/exit", "Leave Tropical"),
];

fn fuzzy(query: &str, text: &str) -> bool {
    let lower = text.to_lowercase();
    let mut chars = lower.chars();
    query.chars().all(|ch| chars.any(|c| c == ch))
}

#[derive(Default)]
pub struct Choice {
    pub group: String,
    pub label: String,
    pub detail: String,
    pub status: String,
    pub command: String,
    pub current: bool,
    pub blocked: bool,
}

pub(crate) struct Picker {
    pub title: &'static str,
    pub query: String,
    pub index: usize,
    pub setup: bool,
    pub providers: bool,
    items: Vec<Choice>,
    replace: Option<usize>,
}

impl Picker {
    pub fn matches(&self) -> Vec<&Choice> {
        let query = self.query.to_lowercase();
        self.items
            .iter()
            .filter(|item| fuzzy(&query, &format!("{} {}", item.group, item.label)))
            .collect()
    }
}

impl Screen {
    pub fn checking(&mut self) {
        if let Some(p) = &mut self.picker {
            p.title = "Checking sign-ins and quota…";
        }
        self.refresh()
    }
    pub fn providers(&mut self, items: Vec<Choice>, setup: bool) {
        let index = items
            .iter()
            .position(|x| x.current)
            .or_else(|| items.iter().position(|x| !x.blocked))
            .unwrap_or_default();
        self.picker = Some(Picker {
            title: if setup {
                "Connect a provider"
            } else {
                "Provider and model"
            },
            items,
            setup,
            providers: true,
            query: String::new(),
            index,
            replace: None,
        });
        self.refresh()
    }

    pub fn pick(&mut self, title: &'static str, items: Vec<(String, String)>) {
        self.picker = Some(Picker {
            title,
            items: items
                .into_iter()
                .map(|(label, command)| Choice {
                    label,
                    command,
                    ..Default::default()
                })
                .collect(),
            query: String::new(),
            setup: false,
            providers: false,
            index: 0,
            replace: None,
        });
        self.refresh()
    }

    pub fn effort_picker(&mut self) {
        use tropical_core::Effort;
        self.pick(
            "Reasoning effort",
            Effort::LEVELS
                .into_iter()
                .map(|level| {
                    let description = match level {
                        Effort::Default => "Use the provider default",
                        Effort::Low => "Quick questions and small changes",
                        Effort::Medium => "Everyday coding and review",
                        Effort::High => "Complex changes and debugging",
                        Effort::XHigh => "Extra reasoning for difficult problems",
                        Effort::Max => "Highest shared request · model dependent",
                    };
                    (
                        format!("{level:8}  {description}", level = level.to_string()),
                        format!("/effort {}", level.key()),
                    )
                })
                .collect(),
        );
        let picker = self.picker.as_mut().unwrap();
        if let Some(index) = Effort::LEVELS
            .iter()
            .position(|level| *level == self.effort)
        {
            picker.index = index;
            picker.items[index].current = true;
        }
    }

    pub(super) fn commands(&self) -> Vec<(&'static str, &'static str)> {
        if !self.input.starts_with('/') || self.input.contains(char::is_whitespace) {
            return vec![];
        }
        let query = self.input.to_lowercase();
        let mut items = COMMANDS
            .iter()
            .copied()
            .filter(|(name, _)| fuzzy(&query, name))
            .collect::<Vec<_>>();
        items.sort_by_key(|(name, _)| (!name.starts_with(&query), *name != query));
        items
    }

    pub(super) fn complete(&mut self) {
        if let Some((cmd, _)) = self.commands().get(self.command_index) {
            self.input = cmd.to_string();
            self.cursor = self.input.len();
            self.command_index = 0;
            return;
        }
        let prefix = &self.input[..self.cursor];
        let word = if prefix.ends_with(char::is_whitespace) {
            ""
        } else {
            prefix.split_whitespace().next_back().unwrap_or("")
        };
        let name = word.strip_prefix('@').unwrap_or(word);
        let start = prefix.len() - name.len();
        let choices = self
            .paths
            .iter()
            .filter(|path| path.starts_with(name))
            .map(|s| (s.clone(), s.clone()))
            .collect::<Vec<_>>();
        if choices.is_empty() {
            return;
        }
        self.pick("Selected paths", choices);
        self.picker.as_mut().unwrap().replace = Some(start);
        if self.picker.as_ref().unwrap().items.len() == 1 {
            self.pick_key(Key::Enter);
        }
    }

    pub(super) fn pick_key(&mut self, key: Key) -> Action {
        let picker = self.picker.as_mut().unwrap();
        match key {
            Key::Esc => self.picker = None,
            Key::F(5) if picker.providers => return Action::Refresh(picker.setup),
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
                if let Some(choice) = picker.matches().get(picker.index) {
                    if choice.blocked {
                        return Action::Tick;
                    }
                    let value = choice.command.clone();
                    let replace = picker.replace;
                    let setup = picker.setup;
                    self.picker = None;
                    if let Some(start) = replace {
                        self.input.drain(start..self.cursor);
                        self.cursor = start;
                        self.insert(&value);
                    } else if setup {
                        return Action::Setup(value);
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

#[test]
fn palette_and_draft() {
    let mut screen = Screen::default();
    screen.insert("/");
    assert_eq!(screen.commands().len(), COMMANDS.len());
    screen.insert("prvd");
    assert_eq!(screen.commands()[0].0, "/provider");
    screen.complete();
    assert_eq!(screen.input, "/provider");
    screen.insert(" codex");
    assert!(screen.commands().is_empty());
    screen.providers(
        vec![Choice {
            group: "claude".into(),
            blocked: true,
            ..Default::default()
        }],
        true,
    );
    assert!(matches!(screen.pick_key(Key::Enter), Action::Tick));
    assert!(screen.picker.is_some());
    screen.pick_key(Key::Esc);
    assert_eq!(screen.input, "/provider codex");
}
