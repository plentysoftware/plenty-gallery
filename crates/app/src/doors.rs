//! The doors that hand photos back to another app (handover §5.15): Pick and Get content (Photos and Albums in picking
//! mode, then Use these), Edit (the photo editor, its result handed back), Crop (the editor's Crop tab alone) and Set
//! as wallpaper (Home screen, Lock screen or Both). Handing files back needs Plenty Core's "reply" piece (being built on
//! `files-core` for Plenty Files); until it's in, [`AppPhone::reply`] says it can't, and these doors say so instead of
//! answering (STATUS, "waiting for the reply piece").

use gallery_logic::w;

use crate::{say, AppPhone, GalleryWindow, Ui};

/// The place for another app's Edit door.
pub const EDIT_PLACE: &str = "edit:";
/// The place for another app's Crop door.
pub const CROP_PLACE: &str = "crop:";
/// The place for Set as wallpaper (and Attach data).
pub const WALLPAPER_PLACE: &str = "wallpaper:";

/// Pick or Get content: the picked photos and videos handed back.
pub(crate) fn picked(win: &GalleryWindow, _st: &mut Ui, phone: &dyn AppPhone, paths: &[String]) {
    if paths.is_empty() {
        say(win, Some(w("pg_hold_to_pick")));
        return;
    }
    if let Err(e) = phone.reply(paths) {
        say(win, Some(e));
    }
}

/// The editor's result for another app's Edit or Crop door.
pub(crate) fn reply_with(phone: &dyn AppPhone, jpeg: &[u8]) {
    let Some(dir) = phone.cache_dir().map(|c| c.join("plenty")) else {
        return;
    };
    let _ = std::fs::create_dir_all(&dir);
    let out = dir.join("edited.jpg");
    if std::fs::write(&out, jpeg).is_ok() {
        let _ = phone.reply(&[out.to_string_lossy().to_string()]);
    }
}

/// Another app's door closed without an answer.
pub(crate) fn cancelled(phone: &dyn AppPhone) {
    let _ = phone.reply(&[]);
}

/// Set as wallpaper: where it goes.
pub(crate) fn wallpaper(win: &GalleryWindow, st: &mut Ui, path: &str) {
    st.g.share = vec![path.to_string()];
    crate::choose(
        win,
        st,
        "wallpaper",
        &w("gn_act_set_as"),
        vec![
            ("1".into(), w("gn_home_screen")),
            ("2".into(), w("gn_lock_screen")),
            ("3".into(), w("gn_both")),
        ],
        "3",
    );
}
