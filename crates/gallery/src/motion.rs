//! Live photos and silent clips, exactly as 0.20.4's `Motion` and `Formats.isClip` find them (handover §8):
//!
//! - Pixel and other Android phones (Motion Photo, the older MicroVideo) and Samsung phones keep the video inside the
//!   photo, after the picture. Where it starts is in the photo's XMP (an offset from the end, or the video item's
//!   length and padding), or after Samsung's `MotionPhoto_Data` marker; failing those, the first MP4 `ftyp` box after
//!   the picture, and only if the photo says it's a motion photo.
//! - iPhones keep `IMG_1234.MOV` beside `IMG_1234.HEIC` (or `.JPG`): a MOV of 60 MB or less beside its photo.
//! - A short video with no sound (up to 30 s) is a GIF in all but name.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

/// The longest silent video that still counts as a clip (ms).
pub const CLIP_MAX_MS: i64 = 30_000;
/// The biggest iPhone live video kept with its photo.
pub const PAIR_MAX: u64 = 60_000_000;

/// Where a live photo's video is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Clip {
    /// Inside the photo, from `start` to `end`.
    Inside {
        /// Where the MP4 starts.
        start: u64,
        /// The file's end.
        end: u64,
    },
    /// A file of its own beside the photo.
    Pair(PathBuf),
}

/// A short clip with no sound (0.20.4's `Formats.isClip`).
pub fn is_clip(duration_ms: i64, has_audio: bool) -> bool {
    !has_audio && (1..=CLIP_MAX_MS).contains(&duration_ms)
}

fn ext_lower(path: &Path) -> String {
    path.extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase()
}

/// Photos that can carry a video inside them.
fn can_hold(path: &Path) -> bool {
    matches!(
        ext_lower(path).as_str(),
        "jpg" | "jpeg" | "heic" | "heif" | "hif" | "avif"
    )
}

/// The MOV an iPhone keeps beside its photo, if it's there (and 60 MB or less).
pub fn pair_of(path: &Path) -> Option<PathBuf> {
    if !can_hold(path) && ext_lower(path) != "png" {
        return None;
    }
    let base = path.file_stem()?.to_str()?;
    let dir = path.parent()?;
    for ext in ["MOV", "mov", "Mov"] {
        let m = dir.join(format!("{base}.{ext}"));
        if let Ok(meta) = std::fs::metadata(&m) {
            if meta.is_file() && (1..=PAIR_MAX).contains(&meta.len()) {
                return Some(m);
            }
        }
    }
    None
}

/// The photo an iPhone video belongs to, so the grid shows them as one.
pub fn photo_of(video: &Path) -> Option<PathBuf> {
    if ext_lower(video) != "mov" {
        return None;
    }
    let base = video.file_stem()?.to_str()?;
    let dir = video.parent()?;
    ["HEIC", "heic", "JPG", "jpg", "JPEG", "jpeg"]
        .iter()
        .map(|e| dir.join(format!("{base}.{e}")))
        .find(|p| p.is_file())
}

/// The live part of a photo, or None for a plain photo (or one that can't be read).
pub fn find(path: &Path) -> Option<Clip> {
    if let Some(p) = pair_of(path) {
        return Some(Clip::Pair(p));
    }
    if !can_hold(path) {
        return None;
    }
    let mut f = File::open(path).ok()?;
    inside(&mut f)
}

fn number_after(text: &str, key: &str) -> Option<u64> {
    let at = text.find(key)? + key.len();
    let digits: String = text
        .get(at..)?
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    digits.parse().ok()
}

/// `MicroVideoOffset = "123"` (spaces allowed around `=`).
fn attr_number(text: &str, name: &str) -> Option<u64> {
    let mut from = 0;
    while let Some(i) = text.get(from..).and_then(|t| t.find(name)) {
        let at = from + i + name.len();
        let rest = text.get(at..)?.trim_start();
        if let Some(r) = rest.strip_prefix('=') {
            if let Some(r) = r.trim_start().strip_prefix('"') {
                let d: String = r.chars().take_while(char::is_ascii_digit).collect();
                if !d.is_empty() && r.get(d.len()..).is_some_and(|x| x.starts_with('"')) {
                    return d.parse().ok();
                }
            }
        }
        from = at;
    }
    None
}

