//! loredmenu — lightweight dmenu-style launcher (iced, Wayland-first).

mod app;
mod cache;
mod config;
mod desktop;
mod drun;
mod filtering;
mod i18n;
mod launcher;
mod model;
mod xdg;

use app::RunMode;
use clap::Parser;
use config::{Config, DefaultRunMode};
use is_terminal::IsTerminal;
use model::Entry;

#[derive(Debug, Parser)]
#[command(
    name = "loredmenu",
    version,
    about = "dmenu-style launcher (drun + stdin)",
    long_about = "dmenu-style launcher (drun + stdin).\n\
\n\
Mode selection:\n\
  • Piped stdin (non-TTY) → always stdin mode (one menu line per input line).\n\
  • TTY stdin and no flags → use config `default_mode` (drun or stdin).\n\
  • `--drun` / `--stdin` override the above.\n\
\n\
Config: ~/.config/loredmenu/config.toml (see config.example.toml)."
)]
struct Cli {
    /// List `.desktop` applications (like `rofi -show drun`).
    #[arg(long)]
    drun: bool,
    /// Force reading menu lines from stdin (one per line).
    #[arg(long)]
    stdin: bool,
}

fn main() -> iced::Result {
    i18n::init();
    let cli = Cli::parse();
    let config = Config::load();

    let mode = resolve_mode(&cli, &config);
    let entries = load_entries(mode, &config);
    let catalog = i18n::catalog_arc();

    app::run(entries, config, mode, catalog)
}

fn resolve_mode(cli: &Cli, config: &Config) -> RunMode {
    if cli.stdin {
        RunMode::Stdin
    } else if cli.drun {
        RunMode::Drun
    } else if std::io::stdin().is_terminal() {
        match config.default_mode {
            DefaultRunMode::Drun => RunMode::Drun,
            DefaultRunMode::Stdin => RunMode::Stdin,
        }
    } else {
        RunMode::Stdin
    }
}

fn load_entries(mode: RunMode, config: &Config) -> Vec<Entry> {
    match mode {
        RunMode::Drun => drun::load_drun_entries(config.cache_enabled, i18n::catalog_ref()),
        RunMode::Stdin => read_stdin_entries(),
    }
}

fn read_stdin_entries() -> Vec<Entry> {
    use std::io::BufRead;
    let stdin = std::io::stdin();
    let mut out = Vec::new();
    let mut invalid_utf8_lines = 0usize;
    for line in stdin.lock().split(b'\n') {
        let chunk = match line {
            Ok(b) => b,
            Err(e) => {
                let c = i18n::catalog_ref();
                eprintln!("{}", c.fmt_warn_stdin_read_error(&e.to_string()));
                break;
            }
        };
        let s = String::from_utf8_lossy(&chunk)
            .trim_end_matches('\r')
            .to_string();
        if s.is_empty() {
            continue;
        }
        if std::str::from_utf8(&chunk).is_err() {
            invalid_utf8_lines += 1;
        }
        out.push(Entry::stdin_line(s));
    }
    if invalid_utf8_lines > 0 {
        let c = i18n::catalog_ref();
        eprintln!("{}", c.fmt_warn_stdin_utf8_replaced(invalid_utf8_lines));
    }
    out
}
