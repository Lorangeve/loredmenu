//! Minimal `.desktop` file parsing (freedesktop.org Desktop Entry Spec subset).

use crate::model::{Entry, EntryAction};
use crate::xdg::desktop_visibility_ok;
use std::path::Path;

#[derive(Debug, Default, Clone)]
pub struct DesktopParse {
    pub ty: Option<String>,
    /// Default `Name=`.
    pub name_default: Option<String>,
    /// `Name[locale]=` values, in file order.
    pub name_locales: Vec<String>,
    pub generic_default: Option<String>,
    pub generic_locales: Vec<String>,
    pub comment_default: Option<String>,
    pub comment_locales: Vec<String>,
    /// Tokens from `Keywords=` and `Keywords[locale]=` (split on `;`).
    pub keywords: Vec<String>,
    pub exec: Option<String>,
    pub hidden: bool,
    pub no_display: bool,
    pub only_show_in: Vec<String>,
    pub not_show_in: Vec<String>,
}

impl DesktopParse {
    pub fn from_ini(content: &str) -> Self {
        let mut d = DesktopParse::default();
        let mut in_desktop = false;

        for raw_line in content.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if line == "[Desktop Entry]" {
                in_desktop = true;
                continue;
            }
            if line.starts_with('[') {
                in_desktop = false;
                continue;
            }
            if !in_desktop {
                continue;
            }

            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let key = k.trim();
            let val = unescape_desktop_value(v.trim());

            if let Some(locale) = split_locale_key(key, "Name") {
                match locale {
                    None => d.name_default = Some(val),
                    Some(_) => push_unique(&mut d.name_locales, val),
                }
                continue;
            }
            if let Some(locale) = split_locale_key(key, "GenericName") {
                match locale {
                    None => d.generic_default = Some(val),
                    Some(_) => push_unique(&mut d.generic_locales, val),
                }
                continue;
            }
            if let Some(locale) = split_locale_key(key, "Comment") {
                match locale {
                    None => d.comment_default = Some(val),
                    Some(_) => push_unique(&mut d.comment_locales, val),
                }
                continue;
            }
            if split_locale_key(key, "Keywords").is_some() {
                for piece in val.split(';').map(str::trim).filter(|s| !s.is_empty()) {
                    push_unique(&mut d.keywords, piece.to_string());
                }
                continue;
            }

            match key {
                "Type" => d.ty = Some(val),
                "Exec" => d.exec = Some(val),
                "Hidden" => d.hidden = val.eq_ignore_ascii_case("true") || val == "1",
                "NoDisplay" => d.no_display = val.eq_ignore_ascii_case("true") || val == "1",
                "OnlyShowIn" => {
                    d.only_show_in = val
                        .split(';')
                        .map(|s| s.trim().to_ascii_uppercase())
                        .filter(|s| !s.is_empty())
                        .collect();
                }
                "NotShowIn" => {
                    d.not_show_in = val
                        .split(';')
                        .map(|s| s.trim().to_ascii_uppercase())
                        .filter(|s| !s.is_empty())
                        .collect();
                }
                _ => {}
            }
        }

        d
    }

    pub fn into_entry(self, desktop_path: &Path) -> Option<Entry> {
        if self.hidden || self.no_display {
            return None;
        }
        if !desktop_visibility_ok(&self.only_show_in, &self.not_show_in) {
            return None;
        }
        let ty = self.ty.as_deref().unwrap_or("Application");
        if ty != "Application" {
            return None;
        }
        let display = combined_display_line(
            self.name_default.as_deref(),
            &self.name_locales,
        )?;
        let exec_raw = self.exec?;
        if !matches!(parse_exec(&exec_raw), Ok(v) if !v.is_empty()) {
            return None;
        }

        let mut search = String::new();
        append_search_chunk(&mut search, Some(display.as_str()));
        for s in self
            .name_default
            .iter()
            .chain(self.name_locales.iter())
        {
            append_search_chunk(&mut search, Some(s.as_str()));
        }
        for s in self
            .generic_default
            .iter()
            .chain(self.generic_locales.iter())
        {
            append_search_chunk(&mut search, Some(s.as_str()));
        }
        for s in self
            .comment_default
            .iter()
            .chain(self.comment_locales.iter())
        {
            append_search_chunk(&mut search, Some(s.as_str()));
        }
        for kw in &self.keywords {
            append_search_chunk(&mut search, Some(kw.as_str()));
        }
        append_search_chunk(
            &mut search,
            Some(desktop_path.to_string_lossy().as_ref()),
        );

        Some(Entry {
            display,
            search_blob: search,
            action: EntryAction::GioLaunch(desktop_path.to_path_buf()),
        })
    }
}

/// `None` => key is exactly `base`. `Some(locale)` => `base[locale]`.
fn split_locale_key<'a>(key: &'a str, base: &str) -> Option<Option<&'a str>> {
    if key == base {
        return Some(None);
    }
    let rest = key.strip_prefix(base)?;
    if !rest.starts_with('[') {
        return None;
    }
    let loc = rest.strip_prefix('[')?.strip_suffix(']')?;
    Some(Some(loc))
}

fn push_unique(v: &mut Vec<String>, s: String) {
    if s.is_empty() {
        return;
    }
    if !v.iter().any(|x| x == &s) {
        v.push(s);
    }
}

/// One line in the menu: default `Name` first (if any), then `Name[locale]` with ` · `.
fn combined_display_line(default: Option<&str>, locales: &[String]) -> Option<String> {
    let mut parts = Vec::new();
    if let Some(d) = default.map(str::trim).filter(|s| !s.is_empty()) {
        parts.push(d.to_string());
    }
    for s in locales {
        let t = s.trim();
        if t.is_empty() || parts.iter().any(|p| p == t) {
            continue;
        }
        parts.push(t.to_string());
    }
    if parts.is_empty() {
        return None;
    }
    Some(parts.join(" · "))
}

fn append_search_chunk(search: &mut String, chunk: Option<&str>) {
    let Some(c) = chunk.map(str::trim).filter(|s| !s.is_empty()) else {
        return;
    };
    if !search.is_empty() {
        search.push(' ');
    }
    search.push_str(c);
}

fn unescape_desktop_value(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('s') => out.push(' '),
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('t') => out.push('\t'),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// Strip field codes (`%f`, `%U`, …) and parse with `shell_words`.
fn parse_exec(exec: &str) -> Result<Vec<String>, shell_words::ParseError> {
    let cleaned = strip_field_codes(exec);
    let cleaned = cleaned.trim();
    if cleaned.is_empty() {
        return Ok(vec![]);
    }
    shell_words::split(cleaned)
}

fn strip_field_codes(exec: &str) -> String {
    let mut out = String::with_capacity(exec.len());
    let mut it = exec.chars().peekable();
    while let Some(c) = it.next() {
        if c == '%' {
            match it.peek().copied() {
                Some(
                    'f' | 'F' | 'u' | 'U' | 'd' | 'D' | 'n' | 'N' | 'i' | 'c' | 'k' | 'v' | 'm',
                ) => {
                    let _ = it.next();
                    continue;
                }
                _ => out.push(c),
            }
        } else {
            out.push(c);
        }
    }
    out
}
