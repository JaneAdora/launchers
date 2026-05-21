mod source;
mod app;

use launcher_core::summary::{wants_summary, Summary};

/// op is palette-only in glance (no card), but it still answers --summary --json
/// for consistency. It emits ONLY a count — never item titles or secrets.
fn build_summary(items: &[source::Item]) -> Summary {
    Summary::new("1p", format!("{} items", items.len()), Vec::new(), items.len())
}

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if wants_summary(&args) {
        println!("{}", build_summary(&source::list()).emit_json());
        return Ok(());
    }
    app::run()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::Item;
    #[test]
    fn summary_is_count_only() {
        let items = vec![Item { id: "1".into(), title: "secretish".into(), vault: "V".into() }];
        let s = build_summary(&items);
        assert_eq!(s.headline, "1 items");
        assert!(s.items.is_empty(), "must not leak titles");
    }
}