/// Where the video starts, from Google's XMP: `MicroVideoOffset` (bytes from the end) or the `MotionPhoto` item's
/// `Length` (and `Padding`) in the container directory.
pub fn from_xmp(xmp: &str, size: u64) -> Option<u64> {
    if let Some(off) = attr_number(xmp, "MicroVideoOffset") {
        if off >= 1 && off < size {
            return Some(size - off);
        }
    }
    if let Some(off) = number_after(xmp, "<GCamera:MicroVideoOffset>") {
        if off >= 1 && off < size {
            return Some(size - off);
        }
    }
    // the items: `<Container:Item ...>` tags, or `<rdf:li ...Item:Semantic...>` tags
    let mut at = 0;
    while let Some(i) = xmp.get(at..).and_then(|t| t.find('<')) {
        let start = at + i;
        let end = xmp
            .get(start..)
            .and_then(|t| t.find('>'))
            .map(|e| start + e + 1);
        let Some(end) = end else { break };
        let tag = xmp.get(start..end).unwrap_or("");
        at = end;
        let is_item = tag.starts_with("<Container:Item")
            && tag
                .get("<Container:Item".len()..)
                .is_some_and(|r| !r.starts_with(|c: char| c.is_alphanumeric()))
            || (tag.starts_with("<rdf:li") && tag.contains("Item:Semantic"));
        if !is_item || !tag.contains("Semantic=\"MotionPhoto\"") {
            continue;
        }
        let Some(len) = number_after(tag, "Item:Length=\"") else {
            continue;
        };
        let pad = number_after(tag, "Item:Padding=\"").unwrap_or(0);
        if let Some(start) = size.checked_sub(len).and_then(|s| s.checked_sub(pad)) {
            if start >= 1 && start < size {
                return Some(start);
            }
        }
    }
    None
}

const BRANDS: &[&[u8; 4]] = &[
    b"isom", b"iso2", b"iso4", b"iso5", b"iso6", b"mp41", b"mp42", b"mp4v", b"avc1", b"qt  ",
    b"3gp4", b"3gp5", b"3gp6", b"3g2a", b"M4V ", b"MSNV", b"dash", b"hvc1",
];

/// An MP4's first box (`....ftypXXXX` with a video brand) at `i`.
pub fn is_mp4_head(b: &[u8], i: usize) -> bool {
    let Some(h) = b.get(i..i + 12) else {
        return false;
    };
    let (Some(len), Some(kind), Some(brand)) = (h.get(0..4), h.get(4..8), h.get(8..12)) else {
        return false;
    };
    let len = len.iter().fold(0u32, |a, x| (a << 8) | u32::from(*x));
    if !(8..=512).contains(&len) || kind != b"ftyp" {
        return false;
    }
    BRANDS.iter().any(|br| brand == br.as_slice())
}

fn read_at<F: Read + Seek>(f: &mut F, at: u64, buf: &mut [u8]) -> usize {
    if f.seek(SeekFrom::Start(at)).is_err() {
        return 0;
    }
    let mut n = 0;
    while n < buf.len() {
        match f.read(buf.get_mut(n..).unwrap_or(&mut [])) {
            Ok(0) | Err(_) => break,
            Ok(k) => n += k,
        }
    }
    n
}

fn mp4_at<F: Read + Seek>(f: &mut F, at: u64, size: u64) -> bool {
    if at + 12 > size {
        return false;
    }
    let mut b = [0u8; 12];
    read_at(f, at, &mut b) == 12 && is_mp4_head(&b, 0)
}

fn find_bytes<F: Read + Seek>(f: &mut F, size: u64, what: &[u8], from: u64) -> Option<u64> {
    const CHUNK: usize = 1 << 20;
    let mut buf = vec![0u8; CHUNK + what.len()];
    let mut pos = from;
    while pos < size {
        let n = read_at(f, pos, &mut buf);
        if n < what.len() {
            break;
        }
        if let Some(i) = buf
            .get(..n)
            .and_then(|b| b.windows(what.len()).position(|w| w == what))
        {
            return Some(pos + i as u64);
        }
        pos += CHUNK as u64;
    }
    None
}

fn first_mp4<F: Read + Seek>(f: &mut F, size: u64) -> Option<u64> {
    const CHUNK: usize = 1 << 20;
    let mut buf = vec![0u8; CHUNK + 16];
    let mut pos = 16u64;
    while pos < size {
        let n = read_at(f, pos, &mut buf);
        if n <= 12 {
            break;
        }
        for i in 0..=n - 12 {
            if buf.get(i + 4) == Some(&b'f') && is_mp4_head(&buf, i) {
                return Some(pos + i as u64);
            }
        }
        pos += CHUNK as u64;
    }
    None
}

