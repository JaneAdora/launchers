//! Interactive op: browse 1Password items, copy password (auto-clearing).
use crate::source::{list, secret, Item};
use crossterm::event::{self, Event, KeyCode};
use launcher_core::clipboard::osc52_sequence;
use launcher_core::exit::{finish, RunOutcome};
use launcher_core::filter::filter_indices;
use launcher_core::list::Selection;
use launcher_core::theme;
use launcher_core::tui::{terminal, TerminalGuard};
use launcher_core::ui::{render_footer, three_row, Toast};
use ratatui::backend::CrosstermBackend;
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::{Frame, Terminal};
use std::io::{Stdout, Write};
use std::process::Command;
use std::time::Duration;

const FOOTER: &str = "j/k move  / filter  y copy pw  e reveal  q quit";

struct State {
    items: Vec<Item>,
    visible: Vec<usize>,
    list: Selection,
    query: String,
    searching: bool,
    toast: Toast,
}

impl State {
    fn new() -> Self {
        let items = list();
        let visible: Vec<usize> = (0..items.len()).collect();
        let list = Selection::new(visible.len());
        Self { items, visible, list, query: String::new(), searching: false, toast: Toast::new() }
    }
    fn refilter(&mut self) {
        self.visible = filter_indices(&self.items, &self.query, |i| i.title.as_str());
        self.list.set_len(self.visible.len());
    }
    fn focused(&self) -> Option<&Item> {
        self.list.selected_index().and_then(|i| self.visible.get(i)).map(|&i| &self.items[i])
    }
}

/// Copy to OSC 52 + Wayland clipboard, and schedule a 30s auto-clear of wl clipboard.
fn copy_secret(s: &str) {
    let (seq, _) = osc52_sequence(s);
    let mut out = std::io::stdout();
    let _ = out.write_all(seq.as_bytes());
    let _ = out.flush();
    if let Ok(mut c) = Command::new("wl-copy").stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn() {
        if let Some(mut si) = c.stdin.take() { let _ = si.write_all(s.as_bytes()); }
        let _ = c.wait();
    }
    // Detached best-effort auto-clear (Wayland clipboard only; OSC 52 can't be cleared).
    let _ = Command::new("sh")
        .args(["-c", "sleep 30 && wl-copy --clear"])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn();
}

pub fn run() -> anyhow::Result<()> {
    let outcome = {
        let _guard = TerminalGuard::enter()?;
        let mut term = terminal()?;
        event_loop(&mut term)?
    };
    finish(outcome);
    Ok(())
}

fn event_loop(term: &mut Terminal<CrosstermBackend<Stdout>>) -> anyhow::Result<RunOutcome> {
    let mut state = State::new();
    loop {
        term.draw(|f| draw(f, &mut state))?;
        if !event::poll(Duration::from_millis(200))? { continue; }
        let Event::Key(k) = event::read()? else { continue };
        if state.searching {
            match k.code {
                KeyCode::Esc | KeyCode::Enter => state.searching = false,
                KeyCode::Backspace => { state.query.pop(); state.refilter(); }
                KeyCode::Char(c) => { state.query.push(c); state.refilter(); }
                _ => {}
            }
            continue;
        }
        match k.code {
            KeyCode::Char('q') | KeyCode::Esc => return Ok(RunOutcome::Quit),
            KeyCode::Char('j') | KeyCode::Down => state.list.down(),
            KeyCode::Char('k') | KeyCode::Up => state.list.up(),
            KeyCode::Char('/') => state.searching = true,
            KeyCode::Char('y') => {
                if let Some(it) = state.focused() {
                    let pw = secret(it);
                    if pw.is_empty() { state.toast.set("no password"); }
                    else { copy_secret(&pw); state.toast.set("copied (clears 30s)"); }
                }
            }
            KeyCode::Char('e') => {
                if let Some(it) = state.focused() {
                    let pw = secret(it);
                    state.toast.set(if pw.is_empty() { "no password".into() } else { pw });
                }
            }
            _ => {}
        }
    }
}

fn draw(f: &mut Frame, state: &mut State) {
    let [head, body, foot] = three_row(f.area());
    let title = if state.searching {
        format!(" 1p  /{}", state.query)
    } else {
        format!(" 1p  {} items", state.items.len())
    };
    f.render_widget(Paragraph::new(Line::from(Span::styled(title, theme::header()))), head);

    let height = body.height as usize;
    let offset = state.list.scroll_to_fit(height);
    let highlighted = state.list.selected_index();
    let lines: Vec<Line> = state.visible.iter().enumerate().skip(offset).take(height).map(|(row, &i)| {
        let it = &state.items[i];
        let is_active = highlighted == Some(row);
        let marker = if is_active { "> " } else { "  " };
        let style = if is_active { theme::active_row() } else { theme::dim() };
        Line::from(Span::styled(format!("{marker}{}  ({})", it.title, it.vault), style))
    }).collect();
    f.render_widget(Paragraph::new(lines), body);

    render_footer(f, foot, FOOTER, &state.toast);
}
