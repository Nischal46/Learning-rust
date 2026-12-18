use ratatui::{
    DefaultTerminal, Frame,
    style::Stylize,
    widgets::{Block, Paragraph},
};

#[derive(Debug)]
struct ProductInventory {
    data: Vec<Option<Product>>,
}

#[derive(Debug)]
struct Product {
    title: String,
    description: String,
    quantity: i32,
    brand: String,
}

fn admin_portal() {
    let ascii_bytes = b"Its Rust time";
    let ascii_str = std::str::from_utf8(ascii_bytes).unwrap();
    println!("{}", ascii_str);
}

fn main() -> color_eyre::Result<()> {
    // let product1 = Product {
    //     title: "Dell inspirion".to_string(),
    //     description: "This is a sleek laptop".to_string(),
    //     quantity: 1,
    //     brand: "DELL".to_string(),
    // };
    //
    // let mut inventory = ProductInventory { data: Vec::new() };
    // inventory.data.push(Some(product1));
    //
    // println!("[Loging]: Product inventory: {:?}", inventory);
    // admin_portal();
    //

    color_eyre::install()?;
    ratatui::run(app)?;
    Ok(())
}

fn app(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    loop {
        terminal.draw(render)?;
        if crossterm::event::read()?.is_key_press() {
            break Ok(());
        }
    }
}

fn render(frame: &mut Frame) {
    let span1 = "hello world".red();
    // frame.render_widget("Rust dev", frame.area());
    frame.render_widget(Paragraph::new(span1).block(Block::bordered()), frame.area());
}