/// A video kept inside the photo's bytes, after the picture (0.20.4's `Motion.inside`).
pub fn inside<F: Read + Seek>(f: &mut F) -> Option<Clip> {
    let size = f.seek(SeekFrom::End(0)).ok()?;
    if !(1024..=200_000_000).contains(&size) {
        return None;
    }
    let mut head = vec![0u8; size.min(256 * 1024) as usize];
    let n = read_at(f, 0, &mut head);
    head.truncate(n);
    // ISO-8859-1, as 0.20.4 read it: one char per byte
    let xmp: String = head.iter().map(|b| char::from(*b)).collect();
    let says = xmp.contains("MotionPhoto") || xmp.contains("MicroVideo");
    if let Some(start) = from_xmp(&xmp, size) {
        if mp4_at(f, start, size) {
            return Some(Clip::Inside { start, end: size });
        }
    }
    const MARK: &[u8] = b"MotionPhoto_Data";
    if let Some(at) = find_bytes(f, size, MARK, size.saturating_sub(64 * 1024 * 1024)) {
        let start = at + MARK.len() as u64;
        if mp4_at(f, start, size) {
            return Some(Clip::Inside { start, end: size });
        }
    }
    if says {
        if let Some(start) = first_mp4(f, size) {
            return Some(Clip::Inside { start, end: size });
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn mp4_head(brand: &str) -> Vec<u8> {
        let mut b = vec![0u8; 24];
        b[3] = 24;
        b[4..8].copy_from_slice(b"ftyp");
        b[8..12].copy_from_slice(brand.as_bytes());
        b
    }

    fn jpeg(xmp: &str) -> Vec<u8> {
        let mut b = vec![0u8; 4000];
        b[0] = 0xFF;
        b[1] = 0xD8;
        b[20..20 + xmp.len()].copy_from_slice(xmp.as_bytes());
        b
    }

    // 0.20.4's MotionTest, vector for vector
    #[test]
    fn an_mp4_box_is_known() {
        assert!(is_mp4_head(&mp4_head("isom"), 0));
        assert!(is_mp4_head(&mp4_head("mp42"), 0));
        assert!(!is_mp4_head(&mp4_head("heic"), 0));
        assert!(!is_mp4_head(&[0u8; 24], 0));
    }

    #[test]
    fn google_says_where_the_video_starts() {
        assert_eq!(
            from_xmp(r#"GCamera:MicroVideoOffset="500""#, 1500),
            Some(1000)
        );
        assert_eq!(
            from_xmp(
                "<GCamera:MicroVideoOffset>700</GCamera:MicroVideoOffset>",
                1500
            ),
            Some(800)
        );
        let dir = r#"<Container:Directory><rdf:Seq>
            <rdf:li rdf:parseType="Resource"><Container:Item Item:Mime="image/jpeg" Item:Semantic="Primary" Item:Length="0" Item:Padding="0"/></rdf:li>
            <rdf:li rdf:parseType="Resource"><Container:Item Item:Mime="video/mp4" Item:Semantic="MotionPhoto" Item:Length="2000" Item:Padding="0"/></rdf:li>
            </rdf:Seq></Container:Directory>"#;
        assert_eq!(from_xmp(dir, 5000), Some(3000));
        assert_eq!(from_xmp("nothing here", 5000), None);
    }

    #[test]
    fn a_pixel_motion_photo_is_found() {
        let mut video = mp4_head("isom");
        video.extend(vec![0u8; 1000]);
        let mut f = jpeg(&format!(
            r#"<x:xmpmeta Camera:MotionPhoto="1" GCamera:MicroVideoOffset="{}" />"#,
            video.len()
        ));
        f.extend(&video);
        let len = f.len() as u64;
        assert_eq!(
            inside(&mut Cursor::new(f)),
            Some(Clip::Inside {
                start: 4000,
                end: len
            })
        );
    }

    #[test]
    fn a_samsung_motion_photo_is_found() {
        let mut f = jpeg("no xmp");
        f.extend(b"MotionPhoto_Data");
        f.extend(mp4_head("mp42"));
        f.extend(vec![0u8; 800]);
        match inside(&mut Cursor::new(f)) {
            Some(Clip::Inside { start, .. }) => assert_eq!(start, 4000 + 16),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_plain_photo_is_just_a_photo() {
        assert_eq!(inside(&mut Cursor::new(jpeg("<x:xmpmeta/>"))), None);
        let mut f = jpeg("<x:xmpmeta/>");
        f.extend(mp4_head("isom"));
        f.extend(vec![0u8; 100]);
        assert_eq!(inside(&mut Cursor::new(f)), None);
    }

    #[test]
    fn an_iphone_live_photo_is_the_pair_beside_it() {
        let dir = tempfile::tempdir().unwrap();
        let photo = dir.path().join("IMG_1234.HEIC");
        let mov = dir.path().join("IMG_1234.MOV");
        std::fs::write(&photo, [0u8; 10]).unwrap();
        std::fs::write(&mov, [0u8; 10]).unwrap();
        assert_eq!(pair_of(&photo), Some(mov.clone()));
        assert_eq!(photo_of(&mov), Some(photo.clone()));
        assert_eq!(pair_of(&dir.path().join("IMG_9999.HEIC")), None);
        assert_eq!(find(&photo), Some(Clip::Pair(mov)));
    }

    // 0.20.4's FormatsTest.shortSilentVideosAreClips
    #[test]
    fn short_silent_videos_are_clips() {
        assert!(is_clip(3000, false));
        assert!(!is_clip(3000, true));
        assert!(!is_clip(5 * 60_000, false));
        assert!(!is_clip(0, false));
    }
}
