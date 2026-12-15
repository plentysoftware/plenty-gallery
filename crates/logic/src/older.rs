//! The older family share (0.20.4's `PhotoShares`, unchanged on the wire), for people whose Gallery has no inbox key
//! yet: each photo goes up as it is through the encrypted link, then one `photoshares` record says who they're for.
//! A phone that sees a record for its person saves the photos (now into Pictures › Shared with me, with the sealed
//! parcels) and ticks itself off in `got`; the sender's phone deletes its record once everyone has them, or after 30
//! days, and the server lets the files go.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufReader, BufWriter, Write};

use plenty_model::record::{Change, Record};
use plenty_model::source::{FileHash, Pending, SourceError, SyncSource};
use plenty_sync::engine::{Engine, Report};
use plenty_sync::Client;
use serde_json::{json, Map, Value};

use crate::connect::SHARED_WITH_ME;
use crate::phone::{channels, Notice, Phone};
use crate::{fill, w};

/// The records' collection.
pub const KIND: &str = "photoshares";
/// Days a share stays on the server at most.
pub const KEEP_DAYS: i64 = 30;
/// The most files one share brings in.
pub const MAX_FILES: usize = 500;
/// Where this phone's own shares still on the server are kept (0.20.4's file name, in the Rust store's folder; 0.20.4's
/// own copy in `files/` is read once and never changed).
pub const MINE: &str = "photo_shares_mine.json";
/// The notice for photos saved from an older share.
pub const NOTICE_OLDER: i32 = 34;

/// A new id for something sent: 18 random hex letters from the phone's random source.
fn random_hex(phone: &dyn Phone, n: usize) -> String {
    let seed = phone.seed();
    let mut s: String = seed.iter().map(|b| format!("{b:02x}")).collect();
    s.truncate(n);
    while s.len() < n {
        s.push('0');
    }
    s
}

/// A UUID-shaped id (0.20.4's `UUID.randomUUID()` for each file entry).
fn uuid(phone: &dyn Phone) -> String {
    let h = random_hex(phone, 32);
    format!(
        "{}-{}-4{}-a{}-{}",
        h.get(0..8).unwrap_or(""),
        h.get(8..12).unwrap_or(""),
        h.get(13..16).unwrap_or(""),
        h.get(17..20).unwrap_or(""),
        h.get(20..32).unwrap_or("")
    )
}

fn strings(v: Option<&Value>) -> Vec<String> {
    v.and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

/// Sends `paths` the older way to `to` (people's ids; everyone else on the server when `everyone`), each photo as it
/// is (without where it was taken when `strip`). How many went.
pub fn send(
    phone: &dyn Phone,
    client: &Client,
    paths: &[String],
    to: &[String],
    everyone: bool,
    strip: bool,
    progress: &dyn Fn(usize, usize),
) -> Result<usize, String> {
    if !client.is_joined() {
        return Err(w("pg_share_not_joined"));
    }
    let prefix = client.prefix().ok_or_else(|| w("pg_share_not_joined"))?;
    let me = client.person_id().unwrap_or_default();
    let recipients: Vec<String> = if everyone {
        client
            .people()
            .into_iter()
            .map(|(id, _)| id)
            .filter(|id| *id != me)
            .collect()
    } else {
        to.to_vec()
    };
    if recipients.is_empty() {
        return Err(w("pg_share_nobody"));
    }
    let cache = phone.cache_dir().ok_or_else(|| w("pg_share_failed"))?;
    let _ = std::fs::create_dir_all(&cache);
    let mut files = Vec::new();
    for (i, p) in paths.iter().enumerate() {
        progress(i, paths.len());
        let Ok(meta) = std::fs::metadata(p) else {
            continue;
        };
        let name = p.rsplit('/').next().unwrap_or(p).to_string();
        let mime = plenty_photo::kinds::mime_of(p).to_string();
        // the location taken out of a copy, never the photo itself
        let mut source = std::path::PathBuf::from(p);
        let mut temp = None;
        if strip && mime == "image/jpeg" && meta.len() <= 64 * 1024 * 1024 {
            if let Ok(mut bytes) = std::fs::read(p) {
                if plenty_photo::exif::strip_location(&mut bytes) {
                    let t = cache.join(format!("older-{i}.jpg"));
                    if std::fs::write(&t, &bytes).is_ok() {
                        source = t.clone();
                        temp = Some(t);
                    }
                }
            }
        }
        let size = std::fs::metadata(&source).map(|m| m.len()).unwrap_or(0);
        let open = || -> std::io::Result<Box<dyn std::io::Read + Send>> {
            Ok(Box::new(BufReader::new(File::open(&source)?)))
        };
        let r = client.upload_file(&open, size, &mime, &mut |_, _| {});
        if let Some(t) = temp {
            let _ = std::fs::remove_file(t);
        }
        let hash = r.map_err(|e| e.message)?;
        let taken = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0);
        files.push(json!({
            "id": uuid(phone),
            "name": name,
            "mime": mime,
            "size": meta.len(),
            "hash": hash,
            "taken": taken,
        }));
    }
    progress(paths.len(), paths.len());
    if files.is_empty() {
        return Err(w("pg_share_failed"));
    }
    let n = files.len();
    let my_name = client.person_name().unwrap_or_default();
    let share = if everyone {
        "household".to_string()
    } else {
        format!(
            "people:{}",
            recipients
                .iter()
                .map(|r| format!("{r}=edit"))
                .collect::<Vec<_>>()
                .join(",")
        )
    };
    let change = json!({
        "c": KIND,
        "id": format!("{prefix}ps-{}", random_hex(phone, 18)),
        "base": 0,
        "share": share,
        "deleted": false,
        "data": {
            "kind": "photos",
            "name": fill(&format!("pg_share_name#{}", if n == 1 { "one" } else { "other" }), &[&n.to_string(), &my_name]),
            "files": files,
            "to": recipients,
            "got": [],
            "sent": phone.now(),
        }
    });
    let r = push(client, vec![change])?;
    match r.first() {
        Some(x) if x.get("ok").and_then(Value::as_bool) == Some(true) => Ok(n),
        Some(x) => Err(x
            .get("error")
            .and_then(Value::as_str)
            .map(str::to_string)
            .unwrap_or_else(|| w("pg_share_failed"))),
        None => Err(w("pg_share_failed")),
    }
}

