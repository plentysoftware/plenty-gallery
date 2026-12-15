//! The photos and albums (handover §5.1 to §5.4): Android's media index, plus extra folders, minus left-out and
//! hidden folders (a `.nomedia` file, or a folder whose name starts with a dot), with fixed dates taken; and what
//! each main screen shows.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;

use gallery::days::{self, Group, Memory};
use gallery::media::{self, Album, Medium};
use gallery::settings as k;
use serde_json::Value;

use crate::keep::Kept;
use crate::phone::{today, tz, Phone};

/// How deep an extra folder is looked through.
const EXTRA_DEPTH: usize = 6;
/// The most files taken from extra folders.
const EXTRA_MAX: usize = 20_000;

/// What's shown "for now" (until the app closes).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ForNow {
    /// Hidden folders show.
    pub hidden: bool,
    /// Left-out folders show.
    pub excluded: bool,
}

/// Folders (of these files' folders and the folders above them) with a `.nomedia` file.
pub fn hidden_folders(paths: &[String], root: &str) -> Vec<String> {
    let mut seen: HashMap<String, bool> = HashMap::new();
    let mut out = BTreeSet::new();
    for p in paths {
        let mut dir = p
            .rsplit_once('/')
            .map(|(d, _)| d.to_string())
            .unwrap_or_default();
        while dir.len() > root.len() && dir.starts_with(root) {
            let has = *seen
                .entry(dir.clone())
                .or_insert_with(|| Path::new(&dir).join(".nomedia").exists());
            if has {
                out.insert(dir.clone());
            }
            dir = match dir.rsplit_once('/') {
                Some((d, _)) => d.to_string(),
                None => break,
            };
        }
    }
    out.into_iter().collect()
}

/// Photos and videos in the extra folders that the index doesn't have.
pub fn extra_files(folders: &[String], known: &BTreeSet<String>) -> Vec<Medium> {
    let mut out = Vec::new();
    for f in folders {
        walk(Path::new(f), 0, known, &mut out);
    }
    out
}

fn walk(dir: &Path, depth: usize, known: &BTreeSet<String>, out: &mut Vec<Medium>) {
    if depth > EXTRA_DEPTH || out.len() >= EXTRA_MAX {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let p = e.path();
        let Ok(meta) = e.metadata() else { continue };
        let path = p.to_string_lossy().to_string();
        if meta.is_dir() {
            walk(&p, depth + 1, known, out);
        } else if plenty_photo::kinds::is_media(&path) && !known.contains(&path) {
            let modified = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_millis() as i64)
                .unwrap_or(0);
            out.push(Medium {
                name: e.file_name().to_string_lossy().to_string(),
                modified,
                size: meta.len(),
                video: plenty_photo::kinds::is_video(&path),
                path,
                ..Default::default()
            });
        }
    }
}

/// Lists everything again from the phone (and the extra folders), with fixed dates taken.
pub fn refresh(kept: &mut Kept, phone: &dyn Phone) {
    let mut all = phone.media();
    let known: BTreeSet<String> = all.iter().map(|m| m.path.clone()).collect();
    all.extend(extra_files(&kept.paths(k::INCLUDED_FOLDERS), &known));
    for m in &mut all {
        if let Some(t) = kept.dates.get(&m.path) {
            m.taken = *t;
        }
    }
    kept.media = all;
    kept.listed_at = phone.now();
}

/// What shows now: folders, hidden and live videos applied.
pub fn showing(kept: &Kept, phone: &dyn Phone, now: ForNow) -> Vec<Medium> {
    let paths: Vec<String> = kept.media.iter().map(|m| m.path.clone()).collect();
    let root = phone.storage_root();
    let hidden = hidden_folders(&paths, &root);
    let folders = kept.folders(&root, hidden, now.hidden, now.excluded);
    media::showing(&kept.media, &folders, kept.flag(k::HIDE_LIVE_VIDEOS))
}

/// One of the grid's groups, with its photos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    /// "Today", "Saturday 12 December".
    pub heading: String,
    /// Its photos and videos, in order.
    pub items: Vec<Medium>,
}

/// A memory with its photos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Remembered {
    /// "1 year ago".
    pub title: String,
    /// Its photos (the cover is the first photo that isn't a video).
    pub items: Vec<Medium>,
}

impl Remembered {
    /// The cover.
    pub fn cover(&self) -> Option<&Medium> {
        self.items
            .iter()
            .find(|m| !m.video)
            .or_else(|| self.items.first())
    }
}

/// A grid (Photos, Favourites, an album).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Grid {
    /// Memories (Photos only, with the chip on All, no search, Memories on).
    pub memories: Vec<Remembered>,
    /// The groups.
    pub sections: Vec<Section>,
}

