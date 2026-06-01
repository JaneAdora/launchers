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
        let seq = osc52_sequence(&cmd).sequence;
        let mut out = std::io::stdout();
        let _ = out.write_all(seq.as_bytes());
        let _ = writeln!(out, "{cmd}");
        let _ = out.flush();
    }
}

pub use suite_term::quote::shell_quote;