fn push(client: &Client, changes: Vec<Value>) -> Result<Vec<Value>, String> {
    let answer = client
        .call(
            "POST",
            "/api/v1/sync",
            Some(&json!({ "lastWins": true, "changes": changes })),
        )
        .map_err(|e| e.message)?;
    Ok(answer
        .get("results")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default())
}

/// The records the pull brings, collected (nothing is sent through the engine: shares go up with [`send`]).
#[derive(Default)]
struct Collected {
    records: std::sync::Mutex<Vec<Record>>,
}

impl SyncSource for Collected {
    fn collections(&self) -> Vec<String> {
        vec![KIND.to_string()]
    }
    fn pending(&self, _collection: &str) -> Result<Vec<Pending>, SourceError> {
        Ok(Vec::new())
    }
    fn sent(&self, _c: &str, _id: &str, _rev: i64, _mark: u64) -> Result<(), SourceError> {
        Ok(())
    }
    fn apply(&self, record: &Record) -> Result<(), SourceError> {
        if let Ok(mut r) = self.records.lock() {
            r.push(record.clone());
        }
        Ok(())
    }
    fn open_file(&self, _hash: &FileHash) -> Result<Box<dyn std::io::Read + Send>, SourceError> {
        Err(SourceError("no files go up this way".into()))
    }
    fn save_file(
        &self,
        _hash: &FileHash,
        _data: &mut dyn std::io::Read,
    ) -> Result<(), SourceError> {
        Ok(())
    }
    fn stays_here(&self, _change: &Change) -> bool {
        false
    }
}

/// This phone's own shares still on the server (id → what it says).
pub fn load_mine(phone: &dyn Phone) -> BTreeMap<String, Value> {
    let read = |p: std::path::PathBuf| -> Option<BTreeMap<String, Value>> {
        let t = std::fs::read_to_string(p).ok()?;
        let o: Map<String, Value> = serde_json::from_str(&t).ok()?;
        Some(o.into_iter().collect())
    };
    phone
        .data_dir()
        .and_then(|d| read(d.join(MINE)))
        .or_else(|| phone.files_dir().and_then(|d| read(d.join(MINE))))
        .unwrap_or_default()
}

