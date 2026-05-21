//! Shared JSON envelope every launcher emits for glance cards via `--summary --json`.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Summary {
    pub launcher: String,
    pub headline: String,
    pub items: Vec<String>,
    pub count: usize,
}

impl Summary {
    pub fn new(launcher: &str, headline: impl Into<String>, items: Vec<String>, count: usize) -> Self {
        Self { launcher: launcher.to_string(), headline: headline.into(), items, count }
    }
    pub fn emit_json(&self) -> String {
        serde_json::to_string(self).expect("Summary serializes")
    }
}

/// True when invoked as `<bin> --summary --json` (order-independent).
pub fn wants_summary(args: &[String]) -> bool {
    args.iter().any(|a| a == "--summary") && args.iter().any(|a| a == "--json")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips() {
        let s = Summary::new("gst", "3 dirty", vec!["a1 wip".into()], 16);
        let json = s.emit_json();
        let back: Summary = serde_json::from_str(&json).unwrap();
        assert_eq!(s, back);
    }

    #[test]
    fn detects_summary_flags() {
        assert!(wants_summary(&["--summary".into(), "--json".into()]));
        assert!(wants_summary(&["--json".into(), "--summary".into()]));
        assert!(!wants_summary(&["--summary".into()]));
        assert!(!wants_summary(&[]));
    }
}
