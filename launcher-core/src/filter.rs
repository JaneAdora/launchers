//! Case-insensitive subsequence matching for list filtering.

/// True if every char of `query` appears in `haystack` in order (subsequence).
pub fn fuzzy_match(haystack: &str, query: &str) -> bool {
    if query.is_empty() {
        return true;
    }
    let h = haystack.to_lowercase();
    let mut hay = h.chars();
    query
        .to_lowercase()
        .chars()
        .all(|qc| hay.any(|hc| hc == qc))
}

/// Indices of `items` (mapped to a string via `key`) that match `query`.
pub fn filter_indices<T>(items: &[T], query: &str, key: impl Fn(&T) -> &str) -> Vec<usize> {
    items
        .iter()
        .enumerate()
        .filter(|(_, it)| fuzzy_match(key(it), query))
        .map(|(i, _)| i)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subsequence_matches() {
        assert!(fuzzy_match("launchers-design.md", "lnchdsg"));
        assert!(fuzzy_match("Cargo.toml", "cargo"));
        assert!(!fuzzy_match("abc", "xyz"));
    }

    #[test]
    fn empty_query_matches_all() {
        assert!(fuzzy_match("anything", ""));
    }

    #[test]
    fn filters_indices() {
        let v = vec!["alpha", "beta", "gamma"];
        assert_eq!(filter_indices(&v, "a", |s| s), vec![0, 1, 2]);
        assert_eq!(filter_indices(&v, "be", |s| s), vec![1]);
    }
}
