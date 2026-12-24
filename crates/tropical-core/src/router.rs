use crate::{Mode, Provider, Router};
use anyhow::Result;
use std::collections::BTreeMap;

pub trait Scheduler {
    fn order(
        &self,
        task: &str,
        previous: Option<Provider>,
        headroom: &BTreeMap<Provider, u8>,
    ) -> Vec<Provider>;
}
impl Scheduler for Router {
    fn order(
        &self,
        task: &str,
        previous: Option<Provider>,
        headroom: &BTreeMap<Provider, u8>,
    ) -> Vec<Provider> {
        let mut order = self.priority.clone();
        match self.mode {
            Mode::Manual => order.truncate(1),
            Mode::Priority | Mode::Auto => (),
            Mode::Conserve => order.rotate_left(1),
            Mode::RoundRobin => {
                if let Some(i) = order.iter().position(|p| Some(*p) == previous) {
                    order.rotate_left(i + 1)
                }
            }
            Mode::QuotaAware => order.sort_by_key(|p| match headroom.get(p) {
                Some(0) => 102,
                None => 101,
                Some(n) => 100u8.saturating_sub(*n),
            }),
            Mode::Task => {
                let task = task.to_lowercase();
                if let Some((_, preferred)) = self
                    .tasks
                    .iter()
                    .find(|(k, _)| task.contains(&k.to_lowercase()))
                {
                    order.sort_by_key(|p| p != preferred)
                }
            }
        }
        order
    }
}
impl Router {
    pub fn select(&mut self, value: &str) -> Result<()> {
        self.mode = match value {
            "auto" => Mode::Auto,
            "manual" => Mode::Manual,
            "priority" => Mode::Priority,
            "quota_aware" => Mode::QuotaAware,
            "round_robin" => Mode::RoundRobin,
            "conserve" => Mode::Conserve,
            "task" => Mode::Task,
            _ => {
                let p = value.parse::<Provider>().map_err(anyhow::Error::msg)?;
                self.priority.retain(|v| v != &p);
                self.priority.insert(0, p);
                Mode::Manual
            }
        };
        self.automatic_failover = self.mode == Mode::Auto;
        Ok(())
    }
}
#[test]
fn deterministic() {
    use crate::Config;
    use Provider::*;
    let mut r = Config::default().router;
    let mut h = BTreeMap::new();
    r.mode = Mode::RoundRobin;
    assert_eq!(r.order("", Some(Claude), &h)[0], Codex);
    r.mode = Mode::Conserve;
    assert_eq!(r.order("", None, &h).last(), Some(&Claude));
    r.mode = Mode::QuotaAware;
    h.insert(Claude, 0);
    h.insert(Qwen, 40);
    assert_eq!(r.order("", None, &h), [Qwen, Codex, Antigravity, Claude]);
    r.mode = Mode::Task;
    r.tasks.insert("test".into(), Qwen);
    assert_eq!(r.order("Test this", None, &h)[0], Qwen)
}
