//! Interactive clip: browse clipboard history, paste/recopy/delete.
use crate::source::{decode, delete, list, wl_copy, Entry};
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
use std::time::Duration;

const FOOTER: &str = "j/k move  / filter  ⏎ paste  y recopy  d delete  q quit";

struct State {
    entries: Vec<Entry>,
    visible: Vec<usize>,
    list: Selection,
    query: String,
    searching: bool,
    toast: Toast,
}

impl State {
    fn new() -> Self {
        let entries = list();
        let visible: Vec<usize> = (0..entries.len()).collect();
        let list = Selection::new(visible.len());
        Self { entries, visible, list, query: String::new(), searching: false, toast: Toast::new() }
    }
    fn refilter(&mut self) {
        self.visible = filter_indices(&self.entries, &self.query, |e| e.preview.as_str());
        self.list.set_len(self.visible.len());
    }
    fn focused(&self) -> Option<&Entry> {
        self.list.selected_index().and_then(|i| self.visible.get(i)).map(|&i| &self.entries[i])
    }
    fn reload(&mut self) {
        self.entries = list();
        self.refilter();
    }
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
            KeyCode::Enter => {
                if let Some(e) = state.focused() {
                    return Ok(RunOutcome::PrintAndExit(decode(&e.id)));
                }
            }
            KeyCode::Char('y') => {
                if let Some(e) = state.focused() {
                    let content = decode(&e.id);
                    let seq = osc52_sequence(&content).sequence;
                    let mut out = std::io::stdout();
                    let _ = out.write_all(seq.as_bytes());
                    let _ = out.flush();
                    wl_copy(&content);
                    state.toast.set("recopied");
                }
            }
            KeyCode::Char('d') => {
                if let Some(e) = state.focused() {
                    let raw = e.raw.clone();
                    delete(&raw);
                    state.reload();
                    state.toast.set("deleted");
                }
            }
            _ => {}
        }
    }
}

fn draw(f: &mut Frame, state: &mut State) {
    let [head, body, foot] = three_row(f.area());
    let title = if state.searching {
        format!(" clip  /{}", state.query)
    } else {
        format!(" clip  {} entries", state.entries.len())
    };
    f.render_widget(Paragraph::new(Line::from(Span::styled(title, theme::header()))), head);

    let height = body.height as usize;
    let offset = state.list.scroll_to_fit(height);
    let highlighted = state.list.selected_index();
    let lines: Vec<Line> = state.visible.iter().enumerate().skip(offset).take(height).map(|(row, &i)| {
        let e = &state.entries[i];
        let is_active = highlighted == Some(row);
        let marker = if is_active { "> " } else { "  " };
        let style = if is_active { theme::active_row() } else { theme::dim() };
        let preview: String = e.preview.chars().take(60).collect();
        Line::from(Span::styled(format!("{marker}{preview}"), style))
    }).collect();
    f.render_widget(Paragraph::new(lines), body);

    render_footer(f, foot, FOOTER, &state.toast);
}
