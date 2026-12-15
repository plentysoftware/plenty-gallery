//! Other ways to sync's album records, unchanged from 0.20.4's `AlbumSync` (handover §9): one record per album, by
//! its folder under the phone's storage ("DCIM/Camera"), holding its favourites' names (up to 20,000). A favourite
//! whose photo isn't on this phone is remembered and ticked when it arrives. Never the photos.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{json, Value};

/// Most favourites one album record carries.
pub const MAX_NAMES: usize = 20_000;
/// The albums collection.
pub const ALBUMS: &str = "albums";
/// The settings collection.
pub const SETTINGS: &str = "settings";
/// The settings record's id.
pub const SETTINGS_ID: &str = "settings";
/// Where what was last synced is kept, in the app's files.
pub const STORE: &str = "gallery_album_sync.json";

/// A folder name from another phone: relative, under the storage, no way out of it.
pub fn clean_folder(folder: &str) -> Option<String> {
    let f = folder.trim().trim_matches('/');
    if f.is_empty() || f.chars().count() > 1000 || f.chars().any(|c| (c as u32) < 0x20) {
        return None;
    }
    let parts: Vec<&str> = f.split('/').collect();
    if parts
        .iter()
        .any(|p| p.is_empty() || *p == "." || *p == "..")
    {
        return None;
    }
    Some(parts.join("/"))
}

/// A file name from another phone: just a name.
pub fn clean_name(name: &str) -> Option<String> {
    if name.is_empty()
        || name.chars().count() > 255
        || name == "."
        || name == ".."
        || name.contains('/')
        || name.contains('\\')
        || name.chars().any(|c| (c as u32) < 0x20)
    {
        return None;
    }
    Some(name.to_string())
}

/// Favourite paths on this phone by album folder under `root` (paths elsewhere stay on this phone).
pub fn by_folder<'a>(
    paths: impl IntoIterator<Item = &'a String>,
    root: &str,
) -> BTreeMap<String, BTreeSet<String>> {
    let prefix = format!("{}/", root.trim_end_matches('/'));
    let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for p in paths {
        let Some(rel) = p.strip_prefix(&prefix) else {
            continue;
        };
        let (folder, name) = rel.rsplit_once('/').unwrap_or(("", rel));
        let (Some(folder), Some(name)) = (clean_folder(folder), clean_name(name)) else {
            continue;
        };
        out.entry(folder).or_default().insert(name);
    }
    out
}

/// An album as remembered: its favourites, and which of their photos weren't on this phone.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Kept {
    /// "f".
    pub favourites: BTreeSet<String>,
    /// "m".
    pub missing: BTreeSet<String>,
}

/// The merge's answer.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Merged {
    /// Each album's favourites as kept in step.
    pub names: BTreeMap<String, BTreeSet<String>>,
    /// Remembered favourites whose photo has arrived: favourites here too now.
    pub arrived: BTreeMap<String, BTreeSet<String>>,
    /// What to remember.
    pub kept: BTreeMap<String, Kept>,
}

