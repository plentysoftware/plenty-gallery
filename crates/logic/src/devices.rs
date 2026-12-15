//! Other ways to sync (0.20.4's `GalleryPhoneSync`): your albums' favourites and your settings, the same on your other
//! device (paired by QR code, or through a folder), through Plenty Core's runner (`plenty_sync::phone::runner`).
//! Never the photos. Each album with favourites is one record by its folder under the storage ("DCIM/Camera"), its id
//! `album:<folder>` on every device; a favourite whose photo isn't here yet is remembered and ticked when it arrives
//! (`gallery_album_sync.json`). The settings are one record (`settings`): `{"Prefs": {…}}`, this phone's own keys left
//! out, as 0.20.4's settings file.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Mutex, MutexGuard};

use gallery::albumsync::{self as rules, ALBUMS, SETTINGS, SETTINGS_ID, STORE};
use plenty_sync::phone::core::{Records, Store as SyncStore};
use serde_json::{Map, Value};

use crate::keep::Kept;
use crate::phone::Phone;

/// The app's key, as other devices know it.
pub const APP: &str = crate::APP;
/// The background job that syncs with your other devices and the folder.
pub const JOB: &str = crate::phone::jobs::OTHER;

/// Gallery's records for the runner.
pub struct GalleryRecords<'a> {
    kept: &'a Mutex<Kept>,
    root: String,
    now: i64,
    store_here: Option<std::path::PathBuf>,
    store_old: Option<std::path::PathBuf>,
    changed: Mutex<bool>,
}

