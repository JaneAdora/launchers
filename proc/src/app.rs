//! Interactive proc: list processes by CPU, filter, signal (TERM/KILL).
use crate::source::{signal, snapshot, Proc};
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
use sysinfo::Signal;

const FOOTER: &str = "j move  / filter  k term  K kill  r refresh  q quit";

struct State {
    procs: Vec<Proc>,
    visible: Vec<usize>,
    list: Selection,
    query: String,
    searching: bool,
    arm_kill: Option<u32>, // pid armed for SIGKILL confirm
    toast: Toast,
}

impl State {
    fn new() -> Self {
        let procs = snapshot();
        let visible: Vec<usize> = (0..procs.len()).collect();
        let list = Selection::new(visible.len());
        Self { procs, visible, list, query: String::new(), searching: false, arm_kill: None, toast: Toast::new() }
    }
    fn refilter(&mut self) {
        self.visible = filter_indices(&self.procs, &self.query, |p| p.name.as_str());
        self.list.set_len(self.visible.len());
    }
    fn focused(&self) -> Option<&Proc> {
        self.list.selected_index().and_then(|i| self.visible.get(i)).map(|&i| &self.procs[i])
    }
    fn reload(&mut self) {
        self.procs = snapshot();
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
        // Any non-K key cancels an armed kill.
        if !matches!(k.code, KeyCode::Char('K')) { state.arm_kill = None; }
        match k.code {
            KeyCode::Char('q') | KeyCode::Esc => return Ok(RunOutcome::Quit),
            KeyCode::Down | KeyCode::Char('j') => state.list.down(),
            KeyCode::Up => state.list.up(),
            KeyCode::Char('k') => {
                if let Some(p) = state.focused() {
                    let ok = signal(p.pid, Signal::Term);
                    state.toast.set(if ok { format!("TERM -> {}", p.name) } else { "not found".into() });
                    state.reload();
                }
            }
            KeyCode::Char('/') => state.searching = true,
            KeyCode::Char('r') => state.reload(),
            KeyCode::Char('K') => {
                if let Some(p) = state.focused() {
                    let pid = p.pid;
                    let name = p.name.clone();
                    if state.arm_kill == Some(pid) {
                        let ok = signal(pid, Signal::Kill);
                        state.arm_kill = None;
                        state.toast.set(if ok { format!("KILL -> {name}") } else { "not found".into() });
                        state.reload();
                    } else {
                        state.arm_kill = Some(pid);
                        state.toast.set(format!("press K again to KILL {name}"));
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
        format!(" proc  /{}", state.query)
    } else {
        format!(" proc  {} procs", state.procs.len())
    };
    f.render_widget(Paragraph::new(Line::from(Span::styled(title, theme::header()))), head);

    let height = body.height as usize;
    let offset = state.list.scroll_to_fit(height);
    let highlighted = state.list.selected_index();
    let lines: Vec<Line> = state.visible.iter().enumerate().skip(offset).take(height).map(|(row, &i)| {
        let p = &state.procs[i];
        let is_active = highlighted == Some(row);
        let marker = if is_active { "> " } else { "  " };
        let style = if is_active { theme::active_row() } else { theme::dim() };
        Line::from(Span::styled(format!("{marker}{:>6} {:>5.0}%  {}", p.pid, p.cpu, p.name), style))
    }).collect();
    f.render_widget(Paragraph::new(lines), body);

    render_footer(f, foot, FOOTER, &state.toast);
}
