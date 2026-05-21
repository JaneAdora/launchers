//! 1Password items via the `op` CLI. We resolve `op` to an absolute path and
//! NEVER call it as bare `op` (see `op_bin`): this launcher was once installed
//! to `~/.local/bin/op`, so `Command::new("op")` re-invoked the launcher itself
//! and fork-bombed the machine into OOM. `op item list --format=json` returns an
//! array; we keep id/title/vault. Secrets are fetched on demand, never cached.
use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub id: String,
    pub title: String,
    pub vault: String,
}

#[derive(Deserialize)]
struct RawItem {
    id: String,
    title: String,
    #[serde(default)]
    vault: RawVault,
}
#[derive(Deserialize, Default)]
struct RawVault {
    #[serde(default)]
    name: String,
}

/// Resolve the 1Password CLI to invoke, by absolute path, never as bare `op`.
///
/// History (2026-05-20): this launcher shipped a cargo bin target named `op` and
/// `install.sh` copied it to `~/.local/bin/op`, ahead of /usr/bin on PATH. The
/// old `Command::new("op")` then resolved to the launcher itself; every launch
/// spawned and blocked on another copy, ~16.8k hung processes -> OOM -> hard
/// hang. To make self-recursion impossible we (a) prefer absolute candidates and
/// (b) skip any candidate that canonicalizes to this very executable. The
/// `~/.local/bin/op` wrapper injects the skai-agent-v2 token, so we try it first,
/// then fall back to the real CLI at /usr/bin/op.
fn op_bin() -> PathBuf {
    let self_exe = std::env::current_exe()
        .ok()
        .and_then(|p| std::fs::canonicalize(p).ok());
    let is_self = |p: &Path| match (&self_exe, std::fs::canonicalize(p).ok()) {
        (Some(me), Some(cand)) => *me == cand,
        _ => false,
    };
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(home) = std::env::var_os("HOME") {
        candidates.push(Path::new(&home).join(".local/bin/op"));
    }
    candidates.push(PathBuf::from("/usr/bin/op"));
    candidates
        .into_iter()
        .find(|p| p.is_file() && !is_self(p))
        // Even if nothing matched, return an absolute path (which simply fails to
        // run) rather than bare `op`, so we never risk recursing into ourselves.
        .unwrap_or_else(|| PathBuf::from("/usr/bin/op"))
}

/// Parse `op item list --format=json` output.
pub fn parse_items(json: &str) -> Vec<Item> {
    let raw: Vec<RawItem> = serde_json::from_str(json).unwrap_or_default();
    raw.into_iter()
        .map(|r| Item { id: r.id, title: r.title, vault: r.vault.name })
        .collect()
}

pub fn list() -> Vec<Item> {
    let o = Command::new(op_bin()).args(["item", "list", "--format=json"]).output();
    match o {
        Ok(o) if o.status.success() => parse_items(&String::from_utf8_lossy(&o.stdout)),
        _ => Vec::new(),
    }
}

/// Fetch a single field (e.g. "password") for an item, revealed. Returns empty on error.
pub fn field(item_id: &str, field: &str) -> String {
    let o = Command::new(op_bin())
        .args(["item", "get", item_id, "--fields", field, "--reveal"])
        .output();
    match o {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).trim().to_string(),
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_items() {
        let json = r#"[{"id":"abc","title":"GitHub","vault":{"name":"Dev"}},
                       {"id":"def","title":"Email","vault":{"name":"Work"}}]"#;
        let items = parse_items(json);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0], Item { id: "abc".into(), title: "GitHub".into(), vault: "Dev".into() });
    }

    #[test]
    fn bad_json_is_empty() {
        assert!(parse_items("not json").is_empty());
        assert!(parse_items("[]").is_empty());
    }

    #[test]
    fn op_bin_is_absolute_and_never_self() {
        let bin = op_bin();
        assert!(bin.is_absolute(), "op binary must be absolute, got {bin:?}");
        if let Ok(me) = std::env::current_exe() {
            assert_ne!(
                std::fs::canonicalize(&bin).ok(),
                std::fs::canonicalize(&me).ok(),
                "op binary must never resolve to this executable"
            );
        }
    }
}
