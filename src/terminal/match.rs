use crossterm::event::{self, KeyCode, KeyEvent};
use ratatui::{
    Frame, layout::{Constraint, Layout}, style::{Color, Modifier}, widgets::{Block, List, ListState, Paragraph},
};

pub struct MatchOption {
    text: String,
    var_id: Vec<String>,
    cases: Vec<String>,
    list_state: ListState,
}

impl MatchOption {
    pub fn new(text: String, var_id: Vec<String>, cases: Vec<String>) -> Self {
        Self {
            text,
            var_id,
            cases,
            list_state: ListState::default(),
        }
    }
    pub fn selected(&self) -> Option<String> {
        Some(self.var_id[self.list_state.selected()?].clone())
    }
    /// Returns true when ready to exit
    fn process_input(&mut self, key: KeyEvent) -> bool {
        if !key.is_press() {
            return false;
        }
        match key.code {
            event::KeyCode::Char('j') | KeyCode::Down => {
                self.list_state.select_next();
            }
            event::KeyCode::Char('k') | KeyCode::Up => {
                self.list_state.select_previous();
            }
            event::KeyCode::Enter => {
                return true;
            }
            _ => {}
        }
        false
    }
    fn render(&mut self, frame: &mut Frame) {
        let [_fill, text_area, input_area] = frame.area().layout(&Layout::vertical([
            Constraint::Fill(1),
            Constraint::Length(5),
            Constraint::Fill(1),
        ]));
        let text = Paragraph::new(self.text.as_str())
            .block(Block::bordered().border_type(ratatui::widgets::BorderType::Rounded));
        let list = List::new(self.cases.clone())
            .style(Color::White)
            .highlight_style(Modifier::REVERSED)
            .highlight_symbol("> ")
            .block(Block::bordered().border_type(ratatui::widgets::BorderType::Rounded));
        frame.render_widget(text, text_area);
        frame.render_stateful_widget(list, input_area, &mut self.list_state);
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
