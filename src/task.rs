#[allow(dead_code)]

use chrono::{Local, NaiveDate};

#[derive(Debug)]
pub struct Task {
    id: uuid::Uuid,
    pub title: String,
    pub explanation: String,
    pub state: TaskState,
    pub date: NaiveDate,
}

impl Task {
    pub fn new(title: String, explanation: String) -> Self {
        Self {
            id: uuid::Uuid::new_v4(),
            title,
            explanation,
            state: TaskState::Undone,
            date: Local::now().date_naive(),
        }
    }
}

#[derive(Debug)]
pub enum TaskState {
    Done = 1,
    Undone,
}