impl<'a> GalleryRecords<'a> {
    /// Gallery's records now.
    pub fn new(kept: &'a Mutex<Kept>, phone: &dyn Phone) -> GalleryRecords<'a> {
        GalleryRecords {
            kept,
            root: phone.storage_root().trim_end_matches('/').to_string(),
            now: phone.now(),
            store_here: phone.data_dir().map(|d| d.join(STORE)),
            store_old: phone.files_dir().map(|d| d.join(STORE)),
            changed: Mutex::new(false),
        }
    }

    fn t(&self) -> MutexGuard<'_, Kept> {
        self.kept.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn mark(&self) {
        *self.changed.lock().unwrap_or_else(|e| e.into_inner()) = true;
    }

    /// Whether anything changed here.
    pub fn did_change(&self) -> bool {
        *self.changed.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn exists(&self, folder: &str, name: &str) -> bool {
        std::path::Path::new(&format!("{}/{folder}/{name}", self.root)).exists()
    }

    fn path(&self, folder: &str, name: &str) -> String {
        format!("{}/{folder}/{name}", self.root)
    }

    /// What was synced last (0.20.4's file is read when there's no newer one; it's never changed).
    fn remembered(&self) -> BTreeMap<String, rules::Kept> {
        let read = |p: &Option<std::path::PathBuf>| {
            p.as_ref()
                .and_then(|p| std::fs::read_to_string(p).ok())
                .map(|t| rules::read_store(&t))
        };
        read(&self.store_here)
            .or_else(|| read(&self.store_old))
            .unwrap_or_default()
    }

    fn remember(&self, all: &BTreeMap<String, rules::Kept>) {
        let Some(p) = &self.store_here else { return };
        if let Some(d) = p.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let tmp = p.with_extension("json.tmp");
        if std::fs::write(&tmp, rules::write_store(all)).is_ok() {
            let _ = std::fs::rename(tmp, p);
        }
    }

    fn favourite(&self, t: &mut Kept, path: &str, on: bool) {
        if t.set_favourite(path, on, self.now).is_ok() {
            self.mark();
        }
    }
}

fn object(v: Value) -> Map<String, Value> {
    match v {
        Value::Object(o) => o,
        _ => Map::new(),
    }
}

impl SyncStore for GalleryRecords<'_> {
    fn records(&self, collection: &str) -> Result<Records, String> {
        match collection {
            ALBUMS => {
                let mut t = self.t();
                let local = rules::by_folder(t.favourites.iter(), &self.root);
                let merged = rules::merge(&local, &self.remembered(), &|f, n| self.exists(f, n));
                // a favourite's photo that has arrived since (it was only on the other device): a favourite here too
                for (folder, names) in &merged.arrived {
                    for n in names {
                        let p = self.path(folder, n);
                        self.favourite(&mut t, &p, true);
                    }
                }
                self.remember(&merged.kept);
                Ok(merged
                    .names
                    .iter()
                    .map(|(folder, names)| (folder.clone(), object(rules::record(folder, names))))
                    .collect())
            }
            SETTINGS => {
                let t = self.t();
                let mut o = Map::new();
                o.insert("Prefs".into(), Value::Object(t.settings_to_share()));
                Ok(vec![(SETTINGS_ID.to_string(), o)])
            }
            _ => Ok(Vec::new()),
        }
    }

    fn shared_id_of(
        &self,
        collection: &str,
        local: &str,
        _data: &Map<String, Value>,
    ) -> Option<String> {
        Some(if collection == SETTINGS {
            SETTINGS_ID.to_string()
        } else {
            rules::shared_id(local)
        })
    }

    fn write(
        &self,
        collection: &str,
        _local: Option<&str>,
        data: &Map<String, Value>,
    ) -> Result<Option<String>, String> {
        match collection {
            ALBUMS => {
                let v = Value::Object(data.clone());
                let Some(folder) = rules::folder_of(&v) else {
                    return Ok(None);
                };
                let names = rules::names_of(&v);
                let mut t = self.t();
                let here: BTreeSet<String> = rules::by_folder(t.favourites.iter(), &self.root)
                    .remove(&folder)
                    .unwrap_or_default();
                let (add, remove) = rules::changes(&names, &here, &|n| self.exists(&folder, n));
                for n in add {
                    let p = self.path(&folder, &n);
                    self.favourite(&mut t, &p, true);
                }
                for n in remove {
                    let p = self.path(&folder, &n);
                    self.favourite(&mut t, &p, false);
                }
                // the ones whose photo isn't here yet are remembered (and ticked here when it arrives)
                let mut all = self.remembered();
                let missing = names
                    .iter()
                    .filter(|n| !self.exists(&folder, n))
                    .cloned()
                    .collect();
                all.insert(
                    folder.clone(),
                    rules::Kept {
                        favourites: names,
                        missing,
                    },
                );
                self.remember(&all);
                Ok(Some(folder))
            }
            SETTINGS => {
                let mut t = self.t();
                if let Some(Value::Object(prefs)) = data.get("Prefs") {
                    for (k, v) in prefs {
                        if gallery::settings::is_this_phone_only(k)
                            || gallery::settings::default_of(k).is_none()
                        {
                            continue;
                        }
                        if t.setting(k).as_ref() != Some(v) && t.set(k, v.clone()).is_ok() {
                            self.mark();
                        }
                    }
                }
                Ok(Some(SETTINGS_ID.to_string()))
            }
            _ => Ok(None),
        }
    }

    fn delete(&self, collection: &str, local: &str) -> Result<(), String> {
        // settings are never deleted; an album's favourites all taken off on the other device go here too
        if collection != ALBUMS {
            return Ok(());
        }
        let Some(folder) = rules::clean_folder(local) else {
            return Ok(());
        };
        let mut t = self.t();
        let names = rules::by_folder(t.favourites.iter(), &self.root)
            .remove(&folder)
            .unwrap_or_default();
        for n in names {
            let p = self.path(&folder, &n);
            self.favourite(&mut t, &p, false);
        }
        let mut all = self.remembered();
        all.remove(&folder);
        self.remember(&all);
        Ok(())
    }
}

/// One sync with your other devices and the folder.
#[allow(clippy::too_many_arguments)]
pub fn run<'f>(
    phone: &dyn Phone,
    kept: &Mutex<Kept>,
    keep: &plenty_sync::phone::keep::Keep,
    nearby: &dyn plenty_sync::phone::runner::Nearby,
    open_folder: &dyn Fn(&str) -> Option<Box<dyn plenty_sync::phone::folder::Folder + 'f>>,
    backup_password: &dyn Fn() -> Option<String>,
    name: &str,
    listen_ms: i64,
    manual: bool,
) -> plenty_sync::phone::runner::Ran {
    use plenty_sync::phone::runner::{self, App};
    let now = phone.now();
    let store = GalleryRecords::new(kept, phone);
    let app = App {
        app: APP,
        name,
        collections: vec![ALBUMS.to_string(), SETTINGS.to_string()],
        store: &store,
        phone: true,
        folder: true,
        files: false,
    };
    let clock = || {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| i64::try_from(d.as_millis()).unwrap_or(now))
            .unwrap_or(now)
    };
    let ran = runner::run(
        keep,
        &app,
        nearby,
        open_folder,
        backup_password,
        listen_ms,
        manual,
        &clock,
    );
    phone.log(&format!("other sync: {} changed", ran.changed));
    ran
}

