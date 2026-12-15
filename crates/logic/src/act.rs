//! The changes people make (handover §5.2 to §5.6, §5.14): favourites, deleting (to Gallery's own bin, no question:
//! family answer 36; for good only with the bin off), bringing back, the bin's 30 days, rename, copy, move, and
//! hiding or leaving out folders. Photos are files: each change is done on the file, then Android's media index is
//! told.

use std::fs;
use std::path::{Path, PathBuf};

use gallery::settings as k;
use serde_json::json;

use crate::keep::{Binned, Kept, Problem};
use crate::phone::Phone;
use crate::{count, w};

fn files_dir(phone: &dyn Phone) -> Result<PathBuf, Problem> {
    phone
        .files_dir()
        .ok_or_else(|| Problem("The app's folder couldn't be found.".into()))
}

/// Moves a file, across drives when it must (a copy, then the original deleted), keeping its date when asked.
pub fn move_file(from: &Path, to: &Path, keep_date: bool) -> std::io::Result<()> {
    if let Some(d) = to.parent() {
        fs::create_dir_all(d)?;
    }
    if fs::rename(from, to).is_ok() {
        return Ok(());
    }
    copy_file(from, to, keep_date)?;
    fs::remove_file(from)
}

/// Copies a file, keeping its date when asked.
pub fn copy_file(from: &Path, to: &Path, keep_date: bool) -> std::io::Result<()> {
    if let Some(d) = to.parent() {
        fs::create_dir_all(d)?;
    }
    fs::copy(from, to)?;
    if keep_date {
        if let Ok(t) = fs::metadata(from).and_then(|m| m.modified()) {
            if let Ok(f) = fs::File::options().write(true).open(to) {
                let _ = f.set_modified(t);
            }
        }
    }
    Ok(())
}

/// Favourites on or off for these photos: all on when any isn't one, else all off. The message.
pub fn toggle_favourites(
    kept: &mut Kept,
    phone: &dyn Phone,
    paths: &[String],
) -> Result<String, Problem> {
    let all = paths.iter().all(|p| kept.favourites.contains(p));
    for p in paths {
        kept.set_favourite(p, !all, phone.now())?;
    }
    Ok(w(if all {
        "pg_removed_favourites"
    } else {
        "pg_added_favourites"
    }))
}

/// The iPhone live video beside a photo, which goes with it (Keep iPhone live videos with their photo).
fn with_pairs(kept: &Kept, paths: &[String]) -> Vec<String> {
    let mut out: Vec<String> = paths.to_vec();
    if kept.flag(k::HIDE_LIVE_VIDEOS) {
        for p in paths {
            if let Some(m) = gallery::motion::pair_of(Path::new(p)) {
                let m = m.to_string_lossy().to_string();
                if !out.contains(&m) {
                    out.push(m);
                }
            }
        }
    }
    out
}

/// What a delete did.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Deleted {
    /// What went in the bin (for Undo), by where each was.
    pub binned: Vec<String>,
    /// How many went for good.
    pub gone: usize,
    /// The message ("Moved to the bin").
    pub message: String,
    /// Explain the bin (the first time).
    pub explain: bool,
}

/// Deletes photos: to the bin while it's on (Undo brings them back), else for good.
pub fn delete(kept: &mut Kept, phone: &dyn Phone, paths: &[String]) -> Result<Deleted, Problem> {
    let paths = with_pairs(kept, paths);
    let mut d = Deleted::default();
    let mut changed = Vec::new();
    if kept.flag(k::USE_RECYCLE_BIN) {
        let files = files_dir(phone)?;
        for p in &paths {
            let Some(copy) = gallery::bin::copy_path(p) else {
                continue;
            };
            let to = files.join(&copy);
            if move_file(Path::new(p), &to, true).is_err() {
                continue;
            }
            kept.add_binned(
                Binned {
                    from: p.clone(),
                    copy,
                    at: phone.now(),
                    video: plenty_photo::kinds::is_video(p),
                },
                phone.now(),
            )?;
            d.binned.push(p.clone());
            changed.push(p.clone());
        }
        d.message = if d.binned.is_empty() && !paths.is_empty() {
            // nothing could be moved (the phone won't let this app change files another app made)
            w("pg_needs_all_files")
        } else {
            w("gn_moved_to_bin")
        };
        if !kept.state.bin_explained && !d.binned.is_empty() {
            kept.state.bin_explained = true;
            kept.save_state()?;
            d.explain = true;
        }
    } else {
        for p in &paths {
            if fs::remove_file(p).is_ok() {
                kept.set_favourite(p, false, phone.now())?;
                d.gone += 1;
                changed.push(p.clone());
            }
        }
        d.message = if d.gone == 0 && !paths.is_empty() {
            w("pg_needs_all_files")
        } else {
            count("gn_deleted_n", d.gone as i64)
        };
    }
    tidy_folders(kept, &changed);
    kept.media.retain(|m| !changed.contains(&m.path));
    phone.scan(&changed);
    Ok(d)
}

