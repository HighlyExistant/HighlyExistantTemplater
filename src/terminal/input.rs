use crossterm::event::{self, KeyEvent};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Position},
    widgets::{Block, Paragraph},
};

pub struct TerminalInput {
    text: String,
    input: String,
    cursor_idx: isize,
}

impl TerminalInput {
    pub fn new(text: String) -> Self {
        Self {
            text,
            input: String::new(),
            cursor_idx: 0,
        }
    }
    pub fn get_input(&self) -> &String {
        &self.input
    }
    fn enter_char(&mut self, ch: char) {
        self.input.insert(self.cursor_idx as usize, ch);
    }
    fn delete_char(&mut self) {
        if self.input.is_empty() || self.cursor_idx == 0 {
            return;
        }
        self.input.remove(self.cursor_idx as usize - 1);
    }
    fn move_cursor(&mut self, inc: isize) {
        self.cursor_idx = (self.cursor_idx + inc).clamp(0, self.input.len() as isize);
    }
    /// Returns true when ready to exit
    fn process_input(&mut self, key: KeyEvent) -> bool {
        if !key.is_press() {
            return false;
        }
        match key.code {
            event::KeyCode::Char(ch) => {
                self.enter_char(ch);
                self.move_cursor(1);
            }
            event::KeyCode::Left => {
                self.move_cursor(-1);
            }
            event::KeyCode::Right => {
                self.move_cursor(1);
            }
            event::KeyCode::Backspace => {
                self.delete_char();
                self.move_cursor(-1);
            }
            event::KeyCode::Enter => {
                return true;
            }
            _ => {}
        }
        false
    }
    fn render(&self, frame: &mut Frame) {
        let [_fill, text_area, input_area] = frame.area().layout(&Layout::vertical([
            Constraint::Fill(1),
            Constraint::Length(5),
            Constraint::Length(3),
        ]));
        let text = Paragraph::new(self.text.as_str())
            .block(Block::bordered().border_type(ratatui::widgets::BorderType::Rounded));
        let input = Paragraph::new(self.input.as_str())
            .block(Block::bordered().border_type(ratatui::widgets::BorderType::Rounded));
        frame.render_widget(text, text_area);
        frame.render_widget(input, input_area);

        frame.set_cursor_position(Position::new(
            input_area.x + self.cursor_idx as u16 + 1,
            input_area.y + 1,
        ));
    }
    pub fn run(&mut self) {
        let _result = ratatui::run(|terminal| {
            loop {
                terminal.draw(|frame| self.render(frame))?;
                if let Some(key) = event::read()?.as_key_press_event() {
                    if self.process_input(key) {
                        return anyhow::Ok(());
                    }
                }
            }
        });
    }
}
