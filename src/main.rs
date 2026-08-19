#![allow(dead_code)]

use crossterm::{
    cursor::SetCursorStyle,
    event::{self, Event, KeyCode, KeyModifiers},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{
    Terminal,
    backend::CrosstermBackend,
    layout::{Constraint, Layout, Margin, Rect},
    style::{Color, Style, Stylize},
    text::Line,
    widgets::{Block, BorderType, Borders, Clear, List, ListItem, Paragraph},
};
use std::{format, io, time::Duration, todo};

use rustuido::{
    FRAME_COLOR, SELECTED_TASK_COLOR, UNSELECTED_TASK_COLOR,
    app::{self, App, Toggle},
    command::Command,
    focus::Focus,
    task::Task,
};

const TASK_NUMBER: u16 = 15;

fn main() -> io::Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, SetCursorStyle::BlinkingBlock)?;

    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let tasks = (0..TASK_NUMBER)
        .map(|i| Task::new(format!("Task {}", i), "Null".to_string()))
        .collect::<Vec<Task>>();

    let mut app = App::new(tasks);

    while !app.is_dead() {
        terminal.draw(|frame| {
            let [_, cut_frame, _] = Layout::vertical([
                Constraint::Length(1),
                Constraint::Fill(1),
                Constraint::Length(2),
            ])
            .areas(frame.area());

            let settings_area = centered_rect(50, 70, frame.area());

            let [cmdless_frame, cmd_area] =
                Layout::vertical([Constraint::Fill(1), Constraint::Length(3)]).areas(cut_frame);

            let [side_bar_area, editor_area] = match app.sidebar {
                app::Toggle::Visible => {
                    Layout::horizontal([Constraint::Length(25), Constraint::Fill(1)])
                        .areas(cmdless_frame)
                }
                app::Toggle::Hidden => {
                    Layout::horizontal([Constraint::Length(0), Constraint::Fill(1)])
                        .areas(cmdless_frame)
                }
            };

            let inner_cmd_area = cmd_area.inner(Margin::new(1, 1));
            let [prompt_area, input_area] =
                Layout::horizontal([Constraint::Length(2), Constraint::Fill(1)])
                    .areas(inner_cmd_area);

            let sidebar_width = side_bar_area.width.saturating_sub(2) as usize;
            let sidebar_separator = "─".repeat(sidebar_width);

            let items: Vec<ListItem> = app
                .tasks
                .iter()
                .enumerate()
                .map(|(i, task)| {
                    let is_selected = i == app.selected_index();

                    let title = if is_selected {
                        format!("[{}]", task.title)
                    } else {
                        format!(" {} ", task.title)
                    };

                    let pad_top = " ".repeat(sidebar_width);
                    let pad_mid = format!("{:<sidebar_width$}", title);
                    let pad_bot = " ".repeat(sidebar_width);

                    let card_style = if is_selected {
                        Style::new().fg(SELECTED_TASK_COLOR)
                    } else {
                        Style::new().fg(UNSELECTED_TASK_COLOR)
                    };

                    let mut lines = vec![
                        Line::from(pad_top).style(card_style),
                        Line::from(pad_mid).style(card_style),
                        Line::from(pad_bot).style(card_style),
                    ];

                    if i + 1 < app.tasks.len() && app.offset() + 9 != i {
                        lines.push(Line::from(sidebar_separator.clone()).fg(FRAME_COLOR));
                    }
                    ListItem::new(lines)
                })
                .collect();
            let task_list = List::new(items)
                .block(Block::bordered().border_type(ratatui::widgets::BorderType::Rounded))
                .fg(FRAME_COLOR);

            if app.settings == Toggle::Visible {
                let settings_widget = Block::bordered()
                    .border_type(BorderType::Rounded)
                    .fg(UNSELECTED_TASK_COLOR);
                frame.render_widget(Clear, settings_area);
                frame.render_widget(settings_widget, settings_area);
                let settings_area = settings_area.inner(Margin::new(1, 1));
                let settings_widget = Block::new().bg(FRAME_COLOR);
                frame.render_widget(settings_widget, settings_area);
            }

            let cmd_widget = Block::default()
                .borders(Borders::TOP | Borders::BOTTOM)
                .fg(FRAME_COLOR);

            frame.render_stateful_widget(task_list, side_bar_area, &mut app.list_state);
            frame.render_widget(&app.editor.text_area, editor_area);
            frame.render_widget(cmd_widget, cmd_area);

            let prompt = Paragraph::new("❯ ").fg(Color::Red).bold();

            frame.render_widget(prompt, prompt_area);
            frame.render_widget(&app.cmd.text_area, input_area);
        })?;

        if event::poll(Duration::from_millis(10))? {
            let event = event::read()?;
            if let Some(command) = handle_event(&app, event) {
                update(&mut app, command);
            }
        }
    }

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;

    Ok(())
}

