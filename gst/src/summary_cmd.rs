//! Builds the gst Summary envelope from discovered repos (no TUI).
use crate::source::Repo;
use launcher_core::summary::Summary;

pub fn build_summary(repos: &[Repo]) -> Summary {
    let dirty: Vec<&Repo> = repos.iter().filter(|r| r.dirty > 0).collect();
    let headline = format!("{} dirty", dirty.len());
    let items: Vec<String> = dirty
        .iter()
        .take(3)
        .map(|r| format!("{} ({})", r.name, r.dirty))
        .collect();
    Summary::new("gst", headline, items, repos.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn summarizes_dirty_repos() {
        let repos = vec![
            Repo { path: PathBuf::from("/x/a"), name: "a".into(), dirty: 3 },
            Repo { path: PathBuf::from("/x/b"), name: "b".into(), dirty: 0 },
        ];
        let s = build_summary(&repos);
        assert_eq!(s.headline, "1 dirty");
        assert_eq!(s.count, 2);
        assert_eq!(s.items, vec!["a (3)".to_string()]);
    }
}
