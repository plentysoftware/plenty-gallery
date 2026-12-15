//! Saving what the editors made (handover §5.10, §5.11, §7.4), Turn, Resize and Print's page: where a copy goes
//! (beside the original, or Pictures › Plenty Gallery › Edited; videos in Movies), changing the original when Settings
//! says so, and the edited photo keeping the original's details (date taken, camera, place) upright.

use std::path::{Path, PathBuf};

use gallery::edit::{self, Pixels, Recipe};
use gallery::marks::{self, Mark};
use gallery::settings as k;

use crate::keep::Kept;
use crate::phone::Phone;
use crate::w;

/// Where an edited photo goes when it can't go beside the original.
pub const EDITED_PHOTOS: &str = "Pictures/Plenty Gallery/Edited";
/// Where an edited video goes when it can't go beside the original.
pub const EDITED_VIDEOS: &str = "Movies/Plenty Gallery/Edited";

/// The whole edit drawn: the recipe, then the marks.
pub fn render(source: &Pixels, recipe: &Recipe, drawn: &[Mark]) -> Pixels {
    let mut out = edit::draw(source, recipe);
    marks::draw(&mut out, drawn);
    out
}

/// RGBA pixels as ARGB numbers (Plenty Core's picture).
pub fn argb(p: &Pixels) -> Vec<u32> {
    p.rgba
        .as_chunks::<4>()
        .0
        .iter()
        .map(|[r, g, b, a]| u32::from_be_bytes([*a, *r, *g, *b]))
        .collect()
}

/// RGBA pixels as a JPEG (quality 92), keeping the original's EXIF block (upright) when it has one.
pub fn jpeg(p: &Pixels, original: Option<&[u8]>) -> Option<Vec<u8>> {
    let argb = argb(p);
    let pic = plenty_ui::picture::Picture::from_argb(p.width, p.height, argb)?;
    let bytes = pic.to_jpeg(92).ok()?;
    Some(match original.and_then(plenty_photo::exif::exif_segment) {
        Some(seg) => plenty_photo::exif::with_exif(&bytes, seg),
        None => bytes,
    })
}

/// The folder under the storage a file is in ("DCIM/Camera"), when a copy can be saved there through the media
/// index (under DCIM, Pictures or Movies).
pub fn beside(phone: &dyn Phone, path: &str) -> Option<String> {
    let root = phone.storage_root();
    let folder = path.rsplit_once('/')?.0;
    let rel = folder.strip_prefix(&root)?.trim_start_matches('/');
    ["DCIM/", "Pictures/", "Movies/"]
        .iter()
        .any(|p| rel.starts_with(p))
        .then(|| rel.to_string())
}

/// "IMG_1-edited.jpg" from "IMG_1.png" (with `ext`).
pub fn edited_name(path: &str, ext: &str) -> String {
    let name = path.rsplit('/').next().unwrap_or(path);
    let stem = name.rsplit_once('.').map(|(s, _)| s).unwrap_or(name);
    format!("{stem}-edited.{ext}")
}

/// What saving did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Saved {
    /// Where it is now.
    pub path: String,
    /// A copy (else the original was changed).
    pub copy: bool,
}

fn temp(phone: &dyn Phone, name: &str, bytes: &[u8]) -> Result<PathBuf, String> {
    let cache = phone.cache_dir().ok_or_else(|| w("pg_edit_failed"))?;
    let dir = cache.join("edits");
    std::fs::create_dir_all(&dir).map_err(|_| w("pg_edit_failed"))?;
    let t = dir.join(name);
    std::fs::write(&t, bytes).map_err(|_| w("pg_edit_failed"))?;
    Ok(t)
}

