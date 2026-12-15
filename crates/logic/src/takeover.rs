//! 0.20.4's files, read once and moved in (handover §9). Nothing old is changed or deleted: a failed takeover is
//! tried again next time, and 0.20.4's files stay for a phone that goes back.
//!
//! - `shared_prefs/Prefs.xml`: every setting under its key (the dropped ones read and forgotten), the shared look and
//!   App lock through Plenty Core, this phone's own keys kept here only.
//! - `databases/gallery.db` (Room, version 10): `favorites`, `date_takens`, `widgets`, and the bin's rows in `media`
//!   (`deleted_ts`), whose copies stay in the app's files folder, keeping their days left.
//! - `shared_prefs/plenty_gallery_parcels.xml`: where the inbox key was published and its public half; the private
//!   half stays sealed where it is (`crate::INBOX_KEY`).
//! - `files/gallery_album_sync.json` stays where it is and is used in place.

use std::collections::BTreeMap;
use std::path::Path;

use gallery::settings as k;
use plenty_store::takeover::{read_prefs, Pref};
use serde_json::{Map, Value};

use crate::keep::{Binned, Kept, Problem};

/// Prefixes of per-folder keys that carry over.
const FOLDER_KEYS: &[&str] = &[
    k::SORT_FOLDER_PREFIX,
    k::GROUP_FOLDER_PREFIX,
    "last_video_position_",
];

/// Single keys that carry over besides those with defaults.
const MORE_KEYS: &[&str] = &[
    k::EXCLUDED_FOLDERS,
    k::INCLUDED_FOLDERS,
    k::PINNED_FOLDERS,
    k::DEFAULT_FOLDER,
    k::ALBUM_COVERS,
    k::PLAYBACK_SPEED,
    k::HIDDEN_PROTECTION,
    "password_hash",
    "protection_type",
    k::EXCLUDED_PROTECTION,
    "excluded_password_hash",
    "excluded_protection_type",
    "delete_password_hash",
    "delete_protection_type",
    k::LAST_BIN_CHECK,
];

/// What was found and moved in, for the log (counts only).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Moved {
    /// Settings.
    pub settings: usize,
    /// Favourites.
    pub favourites: usize,
    /// Fixed dates.
    pub dates: usize,
    /// Widgets.
    pub widgets: usize,
    /// Things in the bin.
    pub binned: usize,
}

fn carries(key: &str) -> bool {
    k::DEFAULTS.iter().any(|(d, _)| *d == key)
        || MORE_KEYS.contains(&key)
        || FOLDER_KEYS.iter().any(|p| key.starts_with(p))
}

/// The settings from 0.20.4's `Prefs.xml`: Gallery's own (under their keys) and the plain map for Plenty Core's
/// shared settings and App lock.
pub fn settings_from(
    prefs: &BTreeMap<String, Pref>,
) -> (BTreeMap<String, Value>, Map<String, Value>) {
    let plain: Map<String, Value> = prefs.iter().map(|(k, v)| (k.clone(), v.plain())).collect();
    let mine = prefs
        .iter()
        .filter(|(key, _)| carries(key) && !k::DROPPED.contains(&key.as_str()))
        .map(|(key, v)| (key.clone(), v.plain()))
        .collect();
    (mine, plain)
}

/// What `gallery.db` holds that carries over.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Db {
    /// Favourite paths.
    pub favourites: Vec<String>,
    /// (path, date taken ms).
    pub dates: Vec<(String, i64)>,
    /// (widget id, folder).
    pub widgets: Vec<(i64, String)>,
    /// The bin's rows: (bin path, deleted ms, a video).
    pub bin: Vec<(String, i64, bool)>,
}

/// Reads `gallery.db` (opened read-only; a table that isn't there gives nothing).
pub fn read_db(path: &Path) -> Result<Db, Problem> {
    use rusqlite::{Connection, OpenFlags};
    let c = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|_| Problem("0.20.4's photo list couldn't be read.".into()))?;
    let mut db = Db::default();
    if let Ok(mut s) = c.prepare("SELECT full_path FROM favorites LIMIT 200000") {
        if let Ok(rows) = s.query_map([], |r| r.get::<_, String>(0)) {
            db.favourites = rows.flatten().filter(|p| p.starts_with('/')).collect();
        }
    }
    if let Ok(mut s) = c.prepare("SELECT full_path, date_taken FROM date_takens LIMIT 200000") {
        if let Ok(rows) = s.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))) {
            db.dates = rows
                .flatten()
                .filter(|(p, t)| p.starts_with('/') && *t > 0)
                .collect();
        }
    }
    if let Ok(mut s) = c.prepare("SELECT widget_id, folder_path FROM widgets LIMIT 1000") {
        if let Ok(rows) = s.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))) {
            db.widgets = rows.flatten().collect();
        }
    }
    if let Ok(mut s) = c
        .prepare("SELECT full_path, deleted_ts, type FROM media WHERE deleted_ts != 0 LIMIT 100000")
    {
        if let Ok(rows) = s.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, i64>(2)?,
            ))
        }) {
            db.bin = rows.flatten().map(|(p, at, t)| (p, at, t == 2)).collect();
        }
    }
    Ok(db)
}