/// Brings one thing back from the bin to where it was (beside it with " (2)" if that name is taken now). Whether it
/// came back.
pub fn bring_back(kept: &mut Kept, phone: &dyn Phone, from: &str) -> Result<bool, Problem> {
    let Some(b) = kept.bin.iter().find(|b| b.from == from).cloned() else {
        return Ok(false);
    };
    let files = files_dir(phone)?;
    let src = files.join(&b.copy);
    let wanted = PathBuf::from(&b.from);
    let dir = wanted.parent().map(Path::to_path_buf).unwrap_or_default();
    let name = wanted
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let name = gallery::pack::unused_name(&name, &|n| dir.join(n).exists());
    let to = dir.join(name);
    if move_file(&src, &to, true).is_err() {
        return Ok(false);
    }
    let to_s = to.to_string_lossy().to_string();
    if to_s != b.from {
        kept.moved(&b.from, &to_s, phone.now())?;
    }
    kept.forget_binned(&b.from)?;
    phone.scan(&[to_s]);
    Ok(true)
}

/// Brings these back: how many came back.
pub fn bring_back_all(
    kept: &mut Kept,
    phone: &dyn Phone,
    from: &[String],
) -> Result<usize, Problem> {
    let mut n = 0;
    for f in from {
        if bring_back(kept, phone, f)? {
            n += 1;
        }
    }
    Ok(n)
}

/// Deletes things in the bin for good.
pub fn delete_for_good(
    kept: &mut Kept,
    phone: &dyn Phone,
    from: &[String],
) -> Result<usize, Problem> {
    let files = files_dir(phone)?;
    let mut n = 0;
    for f in from {
        if let Some(b) = kept.bin.iter().find(|b| &b.from == f).cloned() {
            let _ = fs::remove_file(files.join(&b.copy));
            kept.set_favourite(&b.from, false, phone.now())?;
            kept.forget_binned(&b.from)?;
            n += 1;
        }
    }
    Ok(n)
}

/// Empties the bin.
pub fn empty_bin(kept: &mut Kept, phone: &dyn Phone) -> Result<usize, Problem> {
    let all: Vec<String> = kept.bin.iter().map(|b| b.from.clone()).collect();
    delete_for_good(kept, phone, &all)
}

/// What's been in the bin over 30 days goes for good (once a day).
pub fn tidy_bin(kept: &mut Kept, phone: &dyn Phone) -> Result<usize, Problem> {
    let now = phone.now();
    let old: Vec<String> = kept
        .bin
        .iter()
        .filter(|b| gallery::bin::is_old(b.at, now))
        .map(|b| b.from.clone())
        .collect();
    delete_for_good(kept, phone, &old)
}

/// Turning the bin off: everything in it goes for good now.
pub fn bin_off(kept: &mut Kept, phone: &dyn Phone) -> Result<(), Problem> {
    empty_bin(kept, phone)?;
    kept.set(k::USE_RECYCLE_BIN, json!(false))
}

/// Renames a photo (the ending kept when the new name has none). Its new path.
pub fn rename(
    kept: &mut Kept,
    phone: &dyn Phone,
    path: &str,
    new_name: &str,
) -> Result<String, Problem> {
    let from = Path::new(path);
    let mut name = gallery::pack::safe(new_name.trim(), "");
    if name.is_empty() {
        return Err(Problem(w("gn_name_needed")));
    }
    if !name.contains('.') {
        if let Some(e) = from.extension() {
            name = format!("{name}.{}", e.to_string_lossy());
        }
    }
    let to = from.with_file_name(&name);
    if to.exists() {
        return Err(Problem(w("gn_name_taken")));
    }
    fs::rename(from, &to)?;
    let to_s = to.to_string_lossy().to_string();
    kept.moved(path, &to_s, phone.now())?;
    for m in kept.media.iter_mut().filter(|m| m.path == path) {
        m.path = to_s.clone();
        m.name = name.clone();
    }
    phone.scan(&[path.to_string(), to_s.clone()]);
    Ok(to_s)
}