/// Saves an edited photo's JPEG: a copy (Settings › Editing's "Save a copy", the default) beside the original or in
/// Pictures › Plenty Gallery › Edited; else the original changed in place (a JPEG only; anything else is saved as a
/// copy, since its kind would change). A change that can't be written falls back to a copy.
pub fn save_photo(
    kept: &Kept,
    phone: &dyn Phone,
    original: &str,
    bytes: &[u8],
) -> Result<Saved, String> {
    let copy = kept.flag(k::EDIT_COPY);
    let is_jpeg = plenty_photo::kinds::mime_of(original) == "image/jpeg";
    if !copy && is_jpeg && std::fs::write(original, bytes).is_ok() {
        phone.scan(&[original.to_string()]);
        return Ok(Saved {
            path: original.to_string(),
            copy: false,
        });
    }
    let name = edited_name(original, "jpg");
    let t = temp(phone, &name, bytes)?;
    let r = beside(phone, original)
        .and_then(|f| phone.save_media(&t, &name, &f, false).ok())
        .map(Ok)
        .unwrap_or_else(|| phone.save_media(&t, &name, EDITED_PHOTOS, false));
    let _ = std::fs::remove_file(&t);
    r.map(|path| Saved { path, copy: true })
        .map_err(|_| w("pg_edit_failed"))
}

/// Saves a video the editor made (in the cache) as a new video beside the original, or in Movies › Plenty Gallery ›
/// Edited; the original is never changed.
pub fn save_video(phone: &dyn Phone, original: &str, made: &Path) -> Result<String, String> {
    let name = edited_name(original, "mp4");
    let r = beside(phone, original)
        .and_then(|f| phone.save_media(made, &name, &f, true).ok())
        .map(Ok)
        .unwrap_or_else(|| phone.save_media(made, &name, EDITED_VIDEOS, true));
    let _ = std::fs::remove_file(made);
    r.map_err(|_| w("pg_v_save_nowhere"))
}

/// Saves one moment of a video as a full-size photo beside the video ("clip-0m04s1.jpg").
pub fn save_frame(phone: &dyn Phone, video: &str, ms: i64, bytes: &[u8]) -> Result<String, String> {
    let name = video.rsplit('/').next().unwrap_or(video);
    let stem = name.rsplit_once('.').map(|(s, _)| s).unwrap_or(name);
    let ms = ms.max(0);
    let file = format!(
        "{stem}-{}m{:02}s{}.jpg",
        ms / 60_000,
        ms / 1000 % 60,
        ms % 1000 / 100
    );
    let t = temp(phone, &file, bytes)?;
    let r = beside(phone, video)
        .and_then(|f| phone.save_media(&t, &file, &f, false).ok())
        .map(Ok)
        .unwrap_or_else(|| phone.save_media(&t, &file, EDITED_PHOTOS, false));
    let _ = std::fs::remove_file(&t);
    r.map_err(|_| w("pg_edit_failed"))
}

/// Writes a photo's own file in place. A phone that hasn't allowed All files (Settings › Permissions) won't let this
/// app change a file another app made, so that says how to allow it rather than "couldn't save".
fn write_original(path: &str, bytes: &[u8]) -> Result<(), String> {
    std::fs::write(path, bytes).map_err(|e| {
        if e.kind() == std::io::ErrorKind::PermissionDenied {
            w("pg_needs_all_files")
        } else {
            w("pg_edit_failed")
        }
    })
}

/// Turns a photo a quarter to the right `quarters` times (negative: left) by its EXIF orientation alone (a JPEG with
/// one). True when done; false when the picture itself has to be drawn turned ([`turn_drawn`]).
pub fn turn(phone: &dyn Phone, path: &str, quarters: i32) -> Result<bool, String> {
    if plenty_photo::kinds::mime_of(path) != "image/jpeg" {
        return Ok(false);
    }
    let meta = std::fs::metadata(path).map_err(|_| w("pg_edit_failed"))?;
    if meta.len() > 64 * 1024 * 1024 {
        return Ok(false);
    }
    let mut bytes = std::fs::read(path).map_err(|_| w("pg_edit_failed"))?;
    if !plenty_photo::exif::turn_in_place(&mut bytes, quarters) {
        return Ok(false);
    }
    write_original(path, &bytes)?;
    phone.scan(&[path.to_string()]);
    Ok(true)
}