fn save_mine(phone: &dyn Phone, mine: &BTreeMap<String, Value>) {
    let Some(d) = phone.data_dir() else { return };
    let _ = std::fs::create_dir_all(&d);
    let o: Map<String, Value> = mine.clone().into_iter().collect();
    let tmp = d.join(format!("{MINE}.tmp"));
    if std::fs::write(&tmp, Value::Object(o).to_string()).is_ok() {
        let _ = std::fs::rename(tmp, d.join(MINE));
    }
}

/// What to do with the records a pull brought: (to bring in: id, rev, data, who from), and this phone's own changed.
pub fn sort_out(
    records: &[Record],
    me: &str,
    my_prefix: &str,
    mine: &mut BTreeMap<String, Value>,
) -> Vec<(String, i64, Value, String)> {
    let mut bring = Vec::new();
    for r in records {
        if r.deleted || r.data.is_null() {
            mine.remove(&r.id);
            continue;
        }
        if r.owner == me {
            if r.id.starts_with(my_prefix) {
                mine.insert(r.id.clone(), r.data.clone());
            }
            continue;
        }
        if strings(r.data.get("got")).iter().any(|g| g == me) {
            continue;
        }
        bring.push((r.id.clone(), r.rev, r.data.clone(), r.owner.clone()));
    }
    bring
}

/// This phone's own shares that can go: everyone has them, or they're over 30 days old.
pub fn done_with(mine: &BTreeMap<String, Value>, now: i64) -> Vec<String> {
    mine.iter()
        .filter(|(_, d)| {
            let to = strings(d.get("to"));
            let got = strings(d.get("got"));
            let sent = d.get("sent").and_then(Value::as_i64).unwrap_or(0);
            to.iter().all(|t| got.contains(t)) || now - sent > KEEP_DAYS * 24 * 3600 * 1000
        })
        .map(|(k, _)| k.clone())
        .collect()
}

/// One round: photos sent to this phone's person the older way are saved into Pictures › Shared with me (and ticked
/// off), and this phone's own shares that everyone has are tidied away. How many photos were saved.
pub fn round(phone: &dyn Phone, client: &Client, notify: bool) -> Result<usize, String> {
    let (Some(me), Some(prefix)) = (client.person_id(), client.prefix()) else {
        return Ok(0);
    };
    let names: BTreeMap<String, String> = client.people().into_iter().collect();
    let mut mine = load_mine(phone);
    let source = Collected::default();
    let mut report = Report::default();
    Engine::new(client, &source)
        .pull(&mut report)
        .map_err(|e| e.message)?;
    let records = source.records.lock().map(|r| r.clone()).unwrap_or_default();
    let mut saved_all = 0;
    for (id, rev, data, owner) in sort_out(&records, &me, &prefix, &mut mine) {
        let from = names
            .get(&owner)
            .cloned()
            .unwrap_or_else(|| w("pg_someone"));
        let saved = bring_in(phone, client, &data);
        if saved == 0 {
            continue;
        }
        saved_all += saved;
        if notify {
            phone.show(&Notice {
                id: NOTICE_OLDER,
                channel: channels::RECEIVED.into(),
                title: fill(
                    &format!("pg_got_photos#{}", if saved == 1 { "one" } else { "other" }),
                    &[&from, &saved.to_string()],
                ),
                text: w("gn_in_shared_with_me"),
                open: "shared_with_me".into(),
                progress: None,
            });
        }
        let mut got = strings(data.get("got"));
        if !got.contains(&me) {
            got.push(me.clone());
        }
        let mut new_data = data.clone();
        if let Some(o) = new_data.as_object_mut() {
            o.insert("got".into(), json!(got));
        }
        let _ = push(
            client,
            vec![json!({ "c": KIND, "id": id, "base": rev, "deleted": false, "data": new_data })],
        );
    }
    let gone = done_with(&mine, phone.now());
    if !gone.is_empty() {
        let deletes = gone
            .iter()
            .map(|id| json!({ "c": KIND, "id": id, "base": 0, "deleted": true }))
            .collect();
        if push(client, deletes).is_ok() {
            for id in &gone {
                mine.remove(id);
            }
        }
    }
    save_mine(phone, &mine);
    Ok(saved_all)
}

