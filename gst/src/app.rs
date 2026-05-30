//! Interactive gst: list repos (dirty first), filter, act with exit-with-command.
use crate::source::{discover_repos, recent_commits, Repo};
use crossterm::event::{self, Event, KeyCode};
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
use std::io::Stdout;
use std::time::Duration;

const FOOTER: &str = "j/k move  / filter  o cd  y copy sha  q quit";

struct State {
    repos: Vec<Repo>,
    visible: Vec<usize>,
    list: Selection,
    query: String,
    searching: bool,
    toast: Toast,
}

impl State {
    fn new() -> Self {
        let repos = discover_repos();
        let visible: Vec<usize> = (0..repos.len()).collect();
        let list = Selection::new(visible.len());
        Self { repos, visible, list, query: String::new(), searching: false, toast: Toast::new() }
    }
    fn refilter(&mut self) {
        self.visible = filter_indices(&self.repos, &self.query, |r| r.name.as_str());
        self.list.set_len(self.visible.len());
    }
    fn focused(&self) -> Option<&Repo> {
        self.list
            .selected_index()
            .and_then(|i| self.visible.get(i))
            .map(|&i| &self.repos[i])
    }
}

pub fn run() -> anyhow::Result<()> {
    let outcome = {
        let _guard = TerminalGuard::enter()?;
        let mut term = terminal()?;
        event_loop(&mut term)? // guard drops here even on early `?`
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
                KeyCode::Esc => { state.searching = false; }
                KeyCode::Enter => { state.searching = false; }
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
            KeyCode::Char('/') => { state.searching = true; }
            KeyCode::Char('o') => {
                if let Some(r) = state.focused() {
                    return Ok(RunOutcome::PrintAndExit(format!(
                        "cd {}",
                        launcher_core::exit::shell_quote(&r.path.display().to_string())
                    )));
                }
            }
            KeyCode::Char('y') => {
                if let Some(r) = state.focused() {
                    if let Some(c) = recent_commits(&r.path, 1).first() {
                        return Ok(RunOutcome::PrintAndExit(c.sha.clone()));
                    }
                }
            }
            _ => {}
        }
    }
}

fn draw(f: &mut Frame, state: &mut State) {
    let [head, body, foot] = three_row(f.area());
    let title = if state.searching {
        format!(" gst  /{}", state.query)
    } else {
        format!(" gst  {} repos", state.repos.len())
    };
    f.render_widget(Paragraph::new(Line::from(Span::styled(title, theme::header()))), head);

    let height = body.height as usize;
    let offset = state.list.scroll_to_fit(height);
    let highlighted = state.list.selected_index();
    let lines: Vec<Line> = state
        .visible
        .iter()
        .enumerate()
        .skip(offset)
        .take(height)
        .map(|(row, &i)| {
            let r = &state.repos[i];
            let is_active = highlighted == Some(row);
            let marker = if is_active { "> " } else { "  " };
            let style = if is_active { theme::active_row() } else { theme::dim() };
            Line::from(vec![Span::styled(
                format!("{marker}{}  {} dirty", r.name, r.dirty),
                style,
            )])
        })
        .collect();
    f.render_widget(Paragraph::new(lines), body);

    render_footer(f, foot, FOOTER, &state.toast);
}
