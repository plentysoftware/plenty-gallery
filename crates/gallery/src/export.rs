//! Your data's file, readable both ways (handover §9; 0.20.4's `GalleryData`):
//! `plenty-gallery-YYYY-MM-DD-HHmm.json`, `{"app":"gallery","version":1,"favourites":[paths],"excluded":[…],
//! "included":[…],"settings":{"columns","editCopy","memories","stripLocation","useRecycleBin"}}`.

use serde_json::{json, Value};

/// The most favourites taken from one file.
pub const MAX_FAVOURITES: usize = 100_000;

/// What the file holds.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Export {
    /// Favourite photos' paths.
    pub favourites: Vec<String>,
    /// Left-out folders.
    pub excluded: Vec<String>,
    /// Extra folders.
    pub included: Vec<String>,
    /// Photos across.
    pub columns: i64,
    /// Save edits as a copy.
    pub edit_copy: bool,
    /// Memories.
    pub memories: bool,
    /// Take out where photos were taken.
    pub strip_location: bool,
    /// The recycle bin.
    pub use_recycle_bin: bool,
}

/// The file's name at a local time (year, month, day, hour, minute).
pub fn file_name(y: i32, mo: u32, d: u32, h: u32, mi: u32) -> String {
    format!("plenty-gallery-{y:04}-{mo:02}-{d:02}-{h:02}{mi:02}.json")
}

/// The file's words, as 0.20.4 writes them (two-space indents).
pub fn write(e: &Export) -> String {
    let v = json!({
        "app": "gallery",
        "version": 1,
        "favourites": e.favourites,
        "excluded": e.excluded,
        "included": e.included,
        "settings": {
            "columns": e.columns,
            "editCopy": e.edit_copy,
            "memories": e.memories,
            "stripLocation": e.strip_location,
            "useRecycleBin": e.use_recycle_bin,
        }
    });
    serde_json::to_string_pretty(&v).unwrap_or_default()
}

/// What a file brought in says: favourites (paths starting with "/", at most 100,000; the caller keeps only those on
/// this phone), folders (paths starting with "/"), and only the settings it has.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Import {
    /// Favourites.
    pub favourites: Vec<String>,
    /// Left-out folders to add.
    pub excluded: Vec<String>,
    /// Extra folders to add.
    pub included: Vec<String>,
    /// (key, value) for each setting the file has, under today's keys.
    pub settings: Vec<(&'static str, Value)>,
}

/// Reads a file brought in; Err with "That isn't a Plenty Gallery file" when it isn't one.
pub fn read(text: &str) -> Result<Import, String> {
    let not = || crate::words::w("pg_import_not_gallery");
    let v: Value = serde_json::from_str(text).map_err(|_| not())?;
    if v.get("app").and_then(Value::as_str) != Some("gallery") {
        return Err(not());
    }
    let paths = |k: &str, max: usize| -> Vec<String> {
        v.get(k)
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .take(max)
                    .filter_map(Value::as_str)
                    .filter(|p| p.starts_with('/'))
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default()
    };
    let mut settings = Vec::new();
    if let Some(s) = v.get("settings") {
        use crate::settings as k;
        if let Some(c) = s.get("columns").and_then(Value::as_i64) {
            settings.push((k::COLUMNS, json!(k::clamp(k::COLUMNS, c))));
        }
        for (name, key) in [
            ("editCopy", k::EDIT_COPY),
            ("memories", k::MEMORIES),
            ("stripLocation", k::STRIP_LOCATION),
            ("useRecycleBin", k::USE_RECYCLE_BIN),
        ] {
            if let Some(b) = s.get(name).and_then(Value::as_bool) {
                settings.push((key, json!(b)));
            }
        }
    }
    Ok(Import {
        favourites: paths("favourites", MAX_FAVOURITES),
        excluded: paths("excluded", 10_000),
        included: paths("included", 10_000),
        settings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_ways() {
        let e = Export {
            favourites: vec!["/s/DCIM/a.jpg".into()],
            excluded: vec!["/s/WhatsApp".into()],
            included: vec![],
            columns: 3,
            edit_copy: true,
            memories: false,
            strip_location: true,
            use_recycle_bin: true,
        };
        let text = write(&e);
        assert!(text.starts_with("{\n  \"app\": \"gallery\",\n  \"version\": 1,"));
        let i = read(&text).unwrap();
        assert_eq!(i.favourites, e.favourites);
        assert_eq!(i.excluded, e.excluded);
        assert!(i.settings.contains(&(crate::settings::COLUMNS, json!(3))));
        assert!(i
            .settings
            .contains(&(crate::settings::MEMORIES, json!(false))));
        assert_eq!(
            file_name(2026, 12, 16, 9, 5),
            "plenty-gallery-2026-12-16-0905.json"
        );
    }

    #[test]
    fn a_0_20_4_file_and_odd_ones() {
        // as 0.20.4 wrote it: only some settings, odd entries dropped
        let old = r#"{"app":"gallery","version":1,"favourites":["/s/a.jpg","relative.jpg",3],"excluded":["x","/s/y"],"settings":{"columns":40}}"#;
        let i = read(old).unwrap();
        assert_eq!(i.favourites, vec!["/s/a.jpg".to_string()]);
        assert_eq!(i.excluded, vec!["/s/y".to_string()]);
        assert_eq!(i.settings, vec![(crate::settings::COLUMNS, json!(6))]);
        assert_eq!(
            read("{\"app\":\"notes\"}"),
            Err("That isn't a Plenty Gallery file".into())
        );
        assert!(read("not json").is_err());
    }
}
