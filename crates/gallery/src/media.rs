//! What Photos, Favourites, an album and Albums show (handover §5.1 to §5.4): which files show (left-out and hidden
//! folders, iPhone live videos kept with their photo), the chips, sorting with Fossify's numbers, and albums.

use std::collections::{BTreeMap, HashSet};

use crate::settings::sort;

/// A photo or video on the phone.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Medium {
    /// Android's index id (0 when found another way).
    pub id: i64,
    /// Where it is.
    pub path: String,
    /// Its name.
    pub name: String,
    /// When it last changed (ms).
    pub modified: i64,
    /// When it was taken (ms), or 0.
    pub taken: i64,
    /// Bytes.
    pub size: u64,
    /// A video.
    pub video: bool,
    /// A video's length (ms).
    pub duration: i64,
    /// Width.
    pub width: u32,
    /// Height.
    pub height: u32,
}

impl Medium {
    /// The folder it's in.
    pub fn folder(&self) -> &str {
        self.path.rsplit_once('/').map(|(d, _)| d).unwrap_or("")
    }

    /// When it was taken, else when it last changed (0.20.4's `Plenty.whenTaken`).
    pub fn when(&self) -> i64 {
        if self.taken > 0 {
            self.taken
        } else {
            self.modified
        }
    }

    /// A GIF.
    pub fn is_gif(&self) -> bool {
        plenty_photo::kinds::is_gif(&self.path)
    }

    /// A camera RAW file.
    pub fn is_raw(&self) -> bool {
        plenty_photo::kinds::is_raw(&self.path)
    }

    /// A video's length as the grid's badge shows it ("0:14", "1:02:03").
    pub fn length(&self) -> String {
        let s = self.duration.max(0) / 1000;
        if s >= 3600 {
            format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
        } else {
            format!("{}:{:02}", s / 60, s % 60)
        }
    }
}

/// Which folders show.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Folders {
    /// Left out (and everything under them).
    pub excluded: Vec<String>,
    /// Folders with a `.nomedia` file (and everything under them).
    pub hidden: Vec<String>,
    /// Show hidden folders (the setting, or "for now").
    pub show_hidden: bool,
    /// Show left-out folders for now.
    pub show_excluded: bool,
    /// The phone's storage: only folders under it count as hidden by a leading dot.
    pub root: String,
}

fn under(path: &str, folder: &str) -> bool {
    let f = folder.trim_end_matches('/');
    !f.is_empty() && (path == f || path.starts_with(&format!("{f}/")))
}

impl Folders {
    /// Whether a file at `path` shows.
    pub fn shows(&self, path: &str) -> bool {
        if !self.show_excluded && self.excluded.iter().any(|f| under(path, f)) {
            return false;
        }
        if !self.show_hidden {
            let folder = path.rsplit_once('/').map(|(d, _)| d).unwrap_or("");
            let folder = folder.strip_prefix(self.root.as_str()).unwrap_or(folder);
            if folder.split('/').any(|p| p.starts_with('.') && p.len() > 1) {
                return false;
            }
            if self.hidden.iter().any(|f| under(path, f)) {
                return false;
            }
        }
        true
    }
}

/// What shows: files in folders that show, and (with Keep iPhone live videos with their photo on) without the MOV
/// beside an iPhone photo of the same name.
pub fn showing(all: &[Medium], folders: &Folders, hide_live_videos: bool) -> Vec<Medium> {
    let photos: HashSet<String> = if hide_live_videos {
        all.iter()
            .filter(|m| !m.video)
            .filter_map(|m| {
                let (stem, ext) = m.path.rsplit_once('.')?;
                matches!(ext.to_lowercase().as_str(), "heic" | "jpg" | "jpeg")
                    .then(|| stem.to_string())
            })
            .collect()
    } else {
        HashSet::new()
    };
    all.iter()
        .filter(|m| folders.shows(&m.path))
        .filter(|m| {
            !(hide_live_videos
                && m.video
                && m.size <= crate::motion::PAIR_MAX
                && m.path
                    .rsplit_once('.')
                    .is_some_and(|(s, e)| e.eq_ignore_ascii_case("mov") && photos.contains(s)))
        })
        .cloned()
        .collect()
}

/// The chips: 0 everything, 1 photos, 2 videos.
pub fn chip(items: Vec<Medium>, chip: i64) -> Vec<Medium> {
    match chip {
        1 => items.into_iter().filter(|m| !m.video).collect(),
        2 => items.into_iter().filter(|m| m.video).collect(),
        _ => items,
    }
}

