//! Your data (handover §7.8, §9): Gallery's own file both ways (favourites, left-out and extra folders, settings),
//! a .zip of photos brought in (into Pictures › Plenty Gallery › Received), What's stored, and Reset all settings.
//! The photos themselves are files in the phone's folders: Gallery never backs them up.

use std::path::Path;

use gallery::export::{self, Export};
use gallery::settings as k;
use serde_json::json;

use crate::connect::{save_zip, RECEIVED};
use crate::keep::{Kept, Problem};
use crate::phone::{tz, Phone};
use crate::{count, w};

/// Gallery's file: its name and bytes.
pub fn export_file(kept: &Kept, phone: &dyn Phone) -> (String, Vec<u8>) {
    let e = Export {
        favourites: kept.favourites.iter().cloned().collect(),
        excluded: kept.paths(k::EXCLUDED_FOLDERS),
        included: kept.paths(k::INCLUDED_FOLDERS),
        columns: kept.number(k::COLUMNS),
        edit_copy: kept.flag(k::EDIT_COPY),
        memories: kept.flag(k::MEMORIES),
        strip_location: kept.flag(k::STRIP_LOCATION),
        use_recycle_bin: kept.flag(k::USE_RECYCLE_BIN),
    };
    let d = jiff::Timestamp::from_millisecond(phone.now())
        .map(|t| t.to_zoned(tz(phone)).datetime())
        .unwrap_or_default();
    let name = export::file_name(
        i32::from(d.year()),
        d.month() as u32,
        d.day() as u32,
        d.hour() as u32,
        d.minute() as u32,
    );
    (name, export::write(&e).into_bytes())
}

/// Brings a file in: a .zip of photos, or Gallery's own file. The message.
pub fn import(kept: &mut Kept, phone: &dyn Phone, bytes: &[u8]) -> Result<String, Problem> {
    if bytes.starts_with(b"PK") {
        let cache = phone
            .cache_dir()
            .ok_or_else(|| Problem(w("pg_import_nothing")))?;
        std::fs::create_dir_all(&cache)?;
        let tmp = cache.join("import.zip");
        std::fs::write(&tmp, bytes)?;
        let n = save_zip(phone, &tmp, RECEIVED, gallery::pack::MAX_ZIP_FILES);
        let _ = std::fs::remove_file(&tmp);
        let n = n.map_err(Problem)?;
        if n == 0 {
            return Err(Problem(w("pg_import_nothing")));
        }
        return Ok(count("pg_received_n", n as i64));
    }
    let text = String::from_utf8_lossy(bytes);
    let i = export::read(&text).map_err(Problem)?;
    let mut n = 0;
    for p in &i.favourites {
        if Path::new(p).exists() {
            kept.set_favourite(p, true, phone.now())?;
            n += 1;
        }
    }
    for (key, list) in [
        (k::EXCLUDED_FOLDERS, &i.excluded),
        (k::INCLUDED_FOLDERS, &i.included),
    ] {
        let mut all = kept.paths(key);
        for f in list {
            if !all.contains(f) {
                all.push(f.clone());
            }
        }
        all.sort();
        kept.state.settings.insert(key.to_string(), json!(all));
    }
    for (key, v) in i.settings {
        kept.state.settings.insert(key.to_string(), v);
    }
    kept.save_state()?;
    Ok(count("pg_imported_favourites", n))
}

/// What's stored on this phone, in words.
pub fn whats_stored(kept: &Kept, phone: &dyn Phone) -> String {
    let dir_size = |p: &Path| -> u64 {
        fn walk(p: &Path, depth: usize) -> u64 {
            if depth > 12 {
                return 0;
            }
            std::fs::read_dir(p)
                .map(|r| {
                    r.flatten()
                        .map(|e| match e.metadata() {
                            Ok(m) if m.is_dir() => walk(&e.path(), depth + 1),
                            Ok(m) => m.len(),
                            Err(_) => 0,
                        })
                        .sum()
                })
                .unwrap_or(0)
        }
        walk(p, 0)
    };
    let cache = phone.cache_dir().map(|c| dir_size(&c)).unwrap_or(0);
    let bin_bytes: u64 = phone
        .files_dir()
        .map(|f| {
            kept.bin
                .iter()
                .filter_map(|b| std::fs::metadata(f.join(&b.copy)).ok())
                .map(|m| m.len())
                .sum()
        })
        .unwrap_or(0);
    [
        count("pg_n_favourites", kept.favourites.len() as i64),
        format!(
            "{} · {}",
            w("pg_recycle_bin"),
            crate::connect::size_words(bin_bytes)
        ),
        format!(
            "{} · {}",
            w("gn_thumbnails"),
            crate::connect::size_words(cache)
        ),
        w("pg_data_note"),
    ]
    .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;

    #[test]
    fn the_file_both_ways() {
        let t = tempfile::tempdir().unwrap();
        let f = Fake::new(t.path().to_path_buf());
        let a = f.add_photo("DCIM/a.jpg", 1, b"a");
        let mut k = Kept::open(&f).unwrap();
        k.set_favourite(&a, true, 1).unwrap();
        k.set(k::MEMORIES, json!(false)).unwrap();
        let (name, bytes) = export_file(&k, &f);
        assert!(name.starts_with("plenty-gallery-2026-12-16-"));
        let mut k2 = Kept::open_in(&t.path().join("other")).unwrap();
        assert_eq!(import(&mut k2, &f, &bytes).unwrap(), "Added 1 favourite");
        assert!(k2.favourites.contains(&a));
        assert!(!k2.flag(k::MEMORIES));
        assert_eq!(
            import(&mut k2, &f, b"{}").unwrap_err().0,
            "That isn't a Plenty Gallery file"
        );
        assert!(!whats_stored(&k, &f).is_empty());
    }
}
