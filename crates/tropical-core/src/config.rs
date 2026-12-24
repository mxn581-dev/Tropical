use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, env, fmt, fs, path::PathBuf, str::FromStr};
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum Provider {
    Claude,
    Codex,
    Antigravity,
    Qwen,
}
pub const ALL: [Provider; 4] = [
    Provider::Claude,
    Provider::Codex,
    Provider::Antigravity,
    Provider::Qwen,
];
impl fmt::Display for Provider {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.pad(&format!("{self:?}").to_lowercase())
    }
}
impl FromStr for Provider {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        ALL.into_iter()
            .find(|p| p.to_string() == s)
            .ok_or("expected claude, codex, antigravity or qwen".into())
    }
}
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    Manual,
    Priority,
    Auto,
    QuotaAware,
    RoundRobin,
    Conserve,
    Task,
}
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct Router {
    pub mode: Mode,
    pub priority: Vec<Provider>,
    pub automatic_failover: bool,
    pub allow_paid_api: bool,
    pub max_switches: u8,
    pub tasks: BTreeMap<String, Provider>,
}
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct Access {
    pub enabled: bool,
    pub subscription_confirmed: bool,
    pub share_handoff: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub models: Vec<String>,
}
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub router: Router,
    pub providers: BTreeMap<Provider, Access>,
    pub files: Vec<String>,
    pub exclude: Vec<String>,
    pub constraints: Vec<String>,
    pub timeout_seconds: u64,
    pub retention_days: u32,
    #[serde(default)]
    pub appearance: crate::Appearance,
    #[serde(default)]
    pub automation: crate::Automation,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            router: Router {
                mode: Mode::Manual,
                priority: ALL.to_vec(),
                automatic_failover: false,
                allow_paid_api: false,
                max_switches: 3,
                tasks: BTreeMap::new(),
            },
            providers: ALL
                .into_iter()
                .map(|p| {
                    (
                        p,
                        Access {
                            enabled: false,
                            subscription_confirmed: false,
                            share_handoff: false,
                            models: vec![],
                        },
                    )
                })
                .collect(),
            files: vec![],
            exclude: vec!["private".into(), "data/".into()],
            constraints: vec![],
            timeout_seconds: 300,
            retention_days: 30,
            appearance: crate::Appearance::default(),
            automation: crate::Automation::default(),
        }
    }
}
#[derive(Clone)]
pub struct Project {
    pub root: PathBuf,
    pub dir: PathBuf,
    pub config: Config,
}
impl Project {
    pub fn open() -> Result<Self> {
        let root = env::current_dir()?.canonicalize()?;
        let home = env::var_os("TROPICAL_HOME")
            .map(PathBuf::from)
            .or_else(|| {
                env::var_os(if cfg!(windows) {
                    "LOCALAPPDATA"
                } else {
                    "HOME"
                })
                .map(|d| PathBuf::from(d).join(".tropical"))
            })
            .context("missing home directory")?;
        ensure!(home.is_absolute(), "TROPICAL_HOME must be absolute");
        let dir = home.join(
            blake3::hash(root.as_os_str().as_encoded_bytes())
                .to_hex()
                .as_str(),
        );
        let path = dir.join("config.toml");
        let config: Config = if path.try_exists()? {
            toml::from_str(&fs::read_to_string(path)?)
                .map_err(|_| anyhow::anyhow!("invalid config.toml, check fields and types"))?
        } else {
            Config::default()
        };
        config.automation.validate()?;
        ensure!(
            config
                .providers
                .values()
                .all(|access| access.models.iter().all(|model| {
                    model.len() <= 100
                        && model
                            .as_bytes()
                            .first()
                            .is_some_and(u8::is_ascii_alphanumeric)
                        && model
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
                })),
            "invalid model identifier"
        );
        ensure!(!config.router.allow_paid_api, "paid APIs unsupported");
        ensure!(
            (1..=86400).contains(&config.timeout_seconds),
            "invalid timeout"
        );
        ensure!(
            config.constraints.iter().all(|s| crate::clean(s) == *s)
                && config.constraints.iter().map(String::len).sum::<usize>() <= 4096,
            "invalid constraints"
        );
        ensure!(!config.router.priority.is_empty(), "empty priority list");
        Ok(Self { root, dir, config })
    }
    pub fn prepare(&self) -> Result<()> {
        let mut b = fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            b.mode(0o700);
        }
        b.recursive(true).create(&self.dir)?;
        ensure!(
            !self.dir.canonicalize()?.starts_with(&self.root),
            "storage must be outside project"
        );
        Ok(())
    }
    pub fn path(&self) -> PathBuf {
        self.dir.join("config.toml")
    }
    pub fn save(&self, initial: bool) -> Result<()> {
        self.prepare()?;
        let mut tmp = tempfile::NamedTempFile::new_in(&self.dir)?;
        use std::io::Write;
        tmp.write_all(self.render()?.as_bytes())?;
        tmp.as_file().sync_all()?;
        if initial {
            tmp.persist_noclobber(self.path())
                .context("config already exists")?;
        } else {
            tmp.persist(self.path())?;
        }
        Ok(())
    }
    pub fn render(&self) -> Result<String> {
        Ok(toml::to_string_pretty(&self.config)?)
    }
}
#[test]
fn default_is_closed() {
    let c: Config = toml::from_str(&toml::to_string(&Config::default()).unwrap()).unwrap();
    assert!(c.providers.values().all(|a| !a.enabled));
}
