//! RAII terminal setup/teardown so raw mode + alt screen are always restored,
//! even when the event loop returns early via `?`.
use crossterm::terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen};
use std::io::Stdout;

pub struct TerminalGuard;

impl TerminalGuard {
    /// Enter raw mode + alternate screen. Restored on drop.
    pub fn enter() -> anyhow::Result<Self> {
        enable_raw_mode()?;
        crossterm::execute!(std::io::stdout(), EnterAlternateScreen)?;
        Ok(Self)
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = crossterm::execute!(std::io::stdout(), LeaveAlternateScreen);
        let _ = disable_raw_mode();
    }
}

/// Convenience: a ratatui Terminal over the crossterm backend on stdout.
pub fn terminal() -> anyhow::Result<ratatui::Terminal<ratatui::backend::CrosstermBackend<Stdout>>> {
    Ok(ratatui::Terminal::new(ratatui::backend::CrosstermBackend::new(std::io::stdout()))?)
}
