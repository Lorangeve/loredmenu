//! Launcher entries (stdin lines or `.desktop` applications).

use std::path::{Path, PathBuf};

/// One selectable row in the menu.
#[derive(Debug, Clone)]
pub struct Entry {
    /// Primary label in the list.
    pub display: String,
    /// Extra text used for fuzzy matching (name + keywords + generic name, etc.).
    pub search_blob: String,
    /// How to run or print this entry.
    pub action: EntryAction,
    /// Multi-line text for the detail pane under the list (drun only).
    pub detail_footer: String,
    /// `Icon=` from `.desktop` (name or file path); stdin entries have `None`.
    pub icon_name: Option<String>,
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
            detail_footer: String::new(),
            icon_name: None,
        }
    }

    /// Resolved icon path for the list row, if any.
    pub fn list_icon_path(&self, size_px: u32) -> Option<PathBuf> {
        let raw = self.icon_name.as_deref()?.trim();
        if raw.is_empty() {
            return None;
        }
        let p = Path::new(raw);
        if raw.contains('/') && p.is_file() {
            return Some(p.to_path_buf());
        }
        freedesktop_icons::lookup(raw)
            .with_size(size_px.min(u16::MAX as u32) as u16)
            .find()
    }
}
