//! XDG directories for `.desktop` files.

use std::path::PathBuf;

/// Directories named `…/applications` to scan for `*.desktop`.
pub fn application_dirs() -> Vec<PathBuf> {
    let mut out = Vec::new();

    if let Ok(data_home) = std::env::var("XDG_DATA_HOME") {
        let p = PathBuf::from(data_home).join("applications");
        push_unique(&mut out, p);
    } else if let Some(home) = dirs::home_dir() {
        push_unique(
            &mut out,
            home.join(".local").join("share").join("applications"),
        );
    }

    if let Ok(dirs) = std::env::var("XDG_DATA_DIRS") {
        for part in dirs.split(':') {
            if part.is_empty() {
                continue;
            }
            push_unique(&mut out, PathBuf::from(part).join("applications"));
        }
    } else {
        push_unique(&mut out, PathBuf::from("/usr/share/applications"));
        push_unique(&mut out, PathBuf::from("/usr/local/share/applications"));
    }

    out
}

fn push_unique(v: &mut Vec<PathBuf>, p: PathBuf) {
    if v.iter().any(|x| x == &p) {
        return;
    }
    v.push(p);
}

/// `XDG_CURRENT_DESKTOP` as a list of uppercase ids (e.g. `GNOME`, `KDE`).
pub fn current_desktops() -> Vec<String> {
    std::env::var("XDG_CURRENT_DESKTOP")
        .unwrap_or_default()
        .split(':')
        .map(|s| s.trim().to_ascii_uppercase())
        .filter(|s| !s.is_empty())
        .collect()
}

/// Returns true if `desktop` should be shown in the current session.
pub fn desktop_visibility_ok(only_show_in: &[String], not_show_in: &[String]) -> bool {
    let cur = current_desktops();

    if !only_show_in.is_empty() {
        let ok = only_show_in
            .iter()
            .any(|d| cur.iter().any(|c| c == &d.to_ascii_uppercase()));
        if !ok {
            return false;
        }
    }

    if not_show_in.iter().any(|d| cur.iter().any(|c| c == &d.to_ascii_uppercase())) {
        return false;
    }

    true
}