/// Copies (or moves) photos into a folder; names already there get " (2)". How many.
pub fn copy_to(
    kept: &mut Kept,
    phone: &dyn Phone,
    paths: &[String],
    folder: &str,
    moving: bool,
) -> Result<usize, Problem> {
    let dir = PathBuf::from(folder);
    fs::create_dir_all(&dir)?;
    let keep_date = kept.flag(k::KEEP_LAST_MODIFIED);
    let mut changed = Vec::new();
    let mut n = 0;
    for p in &with_pairs(kept, paths) {
        let src = Path::new(p);
        if src.parent() == Some(dir.as_path()) {
            continue;
        }
        let name = src
            .file_name()
            .map(|x| x.to_string_lossy().to_string())
            .unwrap_or_default();
        let name = gallery::pack::unused_name(&name, &|x| dir.join(x).exists());
        let to = dir.join(name);
        let r = if moving {
            move_file(src, &to, keep_date)
        } else {
            copy_file(src, &to, keep_date)
        };
        if r.is_ok() {
            let to_s = to.to_string_lossy().to_string();
            if moving {
                kept.moved(p, &to_s, phone.now())?;
                changed.push(p.clone());
            }
            changed.push(to_s);
            n += 1;
        }
    }
    if moving {
        tidy_folders(kept, paths);
    }
    phone.scan(&changed);
    Ok(n)
}

/// With Delete empty folders on, folders left with nothing in them go.
fn tidy_folders(kept: &Kept, paths: &[String]) {
    if !kept.flag(k::DELETE_EMPTY_FOLDERS) {
        return;
    }
    for p in paths {
        if let Some(d) = Path::new(p).parent() {
            if fs::read_dir(d)
                .map(|mut r| r.next().is_none())
                .unwrap_or(false)
            {
                let _ = fs::remove_dir(d);
            }
        }
    }
}

/// Hides a folder (a `.nomedia` file, so other apps leave it out too), or shows it again.
pub fn hide_folder(phone: &dyn Phone, folder: &str, hide: bool) -> Result<(), Problem> {
    let f = Path::new(folder).join(".nomedia");
    if hide {
        fs::write(&f, b"")?;
    } else if f.exists() {
        fs::remove_file(&f)?;
    }
    phone.scan(&[folder.to_string()]);
    Ok(())
}

/// Leaves a folder out of Gallery, or shows it again.
pub fn leave_out(kept: &mut Kept, folder: &str, out: bool) -> Result<(), Problem> {
    let mut list = kept.paths(k::EXCLUDED_FOLDERS);
    list.retain(|f| f != folder);
    if out {
        list.push(folder.to_string());
    }
    list.sort();
    kept.set(k::EXCLUDED_FOLDERS, json!(list))
}

/// Adds an extra folder, or takes it off.
pub fn extra_folder(kept: &mut Kept, folder: &str, add: bool) -> Result<(), Problem> {
    let mut list = kept.paths(k::INCLUDED_FOLDERS);
    list.retain(|f| f != folder);
    if add {
        list.push(folder.to_string());
    }
    list.sort();
    kept.set(k::INCLUDED_FOLDERS, json!(list))
}

/// Pins an album to the top, or unpins it.
pub fn pin(kept: &mut Kept, folder: &str, on: bool) -> Result<(), Problem> {
    let mut list = kept.paths(k::PINNED_FOLDERS);
    list.retain(|f| f != folder);
    if on {
        list.push(folder.to_string());
    }
    kept.set(k::PINNED_FOLDERS, json!(list))
}

