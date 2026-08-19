use std::matches;

use arboard::Clipboard;
use ratatui::widgets::ListState;

use crate::{
    app::Toggle::{Hidden, Visible},
    focus::Focus,
    editor::Editor,
    task::Task,
};

pub struct App {
    pub sidebar: Toggle,
    pub cmd: Editor,
    pub settings: Toggle,
    pub editor: Editor,
    pub list_state: ListState,
    pub tasks: Vec<Task>,
    pub focus: Focus,
    pub state: State,
    pub clipboard: Option<Clipboard>,
}

impl App {
    pub fn new(tasks: Vec<Task>) -> Self {
        let mut list_state = ListState::default();
        list_state.select(Some(0));

        Self {
            sidebar: Toggle::Visible,
            cmd: Editor::cmd(),
            settings: Toggle::Hidden,
            editor: Editor::default(),
            list_state,
            tasks,
            focus: Focus::SideBar,
            state: State::Alive,
            clipboard: Clipboard::new().ok(),
        }
    }

    pub fn next_task(&mut self) {
        let i = match self.list_state.selected() {
            Some(i) => {
                if i + 1 < self.tasks.len() {
                    i + 1
                } else {
                    i
                }
            }
            None => 0,
        };
        self.list_state.select(Some(i));
    }

    pub fn previous_task(&mut self) {
        let i = match self.list_state.selected() {
            Some(i) => {
                if i > 0 {
                    i - 1
                } else {
                    0
                }
            }
            None => 0,
        };
        self.list_state.select(Some(i));
    }

    pub fn selected_index(&self) -> usize {
        self.list_state.selected().unwrap_or_default()
    }

    pub fn offset(&self) -> usize {
        self.list_state.offset()
    }

    pub fn kill(&mut self) {
        self.state = State::Dead;
    }

    pub fn is_dead(&self) -> bool {
        matches!(self.state, State::Dead)
    }
}

#[derive(PartialEq)]
pub enum Toggle {
    Visible,
    Hidden,
}

impl Toggle {
    pub fn toggle(&mut self) {
        *self = match self {
            Visible => Hidden,
            Hidden => Visible,
        }
    }
}

#[derive(PartialEq)]
pub enum State {
    Alive,
    Dead,
}
