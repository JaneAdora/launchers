//! OSC 52 clipboard escape with a hard 4 KiB pre-base64 cap (Termux pty limit).
use base64::Engine;

pub const OSC52_CAP: usize = 4096;

/// Build the OSC 52 escape sequence for `data`. Returns (sequence, truncated).
/// Caps the raw bytes at OSC52_CAP before base64 to stay under Termux/Blink limits.
pub fn osc52_sequence(data: &str) -> (String, bool) {
    // Back off to a char boundary so we never split a UTF-8 codepoint.
    let mut end = data.len().min(OSC52_CAP);
    while end > 0 && !data.is_char_boundary(end) {
        end -= 1;
    }
    let truncated = end < data.len();
    let b64 = base64::engine::general_purpose::STANDARD.encode(&data.as_bytes()[..end]);
    (format!("\x1b]52;c;{b64}\x07"), truncated)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_input_not_truncated() {
        let (seq, truncated) = osc52_sequence("hello");
        assert!(!truncated);
        assert!(seq.starts_with("\x1b]52;c;"));
        assert!(seq.ends_with('\x07'));
    }

    #[test]
    fn long_input_truncated_at_cap() {
        let big = "a".repeat(OSC52_CAP + 100);
        let (_seq, truncated) = osc52_sequence(&big);
        assert!(truncated);
    }

    #[test]
    fn never_splits_a_codepoint() {
        // Multibyte chars (4 bytes each) well past the cap force the char-boundary backoff.
        let input = "🌙".repeat(2000);
        let (seq, truncated) = osc52_sequence(&input);
        assert!(truncated);
        // Pull the base64 payload out of "\x1b]52;c;<b64>\x07".
        let b64 = seq
            .strip_prefix("\x1b]52;c;")
            .and_then(|s| s.strip_suffix('\x07'))
            .expect("OSC 52 framing present");
        let decoded = base64::engine::general_purpose::STANDARD
            .decode(b64)
            .expect("payload is valid base64");
        // The emitted bytes must be valid UTF-8 (no split codepoint)...
        let decoded_str = std::str::from_utf8(&decoded).expect("decoded bytes are valid UTF-8");
        // ...and a prefix of the original input.
        assert!(input.starts_with(decoded_str));
    }
}
