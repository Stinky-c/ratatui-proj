mod app;
mod components;

use color_eyre::Result;

fn main() -> Result<()> {
    ratatui::init();
    app::App::new().run();
    Ok(())
}
