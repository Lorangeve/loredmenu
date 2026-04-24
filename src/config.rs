//! User configuration (`~/.config/loredmenu/config.toml`).

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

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
        }
    }
}

impl Config {
    /// Load config from the standard path, or defaults if missing / invalid.
    pub fn load() -> Self {
        let path = config_path();
        match std::fs::read_to_string(&path) {
            Ok(s) => toml::from_str(&s).unwrap_or_else(|e| {
                eprintln!("loredmenu: warning: invalid config {}: {e}", path.display());
                Self::default()
            }),
            Err(_) => Self::default(),
        }
    }

    /// Leak family name for `iced::Font::with_name` (`'static` requirement).
    pub fn iced_font(&self) -> iced::Font {
        let name: &'static str = Box::leak(self.font_family.clone().into_boxed_str());
        iced::Font::with_name(name)
    }
}

pub fn config_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("loredmenu")
        .join("config.toml")
}

pub fn cache_dir() -> PathBuf {
    dirs::cache_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("loredmenu")
}

pub fn drun_cache_path() -> PathBuf {
    cache_dir().join("drun-cache-v4.json")
}