/// Takes 0.20.4's files over into `kept`, once. `app_dir` is the app's own folder. Ok(None) when it already ran or
/// there was nothing to take.
pub fn run(kept: &mut Kept, app_dir: &Path, now: i64) -> Result<Option<Moved>, Problem> {
    if kept.state.taken_over {
        return Ok(None);
    }
    let mut moved = Moved::default();
    let prefs_file = app_dir.join("shared_prefs").join("Prefs.xml");
    let db_file = app_dir.join("databases").join("gallery.db");
    let found = prefs_file.exists() || db_file.exists();
    if let Ok(text) = std::fs::read_to_string(&prefs_file) {
        let prefs =
            read_prefs(&text).map_err(|_| Problem("0.20.4's settings couldn't be read.".into()))?;
        let (mine, plain) = settings_from(&prefs);
        moved.settings = mine.len();
        kept.state.settings.extend(mine);
        kept.state.shared = plenty_ui::shared::Shared::from_prefs(&plain);
        kept.state.lock = plenty_ui::lock::Lock::from_prefs(&plain);
    }
    if let Ok(text) = std::fs::read_to_string(
        app_dir
            .join("shared_prefs")
            .join("plenty_gallery_parcels.xml"),
    ) {
        if let Ok(p) = read_prefs(&text) {
            let s = |key: &str| match p.get(key) {
                Some(Pref::Text(t)) => t.clone(),
                _ => String::new(),
            };
            kept.state.own.published_to = s("published_to");
            kept.state.own.inbox_public = s("parcel_inbox_public");
            kept.state.own.server_has_parcels =
                matches!(p.get("server_has_parcels"), Some(Pref::Bool(true)));
        }
    }
    if db_file.exists() {
        let db = read_db(&db_file)?;
        for p in &db.favourites {
            kept.set_favourite(p, true, now)?;
        }
        moved.favourites = db.favourites.len();
        for (p, t) in &db.dates {
            kept.set_date(p, *t, now)?;
        }
        moved.dates = db.dates.len();
        for (id, folder) in &db.widgets {
            kept.set_widget(*id, folder, now)?;
        }
        moved.widgets = db.widgets.len();
        for (bin_path, at, video) in &db.bin {
            let (Some(from), Some(copy)) = (
                gallery::bin::original_path(bin_path),
                bin_path
                    .strip_prefix(gallery::bin::PREFIX)
                    .map(|r| r.trim_start_matches('/').to_string()),
            ) else {
                continue;
            };
            kept.add_binned(
                Binned {
                    from,
                    copy,
                    at: *at,
                    video: *video,
                },
                now,
            )?;
            moved.binned += 1;
        }
    }
    kept.state.taken_over = true;
    if found {
        // 0.20.4 was here: first open never shows
        kept.state.welcomed = true;
    }
    kept.save_state()?;
    Ok(found.then_some(moved))
}

#[cfg(test)]
mod tests {
    use super::*;

    const PREFS: &str = r#"<?xml version='1.0' encoding='utf-8' standalone='yes' ?>
<map>
    <int name="plenty_gallery_columns" value="3" />
    <boolean name="loop_videos" value="true" />
    <boolean name="animate_gifs" value="false" />
    <set name="excluded_folders"><string>/storage/emulated/0/WhatsApp</string></set>
    <int name="sort_folder_/storage/emulated/0/DCIM/Camera" value="1025" />
    <string name="published_to">ignored here</string>
    <boolean name="was_plenty_gallery_prefs_moved" value="true" />
</map>"#;

