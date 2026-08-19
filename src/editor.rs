use ratatui::style::Stylize;
use tui_textarea::TextArea;

use crate::cursor::Cursor;

pub struct Editor {
    pub text_area: TextArea<'static>,
    pub cursor: Cursor,
}

impl Editor {
    pub fn cmd() -> Self {
        let mut text_area = TextArea::default();
        text_area.set_cursor_line_style(ratatui::style::Style::default());

        Self {
            text_area,
            cursor: Cursor::new(0, 0),
        }
    }
}

impl Default for Editor {
    fn default() -> Self {
        let mut text_area = TextArea::default();
        text_area.set_block(
            ratatui::widgets::Block::bordered()
                .border_type(ratatui::widgets::BorderType::Rounded)
                .title(" Rustuido ")
                .fg(crate::FRAME_COLOR),
        );
        Self {
            text_area,
            cursor: Cursor::new(0, 0),
        }
    }
}