/// Names compared with their numbers in order ("IMG_2" before "IMG_10").
pub fn natural_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    let (mut x, mut y) = (a.chars().peekable(), b.chars().peekable());
    loop {
        match (x.peek().copied(), y.peek().copied()) {
            (None, None) => return std::cmp::Ordering::Equal,
            (None, _) => return std::cmp::Ordering::Less,
            (_, None) => return std::cmp::Ordering::Greater,
            (Some(c), Some(d)) if c.is_ascii_digit() && d.is_ascii_digit() => {
                let mut n1 = String::new();
                while let Some(c) = x.peek().copied().filter(char::is_ascii_digit) {
                    n1.push(c);
                    x.next();
                }
                let mut n2 = String::new();
                while let Some(c) = y.peek().copied().filter(char::is_ascii_digit) {
                    n2.push(c);
                    y.next();
                }
                let t1 = n1.trim_start_matches('0');
                let t2 = n2.trim_start_matches('0');
                let o = t1.len().cmp(&t2.len()).then_with(|| t1.cmp(t2));
                if o != std::cmp::Ordering::Equal {
                    return o;
                }
            }
            (Some(c), Some(d)) => {
                let o = c.to_lowercase().cmp(d.to_lowercase());
                if o != std::cmp::Ordering::Equal {
                    return o;
                }
                x.next();
                y.next();
            }
        }
    }
}

fn ext(name: &str) -> String {
    name.rsplit_once('.')
        .map(|(_, e)| e.to_lowercase())
        .unwrap_or_default()
}

/// Sorts photos with Fossify's numbers (`sort_order`, `sort_folder_<path>`); random takes `seed`.
pub fn sort_media(items: &mut [Medium], flags: i64, seed: u64) {
    let numeric = flags & sort::NUMERIC != 0;
    let name_cmp = |a: &str, b: &str| {
        if numeric {
            natural_cmp(a, b)
        } else {
            a.to_lowercase().cmp(&b.to_lowercase())
        }
    };
    if flags & sort::RANDOM != 0 {
        let mut s = seed | 1;
        let keyed: Vec<u64> = items
            .iter()
            .map(|_| {
                s ^= s << 13;
                s ^= s >> 7;
                s ^= s << 17;
                s
            })
            .collect();
        let mut idx: Vec<usize> = (0..items.len()).collect();
        idx.sort_by_key(|i| keyed.get(*i).copied().unwrap_or(0));
        let copy: Vec<Medium> = items.to_vec();
        for (slot, i) in items.iter_mut().zip(idx) {
            if let Some(m) = copy.get(i) {
                *slot = m.clone();
            }
        }
        return;
    }
    items.sort_by(|a, b| {
        let o = if flags & sort::NAME != 0 {
            name_cmp(&a.name, &b.name)
        } else if flags & sort::PATH != 0 {
            name_cmp(&a.path, &b.path)
        } else if flags & sort::SIZE != 0 {
            a.size.cmp(&b.size)
        } else if flags & sort::DATE_TAKEN != 0 {
            a.when().cmp(&b.when())
        } else if flags & sort::EXTENSION != 0 {
            ext(&a.name).cmp(&ext(&b.name))
        } else {
            a.modified.cmp(&b.modified)
        };
        let o = o.then_with(|| a.path.cmp(&b.path));
        if flags & sort::DESCENDING != 0 {
            o.reverse()
        } else {
            o
        }
    });
}

/// The grid on Photos and Favourites: newest first by date taken (or date changed when there's none).
pub fn newest_first(items: &mut [Medium]) {
    items.sort_by(|a, b| b.when().cmp(&a.when()).then_with(|| b.path.cmp(&a.path)));
}

/// An album: a folder with photos in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Album {
    /// The folder.
    pub path: String,
    /// Its name (the folder's).
    pub name: String,
    /// How many photos and videos.
    pub count: usize,
    /// Its cover: a chosen one, else its newest.
    pub cover: String,
    /// Its newest moment.
    pub newest: i64,
    /// All their bytes.
    pub size: u64,
    /// Pinned to the top.
    pub pinned: bool,
}

