//! Repo discovery and git status/log parsing. Pure functions are unit-tested;
//! the actual `git` subprocess calls are thin wrappers around them.
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq)]
pub struct Commit {
    pub sha: String,
    pub subject: String,
}

#[derive(Debug, Clone)]
pub struct Repo {
    pub path: PathBuf,
    pub name: String,
    pub dirty: usize,
}

/// Count changed entries from `git status --porcelain` output.
pub fn parse_porcelain(out: &str) -> usize {
    out.lines().filter(|l| !l.trim().is_empty()).count()
}

/// Parse `git log --format=%h %s` output into commits.
pub fn parse_log(out: &str) -> Vec<Commit> {
    out.lines()
        .filter_map(|l| l.split_once(' '))
        .map(|(sha, subject)| Commit { sha: sha.to_string(), subject: subject.to_string() })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_dirty_entries() {
        let out = " M src/main.rs\n?? new.txt\n";
        assert_eq!(parse_porcelain(out), 2);
        assert_eq!(parse_porcelain(""), 0);
    }

    #[test]
    fn parses_log_lines() {
        let out = "a1b2c3 weather: wrap forecast\n9f8e7d commits: heatmap fill\n";
        let c = parse_log(out);
        assert_eq!(c.len(), 2);
        assert_eq!(c[0], Commit { sha: "a1b2c3".into(), subject: "weather: wrap forecast".into() });
    }
}

use std::process::Command;

/// Roots to scan for repos: $WT_ROOTS (colon-list) else ~/projects + ~/Projects.
pub fn roots() -> Vec<PathBuf> {
    if let Ok(s) = std::env::var("WT_ROOTS") {
        return s.split(':').filter(|x| !x.is_empty()).map(PathBuf::from).collect();
    }
    let home = dirs::home_dir().unwrap_or_default();
    vec![home.join("projects"), home.join("Projects")]
}

pub fn discover_repos() -> Vec<Repo> {
    let mut out = Vec::new();
    for root in roots() {
        let Ok(entries) = std::fs::read_dir(&root) else { continue };
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() && p.join(".git").exists() {
                let name = p.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                let dirty = git_dirty(&p);
                out.push(Repo { path: p, name, dirty });
            }
        }
    }
    out.sort_by(|a, b| b.dirty.cmp(&a.dirty).then(a.name.cmp(&b.name)));
    out
}

fn git_dirty(repo: &std::path::Path) -> usize {
    let o = Command::new("git").arg("-C").arg(repo).args(["status", "--porcelain"]).output();
    match o {
        Ok(o) if o.status.success() => parse_porcelain(&String::from_utf8_lossy(&o.stdout)),
        _ => 0,
    }
}

pub fn recent_commits(repo: &std::path::Path, n: usize) -> Vec<Commit> {
    let o = Command::new("git")
        .arg("-C").arg(repo)
        .args(["log", &format!("-{n}"), "--format=%h %s", "--no-merges"])
        .output();
    match o {
        Ok(o) if o.status.success() => parse_log(&String::from_utf8_lossy(&o.stdout)),
        _ => Vec::new(),
    }
}
