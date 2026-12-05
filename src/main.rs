mod cli;
mod gui;
mod hid;
mod keymap;
mod protocol;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands, run_cli};

fn main() -> Result<()> {
    let cli = Cli::parse();
    match &cli.command {
        None | Some(Commands::Gui) => {
            if let Err(err) = gui::run_gui(cli.mock) {
                anyhow::bail!("GUI error: {err}");
            }
            Ok(())
        }
        Some(_) => run_cli(cli),
    }
}
