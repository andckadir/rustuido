#![allow(dead_code)]

mod app;
mod command;
mod task;

use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{
    Terminal,
    backend::CrosstermBackend,
    layout::{Constraint, Layout, Position},
    style::{Color, Style, Stylize},
    text::Line,
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph},
};
use std::{format, io, time::Duration};

use crate::{
    app::App,
    command::Command::{self, Input},
    task::Task,
};

fn main() -> io::Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;

    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::default();
    let tasks = (0..15)
        .map(|i| Task::new(format!("Task {}", i), "Null".to_string()))
        .collect::<Vec<Task>>();


    loop {
        terminal.draw(|frame| {

            let [_, cut_area, _] = Layout::vertical([
                Constraint::Length(1),
                Constraint::Fill(1),
                Constraint::Length(2),
            ])
            .areas(frame.area());

            let [outer_area, command_line_area] =
                Layout::vertical([Constraint::Fill(1), Constraint::Length(3)]).areas(cut_area);

            let [side_bar_area, text_area] = match app.task_list {
                app::TaskList::Open => {
                    Layout::horizontal([Constraint::Length(25), Constraint::Fill(1)])
                        .areas(outer_area)
                }
                app::TaskList::Close => {
                    Layout::horizontal([Constraint::Length(0), Constraint::Fill(1)])
                        .areas(outer_area)
                }
            };

            let width = side_bar_area.width.saturating_sub(2) as usize;
            let separator = "─".repeat(width);


            let items: Vec<ListItem> = tasks
                .iter()
                .zip(0..tasks.len())
                .map(|(task, i)| {
                    let is_selected = i == app.selected_index();
                    let prefix = if is_selected { "> " } else { "  " };
                    let text = format!("{}{}", prefix, task.title);
                    let pad_top = " ".repeat(width);
                    let pad_mid = format!("{:<width$}", text);
                    let pad_bot = " ".repeat(width);

                    let card_style = if is_selected {
                        Style::default().bg(Color::LightGreen).bold()
                    } else {
                        Style::default()
                    };

                    let mut lines = vec![
                        Line::from(pad_top).style(card_style),
                        Line::from(pad_mid).style(card_style),
                        Line::from(pad_bot).style(card_style),
                    ];

                    if i + 1 < tasks.len() && app.offset()+9 != i  {
                        lines.push(Line::from(separator.clone()).red());
                    }

                    ListItem::new(lines)
                })
                .collect();

            let task_list = List::new(items).block(Block::bordered().red());

            frame.render_stateful_widget(task_list, side_bar_area, &mut app.list_state);

            let text = Block::bordered();
            frame.render_widget(text, text_area);

            let input_line = Line::from(vec!["> ".red().bold(), app.input.as_str().into()]);

            let command_widget = Paragraph::new(input_line)
                .block(Block::default().borders(Borders::TOP | Borders::BOTTOM));

            frame.render_widget(command_widget, command_line_area);
            frame.set_cursor_position(Position::new(
                command_line_area.x + 2 + app.input.len() as u16,
                command_line_area.y + 1,
            ));
        })?;

        if event::poll(Duration::from_millis(10))? {
            let event = event::read()?;

            if let Some(command) = handle_event(event) {
                match command {
                    Command::Quit => {
                        if confirm_quit(event::read()?) {
                            break;
                        }
                    }
                    Command::OpenTaskList => app.toggle_side_bar(),
                    Command::Down => app.next_task(tasks.len()),
                    Command::Up => app.previous_task(),
                    Command::Input(char) => app.input.push(char),
                    Command::Delete => _ = app.input.pop(),
                    _ => (),
                }
            }
        }
    }

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;

    Ok(())
}

fn handle_event(event: Event) -> Option<Command> {
    if let Event::Key(key) = event {
        match key.code {
            KeyCode::Esc => Some(Command::Quit),
            KeyCode::Up => Some(Command::Up),
            KeyCode::Down => Some(Command::Down),
            KeyCode::Tab => Some(Command::OpenTaskList),
            KeyCode::Backspace => Some(Command::Delete),
            _ => {
                if let KeyCode::Char(c) = key.code {
                    if c.is_ascii() { Some(Input(c)) } else { None }
                } else {
                    None
                }
            }
        }
    } else {
        None
    }
}

fn confirm_quit(event: Event) -> bool {
    matches!(handle_event(event), Some(Command::Quit))
}