/// 0.20.4's `AlbumSync.merge`.
pub fn merge(
    local: &BTreeMap<String, BTreeSet<String>>,
    remembered: &BTreeMap<String, Kept>,
    exists: &dyn Fn(&str, &str) -> bool,
) -> Merged {
    let mut m = Merged::default();
    let folders: BTreeSet<&String> = local.keys().chain(remembered.keys()).collect();
    let empty = BTreeSet::new();
    for folder in folders {
        let mine = local.get(folder).unwrap_or(&empty);
        let before = remembered.get(folder);
        let came: BTreeSet<String> = before
            .map(|b| {
                b.favourites
                    .iter()
                    .filter(|n| b.missing.contains(*n) && !mine.contains(*n) && exists(folder, n))
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();
        let away: BTreeSet<String> = before
            .map(|b| {
                b.favourites
                    .iter()
                    .filter(|n| !exists(folder, n))
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();
        let all: BTreeSet<String> = mine
            .iter()
            .chain(came.iter())
            .chain(away.iter())
            .cloned()
            .collect();
        if !came.is_empty() {
            m.arrived.insert(folder.clone(), came);
        }
        if !all.is_empty() {
            m.kept.insert(
                folder.clone(),
                Kept {
                    favourites: all.clone(),
                    missing: away,
                },
            );
            m.names.insert(folder.clone(), all);
        }
    }
    m
}

/// What changes here for an album's favourites from another phone: (add, remove), photos that are here only.
pub fn changes(
    incoming: &BTreeSet<String>,
    here: &BTreeSet<String>,
    exists: &dyn Fn(&str) -> bool,
) -> (Vec<String>, Vec<String>) {
    (
        incoming
            .iter()
            .filter(|n| !here.contains(*n) && exists(n))
            .cloned()
            .collect(),
        here.iter()
            .filter(|n| !incoming.contains(*n))
            .cloned()
            .collect(),
    )
}

/// An album's record.
pub fn record(folder: &str, names: &BTreeSet<String>) -> Value {
    let list: Vec<&String> = names.iter().take(MAX_NAMES).collect();
    json!({ "kind": "album", "path": folder, "favourites": list })
}

/// The record's folder, checked.
pub fn folder_of(data: &Value) -> Option<String> {
    data.get("path")
        .and_then(Value::as_str)
        .and_then(clean_folder)
}

/// The record's names, checked (anything odd dropped).
pub fn names_of(data: &Value) -> BTreeSet<String> {
    data.get("favourites")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .take(MAX_NAMES)
                .filter_map(Value::as_str)
                .filter_map(clean_name)
                .collect()
        })
        .unwrap_or_default()
}

/// The same album on both phones is one record: "album:<folder>".
pub fn shared_id(folder: &str) -> String {
    format!("album:{folder}")
}

/// Reads the kept file (`{"DCIM/Camera":{"f":[…],"m":[…]}}`).
pub fn read_store(text: &str) -> BTreeMap<String, Kept> {
    let Ok(Value::Object(o)) = serde_json::from_str::<Value>(text) else {
        return BTreeMap::new();
    };
    let names = |v: Option<&Value>| -> BTreeSet<String> {
        v.and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .filter_map(clean_name)
                    .collect()
            })
            .unwrap_or_default()
    };
    o.iter()
        .filter_map(|(k, v)| {
            Some((
                clean_folder(k)?,
                Kept {
                    favourites: names(v.get("f")),
                    missing: names(v.get("m")),
                },
            ))
        })
        .collect()
}

