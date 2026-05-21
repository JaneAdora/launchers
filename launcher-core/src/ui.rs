//! Mobile-first single-column layout helpers + footer with transient toast.
use crate::theme;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::Frame;
use std::time::{Duration, Instant};

/// Split `area` into (header line, body, footer line). Single column always.
pub fn three_row(area: Rect) -> [Rect; 3] {
    let c = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Min(0), Constraint::Length(1)])
        .split(area);
    [c[0], c[1], c[2]]
}

/// How long a toast stays visible before it expires.
const TOAST_TTL: Duration = Duration::from_secs(3);

/// A footer keymap line plus an optional toast that expires after 3s.
pub struct Toast {
    msg: Option<(String, Instant)>,
}
impl Toast {
    pub fn new() -> Self { Self { msg: None } }
    pub fn set(&mut self, m: impl Into<String>) { self.msg = Some((m.into(), Instant::now())); }
    pub fn active(&self) -> Option<&str> {
        match &self.msg {
            Some((m, t)) if t.elapsed() < TOAST_TTL => Some(m),
            _ => None,
        }
    }
}
impl Default for Toast { fn default() -> Self { Self::new() } }

pub fn render_footer(f: &mut Frame, area: Rect, keys: &str, toast: &Toast) {
    let line = match toast.active() {
        Some(m) => Line::from(vec![Span::styled(m.to_string(), theme::header())]),
        None => Line::from(vec![Span::styled(keys.to_string(), theme::dim())]),
    };
    f.render_widget(Paragraph::new(line), area);
}
