//! What goes in a parcel (0.20.4's `Pack`): every photo and video of one send in a single zip, nothing squeezed, its
//! name saying how many of each are inside ("gallery-p12-v2.zip"), and safe names inside it; and the names photos are
//! saved under (0.20.4's `Saver.safe`).

use std::collections::HashSet;

use plenty_crypto::parcel::{safe_name, sealed_size};

/// The most one parcel may hold.
pub const MAX_BYTES: u64 = 2 * 1024 * 1024 * 1024;
/// The most files unpacked from one parcel.
pub const MAX_FILES: usize = 1000;
/// The most files taken from a zip brought in (Your data).
pub const MAX_ZIP_FILES: usize = 5000;

/// How many photos and videos a parcel holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Counts {
    /// Photos.
    pub photos: u32,
    /// Videos.
    pub videos: u32,
}

impl Counts {
    /// Both.
    pub fn total(&self) -> u32 {
        self.photos + self.videos
    }
}

/// The zip's name.
pub fn name(photos: u32, videos: u32) -> String {
    format!("gallery-p{photos}-v{videos}.zip")
}

/// The counts in a parcel's name, or None if it isn't one sent by Plenty Gallery (it's then left alone).
pub fn parse(name: &str) -> Option<Counts> {
    let rest = name.strip_prefix("gallery-p")?.strip_suffix(".zip")?;
    let (p, v) = rest.split_once("-v")?;
    let ok = |s: &str| !s.is_empty() && s.len() <= 6 && s.chars().all(|c| c.is_ascii_digit());
    if !ok(p) || !ok(v) {
        return None;
    }
    Some(Counts {
        photos: p.parse().ok()?,
        videos: v.parse().ok()?,
    })
}

/// A name for a file inside the zip: no folders, and one not used yet ("a.jpg", then "a (2).jpg").
pub fn entry_name(wanted: &str, used: &mut HashSet<String>) -> String {
    let last = wanted.rsplit('/').next().unwrap_or(wanted);
    let last = last.rsplit('\\').next().unwrap_or(last);
    let clean = safe_name(last, "photo.jpg");
    let (base, ext) = match clean.rfind('.') {
        Some(d) if d > 0 => (clean.get(..d).unwrap_or(""), clean.get(d..).unwrap_or("")),
        _ => (clean.as_str(), ""),
    };
    let mut name = clean.clone();
    let mut n = 2;
    while !used.insert(name.to_lowercase()) {
        name = format!("{base} ({n}){ext}");
        n += 1;
    }
    name
}

/// A zip is a little over the files' size.
pub fn zip_size_for(total: u64, files: u64) -> u64 {
    total + total / 1000 + files * 512 + 1024
}

/// Whether a send of `files` files and `total` bytes fits one parcel.
pub fn fits(total: u64, files: u64) -> bool {
    sealed_size(zip_size_for(total, files)) <= MAX_BYTES
}

/// A name safe for a folder or a file (0.20.4's `Saver.safe`): `\ / : * ? " < > |` and control characters become
/// `_`, trimmed, no leading dots, at most 80 letters.
pub fn safe(s: &str, fallback: &str) -> String {
    let mapped: String = s
        .chars()
        .map(|c| {
            if "\\/:*?\"<>|".contains(c) || (c as u32) < 0x20 {
                '_'
            } else {
                c
            }
        })
        .collect();
    let t: String = mapped
        .trim()
        .trim_start_matches('.')
        .chars()
        .take(80)
        .collect();
    if t.is_empty() {
        fallback.to_string()
    } else {
        t
    }
}

/// A name not yet taken in a folder: "a.jpg", then "a (2).jpg" (Shared with me never replaces anything).
pub fn unused_name(wanted: &str, taken: &dyn Fn(&str) -> bool) -> String {
    if !taken(wanted) {
        return wanted.to_string();
    }
    let (base, ext) = match wanted.rfind('.') {
        Some(d) if d > 0 => (wanted.get(..d).unwrap_or(""), wanted.get(d..).unwrap_or("")),
        _ => (wanted, ""),
    };
    (2..100_000)
        .map(|n| format!("{base} ({n}){ext}"))
        .find(|n| !taken(n))
        .unwrap_or_else(|| wanted.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    // 0.20.4's PackTest
    #[test]
    fn the_name_says_what_is_inside() {
        assert_eq!(name(12, 2), "gallery-p12-v2.zip");
        assert_eq!(
            parse("gallery-p12-v2.zip"),
            Some(Counts {
                photos: 12,
                videos: 2
            })
        );
        assert_eq!(parse("gallery-p12-v2.zip").unwrap().total(), 14);
    }

    #[test]
    fn other_parcels_are_left_alone() {
        for n in [
            "Report.pdf",
            "gallery-p1-v1.zip.exe",
            "../gallery-p1-v1.zip",
            "gallery-p-v.zip",
            "gallery-p99999999-v1.zip",
        ] {
            assert_eq!(parse(n), None, "{n}");
        }
    }

    #[test]
    fn names_inside_stay_inside_and_dont_clash() {
        let mut used = HashSet::new();
        assert_eq!(entry_name("a.jpg", &mut used), "a.jpg");
        assert_eq!(entry_name("a.jpg", &mut used), "a (2).jpg");
        assert_eq!(entry_name("a.jpg", &mut used), "a (3).jpg");
        assert_eq!(
            entry_name("../../etc/passwd", &mut HashSet::new()),
            "passwd"
        );
        assert_eq!(
            entry_name("C:\\Users\\me\\x.jpg", &mut HashSet::new()),
            "x.jpg"
        );
        assert_eq!(entry_name("..", &mut HashSet::new()), "photo.jpg");
        assert!(!entry_name("/abs/path/y.mp4", &mut HashSet::new()).contains('/'));
    }

    #[test]
    fn one_send_must_fit_one_parcel() {
        assert!(fits(1_000_000_000, 20));
        assert!(fits(1_900_000_000, 5));
        assert!(!fits(2_147_000_000, 5));
        assert!(!fits(3 * 1024 * 1024 * 1024, 1));
        assert!(zip_size_for(1000, 1) > 1000);
    }

    // 0.20.4's SaverTest.namesAreMadeSafe
    #[test]
    fn names_are_made_safe() {
        assert_eq!(safe("a/b\\c.jpg", "x"), "a_b_c.jpg");
        assert_eq!(safe("..hidden.jpg", "x"), "hidden.jpg");
        assert_eq!(safe("   ", "x"), "x");
        assert_eq!(safe(&"y".repeat(200), "x").len(), 80);
        let taken = |n: &str| n == "a.jpg" || n == "a (2).jpg";
        assert_eq!(unused_name("a.jpg", &taken), "a (3).jpg");
        assert_eq!(unused_name("b.jpg", &taken), "b.jpg");
    }
}