fn handle_event(app: &App, event: Event) -> Option<Command> {
    let Event::Key(key) = event else { return None };

    if key.modifiers.contains(KeyModifiers::CONTROL) {
        return match key.code {
            KeyCode::Char('q' | 'Q') => Some(Command::Quit),
            KeyCode::Char('c' | 'C') if app.focus == Focus::Editor => Some(Command::Copy),
            KeyCode::Char('v' | 'V') if app.focus == Focus::Editor => Some(Command::Paste),
            KeyCode::Char('b' | 'B') if app.focus != Focus::Settings => {
                Some(Command::ToggleSideBar)
            }
            KeyCode::Char('p' | 'P') if app.focus != Focus::Settings => Some(Command::ToggleCmd),
            _ => None,
        };
    }

    match (&app.focus, key.code) {
        (Focus::SideBar, KeyCode::Up) => Some(Command::PreviousTask),
        (Focus::SideBar, KeyCode::Down) => Some(Command::NextTask),

        (Focus::Settings, KeyCode::Up) => Some(Command::SettingsUp),
        (Focus::Settings, KeyCode::Down) => Some(Command::SettingsDown),
        (Focus::Settings, KeyCode::Left) => Some(Command::SettingsLeft),
        (Focus::Settings, KeyCode::Right) => Some(Command::SettingsRight),
        (Focus::Settings, KeyCode::Tab) => None,

        (_, KeyCode::Esc) => Some(Command::ToggleSettings),

        (Focus::Editor, _) => Some(Command::Input(key)),
        (Focus::Cmd, _) => Some(Command::Input(key)),

        _ => None,
    }
}

fn update(app: &mut App, command: Command) {
    match command {
        Command::ToggleSideBar => {
            if app.sidebar == Toggle::Visible {
                app.focus.to_editor();
                app.sidebar.toggle();
            } else {
                app.focus.to_sidebar();
                app.sidebar.toggle();
            }
        }
        Command::NextTask => app.list_state.select_next(),
        Command::PreviousTask => app.list_state.select_previous(),
        Command::ToggleSettings => {
            if app.settings == Toggle::Hidden {
                app.focus.to_settings();
                app.settings.toggle();
            } else {
                app.focus.to_editor();
                app.settings.toggle();
            }
        }
        Command::Input(key_event) => match app.focus {
            Focus::Editor => _ = app.editor.text_area.input(key_event),
            Focus::Cmd => _ = app.cmd.text_area.input(key_event),
            _ => (),
        },
        Command::Quit => app.kill(),
        Command::NewTask => (),
        Command::DeleteTask => todo!(),
        Command::SettingsUp => todo!(),
        Command::SettingsDown => todo!(),
        Command::SettingsRight => todo!(),
        Command::SettingsLeft => todo!(),
        Command::OpenTask => todo!(),
        Command::Copy => {
            let text = app.editor.text_area.lines().join("\n");
            if let Some(ref mut clipboard) = app.clipboard {
                let _ = clipboard.set_text(text);
            }
        }
        Command::Paste => {
            if let Some(ref mut clipboard) = app.clipboard
                && let Ok(text) = clipboard.get_text()
            {
                app.editor.text_area.insert_str(text);
            }
        }
        Command::ToggleCmd => match app.focus {
            Focus::Editor => app.focus.to_cmd(),
            Focus::SideBar => {
                app.sidebar.toggle();
                app.focus.to_cmd();
            }
            Focus::Cmd => app.focus.to_editor(),
            _ => (),
        },
    }
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let vertical_layout = Layout::vertical([
        Constraint::Percentage((100 - percent_y) / 2),
        Constraint::Percentage(percent_y),
        Constraint::Percentage((100 - percent_y) / 2),
    ])
    .split(r);

    Layout::horizontal([
        Constraint::Percentage((100 - percent_x) / 2),
        Constraint::Percentage(percent_x),
        Constraint::Percentage((100 - percent_x) / 2),
    ])
    .split(vertical_layout[1])[1]
}