/// The next background sync with your other devices and the folder, at the next whole interval on the clock (so
/// paired devices meet), if anything is set up.
pub fn schedule(phone: &dyn Phone, keep: &plenty_sync::phone::keep::Keep, minutes: i64) {
    if keep.is_set_up(phone.now()) {
        let ms = plenty_sync::phone::runner::delay_to_slot(phone.now(), minutes.max(15));
        phone.run_later(JOB, ms / 1000);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;

    #[test]
    fn albums_and_settings_both_ways() {
        let t = tempfile::tempdir().unwrap();
        let f = Fake::new(t.path().to_path_buf());
        let a = f.add_photo("DCIM/Camera/a.jpg", 1, b"a");
        let _b = f.add_photo("DCIM/Camera/b.jpg", 1, b"b");
        let mut k = Kept::open_in(&t.path().join("k")).unwrap();
        k.set_favourite(&a, true, 1).unwrap();
        k.set(
            gallery::settings::EXCLUDED_FOLDERS,
            serde_json::json!(["/x"]),
        )
        .unwrap();
        let kept = Mutex::new(k);
        let r = GalleryRecords::new(&kept, &f);
        let albums = r.records(ALBUMS).unwrap();
        assert_eq!(albums.len(), 1);
        assert_eq!(albums[0].0, "DCIM/Camera");
        assert_eq!(albums[0].1["favourites"], serde_json::json!(["a.jpg"]));
        assert_eq!(
            r.shared_id_of(ALBUMS, "DCIM/Camera", &Map::new())
                .as_deref(),
            Some("album:DCIM/Camera")
        );
        let s = r.records(SETTINGS).unwrap();
        assert!(!s[0].1["Prefs"]
            .as_object()
            .unwrap()
            .contains_key(gallery::settings::EXCLUDED_FOLDERS));
        // from the other device: b and a photo not here yet
        let incoming = object(serde_json::json!({
            "kind": "album", "path": "DCIM/Camera", "favourites": ["b.jpg", "later.jpg"]
        }));
        assert_eq!(
            r.write(ALBUMS, None, &incoming).unwrap().as_deref(),
            Some("DCIM/Camera")
        );
        assert!(r.did_change());
        {
            let k = kept.lock().unwrap();
            assert!(!k.favourites.contains(&a));
            assert!(k.favourites.iter().any(|p| p.ends_with("b.jpg")));
        }
        // the photo arrives: it's a favourite at the next sync
        f.add_photo("DCIM/Camera/later.jpg", 1, b"l");
        let again = r.records(ALBUMS).unwrap();
        assert_eq!(
            again[0].1["favourites"],
            serde_json::json!(["b.jpg", "later.jpg"])
        );
        assert!(kept
            .lock()
            .unwrap()
            .favourites
            .iter()
            .any(|p| p.ends_with("later.jpg")));
        // settings from the other device; this phone's own keys stay
        let prefs = object(serde_json::json!({"Prefs": {
            gallery::settings::MEMORIES: false,
            gallery::settings::EXCLUDED_FOLDERS: ["/y"],
        }}));
        r.write(SETTINGS, None, &prefs).unwrap();
        let k = kept.lock().unwrap();
        assert!(!k.flag(gallery::settings::MEMORIES));
        assert_eq!(
            k.paths(gallery::settings::EXCLUDED_FOLDERS),
            vec!["/x".to_string()]
        );
        drop(k);
        r.delete(ALBUMS, "DCIM/Camera").unwrap();
        assert!(kept.lock().unwrap().favourites.is_empty());
    }
}
