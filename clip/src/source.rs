//! Clipboard history via `cliphist`. `cliphist list` emits one entry per line as
//! "<id>\t<preview>"; `cliphist decode <id>` returns the full content; deleting
//! pipes the original list line back to `cliphist delete`.
use std::process::{Command, Stdio};
use std::io::Write;

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub id: String,
    pub preview: String,
    pub raw: String, // the full original "id\tpreview" line, needed for delete
}

/// Parse `cliphist list` output into entries (most-recent first, as cliphist emits).
pub fn parse_list(out: &str) -> Vec<Entry> {
    out.lines()
        .filter(|l| !l.is_empty())
        .filter_map(|l| {
            let (id, preview) = l.split_once('\t')?;
            Some(Entry { id: id.to_string(), preview: preview.to_string(), raw: l.to_string() })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_id_and_preview() {
        let out = "42\thello world\n7\tmulti  spaces\n";
        let e = parse_list(out);
        assert_eq!(e.len(), 2);
        assert_eq!(e[0], Entry { id: "42".into(), preview: "hello world".into(), raw: "42\thello world".into() });
        assert_eq!(e[1].id, "7");
    }

    #[test]
    fn skips_malformed_lines() {
        let out = "no-tab-here\n9\tok\n\n";
        let e = parse_list(out);
        assert_eq!(e.len(), 1);
        assert_eq!(e[0].id, "9");
    }
}

pub fn list() -> Vec<Entry> {
    let o = Command::new("cliphist").arg("list").output();
    match o {
        Ok(o) if o.status.success() => parse_list(&String::from_utf8_lossy(&o.stdout)),
        _ => Vec::new(),
    }
}

/// Full decoded content for an entry id.
pub fn decode(id: &str) -> String {
    let o = Command::new("cliphist").args(["decode", id]).output();
    match o {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).into_owned(),
        _ => String::new(),
    }
}

/// Delete an entry by piping its original list line to `cliphist delete`.
pub fn delete(raw_line: &str) {
    if let Ok(mut child) = Command::new("cliphist").arg("delete").stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn() {
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(raw_line.as_bytes());
        }
        let _ = child.wait();
    }
}

/// Re-copy text to the Wayland clipboard (best-effort; OSC 52 is handled separately).
pub fn wl_copy(text: &str) {
    if let Ok(mut child) = Command::new("wl-copy").stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn() {
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(text.as_bytes());
        }
        let _ = child.wait();
    }
}
