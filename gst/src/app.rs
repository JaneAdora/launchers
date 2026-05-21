//! Interactive gst: list repos (dirty first), filter, act with exit-with-command.
use crate::source::{discover_repos, recent_commits, Repo};
use crossterm::event::{self, Event, KeyCode};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen};
use launcher_core::exit::{finish, RunOutcome};
use launcher_core::filter::filter_indices;
use launcher_core::list::Selection;
use launcher_core::theme;
use launcher_core::ui::{render_footer, three_row, Toast};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::Frame;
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
        self.visible.get(self.list.selected).map(|&i| &self.repos[i])
    }
}

pub fn run() -> anyhow::Result<()> {
    enable_raw_mode()?;
    let mut stdout = std::io::stdout();
    crossterm::execute!(stdout, EnterAlternateScreen)?;
    let backend = ratatui::backend::CrosstermBackend::new(stdout);
    let mut term = ratatui::Terminal::new(backend)?;
    let mut state = State::new();
    let mut outcome = RunOutcome::Quit;

    loop {
        term.draw(|f| draw(f, &state))?;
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
            KeyCode::Char('q') | KeyCode::Esc => break,
            KeyCode::Char('j') | KeyCode::Down => state.list.down(),
            KeyCode::Char('k') | KeyCode::Up => state.list.up(),
            KeyCode::Char('/') => { state.searching = true; }
            KeyCode::Char('o') => {
                if let Some(r) = state.focused() {
                    outcome = RunOutcome::PrintAndExit(format!("cd {}", r.path.display()));
                    break;
                }
            }
            KeyCode::Char('y') => {
                if let Some(r) = state.focused() {
                    if let Some(c) = recent_commits(&r.path, 1).first() {
                        outcome = RunOutcome::PrintAndExit(c.sha.clone());
                        break;
                    }
                }
            }
            _ => {}
        }
    }

    crossterm::execute!(std::io::stdout(), LeaveAlternateScreen)?;
    disable_raw_mode()?;
    finish(outcome);
    Ok(())
}

fn draw(f: &mut Frame, state: &State) {
    let [head, body, foot] = three_row(f.area());
    let title = if state.searching {
        format!(" gst  /{}", state.query)
    } else {
        format!(" gst  {} repos", state.repos.len())
    };
    f.render_widget(Paragraph::new(Line::from(Span::styled(title, theme::header()))), head);

    let lines: Vec<Line> = state
        .visible
        .iter()
        .enumerate()
        .map(|(row, &i)| {
            let r = &state.repos[i];
            let marker = if row == state.list.selected { "> " } else { "  " };
            let style = if row == state.list.selected { theme::active_row() } else { theme::dim() };
            Line::from(vec![Span::styled(
                format!("{marker}{}  {} dirty", r.name, r.dirty),
                style,
            )])
        })
        .collect();
    f.render_widget(Paragraph::new(lines), body);

    render_footer(f, foot, FOOTER, &state.toast);
}
