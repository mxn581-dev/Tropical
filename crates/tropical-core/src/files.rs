use crate::{Config, clean, limit};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use similar::TextDiff;
use std::{
    collections::BTreeMap,
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Debug, Serialize, Deserialize, Default, Clone, PartialEq, Eq)]
pub struct Files {
    pub git: String,
    pub base: BTreeMap<String, Option<String>>,
    pub proposed: BTreeMap<String, String>,
}
fn checked(root: &Path, name: &str, c: &Config) -> Result<PathBuf> {
    let lower = name.to_ascii_lowercase();
    for segment in lower.split('/') {
        let stem = segment.split('.').next().unwrap_or("");
        ensure!(
            !matches!(stem, "con" | "aux" | "prn" | "nul")
                && !stem.starts_with("com1")
                && !stem.starts_with("lpt1"),
            "reserved name"
        );
    }
    ensure!(
        !name.is_empty()
            && name.len() <= 240
            && name.split('/').all(|part| !part.is_empty()
                && !part.starts_with('.')
                && !part.ends_with('.')
                && part
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))),
        "unsafe relative path"
    );
    ensure!(
        ![
            "secret",
            "credential",
            "password",
            "token",
            "cookie",
            "id_rsa",
            "id_ed25519",
            "kubeconfig",
            ".pem",
            ".key",
            ".p12",
            ".pfx",
            "auth.json",
            "netrc",
            "private_key"
        ]
        .iter()
        .any(|p| lower.contains(p))
            && !c.exclude.iter().any(|p| lower.contains(&p.to_lowercase())),
        "path excluded by policy"
    );
    let mut path = root.to_owned();
    for part in name.split('/') {
        path.push(part);
        match path.symlink_metadata() {
            Ok(meta) => {
                ensure!(
                    !meta.is_symlink() && path.canonicalize()?.starts_with(root),
                    "links forbidden"
                );
                #[cfg(unix)]
                {
                    use std::os::unix::fs::MetadataExt;
                    ensure!(!meta.is_file() || meta.nlink() == 1, "hard links forbidden");
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(e) => return Err(e.into()),
        }
    }
    Ok(path)
}
fn valid(data: &str) -> bool {
    let lf = data.replace("\r\n", "\n");
    clean(&lf) == lf
}
fn read(path: &Path) -> Result<Option<String>> {
    if !path.try_exists()? {
        return Ok(None);
    }
    ensure!(path.is_file(), "regular files only");
    let mut options = fs::OpenOptions::new();
    options.read(true);
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    let file = options.open(path)?;
    let meta = file.metadata()?;
    ensure!(meta.is_file(), "regular files only");
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        ensure!(meta.nlink() == 1, "hard links forbidden");
    }
    let mut data = String::new();
    file.take(32769).read_to_string(&mut data)?;
    ensure!(
        data.len() <= 32768 && valid(&data),
        "file exceeds 32 KiB or contains restricted content"
    );
    Ok(Some(data))
}
// Keep a descriptor for the actual directory across temp creation and rename.
// Each component must still be a real directory when opened.
#[cfg(target_os = "linux")]
fn pin_parent(root: &Path, name: &str) -> Result<(fs::File, PathBuf)> {
    use std::os::{fd::AsRawFd, unix::fs::OpenOptionsExt};
    let open = |p: &Path| {
        fs::OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW)
            .open(p)
    };
    let mut dir = open(root)?;
    let mut parts = name.split('/').peekable();
    while let Some(part) = parts.next() {
        let next = PathBuf::from(format!("/proc/self/fd/{}", dir.as_raw_fd())).join(part);
        if parts.peek().is_none() {
            return Ok((dir, next));
        }
        dir = open(&next)?;
    }
    anyhow::bail!("missing path")
}
fn git(root: &Path, args: &[&str], paths: &[String]) -> String {
    #[cfg(unix)]
    let binary = "/usr/bin/git";
    #[cfg(not(unix))]
    let binary = "git";
    Command::new(binary)
        .env("GIT_ALLOW_PROTOCOL", "")
        .env("GIT_NO_LAZY_FETCH", "1")
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .current_dir(root)
        .args([
            "--no-optional-locks",
            "-c",
            "core.fsmonitor=false",
            "--literal-pathspecs",
        ])
        .args(args)
        .args(paths)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| limit(&clean(&String::from_utf8_lossy(&o.stdout)), 2048))
        .unwrap_or_else(|| "unavailable".into())
}
impl Files {
    pub fn capture(root: &Path, c: &Config) -> Result<Self> {
        ensure!(c.files.len() <= 32, "select at most 32 files");
        let mut snap = Self::default();
        let mut bytes = 0;
        for name in &c.files {
            ensure!(
                !snap.base.keys().any(|n| n.eq_ignore_ascii_case(name)),
                "duplicate path"
            );
            let path = checked(root, name, c)?;
            ensure!(path.parent().is_some_and(Path::is_dir), "parent must exist");
            let data = read(&path)?;
            bytes += data.as_ref().map_or(0, String::len);
            ensure!(bytes <= 65536, "context exceeds 64 KiB");
            snap.base.insert(name.clone(), data);
        }
        snap.git = git(root, &["rev-parse", "--verify", "HEAD"], &[]);
        if !c.files.is_empty() {
            snap.git += &git(root, &["ls-files", "--stage", "--"], &c.files)
        }
        Ok(snap)
    }
    pub fn content(&self, name: &str) -> Option<&str> {
        self.proposed
            .get(name)
            .or_else(|| self.base.get(name)?.as_ref())
            .map(String::as_str)
    }
    pub fn stage(&self) -> Result<tempfile::TempDir> {
        let tmp = tempfile::tempdir()?;
        for name in self.base.keys() {
            if let Some(text) = self.content(name) {
                let path = tmp.path().join(name);
                fs::create_dir_all(path.parent().unwrap())?;
                fs::write(path, text)?
            }
        }
        Ok(tmp)
    }
    pub fn collect(&mut self, root: &Path, c: &Config, response: &str) -> Result<()> {
        let root = root.canonicalize()?;
        let mut updates = BTreeMap::new();
        for name in self.base.keys() {
            let data = read(&checked(&root, name, c)?)?;
            ensure!(
                data.is_some() || self.content(name).is_none(),
                "deletion requires reconciliation"
            );
            if let Some(data) = data {
                updates.insert(name.clone(), data);
            }
        }
        // File extraction never interprets proposed operations as shell text.
        let trimmed = response.trim();
        let json = trimmed
            .strip_prefix("```json")
            .and_then(|s| s.strip_suffix("```"))
            .unwrap_or(trimmed);
        let parsed = serde_json::from_str::<serde_json::Value>(json);
        ensure!(
            !json.trim_start().starts_with('{')
                || !json.contains("\"tropical_files\"")
                || parsed.is_ok(),
            "malformed proposal"
        );
        if let Ok(obj) = parsed
            && let Some(files) = obj.get("tropical_files")
        {
            let changes: BTreeMap<String, String> = serde_json::from_value(files.clone())
                .map_err(|_| anyhow::anyhow!("invalid proposal format"))?;
            for (name, data) in changes {
                ensure!(
                    self.base.contains_key(&name) && data.len() <= 32768 && valid(&data),
                    "invalid proposed edit"
                );
                updates.insert(name, data);
            }
        }
        ensure!(
            updates.values().map(String::len).sum::<usize>() <= 65536,
            "edits exceed 64 KiB"
        );
        updates.retain(|name, text| self.base[name].as_ref() != Some(text));
        self.proposed = updates;
        Ok(())
    }
    pub fn diff(&self) -> String {
        self.proposed
            .iter()
            .map(|(name, text)| {
                TextDiff::from_lines(self.base[name].as_deref().unwrap_or(""), text)
                    .unified_diff()
                    .header(&format!("a/{name}"), &format!("b/{name}"))
                    .to_string()
            })
            .collect()
    }
    pub fn approval(&self) -> Result<String> {
        Ok(blake3::hash(&serde_json::to_vec(self)?)
            .to_hex()
            .to_string())
    }
    pub fn apply(&self, root: &Path, c: &Config, name: &str, approval: &str) -> Result<()> {
        ensure!(
            approval == self.approval()?,
            "review the current diff before approval"
        );
        let text = self.proposed.get(name).context("no proposal for path")?;
        ensure!(c.files.iter().any(|s| s == name), "no longer selected");
        Self::replace(
            root,
            c,
            &crate::Revision {
                path: name.into(),
                before: self.base[name].clone(),
                after: Some(text.clone()),
                undo: false,
            },
        )
    }
    pub fn selected(root: &Path, c: &Config, name: &str) -> Result<Option<String>> {
        ensure!(c.files.iter().any(|s| s == name), "no longer selected");
        read(&checked(root, name, c)?)
    }
    // Compare raw working bytes to both Git objects without filters, difftools or hooks.
    pub fn pristine(&self, root: &Path, name: &str) -> bool {
        let paths = &[name.to_owned()];
        let index = git(root, &["ls-files", "--stage", "--"], paths);
        let head = git(root, &["ls-tree", "HEAD", "--"], paths);
        if self.base[name].is_none() {
            return index.is_empty()
                && (head.is_empty()
                    || (head == "unavailable"
                        && git(root, &["rev-parse", "--verify", "HEAD"], &[]) == "unavailable"));
        }
        let hash = git(root, &["hash-object", "--no-filters", "--"], paths);
        let hash = hash.trim();
        ["100644", "100755"].iter().any(|mode| {
            index == format!("{mode} {hash} 0\t{name}\n")
                && head == format!("{mode} blob {hash}\t{name}\n")
        })
    }
    pub fn replace(root: &Path, c: &Config, rev: &crate::Revision) -> Result<()> {
        let name = &rev.path;
        ensure!(c.files.contains(name), "no longer selected");
        let original = checked(root, name, c)?;
        #[cfg(target_os = "linux")]
        let (_parent, path) = pin_parent(root, name)?;
        #[cfg(not(target_os = "linux"))]
        let path = original.clone();
        let Some(text) = &rev.after else {
            ensure!(
                rev.undo && rev.before.is_some() && read(&path)? == rev.before,
                "changed, refusing removal"
            );
            fs::remove_file(path)?;
            return Ok(());
        };
        ensure!(valid(text) && text.len() <= 32768, "invalid edit");
        let mut temp = tempfile::NamedTempFile::new_in(path.parent().unwrap())?;
        temp.write_all(text.as_bytes())?;
        temp.as_file().sync_all()?;
        let current = read(&path)?;
        ensure!(
            current == rev.before && checked(root, name, c)? == original,
            "base changed, refusing overwrite"
        );
        if current.is_some() {
            temp.as_file()
                .set_permissions(path.metadata()?.permissions())?;
            temp.persist(path)?;
        } else {
            temp.persist_noclobber(path)?;
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn paths_and_windows_text() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().canonicalize().unwrap();
        let c = Config::default();
        for name in [
            "../outside",
            "private.rs",
            "auth.json",
            ".hidden",
            "a//b",
            "C:/a",
            "NUL",
            "a\\b",
            "x.pem",
        ] {
            assert!(checked(&root, name, &c).is_err(), "{name}")
        }
        assert!(valid("line\r\n"));
        assert!(!valid("line\x1b"));
    }
    #[cfg(unix)]
    #[test]
    fn link_escape() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().canonicalize().unwrap();
        std::os::unix::fs::symlink("/tmp", root.join("link")).unwrap();
        assert!(checked(&root, "link/a", &Config::default()).is_err());
    }
}
