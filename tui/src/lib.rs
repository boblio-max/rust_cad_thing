use std::io;
use crossterm::event::{self, Event, KeyCode};
use ratatui::{
    DefaultTerminal, Frame,
    widgets::{Block, Paragraph},
};

fn main() -> io::Result<()> {
    // 1. Initialize terminal (enables raw mode & alternate screen)
    let mut terminal = ratatui::init();
    
    // 2. Run the main app loop
    let app_result = run(&mut terminal);
    
    // 3. Restore terminal state before exiting
    ratatui::restore();
    app_result
}

fn run(terminal: &mut DefaultTerminal) -> io::Result<()> {
    loop {
        // Draw the UI
        terminal.draw(draw)?;

        // Handle input events
        if let Event::Key(key) = event::read()? {
            if key.code == KeyCode::Char('q') {
                return Ok(());
            }
        }
    }
}

fn draw(frame: &mut Frame) {
    let block = Block::bordered().title(" My Rust TUI ");
    let text = Paragraph::new("Hello, World! Press 'q' to quit.")
        .centered()
        .block(block);
        
    frame.render_widget(text, frame.area());
}
