//! Rep Cap palette, shared across the suite.
use ratatui::style::{Color, Modifier, Style};

pub const PINK: Color = Color::Rgb(0xe8, 0x8b, 0x9f);
pub const LAVENDER: Color = Color::Rgb(0xc5, 0xa3, 0xff);
pub const MAGENTA: Color = Color::Rgb(0xff, 0x6e, 0xc7);

pub fn header() -> Style {
    Style::default().fg(MAGENTA).add_modifier(Modifier::BOLD)
}
pub fn dim() -> Style {
    Style::default().fg(LAVENDER).add_modifier(Modifier::DIM)
}
pub fn active_row() -> Style {
    Style::default().fg(MAGENTA).add_modifier(Modifier::BOLD)
}
