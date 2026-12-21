use crossterm::style::Color;
use ratatui::{
    DefaultTerminal, Frame,
    layout::{Constraint, Layout, Rect},
    style::Stylize,
    text::{Line, Span},
    widgets::{Block, List, ListState},
};

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    ratatui::run(app)?;
    Ok(())
}

fn app(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    loop {
        terminal.draw(render)?;

        if crossterm::event::read()?.is_mouse() {
            println!("mouse event noticed");
        }

        if crossterm::event::read()?.is_key_press() {
            break Ok(());
        }
    }
}

fn render(frame: &mut Frame) {
    let vertical = Layout::vertical([Constraint::Length(1), Constraint::Fill(1)]).spacing(1);
    let horizontal =
        Layout::horizontal([Constraint::Percentage(30), Constraint::Percentage(70)]).spacing(1);

    let [first, second] = frame.area().layout(&horizontal);

    let [top, main] = frame.area().layout(&vertical);
    let [left, _right] = main.layout(&horizontal);

    let title = Line::from_iter([
        Span::from("Nischal typing rust").bold(),
        Span::from(" (press q to quit) "),
    ]);

    frame.render_widget(title.centered(), top);

    let block1 = Block::bordered().title("Border block");
    let block2 = Block::bordered().title("Next Border");
    frame.render_widget(block1, left);
    frame.render_widget(block2, _right);

    render_list(frame, second);
}

fn render_list(frame: &mut Frame, area: Rect) {
    let items = [
        "hello myself",
        "coding",
        "about list in ratatui",
        "for terminal gui app",
    ];

    let list = List::new(items).direction(ratatui::widgets::ListDirection::TopToBottom);

    let mut state = ListState::default();
    state.select_first();

    frame.render_stateful_widget(list, area, &mut state);
}