    fn make_db(path: &Path) {
        let c = rusqlite::Connection::open(path).unwrap();
        c.execute_batch(
            "CREATE TABLE favorites (id INTEGER PRIMARY KEY, full_path TEXT, filename TEXT, parent_path TEXT);
             CREATE TABLE date_takens (id INTEGER PRIMARY KEY, full_path TEXT, filename TEXT, parent_path TEXT, date_taken INTEGER, last_fixed INTEGER, last_modified INTEGER);
             CREATE TABLE widgets (id INTEGER PRIMARY KEY, widget_id INTEGER, folder_path TEXT);
             CREATE TABLE media (id INTEGER PRIMARY KEY, filename TEXT, full_path TEXT, parent_path TEXT, last_modified INTEGER, date_taken INTEGER, size INTEGER, type INTEGER, video_duration INTEGER, is_favorite INTEGER, deleted_ts INTEGER, media_store_id INTEGER);
             INSERT INTO favorites (full_path, filename, parent_path) VALUES ('/storage/emulated/0/DCIM/Camera/a.jpg', 'a.jpg', '/storage/emulated/0/DCIM/Camera');
             INSERT INTO date_takens (full_path, filename, parent_path, date_taken, last_fixed, last_modified) VALUES ('/storage/emulated/0/DCIM/Camera/a.jpg', 'a.jpg', '/x', 1700000000000, 0, 0);
             INSERT INTO widgets (widget_id, folder_path) VALUES (12, '/storage/emulated/0/DCIM/Camera');
             INSERT INTO media (filename, full_path, parent_path, last_modified, date_taken, size, type, video_duration, is_favorite, deleted_ts, media_store_id) VALUES ('b.mp4', 'recycle_bin/storage/emulated/0/DCIM/Camera/b.mp4', 'recycle_bin/storage/emulated/0/DCIM/Camera', 0, 0, 5, 2, 0, 0, 1797000000000, 0);
             INSERT INTO media (filename, full_path, parent_path, last_modified, date_taken, size, type, video_duration, is_favorite, deleted_ts, media_store_id) VALUES ('c.jpg', '/storage/emulated/0/c.jpg', '/storage/emulated/0', 0, 0, 5, 1, 0, 0, 0, 0);",
        )
        .unwrap();
    }

    #[test]
    fn todays_files_come_across() {
        let t = tempfile::tempdir().unwrap();
        let app = t.path().join("app");
        std::fs::create_dir_all(app.join("shared_prefs")).unwrap();
        std::fs::create_dir_all(app.join("databases")).unwrap();
        std::fs::write(app.join("shared_prefs/Prefs.xml"), PREFS).unwrap();
        std::fs::write(
            app.join("shared_prefs/plenty_gallery_parcels.xml"),
            "<map><string name=\"published_to\">srv/dev</string><string name=\"parcel_inbox_public\">PUB</string></map>",
        )
        .unwrap();
        make_db(&app.join("databases/gallery.db"));
        let mut kept = Kept::open_in(&t.path().join("rust")).unwrap();
        let m = run(&mut kept, &app, 5).unwrap().unwrap();
        assert_eq!(m.favourites, 1);
        assert_eq!(m.dates, 1);
        assert_eq!(m.widgets, 1);
        assert_eq!(m.binned, 1);
        assert_eq!(kept.number(k::COLUMNS), 3);
        assert!(kept.flag(k::LOOP_VIDEOS));
        assert!(!kept.state.settings.contains_key("animate_gifs"));
        assert_eq!(
            kept.paths(k::EXCLUDED_FOLDERS),
            vec!["/storage/emulated/0/WhatsApp".to_string()]
        );
        assert!(kept
            .state
            .settings
            .contains_key("sort_folder_/storage/emulated/0/DCIM/Camera"));
        assert_eq!(kept.state.own.published_to, "srv/dev");
        assert_eq!(kept.state.own.inbox_public, "PUB");
        let b = &kept.bin[0];
        assert_eq!(b.from, "/storage/emulated/0/DCIM/Camera/b.mp4");
        assert_eq!(b.copy, "storage/emulated/0/DCIM/Camera/b.mp4");
        assert!(b.video);
        assert!(kept.state.welcomed);
        // once only
        assert_eq!(run(&mut kept, &app, 6).unwrap(), None);
        // the old files are untouched
        assert_eq!(
            std::fs::read_to_string(app.join("shared_prefs/Prefs.xml")).unwrap(),
            PREFS
        );
    }

    #[test]
    fn a_new_phone_has_nothing_to_take() {
        let t = tempfile::tempdir().unwrap();
        let mut kept = Kept::open_in(&t.path().join("rust")).unwrap();
        assert_eq!(run(&mut kept, &t.path().join("app"), 5).unwrap(), None);
        assert!(kept.state.taken_over);
        assert!(!kept.state.welcomed);
    }
}
