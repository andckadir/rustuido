use ratatui::widgets::ListState;

use crate::app::SideBar::{Closed, Opened};

pub struct App {
    pub sidebar: SideBar,
    pub notebook: TextArea,
    pub list_state: ListState,
    pub input: String,
}

impl App {
    pub fn toggle_side_bar(&mut self) {
        self.sidebar = match self.sidebar {
            Opened => Closed,
            Closed => Opened,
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

    pub fn offset(&self) -> usize {
        self.list_state.offset()
    }
}

impl Default for App {
    fn default() -> Self {
        let mut list_state = ListState::default();
        list_state.select(Some(0));

        Self {
            sidebar: SideBar::Opened,
            notebook: TextArea::None,
            input: String::new(),
            list_state,
        }
    }
}

#[derive(PartialEq)]
pub enum SideBar {
    Opened,
    Closed,
}

pub enum TextArea {
    None,
}
