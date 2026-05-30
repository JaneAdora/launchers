//! Exit-with-command plumbing. PrintAndExit writes the command to stdout AND
//! copies it via OSC 52 (belt-and-suspenders), so `eval "$(launcher)"` works
//! and the command is also on the clipboard.
use crate::clipboard::osc52_sequence;
use std::io::Write;

pub enum RunOutcome {
    Quit,
    PrintAndExit(String),
}

/// Call AFTER terminal raw mode is disabled and the alt screen is left.
pub fn finish(outcome: RunOutcome) {
    if let RunOutcome::PrintAndExit(cmd) = outcome {
        let (seq, _truncated) = osc52_sequence(&cmd);
        let mut out = std::io::stdout();
        let _ = out.write_all(seq.as_bytes());
        let _ = writeln!(out, "{cmd}");
        let _ = out.flush();
    }
}

/// Shell-quote a path/argument for an emitted `eval "$(launcher)"` command.
/// Shell-safe strings stay bare; anything with metacharacters (spaces, `;`, `$`,
/// backticks, ...) is single-quoted so a directory name can't inject commands.
pub fn shell_quote(s: &str) -> String {
    let safe = !s.is_empty()
        && s.chars().all(|c| {
            c.is_alphanumeric()
                || matches!(c, '/' | '_' | '-' | '.' | '+' | '~' | ',' | ':' | '@' | '%')
        });
    if safe {
        s.to_string()
    } else {
        format!("'{}'", s.replace('\'', "'\\''"))
    }
}

#[cfg(test)]
mod tests {
    use super::shell_quote;

    #[test]
    fn plain_path_stays_bare() {
        assert_eq!(shell_quote("/home/jane/projects/wt"), "/home/jane/projects/wt");
    }

    #[test]
    fn space_is_quoted() {
        assert_eq!(shell_quote("/home/jane/My Repo"), "'/home/jane/My Repo'");
    }

    #[test]
    fn injection_is_neutralized() {
        assert_eq!(shell_quote("foo; rm -rf ~"), "'foo; rm -rf ~'");
    }

    #[test]
    fn apostrophe_is_escaped() {
        assert_eq!(shell_quote("/a/b's"), "'/a/b'\\''s'");
    }
}
