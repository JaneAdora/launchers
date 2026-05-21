//! 1Password items via the `op` CLI (the ~/.local/bin/op wrapper, skai-agent-v2
//! token). `op item list --format=json` returns an array; we keep id/title/vault.
//! Secrets are fetched on demand and never cached or logged.
use serde::Deserialize;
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

/// Parse `op item list --format=json` output.
pub fn parse_items(json: &str) -> Vec<Item> {
    let raw: Vec<RawItem> = serde_json::from_str(json).unwrap_or_default();
    raw.into_iter()
        .map(|r| Item { id: r.id, title: r.title, vault: r.vault.name })
        .collect()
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
}

pub fn list() -> Vec<Item> {
    let o = Command::new("op").args(["item", "list", "--format=json"]).output();
    match o {
        Ok(o) if o.status.success() => parse_items(&String::from_utf8_lossy(&o.stdout)),
        _ => Vec::new(),
    }
}

/// Fetch a single field (e.g. "password") for an item, revealed. Returns empty on error.
pub fn field(item_id: &str, field: &str) -> String {
    let o = Command::new("op")
        .args(["item", "get", item_id, "--fields", field, "--reveal"])
        .output();
    match o {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).trim().to_string(),
        _ => String::new(),
    }
}
