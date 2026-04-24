//! Launcher entries (stdin lines or `.desktop` applications).

use std::path::PathBuf;

/// One selectable row in the menu.
#[derive(Debug, Clone)]
pub struct Entry {
    /// Primary label in the list.
    pub display: String,
    /// Extra text used for fuzzy matching (name + keywords + generic name, etc.).
    pub search_blob: String,
    /// How to run or print this entry.
    pub action: EntryAction,
}

/// What happens when the user confirms an entry.
#[derive(Debug, Clone)]
pub enum EntryAction {
    /// Print this exact line to stdout (dmenu-style stdin mode).
    PrintLine(String),
    /// Launch a `.desktop` file via GLib (`gio launch`), same stack as GTK/wofi — handles
    /// `Terminal=true`, DBus activation, field codes, etc.
    GioLaunch(PathBuf),
}

impl Entry {
    pub fn stdin_line(line: String) -> Self {
        let display = line.clone();
        Self {
            search_blob: line.clone(),
            display,
            action: EntryAction::PrintLine(line),
        }
    }
}