/// The albums: pinned first, then (with the usual sort) the camera's own folder, then by newest photo; or by
/// Fossify's folder sort numbers (`directory_sort_order`).
pub fn albums(
    items: &[Medium],
    pinned: &[String],
    covers: &BTreeMap<String, String>,
    flags: i64,
) -> Vec<Album> {
    let mut by: BTreeMap<String, Vec<&Medium>> = BTreeMap::new();
    for m in items {
        by.entry(m.folder().to_string()).or_default().push(m);
    }
    let mut out: Vec<Album> = by
        .into_iter()
        .map(|(path, list)| {
            let newest = list.iter().max_by_key(|m| m.when());
            let name = path
                .rsplit('/')
                .next()
                .filter(|n| !n.is_empty())
                .unwrap_or(&path)
                .to_string();
            Album {
                cover: covers
                    .get(&path)
                    .cloned()
                    .filter(|c| list.iter().any(|m| &m.path == c))
                    .or_else(|| newest.map(|m| m.path.clone()))
                    .unwrap_or_default(),
                newest: newest.map(|m| m.when()).unwrap_or(0),
                count: list.len(),
                size: list.iter().map(|m| m.size).sum(),
                pinned: pinned.contains(&path),
                name,
                path,
            }
        })
        .collect();
    let usual = flags == sort::DEFAULT;
    out.sort_by(|a, b| {
        let pin = b.pinned.cmp(&a.pinned);
        if pin != std::cmp::Ordering::Equal {
            return pin;
        }
        if usual {
            let cam = |x: &Album| !x.path.to_lowercase().ends_with("/dcim/camera");
            return cam(a).cmp(&cam(b)).then_with(|| b.newest.cmp(&a.newest));
        }
        let o = if flags & sort::NAME != 0 {
            natural_cmp(&a.name, &b.name)
        } else if flags & sort::PATH != 0 {
            natural_cmp(&a.path, &b.path)
        } else if flags & sort::SIZE != 0 {
            a.size.cmp(&b.size)
        } else {
            a.newest.cmp(&b.newest)
        };
        if flags & sort::DESCENDING != 0 {
            o.reverse()
        } else {
            o
        }
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(path: &str, when: i64) -> Medium {
        Medium {
            path: path.into(),
            name: path.rsplit('/').next().unwrap().into(),
            modified: when,
            size: 10,
            video: path.to_lowercase().ends_with(".mov") || path.ends_with(".mp4"),
            ..Default::default()
        }
    }

    #[test]
    fn left_out_and_hidden_folders() {
        let f = Folders {
            excluded: vec!["/s/WhatsApp".into()],
            hidden: vec!["/s/Secret".into()],
            ..Default::default()
        };
        assert!(f.shows("/s/DCIM/Camera/a.jpg"));
        assert!(!f.shows("/s/WhatsApp/Media/a.jpg"));
        assert!(f.shows("/s/WhatsAppOld/a.jpg"));
        assert!(!f.shows("/s/Secret/a.jpg"));
        assert!(!f.shows("/s/.thumbnails/a.jpg"));
        let all = Folders {
            show_hidden: true,
            show_excluded: true,
            ..f
        };
        assert!(all.shows("/s/WhatsApp/a.jpg") && all.shows("/s/Secret/a.jpg"));
    }

    #[test]
    fn iphone_live_videos_stay_with_their_photo() {
        let all = vec![
            m("/s/i/IMG_1.HEIC", 1),
            m("/s/i/IMG_1.MOV", 1),
            m("/s/i/IMG_2.MOV", 2),
        ];
        let shown = showing(&all, &Folders::default(), true);
        assert_eq!(shown.len(), 2);
        assert_eq!(showing(&all, &Folders::default(), false).len(), 3);
        assert_eq!(chip(shown.clone(), 1).len(), 1);
        assert_eq!(chip(shown, 2).len(), 1);
    }

    #[test]
    fn sorting() {
        let mut v = vec![
            m("/a/IMG_10.jpg", 3),
            m("/a/IMG_2.jpg", 1),
            m("/a/img_1.jpg", 2),
        ];
        sort_media(&mut v, sort::NAME | sort::NUMERIC, 0);
        assert_eq!(
            v.iter().map(|x| x.name.as_str()).collect::<Vec<_>>(),
            ["img_1.jpg", "IMG_2.jpg", "IMG_10.jpg"]
        );
        sort_media(&mut v, sort::DEFAULT, 0);
        assert_eq!(v[0].name, "IMG_10.jpg");
        newest_first(&mut v);
        assert_eq!(v[0].modified, 3);
        sort_media(&mut v, sort::RANDOM, 7);
        assert_eq!(v.len(), 3);
    }

    #[test]
    fn albums_camera_first_then_newest() {
        let items = vec![
            m("/s/Pictures/Trip/a.jpg", 50),
            m("/s/DCIM/Camera/b.jpg", 10),
            m("/s/Download/c.jpg", 30),
            m("/s/Download/d.jpg", 40),
        ];
        let a = albums(&items, &[], &BTreeMap::new(), sort::DEFAULT);
        assert_eq!(
            a.iter().map(|x| x.name.as_str()).collect::<Vec<_>>(),
            ["Camera", "Trip", "Download"]
        );
        assert_eq!(a[2].count, 2);
        assert_eq!(a[2].cover, "/s/Download/d.jpg");
        let mut covers = BTreeMap::new();
        covers.insert("/s/Download".to_string(), "/s/Download/c.jpg".to_string());
        let a = albums(&items, &["/s/Download".into()], &covers, sort::NAME);
        assert_eq!(a[0].name, "Download");
        assert_eq!(a[0].cover, "/s/Download/c.jpg");
        assert_eq!(a[1].name, "Camera");
    }

    #[test]
    fn lengths() {
        let mut v = m("/a/v.mp4", 1);
        v.duration = 14_400;
        assert_eq!(v.length(), "0:14");
        v.duration = 3_723_000;
        assert_eq!(v.length(), "1:02:03");
    }
}
