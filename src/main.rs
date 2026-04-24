//! loredmenu — lightweight dmenu-style launcher (iced, Wayland-first).

mod app;
mod cache;
mod config;
mod desktop;
mod drun;
mod filtering;
mod launcher;
mod model;
mod xdg;

use app::RunMode;
use clap::Parser;
use config::Config;
use is_terminal::IsTerminal;
use model::Entry;

#[derive(Debug, Parser)]
#[command(name = "loredmenu", version, about = "dmenu-style launcher (drun + stdin)")]
struct Cli {
    /// List `.desktop` applications (like `rofi -show drun`).
    #[arg(long)]
    drun: bool,
    /// Force reading menu lines from stdin (one per line).
    #[arg(long)]
    stdin: bool,
}

fn main() -> iced::Result {
    let cli = Cli::parse();
    let config = Config::load();

    let mode = resolve_mode(&cli);
    let entries = load_entries(mode, &config);

    app::run(entries, config, mode)
}

fn resolve_mode(cli: &Cli) -> RunMode {
    if cli.stdin {
        RunMode::Stdin
    } else if cli.drun || std::io::stdin().is_terminal() {
        RunMode::Drun
    } else {
        RunMode::Stdin
    }
}

fn load_entries(mode: RunMode, config: &Config) -> Vec<Entry> {
    match mode {
        RunMode::Drun => drun::load_drun_entries(config.cache_enabled),
        RunMode::Stdin => read_stdin_entries(),
    }
}

fn read_stdin_entries() -> Vec<Entry> {
    use std::io::BufRead;
    let stdin = std::io::stdin();
    stdin
        .lock()
        .lines()
        .map_while(Result::ok)
        .filter(|l| !l.is_empty())
        .map(Entry::stdin_line)
        .collect()
}
