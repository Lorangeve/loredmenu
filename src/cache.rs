//! Disk cache for `drun` scan results.

use crate::config;
use crate::model::{Entry, EntryAction};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

const CACHE_VERSION: u32 = 7;

#[derive(Debug, Serialize, Deserialize)]
struct DrunCacheFile {
    version: u32,
    /// Matches [`crate::i18n::LocaleId`] string (`en`, `zh-CN`) so cached footers stay language-correct.
    locale: String,
    /// Sorted map path -> file modified time (unix seconds).
    files: BTreeMap<String, u64>,
    items: Vec<CachedItem>,
}

#[derive(Debug, Serialize, Deserialize)]
struct CachedItem {
    display: String,
    search_blob: String,
    desktop_path: String,
    detail_footer: String,
    #[serde(default)]
    icon_name: Option<String>,
}

pub fn try_load(validated_files: &BTreeMap<String, u64>, locale: &str) -> Option<Vec<Entry>> {
    let path = config::drun_cache_path();
    let bytes = std::fs::read(&path).ok()?;
    let parsed: DrunCacheFile = serde_json::from_slice(&bytes).ok()?;
    if parsed.version != CACHE_VERSION {
        return None;
    }
    if parsed.locale != locale {
        return None;
    }
    if &parsed.files != validated_files {
        return None;
    }
    Some(
        parsed
            .items
            .into_iter()
            .map(|c| Entry {
                display: c.display,
                search_blob: c.search_blob,
                action: EntryAction::GioLaunch(PathBuf::from(c.desktop_path)),
                detail_footer: c.detail_footer,
                icon_name: c.icon_name,
            })
            .collect(),
    )
}

pub fn save(files: BTreeMap<String, u64>, entries: &[Entry], locale: &str) -> std::io::Result<()> {
    let dir = config::cache_dir();
    std::fs::create_dir_all(&dir)?;
    let path: PathBuf = config::drun_cache_path();
    let mut items = Vec::with_capacity(entries.len());
    for e in entries {
        if let EntryAction::GioLaunch(p) = &e.action {
            items.push(CachedItem {
                display: e.display.clone(),
                search_blob: e.search_blob.clone(),
                desktop_path: p.to_string_lossy().into_owned(),
                detail_footer: e.detail_footer.clone(),
                icon_name: e.icon_name.clone(),
            });
        }
    }
    let file = DrunCacheFile {
        version: CACHE_VERSION,
        locale: locale.to_string(),
        files,
        items,
    };
    let json = serde_json::to_vec_pretty(&file)?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, &json)?;
    std::fs::rename(&tmp, &path)?;
    Ok(())
}
