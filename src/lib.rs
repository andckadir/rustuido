use ratatui::style::Color::{self, Red};

pub mod app;
pub mod command;
pub mod cursor;
pub mod editor;
pub mod focus;
pub mod task;

const _GRAY: Color = Color::Rgb(102, 102, 87);
pub const _ORANGE: Color = Color::Rgb(215, 119, 87);

pub const FRAME_COLOR: Color = _GRAY;
pub const UNSELECTED_TASK_COLOR: Color = _ORANGE;
pub const SELECTED_TASK_COLOR: Color = Red;
