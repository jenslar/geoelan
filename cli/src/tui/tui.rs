use std::io::stdout;

use crossterm::{ExecutableCommand, event::{Event, KeyCode, read}, terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode}};
use ratatui::{DefaultTerminal, Frame, Terminal, backend::CrosstermBackend, layout::{Constraint, Direction, Layout}, widgets::{Block, Borders, FrameExt, Paragraph}};
use ratatui_explorer::{FileExplorerBuilder, Theme};

pub struct GeoelanTui {

}

impl GeoelanTui {
    pub fn run() -> color_eyre::Result<()> {
        color_eyre::install()?;
        ratatui::run(app1)?;
        Ok(())
    }

}

// fn app1(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
fn app1(_terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    enable_raw_mode()?;
    stdout().execute(EnterAlternateScreen)?;

    let mut terminal = Terminal::new(CrosstermBackend::new(stdout()))?;

    // Create a new file explorer with the default theme and title.
    let theme = Theme::default().add_default_title();
    let mut file_explorer = FileExplorerBuilder::build_with_theme(theme)?;

    loop {
        // Render the file explorer widget.
        terminal.draw(|f| {
            f.render_widget_ref(file_explorer.widget(), f.area());
        })?;

        // Read the next event from the terminal.
        let event = read()?;
        if let Event::Key(key) = event
            && key.code == KeyCode::Char('q')
        {
            break;
        }
        // Handle the event in the file explorer.
        file_explorer.handle(&event)?;
    }

    disable_raw_mode()?;
    stdout().execute(LeaveAlternateScreen)?;
    Ok(())
}

fn app2(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    loop {
        terminal.draw(render)?;
        if crossterm::event::read()?.is_key_press() {
            break Ok(())
        }
    }
}

fn render(frame: &mut Frame) {
    // frame.render_widget("hello!", frame.area());
    let outer_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints(vec![
            Constraint::Percentage(50), // also ::Length(<columns or rows>)...
            Constraint::Percentage(50), // ... ::Fill(<ratio>)
        ])
        .split(frame.area());

    let inner_layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(vec![
            Constraint::Percentage(25),
            Constraint::Percentage(50),
            Constraint::Percentage(25),
        ])
        .split(outer_layout[1]); // lower or right of outer

    frame.render_widget( // also render_stateful_widget
        Paragraph::new("outer 0").block(Block::new().borders(Borders::ALL)),
        outer_layout[0]
    );
    frame.render_widget( // also render_stateful_widget
        Paragraph::new("inner 0").block(Block::new().borders(Borders::ALL)),
        inner_layout[0]
    );
    frame.render_widget( // also render_stateful_widget
        Paragraph::new("inner 1").block(Block::new().borders(Borders::ALL)),
        inner_layout[1]
    );
    frame.render_widget( // also render_stateful_widget
        Paragraph::new("inner 2").block(Block::new().borders(Borders::ALL)),
        inner_layout[2]
    );

}