impl Grid {
    /// Everything in the grid, in order (the viewer goes through these).
    pub fn all(&self) -> Vec<Medium> {
        self.sections
            .iter()
            .flat_map(|s| s.items.iter().cloned())
            .collect()
    }

    /// Nothing in it.
    pub fn is_empty(&self) -> bool {
        self.sections.iter().all(|s| s.items.is_empty())
    }
}

fn grouped(items: Vec<Medium>, phone: &dyn Phone, group: i64) -> Vec<Section> {
    use k::group as g;
    if group & g::NONE != 0 || items.is_empty() {
        return if items.is_empty() {
            Vec::new()
        } else {
            vec![Section {
                heading: String::new(),
                items,
            }]
        };
    }
    let monthly = group & (g::LAST_MODIFIED_MONTHLY | g::DATE_TAKEN_MONTHLY) != 0;
    let by_changed = group & (g::LAST_MODIFIED_DAILY | g::LAST_MODIFIED_MONTHLY) != 0;
    if group & (g::FOLDER | g::FILE_TYPE | g::EXTENSION) != 0 {
        let mut by: BTreeMap<String, Vec<Medium>> = BTreeMap::new();
        for m in items {
            let key = if group & g::FOLDER != 0 {
                m.folder().rsplit('/').next().unwrap_or("").to_string()
            } else if group & g::FILE_TYPE != 0 {
                if m.video {
                    "Videos".into()
                } else {
                    "Photos".into()
                }
            } else {
                m.name
                    .rsplit_once('.')
                    .map(|(_, e)| e.to_uppercase())
                    .unwrap_or_default()
            };
            by.entry(key).or_default().push(m);
        }
        let mut out: Vec<Section> = by
            .into_iter()
            .map(|(heading, items)| Section { heading, items })
            .collect();
        if group & g::DESCENDING != 0 {
            out.reverse();
        }
        return out;
    }
    let moments: Vec<i64> = items
        .iter()
        .map(|m| if by_changed { m.modified } else { m.when() })
        .collect();
    let groups: Vec<Group> = days::group(&moments, &tz(phone), today(phone), monthly);
    groups
        .into_iter()
        .map(|gr| Section {
            heading: gr.heading,
            items: gr
                .items
                .iter()
                .filter_map(|i| items.get(*i).cloned())
                .collect(),
        })
        .collect()
}

fn searched(items: Vec<Medium>, query: &str, phone: &dyn Phone) -> Vec<Medium> {
    if query.trim().is_empty() {
        return items;
    }
    let z = tz(phone);
    items
        .into_iter()
        .filter(|m| days::matches(query, &m.name, m.folder(), m.when(), &z))
        .collect()
}

/// Photos: everything, newest first by date taken, grouped by day, with memories.
pub fn photos(kept: &Kept, phone: &dyn Phone, now: ForNow, query: &str, chip: i64) -> Grid {
    let mut items = media::chip(showing(kept, phone, now), chip);
    media::newest_first(&mut items);
    let items = searched(items, query, phone);
    let memories = if chip == 0 && query.trim().is_empty() && kept.flag(k::MEMORIES) {
        let moments: Vec<i64> = items.iter().map(Medium::when).collect();
        days::memories(&moments, &tz(phone), today(phone))
            .into_iter()
            .map(|m: Memory| Remembered {
                title: m.title,
                items: m
                    .items
                    .iter()
                    .filter_map(|i| items.get(*i).cloned())
                    .collect(),
            })
            .collect()
    } else {
        Vec::new()
    };
    Grid {
        memories,
        sections: grouped(items, phone, k::group::DEFAULT),
    }
}

/// Favourites, newest first, by day.
pub fn favourites(kept: &Kept, phone: &dyn Phone, now: ForNow, query: &str, chip: i64) -> Grid {
    let mut items: Vec<Medium> = media::chip(showing(kept, phone, now), chip)
        .into_iter()
        .filter(|m| kept.favourites.contains(&m.path))
        .collect();
    media::newest_first(&mut items);
    Grid {
        memories: Vec::new(),
        sections: grouped(searched(items, query, phone), phone, k::group::DEFAULT),
    }
}

/// An album's sort and group numbers (its own, else the app's).
pub fn album_order(kept: &Kept, folder: &str) -> (i64, i64) {
    let num = |key: String, fallback: &str| {
        kept.state
            .settings
            .get(&key)
            .and_then(Value::as_i64)
            .unwrap_or_else(|| kept.number(fallback))
    };
    (
        num(format!("{}{folder}", k::SORT_FOLDER_PREFIX), k::SORT_ORDER),
        num(format!("{}{folder}", k::GROUP_FOLDER_PREFIX), k::GROUP_BY),
    )
}

