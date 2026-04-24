//! Run desktop entries or print dmenu-style results.

use crate::model::{Entry, EntryAction};
use std::io::ErrorKind;
use std::io::Write;
use std::path::Path;
use std::process::Command;

pub fn activate(entry: &Entry) -> Result<(), String> {
    match &entry.action {
        EntryAction::PrintLine(line) => {
            let mut stdout = std::io::stdout().lock();
            stdout
                .write_all(line.as_bytes())
                .map_err(|e| e.to_string())?;
            stdout.write_all(b"\n").map_err(|e| e.to_string())?;
            stdout.flush().map_err(|e| e.to_string())?;
            Ok(())
        }
        EntryAction::GioLaunch(desktop) => launch_desktop_file(desktop),
    }
}

/// Same family as GTK/wofi: GLib’s `gio launch` applies `Terminal=true`, DBus activation, etc.
fn launch_desktop_file(desktop: &Path) -> Result<(), String> {
    let path_str = desktop
        .to_str()
        .ok_or("desktop file path must be UTF-8")?;

    match Command::new("gio").args(["launch", path_str]).spawn() {
        Ok(_) => Ok(()),
        Err(e) if e.kind() == ErrorKind::NotFound => gtk_launch_fallback(desktop),
        Err(e) => Err(format!("gio launch failed: {e}")),
    }
}

/// Minimal systems may ship GTK without the `gio` CLI; `gtk-launch` resolves by app id from XDG dirs.
fn gtk_launch_fallback(desktop: &Path) -> Result<(), String> {
    let file_name = desktop
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or("invalid desktop file path")?;
    let app = file_name.strip_suffix(".desktop").unwrap_or(file_name);

    Command::new("gtk-launch")
        .arg(app)
        .spawn()
        .map_err(|e| {
            format!(
                "could not run `gio launch` or `gtk-launch` ({e}). \
                 Install glib2 (provides `gio`) or gtk3 (provides `gtk-launch`) for .desktop launching."
            )
        })?;
    Ok(())
}
