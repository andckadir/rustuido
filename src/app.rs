use ratatui::widgets::ListState;

use crate::app::TaskList::{Close, Open};

pub struct App {
    pub task_list: TaskList,
    pub notebook: NoteBook,
    pub list_state: ListState,
    pub input: String,
}

impl App {
    pub fn toggle_side_bar(&mut self) {
        self.task_list = match self.task_list {
            Open => Close,
            Close => Open,
        }
    }

    pub fn next_task(&mut self, total: usize) {
        let i = match self.list_state.selected() {
            Some(i) => {
                if i + 1 < total {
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

    pub fn offset(&self) -> usize{
        self.list_state.offset()
    }
}

impl Default for App {
    fn default() -> Self {
        let mut list_state = ListState::default();
        list_state.select(Some(0));

        Self {
            task_list: TaskList::Open,
            notebook: NoteBook::None,
            input: String::new(),
            list_state,
        }
    }
}

#[derive(PartialEq)]
pub enum TaskList {
    Open,
    Close,
}

enum NoteBook {
    None,
}
