//! What's kept (handover §9). Photos stay files in the phone's folders: Gallery keeps only what it knows about them.
//! Plenty Core's store holds favourites, fixed dates taken, folder widgets and the bin's entries, each as 0.20.4's
//! `gallery.db` had them; `gallery-app.json` beside it keeps the settings (0.20.4's keys), the shared settings, App
//! lock, this phone's own state and whether the takeover ran. The bin's copies stay where 0.20.4 put them, in the
//! app's files folder in a copy of their paths.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use gallery::media::Medium;
use plenty_store::{Store, StoreError};
use plenty_ui::lock::Lock;
use plenty_ui::shared::Shared;
use serde_json::{json, Map, Value};

use crate::phone::Phone;

/// The app's state file, beside the store.
pub const STATE_FILE: &str = "gallery-app.json";

/// The store's collections.
pub mod coll {
    /// Favourites, by path.
    pub const FAVOURITE: &str = "favourite";
    /// Fixed dates taken, by path (0.20.4's `date_takens`).
    pub const DATE_TAKEN: &str = "date_taken";
    /// Folder widgets, by widget id.
    pub const WIDGET: &str = "widget";
    /// The bin's entries, by where each came from.
    pub const BINNED: &str = "binned";
}

/// Something that stopped keeping, in plain words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem(pub String);

impl std::fmt::Display for Problem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<StoreError> for Problem {
    fn from(e: StoreError) -> Problem {
        Problem(e.to_string())
    }
}

impl From<std::io::Error> for Problem {
    fn from(_: std::io::Error) -> Problem {
        Problem("The phone's storage couldn't be written. Is it full?".into())
    }
}

/// A photo in the bin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Binned {
    /// Where it was.
    pub from: String,
    /// Its copy, relative to the app's files folder.
    pub copy: String,
    /// When it went in (ms).
    pub at: i64,
    /// A video.
    pub video: bool,
}

/// This phone's own bookkeeping: the parcels round. Never exported, never sent.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Own {
    /// When the last round finished (ms), or 0.
    pub last_sync: i64,
    /// The last round's problem, in plain words.
    pub last_problem: Option<String>,
    /// Where the inbox key was published ("server/device"), as 0.20.4's `published_to`.
    pub published_to: String,
    /// The inbox key's public half (base64url SPKI), as 0.20.4's `parcel_inbox_public`.
    pub inbox_public: String,
    /// Parcels already told about.
    pub noticed: BTreeSet<String>,
    /// The server takes parcels.
    pub server_has_parcels: bool,
    /// Other ways to sync: how often (minutes; 0 is the usual hour).
    pub sync_minutes: i64,
}

impl Own {
    /// Other ways to sync's interval in minutes.
    pub fn every(&self) -> i64 {
        if self.sync_minutes <= 0 {
            60
        } else {
            self.sync_minutes.clamp(15, 24 * 60)
        }
    }
}

/// This phone's own state, beside the store.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct State {
    /// Gallery's settings under 0.20.4's keys, as plain JSON values.
    pub settings: BTreeMap<String, Value>,
    /// The shared settings (look, accessibility, region, screenshots, the bin's explanation): Plenty Core's.
    pub shared: Shared,
    /// App lock.
    pub lock: Lock,
    /// This phone's own bookkeeping.
    pub own: Own,
    /// First open is done (or 0.20.4 was here).
    pub welcomed: bool,
    /// 0.20.4's files have been taken over (or there were none).
    pub taken_over: bool,
    /// The first time something went in the bin was explained.
    pub bin_explained: bool,
}