/// Turns a photo by drawing it again turned (one without an orientation entry) and writing it in place: a PNG as a
/// PNG, a JPEG as a JPEG keeping its details. Other kinds can't be written here.
pub fn turn_drawn(
    phone: &dyn Phone,
    path: &str,
    upright: &Pixels,
    quarters: i32,
) -> Result<(), String> {
    let turned = edit::shape(
        upright,
        &Recipe::default().turned(quarters.rem_euclid(4) as i8),
    );
    let mime = plenty_photo::kinds::mime_of(path);
    let bytes = match mime {
        "image/jpeg" => {
            let old = std::fs::read(path).ok();
            jpeg(&turned, old.as_deref())
        }
        "image/png" => png(&turned),
        _ => None,
    }
    .ok_or_else(|| w("gn_cant_turn"))?;
    write_original(path, &bytes)?;
    phone.scan(&[path.to_string()]);
    Ok(())
}

fn png(p: &Pixels) -> Option<Vec<u8>> {
    let argb = argb(p);
    plenty_ui::picture::Picture::from_argb(p.width, p.height, argb)?
        .to_png()
        .ok()
}

/// A photo made smaller (Resize): each side at `percent`, saved as a JPEG copy beside it.
pub fn resized(upright: &Pixels, percent: u32) -> Pixels {
    let (w, h) = gallery::show::resized(upright.width, upright.height, percent);
    let argb = argb(upright);
    match plenty_ui::picture::Picture::from_argb(upright.width, upright.height, argb) {
        Some(p) => {
            let small = p.fitted(w.max(h));
            Pixels {
                width: small.width,
                height: small.height,
                rgba: small.to_rgba(),
            }
        }
        None => upright.clone(),
    }
}

/// Print's PDF: the photo upright on its own page.
pub fn print_pdf(upright: &Pixels) -> Option<Vec<u8>> {
    let jpeg = jpeg(upright, None)?;
    plenty_pdf::images(&[plenty_pdf::Page {
        jpeg,
        width: upright.width,
        height: upright.height,
        grey: false,
    }])
    .ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;

    fn photo(w: u32, h: u32) -> Pixels {
        Pixels {
            width: w,
            height: h,
            rgba: [200u8, 100, 50, 255].repeat((w * h) as usize),
        }
    }

    #[test]
    fn names_and_places() {
        let t = tempfile::tempdir().unwrap();
        let f = Fake::new(t.path().to_path_buf());
        let root = f.storage_root();
        assert_eq!(edited_name("/x/IMG_1.png", "jpg"), "IMG_1-edited.jpg");
        assert_eq!(edited_name("/x/noext", "mp4"), "noext-edited.mp4");
        assert_eq!(
            beside(&f, &format!("{root}/DCIM/Camera/a.jpg")).as_deref(),
            Some("DCIM/Camera")
        );
        assert_eq!(beside(&f, &format!("{root}/Download/a.jpg")), None);
        assert_eq!(beside(&f, "/elsewhere/DCIM/a.jpg"), None);
    }

    #[test]
    fn an_edit_saves_a_copy_beside_it_with_its_details() {
        let t = tempfile::tempdir().unwrap();
        let f = Fake::new(t.path().to_path_buf());
        let kept = Kept::open_in(&t.path().join("k")).unwrap();
        let orig = f.add_photo("DCIM/Camera/a.jpg", 1, &[0xFF, 0xD8, 0xFF, 0xD9]);
        let p = render(&photo(8, 6), &Recipe::default().turned(1), &[]);
        assert_eq!((p.width, p.height), (6, 8));
        let bytes = jpeg(&p, None).unwrap();
        let s = save_photo(&kept, &f, &orig, &bytes).unwrap();
        assert!(s.copy);
        assert!(s.path.ends_with("DCIM/Camera/a-edited.jpg"), "{}", s.path);
        // the original is as it was
        assert_eq!(std::fs::read(&orig).unwrap(), vec![0xFF, 0xD8, 0xFF, 0xD9]);
    }

    #[test]
    fn resize_and_print() {
        let r = resized(&photo(100, 50), 50);
        assert_eq!((r.width, r.height), (50, 25));
        let pdf = print_pdf(&photo(10, 10)).unwrap();
        assert!(pdf.starts_with(b"%PDF-"));
        assert!(jpeg(&photo(4, 4), None).unwrap().starts_with(&[0xFF, 0xD8]));
    }
}
