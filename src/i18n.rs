//! UI and CLI-adjacent message catalogs (TOML under `locales/`).
//!
//! Resolution order:
//! 1. `LOREDMENU_LOCALE` (`zh`, `zh_CN`, `zh-CN`, … → Chinese; `en` → English)
//! 2. `LC_ALL`, `LC_MESSAGES`, `LANG` (first tag before `.` / `@`)
//! 3. `LANGUAGE` (first segment before `:`)
//! 4. Fallback: English

use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocaleId {
    En,
    ZhCn,
}

impl LocaleId {
    pub fn as_str(self) -> &'static str {
        match self {
            LocaleId::En => "en",
            LocaleId::ZhCn => "zh-CN",
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Catalog {
    pub search_placeholder: String,
    pub title_drun: String,
    pub title_stdin: String,
    pub empty_stdin_help: String,
    pub no_matches: String,
    pub enter_no_selection: String,
    pub stdin_footer: String,
    pub hint_drun: String,
    pub hint_stdin: String,
    pub desktop_cmd_label: String,
    pub desktop_file_label: String,
    pub warn_config_write_failed: String,
    pub warn_config_invalid: String,
    pub warn_config_read_failed: String,
    pub warn_no_config_dir: String,
    pub warn_drun_cache_write: String,
    pub warn_stdin_read_error: String,
    pub warn_stdin_utf8_replaced: String,
}

static CATALOG: OnceLock<std::sync::Arc<Catalog>> = OnceLock::new();
static LOCALE_TAG: OnceLock<String> = OnceLock::new();

/// Call once at process start (before [`crate::config::Config::load`]).
pub fn init() {
    let id = resolve_locale();
    let _ = LOCALE_TAG.set(id.as_str().to_string());
    let cat = std::sync::Arc::new(Catalog::load(id));
    let _ = CATALOG.set(cat);
}

pub fn catalog_arc() -> std::sync::Arc<Catalog> {
    CATALOG.get().expect("i18n::init() must run first").clone()
}

pub fn catalog_ref() -> &'static Catalog {
    CATALOG.get().expect("i18n::init() must run first").as_ref()
}

/// `en` or `zh-CN` — stored for [`crate::cache`] locale-aware drun entries.
pub fn locale_tag() -> &'static str {
    LOCALE_TAG.get().expect("i18n::init() must run first").as_str()
}

pub fn resolve_locale() -> LocaleId {
    if let Ok(v) = std::env::var("LOREDMENU_LOCALE") {
        if tag_implies_zh(&v) {
            return LocaleId::ZhCn;
        }
        if tag_implies_en(&v) {
            return LocaleId::En;
        }
    }
    for key in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(v) = std::env::var(key)
            && let Some(tag) = first_locale_tag(&v)
            && tag_implies_zh(&tag)
        {
            return LocaleId::ZhCn;
        }
    }
    if let Ok(v) = std::env::var("LANGUAGE")
        && let Some(part) = v.split(':').next()
        && tag_implies_zh(part.trim())
    {
        return LocaleId::ZhCn;
    }
    LocaleId::En
}

fn first_locale_tag(raw: &str) -> Option<String> {
    let s = raw.trim();
    if s.is_empty() {
        return None;
    }
    let main = s.split('.').next().unwrap_or(s);
    let main = main.split('@').next().unwrap_or(main).trim();
    if main.is_empty() {
        return None;
    }
    let lower = main.to_ascii_lowercase();
    if lower == "c" || lower == "posix" {
        return None;
    }
    Some(main.to_string())
}

fn tag_implies_zh(raw: &str) -> bool {
    let s = raw.trim().to_ascii_lowercase().replace('_', "-");
    s.starts_with("zh")
}

fn tag_implies_en(raw: &str) -> bool {
    let s = raw.trim().to_ascii_lowercase();
    s.starts_with("en")
}

impl Catalog {
    fn load(id: LocaleId) -> Self {
        let raw = match id {
            LocaleId::ZhCn => include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/locales/zh-CN.toml")),
            LocaleId::En => include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/locales/en.toml")),
        };
        match toml::from_str::<Catalog>(raw) {
            Ok(c) => c,
            Err(e) => {
                eprintln!(
                    "loredmenu: warning: i18n catalog parse failed ({}): {e}; using English",
                    id.as_str()
                );
                toml::from_str(include_str!(concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/locales/en.toml"
                )))
                .expect("embedded English catalog must parse")
            }
        }
    }

    pub fn fmt_warn_config_write_failed(&self, path: &str, err: &str) -> String {
        self.warn_config_write_failed
            .replace("{path}", path)
            .replace("{err}", err)
    }

    pub fn fmt_warn_config_invalid(&self, path: &str, err: &str) -> String {
        self.warn_config_invalid
            .replace("{path}", path)
            .replace("{err}", err)
    }

    pub fn fmt_warn_config_read_failed(&self, path: &str, err: &str) -> String {
        self.warn_config_read_failed
            .replace("{path}", path)
            .replace("{err}", err)
    }

    pub fn fmt_warn_drun_cache_write(&self, err: &str) -> String {
        self.warn_drun_cache_write.replace("{err}", err)
    }

    pub fn fmt_warn_stdin_read_error(&self, err: &str) -> String {
        self.warn_stdin_read_error.replace("{err}", err)
    }

    pub fn fmt_warn_stdin_utf8_replaced(&self, n: usize) -> String {
        self.warn_stdin_utf8_replaced
            .replace("{n}", &n.to_string())
    }
}
