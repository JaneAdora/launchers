mod source;
mod app;

use launcher_core::summary::{wants_summary, Summary};

/// Card summary: a short, one-line, truncated preview of the most recent entry,
/// plus the entry count. Set CLIP_CARD_HIDE=1 to suppress content (count only) —
/// the clipboard can hold secrets and this card is always-on in glance.
fn build_summary(entries: &[source::Entry]) -> Summary {
    let hide = std::env::var("CLIP_CARD_HIDE").map(|v| v == "1").unwrap_or(false);
    let headline = match entries.first() {
        _ if hide => format!("{} entries", entries.len()),
        Some(e) => {
            let mut p: String = e.preview.chars().take(24).collect();
            if e.preview.chars().count() > 24 { p.push('…'); }
            p
        }
        None => "empty".to_string(),
    };
    Summary::new("clip", headline, Vec::new(), entries.len())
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
    use crate::source::Entry;

    fn e(id: &str, prev: &str) -> Entry { Entry { id: id.into(), preview: prev.into(), raw: format!("{id}\t{prev}") } }

    #[test]
    fn headline_is_truncated_preview() {
        let s = build_summary(&[e("1", "short")]);
        assert_eq!(s.headline, "short");
        assert_eq!(s.count, 1);
    }

    #[test]
    fn empty_history() {
        let s = build_summary(&[]);
        assert_eq!(s.headline, "empty");
        assert_eq!(s.count, 0);
    }
}