fn strings(v: Option<&Value>) -> BTreeSet<String> {
    v.and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

impl State {
    fn read(text: &str) -> State {
        let Ok(Value::Object(o)) = serde_json::from_str::<Value>(text) else {
            return State::default();
        };
        let obj = |k: &str| {
            o.get(k)
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default()
        };
        let b = |k: &str| o.get(k).and_then(Value::as_bool).unwrap_or(false);
        let p = obj("phone");
        let ps = |k: &str| p.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        State {
            settings: obj("settings").into_iter().collect(),
            shared: if o.contains_key("Prefs") {
                Shared::from_prefs(&obj("Prefs"))
            } else {
                Shared::default()
            },
            lock: Lock::from_prefs(&obj("lock")),
            own: Own {
                last_sync: p.get("last_sync").and_then(Value::as_i64).unwrap_or(0),
                last_problem: Some(ps("last_problem")).filter(|s| !s.is_empty()),
                published_to: ps("published_to"),
                inbox_public: ps("inbox_public"),
                noticed: strings(p.get("noticed")),
                server_has_parcels: p
                    .get("server_has_parcels")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
                sync_minutes: p.get("sync_minutes").and_then(Value::as_i64).unwrap_or(0),
            },
            welcomed: b("welcomed"),
            taken_over: b("takenOver"),
            bin_explained: b("binExplained"),
        }
    }

    fn write(&self) -> String {
        json!({
            "settings": self.settings,
            "Prefs": Value::Object(self.shared.to_prefs()),
            "lock": Value::Object(self.lock.to_prefs()),
            "phone": {
                "last_sync": self.own.last_sync,
                "last_problem": self.own.last_problem,
                "published_to": self.own.published_to,
                "inbox_public": self.own.inbox_public,
                "noticed": self.own.noticed,
                "server_has_parcels": self.own.server_has_parcels,
                "sync_minutes": self.own.sync_minutes,
            },
            "welcomed": self.welcomed,
            "takenOver": self.taken_over,
            "binExplained": self.bin_explained,
        })
        .to_string()
    }
}

/// Everything kept, open.
pub struct Kept {
    /// The store.
    pub store: Store,
    dir: PathBuf,
    /// Favourite photos' paths.
    pub favourites: BTreeSet<String>,
    /// Fixed dates taken (path → ms).
    pub dates: BTreeMap<String, i64>,
    /// Folder widgets (widget id → folder).
    pub widgets: BTreeMap<i64, String>,
    /// The bin, newest first.
    pub bin: Vec<Binned>,
    /// This phone's own state.
    pub state: State,
    /// Every photo and video, as last listed.
    pub media: Vec<Medium>,
    /// When they were listed (ms), 0 when not yet.
    pub listed_at: i64,
}

impl Kept {
    /// Opens (or makes) what's kept in `dir`.
    pub fn open_in(dir: &Path) -> Result<Kept, Problem> {
        fs::create_dir_all(dir)?;
        let store = Store::open(dir)?;
        let text = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        let favourites = store
            .list(coll::FAVOURITE)?
            .iter()
            .map(|s| text(&s.data, "path"))
            .filter(|p| p.starts_with('/'))
            .collect();
        let dates = store
            .list(coll::DATE_TAKEN)?
            .iter()
            .filter_map(|s| Some((text(&s.data, "path"), s.data.get("taken")?.as_i64()?)))
            .collect();
        let widgets = store
            .list(coll::WIDGET)?
            .iter()
            .filter_map(|s| Some((s.data.get("widget")?.as_i64()?, text(&s.data, "folder"))))
            .collect();
        let mut bin: Vec<Binned> = store
            .list(coll::BINNED)?
            .iter()
            .map(|s| Binned {
                from: text(&s.data, "from"),
                copy: text(&s.data, "copy"),
                at: s.data.get("at").and_then(Value::as_i64).unwrap_or(0),
                video: s
                    .data
                    .get("video")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
            })
            .filter(|b| b.from.starts_with('/') && !b.copy.is_empty())
            .collect();
        bin.sort_by_key(|b| std::cmp::Reverse(b.at));
        let state = fs::read_to_string(dir.join(STATE_FILE))
            .map(|t| State::read(&t))
            .unwrap_or_default();
        Ok(Kept {
            store,
            dir: dir.to_path_buf(),
            favourites,
            dates,
            widgets,
            bin,
            state,
            media: Vec::new(),
            listed_at: 0,
        })
    }

    /// Opens what's kept on the phone.
    pub fn open(phone: &dyn Phone) -> Result<Kept, Problem> {
        let dir = phone
            .data_dir()
            .ok_or_else(|| Problem("The app's folder couldn't be found.".into()))?;
        Kept::open_in(&dir)
    }

    /// The store's folder.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Writes the state file (atomically).
    pub fn save_state(&self) -> Result<(), Problem> {
        let tmp = self.dir.join(format!("{STATE_FILE}.tmp"));
        fs::write(&tmp, self.state.write())?;
        fs::rename(&tmp, self.dir.join(STATE_FILE))?;
        Ok(())
    }

    /// A setting's value: kept, else its default.
    pub fn setting(&self, key: &str) -> Option<Value> {
        self.state
            .settings
            .get(key)
            .cloned()
            .or_else(|| gallery::settings::default_of(key))
    }

    /// A switch.
    pub fn flag(&self, key: &str) -> bool {
        self.setting(key).and_then(|v| v.as_bool()).unwrap_or(false)
    }

    /// A number, kept in its range.
    pub fn number(&self, key: &str) -> i64 {
        let v = self.setting(key).and_then(|v| v.as_i64()).unwrap_or(0);
        gallery::settings::clamp(key, v)
    }

    /// A list of paths (left-out and extra folders, pinned albums).
    pub fn paths(&self, key: &str) -> Vec<String> {
        strings(self.state.settings.get(key)).into_iter().collect()
    }

    /// Sets a setting and saves.
    pub fn set(&mut self, key: &str, v: Value) -> Result<(), Problem> {
        self.state.settings.insert(key.to_string(), v);
        self.save_state()
    }

    /// Favourite or not.
    pub fn set_favourite(&mut self, path: &str, on: bool, now: i64) -> Result<(), Problem> {
        if on {
            if self.favourites.insert(path.to_string()) {
                self.store
                    .put(coll::FAVOURITE, path, json!({ "path": path }), now)?;
            }
        } else if self.favourites.remove(path) {
            self.store.forget(coll::FAVOURITE, path)?;
        }
        Ok(())
    }

    /// A fixed date taken.
    pub fn set_date(&mut self, path: &str, taken: i64, now: i64) -> Result<(), Problem> {
        self.dates.insert(path.to_string(), taken);
        self.store.put(
            coll::DATE_TAKEN,
            path,
            json!({ "path": path, "taken": taken }),
            now,
        )?;
        Ok(())
    }

    /// A folder widget's folder.
    pub fn set_widget(&mut self, widget: i64, folder: &str, now: i64) -> Result<(), Problem> {
        self.widgets.insert(widget, folder.to_string());
        self.store.put(
            coll::WIDGET,
            &widget.to_string(),
            json!({ "widget": widget, "folder": folder }),
            now,
        )?;
        Ok(())
    }

    /// Puts an entry in the bin's list.
    pub fn add_binned(&mut self, b: Binned, now: i64) -> Result<(), Problem> {
        self.store.put(
            coll::BINNED,
            &b.from,
            json!({ "from": b.from, "copy": b.copy, "at": b.at, "video": b.video }),
            now,
        )?;
        self.bin.retain(|x| x.from != b.from);
        self.bin.insert(0, b);
        Ok(())
    }

    /// Takes an entry off the bin's list.
    pub fn forget_binned(&mut self, from: &str) -> Result<(), Problem> {
        self.store.forget(coll::BINNED, from)?;
        self.bin.retain(|b| b.from != from);
        Ok(())
    }

    /// A path moved or renamed: its favourite and fixed date follow.
    pub fn moved(&mut self, from: &str, to: &str, now: i64) -> Result<(), Problem> {
        if self.favourites.contains(from) {
            self.set_favourite(from, false, now)?;
            self.set_favourite(to, true, now)?;
        }
        if let Some(t) = self.dates.remove(from) {
            self.store.forget(coll::DATE_TAKEN, from)?;
            self.set_date(to, t, now)?;
        }
        Ok(())
    }

    /// The media list's settings as Folders.
    pub fn folders(
        &self,
        root: &str,
        hidden: Vec<String>,
        show_hidden_now: bool,
        show_excluded_now: bool,
    ) -> gallery::media::Folders {
        gallery::media::Folders {
            excluded: self.paths(gallery::settings::EXCLUDED_FOLDERS),
            hidden,
            show_hidden: self.flag(gallery::settings::SHOW_HIDDEN_MEDIA) || show_hidden_now,
            show_excluded: show_excluded_now,
            root: root.to_string(),
        }
    }

    /// Everything Gallery's own settings say, for the settings file and Other ways to sync (this phone's own keys
    /// left out).
    pub fn settings_to_share(&self) -> Map<String, Value> {
        self.state
            .settings
            .iter()
            .filter(|(k, _)| !gallery::settings::is_this_phone_only(k))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kept_and_read_back() {
        let t = tempfile::tempdir().unwrap();
        {
            let mut k = Kept::open_in(t.path()).unwrap();
            k.set_favourite("/s/a.jpg", true, 1).unwrap();
            k.set_date("/s/a.jpg", 99, 1).unwrap();
            k.set_widget(7, "/s/DCIM", 1).unwrap();
            k.add_binned(
                Binned {
                    from: "/s/b.jpg".into(),
                    copy: "s/b.jpg".into(),
                    at: 5,
                    video: false,
                },
                1,
            )
            .unwrap();
            k.state.welcomed = true;
            k.state.own.noticed.insert("pcl_x".into());
            k.set(gallery::settings::COLUMNS, json!(3)).unwrap();
        }
        let mut k = Kept::open_in(t.path()).unwrap();
        assert!(k.favourites.contains("/s/a.jpg"));
        assert_eq!(k.dates["/s/a.jpg"], 99);
        assert_eq!(k.widgets[&7], "/s/DCIM");
        assert_eq!(k.bin.len(), 1);
        assert!(k.state.welcomed);
        assert!(k.state.own.noticed.contains("pcl_x"));
        assert_eq!(k.number(gallery::settings::COLUMNS), 3);
        assert!(k.flag(gallery::settings::USE_RECYCLE_BIN));
        k.moved("/s/a.jpg", "/s/c.jpg", 2).unwrap();
        assert!(k.favourites.contains("/s/c.jpg") && !k.favourites.contains("/s/a.jpg"));
        assert_eq!(k.dates.get("/s/c.jpg"), Some(&99));
        k.forget_binned("/s/b.jpg").unwrap();
        assert!(k.bin.is_empty());
        k.set(gallery::settings::EXCLUDED_FOLDERS, json!(["/s/x"]))
            .unwrap();
        assert!(!k
            .settings_to_share()
            .contains_key(gallery::settings::EXCLUDED_FOLDERS));
        k.set(gallery::settings::MEMORIES, json!(false)).unwrap();
        assert!(k
            .settings_to_share()
            .contains_key(gallery::settings::MEMORIES));
    }
}