/// An album: its folder's photos, in its sort, grouped as it says.
pub fn album(
    kept: &Kept,
    phone: &dyn Phone,
    now: ForNow,
    folder: &str,
    query: &str,
    chip: i64,
) -> Grid {
    let mut items: Vec<Medium> = media::chip(showing(kept, phone, now), chip)
        .into_iter()
        .filter(|m| m.folder() == folder)
        .collect();
    let (sort, group) = album_order(kept, folder);
    if sort == k::sort::DEFAULT && group & k::group::DATE_TAKEN_DAILY != 0 {
        media::newest_first(&mut items);
    } else {
        media::sort_media(&mut items, sort, phone.now() as u64);
    }
    Grid {
        memories: Vec::new(),
        sections: grouped(searched(items, query, phone), phone, group),
    }
}

/// Album covers chosen (Fossify's `album_covers`: a JSON list of `{"path", "tmb"}`).
pub fn covers(kept: &Kept) -> BTreeMap<String, String> {
    let text = kept
        .setting(k::ALBUM_COVERS)
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_default();
    let Ok(Value::Array(list)) = serde_json::from_str::<Value>(&text) else {
        return BTreeMap::new();
    };
    list.iter()
        .filter_map(|c| {
            Some((
                c.get("path")?.as_str()?.to_string(),
                c.get("tmb")?.as_str()?.to_string(),
            ))
        })
        .collect()
}

/// Albums, searched by name.
pub fn albums(kept: &Kept, phone: &dyn Phone, now: ForNow, query: &str) -> Vec<Album> {
    let items = showing(kept, phone, now);
    let list = media::albums(
        &items,
        &kept.paths(k::PINNED_FOLDERS),
        &covers(kept),
        kept.number(k::DIRECTORY_SORT_ORDER),
    );
    let q = query.trim().to_lowercase();
    list.into_iter()
        .filter(|a| q.is_empty() || a.name.to_lowercase().contains(&q))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;

    const DAY: i64 = 86_400_000;

    #[test]
    fn photos_favourites_albums_and_hidden_folders() {
        let t = tempfile::tempdir().unwrap();
        let f = Fake::new(t.path().to_path_buf());
        let now = *f.now.borrow();
        let a = f.add_photo("DCIM/Camera/a.jpg", now - 1000, b"a");
        f.add_photo("DCIM/Camera/b.jpg", now - DAY, b"b");
        f.add_photo("Pictures/Trip/c.jpg", now - 365 * DAY, b"c");
        f.add_photo("Secret/d.jpg", now, b"d");
        std::fs::write(f.root.join("Secret/.nomedia"), b"").unwrap();
        let mut k = Kept::open(&f).unwrap();
        refresh(&mut k, &f);
        assert_eq!(k.media.len(), 4);
        let g = photos(&k, &f, ForNow::default(), "", 0);
        assert_eq!(g.all().len(), 3);
        assert_eq!(g.sections[0].heading, "Today");
        assert_eq!(g.sections[1].heading, "Yesterday");
        assert_eq!(g.memories.len(), 1);
        assert_eq!(g.memories[0].title, "1 year ago");
        let all = photos(
            &k,
            &f,
            ForNow {
                hidden: true,
                excluded: false,
            },
            "",
            0,
        );
        assert_eq!(all.all().len(), 4);
        k.set_favourite(&a, true, now).unwrap();
        assert_eq!(favourites(&k, &f, ForNow::default(), "", 0).all().len(), 1);
        let list = albums(&k, &f, ForNow::default(), "");
        assert_eq!(list[0].name, "Camera");
        assert_eq!(list.len(), 2);
        assert_eq!(albums(&k, &f, ForNow::default(), "tri").len(), 1);
        let cam = album(&k, &f, ForNow::default(), list[0].path.as_str(), "", 0);
        assert_eq!(cam.all().len(), 2);
        // search by day name
        assert_eq!(photos(&k, &f, ForNow::default(), "trip", 0).all().len(), 1);
        // left out
        k.set(
            k::EXCLUDED_FOLDERS,
            serde_json::json!([format!("{}/Pictures", f.storage_root())]),
        )
        .unwrap();
        assert_eq!(albums(&k, &f, ForNow::default(), "").len(), 1);
    }

    #[test]
    fn extra_folders_are_looked_through() {
        let t = tempfile::tempdir().unwrap();
        let f = Fake::new(t.path().to_path_buf());
        let extra = f.root.join("Odd/Deep");
        std::fs::create_dir_all(&extra).unwrap();
        std::fs::write(extra.join("x.jpg"), b"x").unwrap();
        std::fs::write(extra.join("notes.txt"), b"x").unwrap();
        let mut k = Kept::open(&f).unwrap();
        k.set(
            k::INCLUDED_FOLDERS,
            serde_json::json!([f.root.join("Odd").to_string_lossy()]),
        )
        .unwrap();
        refresh(&mut k, &f);
        assert_eq!(k.media.len(), 1);
        assert_eq!(k.media[0].name, "x.jpg");
    }
}
