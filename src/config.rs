//! User configuration (`~/.config/loredmenu/config.toml`).

use crate::i18n;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// When stdin is a TTY and no `--drun` / `--stdin` is given, which mode to use.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DefaultRunMode {
    /// List `.desktop` applications (same as `rofi -show drun`).
    #[default]
    Drun,
    /// Read menu lines from stdin (dmenu-style).
    Stdin,
}

/// Runtime UI / cache options.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Preferred font family name (passed to iced as [`iced::Font::with_name`]).
    #[serde(default = "default_font_family")]
    pub font_family: String,
    #[serde(default = "default_font_size")]
    pub font_size: f32,
    #[serde(default = "default_window_width")]
    pub window_width: f32,
    #[serde(default = "default_max_visible")]
    pub max_visible: usize,
    #[serde(default = "default_true")]
    pub cache_enabled: bool,
    /// Close the menu when the window loses keyboard focus (click outside, Alt+Tab, etc.).
    #[serde(default = "default_true")]
    pub exit_on_unfocus: bool,
    /// Show a one-line shortcut hint row at the bottom (can be turned off for minimal UI).
    #[serde(default = "default_true")]
    pub show_shortcut_hints: bool,
    /// Default mode with no CLI flags while stdin is a terminal (`drun` or `stdin`). Piped stdin always uses stdin mode.
    #[serde(default)]
    pub default_mode: DefaultRunMode,
}

fn default_font_family() -> String {
    "Sans".to_string()
}

fn default_font_size() -> f32 {
    18.0
}

fn default_window_width() -> f32 {
    720.0
}

fn default_max_visible() -> usize {
    14
}

fn default_true() -> bool {
    true
}

impl Default for Config {
    fn default() -> Self {
        Self {
            font_family: default_font_family(),
            font_size: default_font_size(),
            window_width: default_window_width(),
            max_visible: default_max_visible(),
            cache_enabled: default_true(),
            exit_on_unfocus: true,
            show_shortcut_hints: true,
            default_mode: DefaultRunMode::default(),
        }
    }
}

const EXAMPLE_CONFIG: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/config.example.toml"));

impl Config {
    /// Load config from the standard path, or defaults if missing / invalid.
    ///
    /// If `~/.config/loredmenu/config.toml` does not exist, creates the directory
    /// and writes [`EXAMPLE_CONFIG`] (from `config.example.toml` in the repo) then loads it.
    pub fn load() -> Self {
        let path = config_path();
        if !path.exists() {
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            if let Err(e) = std::fs::write(&path, EXAMPLE_CONFIG) {
                let c = i18n::catalog_ref();
                eprintln!(
                    "{}",
                    c.fmt_warn_config_write_failed(&path.display().to_string(), &e.to_string())
                );
                return Self::default();
            }
        }
        match std::fs::read_to_string(&path) {
            Ok(s) => toml::from_str(&s).unwrap_or_else(|e| {
                let c = i18n::catalog_ref();
                eprintln!(
                    "{}",
                    c.fmt_warn_config_invalid(&path.display().to_string(), &e.to_string())
                );
                Self::default()
            }),
            Err(e) => {
                let c = i18n::catalog_ref();
                eprintln!(
                    "{}",
                    c.fmt_warn_config_read_failed(&path.display().to_string(), &e.to_string())
                );
                Self::default()
            }
        }
    }

    /// Leak family name for `iced::Font::with_name` (`'static` requirement).
    pub fn iced_font(&self) -> iced::Font {
        let name: &'static str = Box::leak(self.font_family.clone().into_boxed_str());
        iced::Font::with_name(name)
    }
}

pub fn config_path() -> PathBuf {
    match dirs::config_dir() {
        Some(p) => p.join("loredmenu").join("config.toml"),
        None => {
            eprintln!("{}", i18n::catalog_ref().warn_no_config_dir);
            PathBuf::from(".").join("loredmenu").join("config.toml")
        }
    }
}

pub fn cache_dir() -> PathBuf {
    dirs::cache_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("loredmenu")
}

pub fn drun_cache_path() -> PathBuf {
    cache_dir().join("drun-cache-v7.json")
}