/// Settings back to how they started (favourites, folders and the bin left alone).
pub fn reset_settings(kept: &mut Kept) -> Result<(), Problem> {
    let keep = [
        k::EXCLUDED_FOLDERS,
        k::INCLUDED_FOLDERS,
        k::PINNED_FOLDERS,
        k::ALBUM_COVERS,
    ];
    kept.state.settings.retain(|key, _| {
        keep.contains(&key.as_str()) || gallery::settings::is_this_phone_only(key)
    });
    kept.state.shared = plenty_ui::shared::Shared::default();
    kept.save_state()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;
    use crate::library;

    #[test]
    fn delete_to_the_bin_and_bring_back() {
        let t = tempfile::tempdir().unwrap();
        let f = Fake::new(t.path().to_path_buf());
        let a = f.add_photo("DCIM/Camera/a.jpg", 1, b"a");
        let mut k = Kept::open(&f).unwrap();
        library::refresh(&mut k, &f);
        k.set_favourite(&a, true, 1).unwrap();
        let d = delete(&mut k, &f, std::slice::from_ref(&a)).unwrap();
        assert_eq!(d.binned, vec![a.clone()]);
        assert!(d.explain);
        assert_eq!(d.message, "Moved to the bin");
        assert!(!Path::new(&a).exists());
        assert_eq!(k.bin.len(), 1);
        // a second delete doesn't explain again
        let b = f.add_photo("DCIM/Camera/b.jpg", 1, b"b");
        assert!(!delete(&mut k, &f, &[b]).unwrap().explain);
        assert!(bring_back(&mut k, &f, &a).unwrap());
        assert_eq!(fs::read(&a).unwrap(), b"a");
        assert!(k.favourites.contains(&a));
        assert_eq!(k.bin.len(), 1);
        assert_eq!(empty_bin(&mut k, &f).unwrap(), 1);
        assert!(k.bin.is_empty());
    }

    #[test]
    fn the_bin_tidies_after_30_days_and_can_be_turned_off() {
        let t = tempfile::tempdir().unwrap();
        let f = Fake::new(t.path().to_path_buf());
        let a = f.add_photo("DCIM/a.jpg", 1, b"a");
        let mut k = Kept::open(&f).unwrap();
        delete(&mut k, &f, std::slice::from_ref(&a)).unwrap();
        *f.now.borrow_mut() += 31 * 86_400_000;
        assert_eq!(tidy_bin(&mut k, &f).unwrap(), 1);
        bin_off(&mut k, &f).unwrap();
        let b = f.add_photo("DCIM/b.jpg", 1, b"b");
        let d = delete(&mut k, &f, std::slice::from_ref(&b)).unwrap();
        assert_eq!(d.gone, 1);
        assert_eq!(d.message, "Deleted 1 photo for good");
        assert!(!Path::new(&b).exists());
    }

    #[test]
    fn rename_copy_move_hide_leave_out() {
        let t = tempfile::tempdir().unwrap();
        let f = Fake::new(t.path().to_path_buf());
        let a = f.add_photo("DCIM/a.jpg", 1, b"a");
        let mut k = Kept::open(&f).unwrap();
        k.set_favourite(&a, true, 1).unwrap();
        let r = rename(&mut k, &f, &a, "Beach").unwrap();
        assert!(r.ends_with("/DCIM/Beach.jpg"));
        assert!(k.favourites.contains(&r));
        assert!(rename(&mut k, &f, &r, "  ").is_err());
        let dest = f.root.join("Pictures/Trip").to_string_lossy().to_string();
        assert_eq!(
            copy_to(&mut k, &f, std::slice::from_ref(&r), &dest, false).unwrap(),
            1
        );
        assert_eq!(
            copy_to(&mut k, &f, std::slice::from_ref(&r), &dest, true).unwrap(),
            1
        );
        assert!(Path::new(&format!("{dest}/Beach (2).jpg")).exists());
        assert!(!Path::new(&r).exists());
        hide_folder(&f, &dest, true).unwrap();
        assert!(Path::new(&format!("{dest}/.nomedia")).exists());
        hide_folder(&f, &dest, false).unwrap();
        leave_out(&mut k, &dest, true).unwrap();
        assert_eq!(k.paths(k::EXCLUDED_FOLDERS), vec![dest.clone()]);
        leave_out(&mut k, &dest, false).unwrap();
        assert!(k.paths(k::EXCLUDED_FOLDERS).is_empty());
        let msg = toggle_favourites(&mut k, &f, &[format!("{dest}/Beach.jpg")]).unwrap();
        assert_eq!(msg, "Added to Favourites");
    }
}