/// Downloads one share's photos into Pictures › Shared with me; how many were saved.
fn bring_in(phone: &dyn Phone, client: &Client, data: &Value) -> usize {
    let Some(cache) = phone.cache_dir().map(|c| c.join("received")) else {
        return 0;
    };
    let _ = std::fs::create_dir_all(&cache);
    let files = data
        .get("files")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut saved = 0;
    for f in files.iter().take(MAX_FILES) {
        let Some(hash) = f.get("hash").and_then(Value::as_str) else {
            continue;
        };
        if hash.len() != 43
            || !hash
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
        {
            continue;
        }
        let raw = f.get("name").and_then(Value::as_str).unwrap_or("");
        let name = gallery::pack::safe(raw, "photo.jpg");
        if !plenty_photo::kinds::is_photo(&name) && !plenty_photo::kinds::is_video(&name) {
            continue;
        }
        let part = cache.join(hash.get(0..16).unwrap_or("part"));
        let ok = File::create(&part)
            .map(BufWriter::new)
            .map_err(|_| ())
            .and_then(|mut o| {
                client
                    .download_file(hash, &mut o, &mut |_, _| {})
                    .map_err(|_| ())?;
                o.flush().map_err(|_| ())
            });
        if ok.is_ok() {
            let video = plenty_photo::kinds::is_video(&name);
            if phone
                .save_media(&part, &name, SHARED_WITH_ME, video)
                .is_ok()
            {
                saved += 1;
            }
        }
        let _ = std::fs::remove_file(&part);
    }
    saved
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(id: &str, owner: &str, data: Value, deleted: bool) -> Record {
        serde_json::from_value(json!({
            "c": KIND, "id": id, "rev": 5, "owner": owner, "share": "household",
            "deleted": deleted, "data": data
        }))
        .unwrap()
    }

    #[test]
    fn a_round_brings_in_only_what_is_new_for_me() {
        let mut mine = BTreeMap::new();
        mine.insert(
            "abc.ps-old".to_string(),
            json!({"to": ["p2"], "got": [], "sent": 0}),
        );
        let records = vec![
            rec(
                "x.ps-1",
                "p2",
                json!({"to": ["me"], "got": [], "files": []}),
                false,
            ),
            rec(
                "x.ps-2",
                "p2",
                json!({"to": ["me"], "got": ["me"], "files": []}),
                false,
            ),
            rec(
                "abc.ps-3",
                "me",
                json!({"to": ["p2"], "got": [], "sent": 10}),
                false,
            ),
            rec(
                "zzz.ps-4",
                "me",
                json!({"to": ["p2"], "got": [], "sent": 10}),
                false,
            ),
            rec("abc.ps-old", "me", Value::Null, true),
        ];
        let bring = sort_out(&records, "me", "abc.", &mut mine);
        assert_eq!(bring.len(), 1);
        assert_eq!(bring[0].0, "x.ps-1");
        assert_eq!(bring[0].3, "p2");
        assert_eq!(mine.keys().cloned().collect::<Vec<_>>(), vec!["abc.ps-3"]);
    }

    #[test]
    fn shares_go_once_everyone_has_them_or_after_30_days() {
        let mut mine = BTreeMap::new();
        let now = 100 * 24 * 3600 * 1000;
        mine.insert(
            "a".to_string(),
            json!({"to": ["p1", "p2"], "got": ["p2", "p1"], "sent": now}),
        );
        mine.insert(
            "b".to_string(),
            json!({"to": ["p1", "p2"], "got": ["p2"], "sent": now}),
        );
        mine.insert(
            "c".to_string(),
            json!({"to": ["p1"], "got": [], "sent": now - 31 * 24 * 3600 * 1000}),
        );
        assert_eq!(
            done_with(&mine, now),
            vec!["a".to_string(), "c".to_string()]
        );
    }

    #[test]
    fn mine_is_kept_beside_the_store() {
        let t = tempfile::tempdir().unwrap();
        let f = crate::fake::Fake::new(t.path().to_path_buf());
        // 0.20.4's file is read when there's nothing newer
        let old = f.files_dir().unwrap();
        std::fs::create_dir_all(&old).unwrap();
        std::fs::write(old.join(MINE), r#"{"s1":{"to":["p"]}}"#).unwrap();
        assert!(load_mine(&f).contains_key("s1"));
        let mut m = BTreeMap::new();
        m.insert("s2".to_string(), json!({}));
        save_mine(&f, &m);
        assert!(load_mine(&f).contains_key("s2"));
        // the old one isn't changed
        assert!(std::fs::read_to_string(old.join(MINE))
            .unwrap()
            .contains("s1"));
        assert_eq!(uuid(&f).len(), 36);
    }
}
