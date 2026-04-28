//! Discover and load `.desktop` application entries.

use crate::cache;
use crate::desktop::DesktopParse;
use crate::i18n::{self, Catalog};
use crate::model::Entry;
use crate::xdg;
use std::collections::BTreeMap;
use std::path::Path;
use walkdir::WalkDir;

/// Load all drun entries, using disk cache when fingerprints match.
pub fn load_drun_entries(cache_enabled: bool, catalog: &Catalog) -> Vec<Entry> {
    let fingerprints = scan_fingerprints();

    if cache_enabled && let Some(entries) = cache::try_load(&fingerprints, i18n::locale_tag()) {
        return entries;
    }

    let mut entries = Vec::new();
    for path in fingerprints.keys() {
        let p = Path::new(path);
        let Ok(content) = std::fs::read_to_string(p) else {
            continue;
        };
        let d = DesktopParse::from_ini(&content);
        if let Some(e) = d.into_entry(p, catalog) {
            entries.push(e);
        }
    }

    entries.sort_by(|a, b| {
        a.display
            .to_lowercase()
            .cmp(&b.display.to_lowercase())
            .then_with(|| a.search_blob.cmp(&b.search_blob))
    });

    if cache_enabled && let Err(e) = cache::save(fingerprints, &entries, i18n::locale_tag()) {
        let c = i18n::catalog_ref();
        eprintln!("{}", c.fmt_warn_drun_cache_write(&e.to_string()));
    }

    entries
}

fn scan_fingerprints() -> BTreeMap<String, u64> {
    let mut map = BTreeMap::new();
    for dir in xdg::application_dirs() {
        if !dir.is_dir() {
            continue;
        }
        for entry in WalkDir::new(&dir)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file())
        {
            let p = entry.path();
            if p.extension().and_then(|s| s.to_str()) != Some("desktop") {
                continue;
            }
            let Ok(meta) = p.metadata() else {
                continue;
            };
            let Ok(mtime) = meta.modified() else {
                continue;
            };
            let Ok(d) = mtime.duration_since(std::time::UNIX_EPOCH) else {
                continue;
            };
            let key = p.to_string_lossy().to_string();
            map.insert(key, d.as_secs());
        }
    }
    map
}