/// Writes the kept file, as 0.20.4 did (albums with favourites only, names sorted).
pub fn write_store(all: &BTreeMap<String, Kept>) -> String {
    let mut o = serde_json::Map::new();
    for (k, v) in all.iter().filter(|(_, v)| !v.favourites.is_empty()) {
        o.insert(k.clone(), json!({ "f": v.favourites, "m": v.missing }));
    }
    Value::Object(o).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(v: &[&str]) -> BTreeSet<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    const ROOT: &str = "/storage/emulated/0";

    // 0.20.4's AlbumSyncTest, vector for vector
    #[test]
    fn favourites_go_by_album_under_the_storage() {
        let paths: Vec<String> = [
            "/storage/emulated/0/DCIM/Camera/a.jpg",
            "/storage/emulated/0/DCIM/Camera/b.jpg",
            "/storage/emulated/0/Pictures/Trip/c.heic",
            "/storage/1234-ABCD/DCIM/d.jpg",
            "/storage/emulated/0/top.jpg",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        let by = by_folder(&paths, ROOT);
        let mut want = BTreeMap::new();
        want.insert("DCIM/Camera".to_string(), set(&["a.jpg", "b.jpg"]));
        want.insert("Pictures/Trip".to_string(), set(&["c.heic"]));
        assert_eq!(by, want);
    }

    #[test]
    fn folders_and_names_from_another_phone_stay_inside() {
        assert_eq!(
            clean_folder("/DCIM/Camera/").as_deref(),
            Some("DCIM/Camera")
        );
        assert_eq!(
            clean_folder("../data/data/org.plentysoftware.gallery"),
            None
        );
        assert_eq!(clean_folder("DCIM/../../x"), None);
        assert_eq!(clean_folder("DCIM//x"), None);
        assert_eq!(clean_folder(""), None);
        assert_eq!(clean_name("../a.jpg"), None);
        assert_eq!(clean_name("a/b.jpg"), None);
        assert_eq!(clean_name(".."), None);
        assert_eq!(clean_name("a.jpg").as_deref(), Some("a.jpg"));
    }

    #[test]
    fn a_favourite_whose_photo_isnt_here_is_kept() {
        let mut local = BTreeMap::new();
        local.insert("DCIM/Camera".to_string(), set(&["a.jpg"]));
        let mut rem = BTreeMap::new();
        rem.insert(
            "DCIM/Camera".to_string(),
            Kept {
                favourites: set(&["a.jpg", "b.jpg"]),
                missing: set(&["b.jpg"]),
            },
        );
        let m = merge(&local, &rem, &|_, n| n == "a.jpg");
        assert_eq!(m.names["DCIM/Camera"], set(&["a.jpg", "b.jpg"]));
        assert_eq!(m.kept["DCIM/Camera"].missing, set(&["b.jpg"]));
        assert!(m.arrived.is_empty());
    }

    #[test]
    fn taking_off_a_favourite_here_counts() {
        let mut rem = BTreeMap::new();
        rem.insert(
            "DCIM/Camera".to_string(),
            Kept {
                favourites: set(&["a.jpg"]),
                missing: set(&[]),
            },
        );
        let m = merge(&BTreeMap::new(), &rem, &|_, _| true);
        assert!(m.names.is_empty() && m.kept.is_empty());
    }

    #[test]
    fn a_photo_that_arrives_becomes_a_favourite_here() {
        let mut rem = BTreeMap::new();
        rem.insert(
            "DCIM/Camera".to_string(),
            Kept {
                favourites: set(&["b.jpg"]),
                missing: set(&["b.jpg"]),
            },
        );
        let m = merge(&BTreeMap::new(), &rem, &|_, _| true);
        assert_eq!(m.arrived["DCIM/Camera"], set(&["b.jpg"]));
        assert_eq!(m.names["DCIM/Camera"], set(&["b.jpg"]));
        assert!(m.kept["DCIM/Camera"].missing.is_empty());
    }

    #[test]
    fn changes_from_another_phone_only_touch_photos_that_are_here() {
        let (add, remove) = changes(
            &set(&["a.jpg", "b.jpg", "gone.jpg"]),
            &set(&["b.jpg", "c.jpg"]),
            &|n| n != "gone.jpg",
        );
        assert_eq!(add, vec!["a.jpg".to_string()]);
        assert_eq!(remove, vec!["c.jpg".to_string()]);
    }

    #[test]
    fn a_record_carries_names_only() {
        let r = record("DCIM/Camera", &set(&["b.jpg", "a.jpg"]));
        assert_eq!(r.as_object().unwrap().len(), 3);
        assert_eq!(folder_of(&r).as_deref(), Some("DCIM/Camera"));
        assert_eq!(names_of(&r), set(&["a.jpg", "b.jpg"]));
        let odd = json!({"path": "../x", "favourites": ["../a", 3, "ok.jpg"]});
        assert_eq!(folder_of(&odd), None);
        assert_eq!(names_of(&odd), set(&["ok.jpg"]));
        let mut all = BTreeMap::new();
        all.insert(
            "DCIM/Camera".to_string(),
            Kept {
                favourites: set(&["a.jpg"]),
                missing: set(&[]),
            },
        );
        all.insert("Empty".to_string(), Kept::default());
        let text = write_store(&all);
        assert_eq!(text, r#"{"DCIM/Camera":{"f":["a.jpg"],"m":[]}}"#);
        assert_eq!(read_store(&text).len(), 1);
    }
}
