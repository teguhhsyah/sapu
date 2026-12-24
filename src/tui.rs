//! Tampilan interaktif untuk memilih folder yang dihapus.

use std::io;
use std::path::PathBuf;

use ratatui::Frame;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::layout::{Constraint, Layout};
use ratatui::style::{Modifier, Style};
use ratatui::widgets::{List, ListState, Paragraph, Wrap};

use crate::{Artifact, folders, human};

const CONFIRM_WORD: &str = "delete";

#[derive(Debug, PartialEq, Eq)]
pub enum Action {
    Continue,
    Quit,
    Delete,
}

pub struct App {
    root: PathBuf,
    items: Vec<Artifact>,
    checked: Vec<bool>,
    list: ListState,
    /// `Some` selama layar konfirmasi terbuka, berisi ketikan pengguna.
    typed: Option<String>,
}

impl App {
    pub fn new(root: PathBuf, items: Vec<Artifact>) -> Self {
        App {
            root,
            checked: vec![false; items.len()],
            list: ListState::default().with_selected(Some(0)),
            typed: None,
            items,
        }
    }

    pub fn selected(&self) -> Vec<Artifact> {
        self.items
            .iter()
            .zip(&self.checked)
            .filter(|(_, checked)| **checked)
            .map(|(item, _)| item.clone())
            .collect()
    }

    pub fn on_key(&mut self, key: KeyEvent) -> Action {
        if key.kind == KeyEventKind::Release {
            return Action::Continue;
        }
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            return Action::Quit;
        }

        if let Some(typed) = &mut self.typed {
            match key.code {
                KeyCode::Char(c) => typed.push(c),
                KeyCode::Backspace => {
                    typed.pop();
                }
                KeyCode::Enter if typed == CONFIRM_WORD => return Action::Delete,
                KeyCode::Esc => self.typed = None,
                _ => {}
            }
            return Action::Continue;
        }

        let last = self.items.len().saturating_sub(1);
        let cursor = self.list.selected().unwrap_or(0).min(last);
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => return Action::Quit,
            KeyCode::Down | KeyCode::Char('j') => self.list.select(Some((cursor + 1).min(last))),
            KeyCode::Up | KeyCode::Char('k') => self.list.select(Some(cursor.saturating_sub(1))),
            KeyCode::Char(' ') => {
                if let Some(checked) = self.checked.get_mut(cursor) {
                    *checked = !*checked;
                }
            }
            KeyCode::Char('a') => {
                let all = self.checked.iter().all(|c| *c);
                self.checked.fill(!all);
            }
            KeyCode::Enter if self.checked.contains(&true) => self.typed = Some(String::new()),
            _ => {}
        }
        Action::Continue
    }

    pub fn draw(&mut self, frame: &mut Frame) {
        match self.typed.clone() {
            Some(typed) => self.draw_confirm(frame, &typed),
            None => self.draw_list(frame),
        }
    }

    fn relative(&self, item: &Artifact) -> String {
        item.path
            .strip_prefix(&self.root)
            .unwrap_or(&item.path)
            .display()
            .to_string()
    }

    fn summary(&self) -> (usize, String) {
        let selected = self.selected();
        let size = selected.iter().map(|a| a.size).sum();
        (selected.len(), human(size))
    }

    fn draw_list(&mut self, frame: &mut Frame) {
        let [header, body, note, keys] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Min(1),
            Constraint::Length(2),
            Constraint::Length(1),
        ])
        .areas(frame.area());

        let (count, size) = self.summary();
        frame.render_widget(
            Paragraph::new(format!("sapu  |  selected: {}, {size}", folders(count))),
            header,
        );

        let rows: Vec<String> = self
            .items
            .iter()
            .zip(&self.checked)
            .map(|(a, checked)| {
                format!(
                    "[{}] {:>10} {:>5} days  {:<12}  {}",
                    if *checked { "x" } else { " " },
                    human(a.size),
                    a.idle_days,
                    a.kind.label(),
                    self.relative(a)
                )
            })
            .collect();
        let list = List::new(rows).highlight_style(Style::new().add_modifier(Modifier::REVERSED));
        frame.render_stateful_widget(list, body, &mut self.list);

        let hint = self
            .list
            .selected()
            .and_then(|i| self.items.get(i))
            .map_or(String::new(), |a| a.kind.how_to_restore().to_string());
        frame.render_widget(Paragraph::new(hint).wrap(Wrap { trim: true }), note);
        frame.render_widget(
            Paragraph::new("↑/↓ move  space check  a all  Enter delete  q quit"),
            keys,
        );
    }

    fn draw_confirm(&self, frame: &mut Frame, typed: &str) {
        let (count, size) = self.summary();
        let mut lines = vec![
            format!("PERMANENTLY delete {} ({size})?", folders(count)),
            format!("Type \"{CONFIRM_WORD}\" and press Enter. Esc to cancel."),
            format!("> {typed}"),
            String::new(),
        ];
        let selected = self.selected();
        let room = usize::from(frame.area().height).saturating_sub(lines.len() + 1);
        lines.extend(selected.iter().take(room).map(|a| self.relative(a)));
        if selected.len() > room {
            lines.push(format!("... and {} more", selected.len() - room));
        }
        frame.render_widget(Paragraph::new(lines.join("\n")), frame.area());
    }
}

/// Menjalankan tampilan sampai pengguna keluar atau mengonfirmasi.
/// Mengembalikan folder yang harus dihapus (kosong jika batal).
pub fn run(root: PathBuf, items: Vec<Artifact>) -> io::Result<Vec<Artifact>> {
    let mut app = App::new(root, items);
    ratatui::run(|terminal| {
        loop {
            terminal.draw(|frame| app.draw(frame))?;
            if let Event::Key(key) = event::read()? {
                match app.on_key(key) {
                    Action::Continue => {}
                    Action::Quit => return Ok(Vec::new()),
                    Action::Delete => return Ok(app.selected()),
                }
            }
        }
    })
}
