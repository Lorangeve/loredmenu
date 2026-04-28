//! Minimal `.desktop` file parsing (freedesktop.org Desktop Entry Spec subset).

use crate::i18n::Catalog;
use crate::model::{Entry, EntryAction};
use crate::xdg::desktop_visibility_ok;
use std::path::Path;

#[derive(Debug, Default, Clone)]
pub struct DesktopParse {
    pub ty: Option<String>,
    /// Default `Name=`.
    pub name_default: Option<String>,
    /// `Name[locale]=` in file order: (locale tag, value).
    pub name_locales: Vec<(String, String)>,
    pub generic_default: Option<String>,
    pub generic_locales: Vec<(String, String)>,
    pub comment_default: Option<String>,
    pub comment_locales: Vec<(String, String)>,
    /// Tokens from `Keywords=` and `Keywords[locale]=` (split on `;`).
    pub keywords: Vec<String>,
    pub exec: Option<String>,
    /// `Icon=` (icon name or path).
    pub icon: Option<String>,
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
                    Some(loc) => push_unique_locale(&mut d.name_locales, loc, val),
                }
                continue;
            }
            if let Some(locale) = split_locale_key(key, "GenericName") {
                match locale {
                    None => d.generic_default = Some(val),
                    Some(loc) => push_unique_locale(&mut d.generic_locales, loc, val),
                }
                continue;
            }
            if let Some(locale) = split_locale_key(key, "Comment") {
                match locale {
                    None => d.comment_default = Some(val),
                    Some(loc) => push_unique_locale(&mut d.comment_locales, loc, val),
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
                "Icon" => {
                    if d.icon.is_none() {
                        d.icon = Some(val);
                    }
                }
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

    pub fn into_entry(self, desktop_path: &Path, catalog: &Catalog) -> Option<Entry> {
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

        let prefs = user_locale_preferences();
        let display = pick_localized_name(
            self.name_default.as_ref(),
            &self.name_locales,
            &prefs,
        )?;
        let exec_raw = self.exec.clone()?;
        if !matches!(parse_exec(&exec_raw), Ok(v) if !v.is_empty()) {
            return None;
        }

        let detail_footer = detail_footer_text(&self, desktop_path, &prefs, &exec_raw, catalog);
        let icon_name = self
            .icon
            .as_ref()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());

        let mut search = String::new();
        append_search_chunk(&mut search, Some(display.as_str()));
        append_search_chunk(&mut search, self.name_default.as_deref());
        for (_, v) in &self.name_locales {
            append_search_chunk(&mut search, Some(v.as_str()));
        }
        append_search_chunk(&mut search, self.generic_default.as_deref());
        for (_, v) in &self.generic_locales {
            append_search_chunk(&mut search, Some(v.as_str()));
        }
        append_search_chunk(&mut search, self.comment_default.as_deref());
        for (_, v) in &self.comment_locales {
            append_search_chunk(&mut search, Some(v.as_str()));
        }
        for kw in &self.keywords {
            append_search_chunk(&mut search, Some(kw.as_str()));
        }
        // Intentionally do NOT include the full desktop file path in `search_blob`.
        // Fuzzy matching on long paths causes many unrelated false positives.

        Some(Entry {
            display,
            search_blob: search,
            action: EntryAction::GioLaunch(desktop_path.to_path_buf()),
            detail_footer,
            icon_name,
        })
    }
}

fn detail_footer_text(
    d: &DesktopParse,
    desktop_path: &Path,
    prefs: &[String],
    exec_raw: &str,
    catalog: &Catalog,
) -> String {
    let mut lines = Vec::new();
    if let Some(t) = pick_localized_name(
        d.comment_default.as_ref(),
        &d.comment_locales,
        prefs,
    ) {
        lines.push(t);
    } else if let Some(t) = pick_localized_name(
        d.generic_default.as_ref(),
        &d.generic_locales,
        prefs,
    ) {
        lines.push(t);
    }
    lines.push(format!(
        "{}: {exec_raw}",
        catalog.desktop_cmd_label
    ));
    lines.push(format!(
        "{}: {}",
        catalog.desktop_file_label,
        desktop_path.display()
    ));
    lines.join("\n")
}

/// Preference order from the environment (`LC_*`, `LANG`, `LANGUAGE`).
fn user_locale_preferences() -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut push = |raw: &str| {
        for tag in strip_locale_encoding(raw) {
            if tag == "C" || tag == "POSIX" {
                continue;
            }
            if !out.iter().any(|x| x.eq_ignore_ascii_case(&tag)) {
                out.push(tag);
            }
        }
    };

    if let Ok(s) = std::env::var("LC_ALL") {
        push(&s);
    }
    if let Ok(s) = std::env::var("LC_MESSAGES") {
        push(&s);
    }
    if let Ok(s) = std::env::var("LANG") {
        push(&s);
    }
    if let Ok(lang) = std::env::var("LANGUAGE") {
        for part in lang.split(':') {
            push(part.trim());
        }
    }

    out
}

/// `zh_CN.UTF-8` → `["zh_CN"]`; `sr_RS@latin` → `["sr_RS"]`.
fn strip_locale_encoding(raw: &str) -> Vec<String> {
    let s = raw.trim();
    if s.is_empty() {
        return vec![];
    }
    let main = s.split('.').next().unwrap_or(s);
    let main = main.split('@').next().unwrap_or(main).trim();
    if main.is_empty() {
        vec![]
    } else {
        vec![main.to_string()]
    }
}

/// One visible title: first `Name[locale]` matching user preference, else default `Name=`.
fn pick_localized_name(
    default: Option<&String>,
    locales: &[(String, String)],
    user_prefs: &[String],
) -> Option<String> {
    if !user_prefs.is_empty() {
        for pref in user_prefs {
            if let Some((_, v)) = locales
                .iter()
                .find(|(loc, _)| loc.eq_ignore_ascii_case(pref))
            {
                let t = v.trim();
                if !t.is_empty() {
                    return Some(v.clone());
                }
            }
        }
        for pref in user_prefs {
            let head = pref
                .split_once('_')
                .or_else(|| pref.split_once('-'))
                .map(|(a, _)| a)
                .unwrap_or(pref.as_str());
            if head.len() >= 2
                && head != pref.as_str()
                && let Some((_, v)) = locales
                    .iter()
                    .find(|(loc, _)| loc.eq_ignore_ascii_case(head))
            {
                let t = v.trim();
                if !t.is_empty() {
                    return Some(v.clone());
                }
            }
        }
    }

    default
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .or_else(|| {
            locales
                .iter()
                .map(|(_, v)| v.trim().to_string())
                .find(|s| !s.is_empty())
        })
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

fn push_unique_locale(v: &mut Vec<(String, String)>, tag: &str, val: String) {
    if val.trim().is_empty() {
        return;
    }
    let tag = tag.trim().to_string();
    if tag.is_empty() {
        return;
    }
    if !v.iter().any(|(t, _)| t.eq_ignore_ascii_case(&tag)) {
        v.push((tag, val));
    }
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
