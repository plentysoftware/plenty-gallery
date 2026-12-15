//! The viewer's and an album's other tools: Slideshow (handover §5.12), Turn, Resize, Print (Plenty Notes' printing:
//! a PDF from `plenty-pdf` handed to Android's print screen), Make a shortcut; pinch to change the grid (§6.2); the
//! locks on hidden and left-out folders (§7.5, §7.6: their own PIN, pattern or fingerprint, kept under 0.20.4's
//! keys); the folder widget's set-up (§5.16).

use gallery::media::Medium;
use gallery::settings as gk;
use gallery::show::{self, Animation, Slideshow};
use gallery_logic::{count, w};
use slint::ComponentHandle;

use crate::{
    choose, go_back, image_of, later, push, say, strings, AppPhone, GalleryWindow, Place, Ui,
};

/// What the slideshow shows.
#[derive(Default)]
pub(crate) struct Showing {
    list: Vec<Medium>,
    order: Vec<usize>,
    at: usize,
    how: Option<Slideshow>,
    /// The viewer's place to go back to.
    from_viewer: bool,
}

/// Which lock is asked for (App lock's, or a folder lock's), and what happens once it opens.
#[derive(Default, Clone, PartialEq, Eq)]
pub(crate) struct Locking {
    /// 0 App lock, 1 hidden folders, 2 left-out folders.
    pub which: u8,
    /// What to do once it opens ("hidden_now", "excluded_now", "show_hidden", a page id).
    pub then: String,
}

// ---------------------------------------------------------------- slideshow

/// Asks the slideshow's choices (the shared dialog), from the viewer or an album.
pub(crate) fn ask_slideshow(win: &GalleryWindow, st: &mut Ui, from_viewer: bool) {
    let list = if from_viewer {
        st.g.viewer.clone()
    } else {
        st.g.items.clone()
    };
    if list.is_empty() {
        say(win, Some(w("no_media_for_slideshow")));
        return;
    }
    st.ss = Showing {
        list,
        from_viewer,
        ..Showing::default()
    };
    let t = st.t();
    win.set_w_slideshow(w("slideshow").into());
    win.set_w_start(w("gn_start").into());
    win.set_w_interval(w("interval").into());
    win.set_w_include_videos(w("include_videos").into());
    win.set_w_include_gifs(w("include_gifs").into());
    win.set_w_random(w("random_order").into());
    win.set_w_backwards(w("move_backwards").into());
    win.set_w_loop(w("loop_slideshow").into());
    win.set_w_animation(w("animation").into());
    win.set_sso_animations(strings(vec![
        w("no_animation"),
        w("gn_anim_slide"),
        w("gn_anim_fade"),
    ]));
    win.set_sso_seconds(t.number(gk::SLIDESHOW_INTERVAL).clamp(1, 300) as i32);
    win.set_sso_videos(t.flag(gk::SLIDESHOW_INCLUDE_VIDEOS));
    win.set_sso_gifs(t.flag(gk::SLIDESHOW_INCLUDE_GIFS));
    win.set_sso_random(t.flag(gk::SLIDESHOW_RANDOM_ORDER));
    win.set_sso_backwards(t.flag(gk::SLIDESHOW_MOVE_BACKWARDS));
    win.set_sso_loop(t.flag(gk::SLIDESHOW_LOOP));
    win.set_sso_anim(t.number(gk::SLIDESHOW_ANIMATION).clamp(0, 2) as i32);
    drop(t);
    win.set_dialog(30);
}

/// Starts the slideshow with the choices made (kept, as 0.20.4 kept them).
fn start_slideshow(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let how = Slideshow {
        seconds: i64::from(win.get_sso_seconds()).clamp(1, 300),
        videos: win.get_sso_videos(),
        gifs: win.get_sso_gifs(),
        random: win.get_sso_random(),
        backwards: win.get_sso_backwards(),
        again: win.get_sso_loop(),
        animation: Animation::from_number(i64::from(win.get_sso_anim())),
    };
    {
        let mut t = st.t();
        let _ = t.set(gk::SLIDESHOW_INTERVAL, serde_json::json!(how.seconds));
        let _ = t.set(gk::SLIDESHOW_INCLUDE_VIDEOS, serde_json::json!(how.videos));
        let _ = t.set(gk::SLIDESHOW_INCLUDE_GIFS, serde_json::json!(how.gifs));
        let _ = t.set(gk::SLIDESHOW_RANDOM_ORDER, serde_json::json!(how.random));
        let _ = t.set(
            gk::SLIDESHOW_MOVE_BACKWARDS,
            serde_json::json!(how.backwards),
        );
        let _ = t.set(gk::SLIDESHOW_LOOP, serde_json::json!(how.again));
        let _ = t.set(
            gk::SLIDESHOW_ANIMATION,
            serde_json::json!(win.get_sso_anim()),
        );
    }
    let from = if st.ss.from_viewer { st.g.at } else { 0 };
    let seed = crate::now_ms() as u64;
    st.ss.order = show::order(&st.ss.list, from, &how, seed);
    if st.ss.order.is_empty() {
        say(win, Some(w("no_media_for_slideshow")));
        return;
    }
    st.ss.at = 0;
    st.ss.how = Some(how);
    push(st, Place::Slideshow);
    win.set_ss_seconds(how.seconds as i32);
    win.set_ss_has_photo(false);
    win.set_ss_running(true);
    win.set_screen(16);
    phone.keep_screen_on(true);
    show_slide(win, st, phone);
}

fn show_slide(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(m) = st
        .ss
        .order
        .get(st.ss.at)
        .and_then(|i| st.ss.list.get(*i))
        .cloned()
    else {
        return;
    };
    win.set_ss_spoken(m.name.clone().into());
    let anim = st.ss.how.map(|h| h.animation).unwrap_or(Animation::None);
    let path = m.path.clone();
    let got = move |d: Option<crate::Decoded>| {
        later(move |win, st, _phone| {
            let current = st
                .ss
                .order
                .get(st.ss.at)
                .and_then(|i| st.ss.list.get(*i))
                .map(|m| m.path.clone());
            if current.as_deref() != Some(path.as_str()) || win.get_screen() != 16 {
                return;
            }
            let Some(d) = d else { return };
            // the next one comes in: from the side, or fading in
            win.set_ss_animate(false);
            match anim {
                Animation::Slide => win.set_ss_offset(800.0),
                Animation::Fade => win.set_ss_opacity(0.0),
                Animation::None => {}
            }
            win.set_ss_photo(image_of(&d));
            win.set_ss_has_photo(true);
            let weak = win.as_weak();
            slint::Timer::single_shot(std::time::Duration::from_millis(30), move || {
                if let Some(win) = weak.upgrade() {
                    win.set_ss_animate(anim != Animation::None);
                    win.set_ss_offset(0.0);
                    win.set_ss_opacity(1.0);
                }
            });
        });
    };
    if m.video {
        phone.frame(&m.path, 0, 2048, Box::new(got));
    } else {
        phone.picture(&m.path, 2048, Box::new(got));
    }
}

fn next_slide(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone) {
    st.ss.at += 1;
    if st.ss.at >= st.ss.order.len() {
        if st.ss.how.is_some_and(|h| h.again) {
            st.ss.at = 0;
        } else {
            stop_slideshow(win, st, phone);
            say(win, Some(w("slideshow_ended")));
            return;
        }
    }
    show_slide(win, st, phone);
}

/// Stops the slideshow, back where it started (the viewer on the photo it stopped at).
fn stop_slideshow(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone) {
    win.set_ss_running(false);
    phone.keep_screen_on(false);
    if st.ss.from_viewer {
        if let Some(i) = st.ss.order.get(st.ss.at) {
            st.g.at = *i;
        }
    }
    st.ss = Showing::default();
    go_back(win, st, phone);
}

// ---------------------------------------------------------------- Turn, Resize, Print, shortcuts

/// Turn's choices (left, right or upside down, as today).
pub(crate) fn ask_turn(win: &GalleryWindow, st: &mut Ui, path: &str) {
    st.g.share = vec![path.to_string()];
    choose(
        win,
        st,
        "turn",
        &w("gn_act_turn"),
        vec![
            ("1".into(), w("pg_turn_right")),
            ("-1".into(), w("pg_turn_left")),
            ("2".into(), w("gn_upside_down")),
        ],
        "1",
    );
}

/// Turns the photo: by its EXIF orientation when it has one, else drawn again turned.
fn turn(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone, path: &str, quarters: i32) {
    match gallery_logic::edits::turn(phone, path, quarters) {
        Ok(true) => turned(win, st, phone, path),
        Ok(false) => {
            win.set_busy(true);
            win.set_busy_line(w("pg_preparing").into());
            let p = path.to_string();
            let ph = phone.worker();
            phone.picture(
                path,
                plenty_shell::media::MAX_SIDE,
                Box::new(move |d| {
                    let r = d.ok_or_else(|| w("pg_edit_failed")).and_then(|d| {
                        let px = gallery::edit::Pixels {
                            width: d.0,
                            height: d.1,
                            rgba: d.2,
                        };
                        gallery_logic::edits::turn_drawn(ph.as_ref(), &p, &px, quarters)
                    });
                    later(move |win, st, phone| {
                        win.set_busy(false);
                        match r {
                            Ok(()) => turned(win, st, phone, &p),
                            Err(e) => say(win, Some(e)),
                        }
                    });
                }),
            );
        }
        Err(e) => say(win, Some(e)),
    }
}

fn turned(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone, path: &str) {
    st.g.thumbs.remove(path);
    st.g.relist = true;
    st.g.dirty = true;
    if win.get_screen() == 10 {
        crate::screens::show_viewer(win, st, phone);
    }
}

/// Resize: asks how big, as a part of now (10 to 90).
pub(crate) fn ask_resize(win: &GalleryWindow, st: &mut Ui, path: &str) {
    st.g.share = vec![path.to_string()];
    crate::ask_text(
        win,
        st,
        "resize",
        &w("gn_act_resize"),
        &w("resize_factor_info"),
        &w("resize_factor"),
        "50",
        &w("gn_act_resize"),
    );
}

/// Makes a smaller copy beside the photo.
fn resize(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone, text: &str) {
    let Some(pct) = show::resize_percent(text) else {
        say(win, Some(w("resize_factor_error")));
        return;
    };
    let Some(path) = st.g.share.first().cloned() else {
        return;
    };
    win.set_busy(true);
    win.set_busy_line(w("pg_preparing").into());
    let at = path.clone();
    phone.picture(
        &at,
        plenty_shell::media::MAX_SIDE,
        Box::new(move |d| {
            let made = d.and_then(|d| {
                let px = gallery::edit::Pixels {
                    width: d.0,
                    height: d.1,
                    rgba: d.2,
                };
                let small = gallery_logic::edits::resized(&px, pct);
                let original = std::fs::read(&path).ok();
                gallery_logic::edits::jpeg(&small, original.as_deref())
            });
            later(move |win, st, phone| {
                win.set_busy(false);
                let saved = made.and_then(|bytes| {
                    let name = {
                        let n = path.rsplit('/').next().unwrap_or(&path);
                        let stem = n.rsplit_once('.').map(|(s, _)| s).unwrap_or(n);
                        format!("{stem}-{pct}.jpg")
                    };
                    let tmp = phone.cache_dir()?.join(&name);
                    std::fs::write(&tmp, &bytes).ok()?;
                    let r = gallery_logic::edits::beside(phone, &path)
                        .and_then(|f| phone.save_media(&tmp, &name, &f, false).ok())
                        .or_else(|| {
                            phone
                                .save_media(&tmp, &name, gallery_logic::edits::EDITED_PHOTOS, false)
                                .ok()
                        });
                    let _ = std::fs::remove_file(&tmp);
                    r
                });
                match saved {
                    Some(_) => {
                        st.g.relist = true;
                        say(win, Some(w("images_resized_successfully")));
                    }
                    None => say(win, Some(count("failed_to_resize_images", 1))),
                }
            });
        }),
    );
}

/// Print: the photo on its own page, to Android's print screen.
pub(crate) fn print(win: &GalleryWindow, phone: &dyn AppPhone, path: &str) {
    let p = path.to_string();
    let title = path.rsplit('/').next().unwrap_or("Plenty").to_string();
    phone.picture(
        path,
        2400,
        Box::new(move |d| {
            let pdf = d.and_then(|d| {
                gallery_logic::edits::print_pdf(&gallery::edit::Pixels {
                    width: d.0,
                    height: d.1,
                    rgba: d.2,
                })
            });
            later(move |win, _st, phone| {
                let r = pdf.ok_or_else(|| w("pg_edit_failed")).and_then(|bytes| {
                    let dir = phone
                        .cache_dir()
                        .ok_or_else(|| w("pg_edit_failed"))?
                        .join("plenty");
                    std::fs::create_dir_all(&dir).map_err(|_| w("pg_edit_failed"))?;
                    let f = dir.join("print.pdf");
                    std::fs::write(&f, bytes).map_err(|_| w("pg_edit_failed"))?;
                    phone.print_pdf(&f, &title)
                });
                if let Err(e) = r {
                    say(win, Some(e));
                }
                let _ = &p;
            });
        }),
    );
    let _ = win;
}

/// Make a shortcut on the home screen: a photo (0.20.4's id: its path) or an album.
pub(crate) fn shortcut(win: &GalleryWindow, phone: &dyn AppPhone, path: &str, album: bool) {
    let label = path.rsplit('/').next().unwrap_or(path).to_string();
    let place = if album {
        format!("{ALBUM_PLACE}{path}")
    } else {
        format!("{}{path}", crate::VIEW_PLACE)
    };
    if !phone.pin_shortcut(path, &label, &place) {
        say(win, Some(w("gn_no_shortcuts")));
    }
}

/// The place an album opens at (a widget's tap, a shortcut).
pub(crate) const ALBUM_PLACE: &str = "album:";

// ---------------------------------------------------------------- pinch

/// A pinch on the grid: fewer or more across, snapped, spoken.
pub(crate) fn pinched(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone, scale: f32) {
    let now = st.t().number(gk::COLUMNS);
    let next = show::columns_after_pinch(now, scale);
    if next == now {
        return;
    }
    let _ = st.t().set(gk::COLUMNS, serde_json::json!(next));
    crate::screens::refresh_grid(win, st, phone);
    say(win, Some(count("pg_n_across", next)));
}

// ---------------------------------------------------------------- folder locks

/// A folder lock as plenty-ui's lock sees it (0.20.4's keys: `password_protection`, `password_hash`,
/// `protection_type`; `excluded_…` for left-out folders).
pub(crate) fn folder_lock(st: &Ui, which: u8) -> plenty_ui::lock::Lock {
    let t = st.t();
    let (on, hash, kind) = if which == 1 {
        (gk::HIDDEN_PROTECTION, "password_hash", "protection_type")
    } else {
        (
            gk::EXCLUDED_PROTECTION,
            "excluded_password_hash",
            "excluded_protection_type",
        )
    };
    let mut l = plenty_ui::lock::Lock {
        on: t.flag(on),
        ..Default::default()
    };
    l.hash = t
        .setting(hash)
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_default();
    l.kind =
        plenty_ui::lock::Kind::from_number(t.setting(kind).and_then(|v| v.as_i64()).unwrap_or(1));
    l
}

/// Keeps a folder lock after it's set, turned off or opened.
pub(crate) fn keep_folder_lock(st: &Ui, which: u8, l: &plenty_ui::lock::Lock) {
    let (on, hash, kind) = if which == 1 {
        (gk::HIDDEN_PROTECTION, "password_hash", "protection_type")
    } else {
        (
            gk::EXCLUDED_PROTECTION,
            "excluded_password_hash",
            "excluded_protection_type",
        )
    };
    let mut t = st.t();
    let _ = t.set(on, serde_json::json!(l.on));
    let _ = t.set(hash, serde_json::json!(l.hash));
    let _ = t.set(kind, serde_json::json!(l.kind.number()));
}

/// Whether something behind a folder lock needs it opened first: shows the lock and returns true.
pub(crate) fn locked(win: &GalleryWindow, st: &mut Ui, which: u8, then: &str) -> bool {
    let l = folder_lock(st, which);
    if !l.on {
        return false;
    }
    st.locking = Locking {
        which,
        then: then.into(),
    };
    crate::open_lock(win, plenty_ui::lock::Purpose::Open, &l);
    true
}

/// The lock switch on Folders and albums or Hidden folders: turning it on sets the lock's own PIN, pattern or
/// fingerprint (typed twice); off asks for it first.
pub(crate) fn toggle_folder_lock(win: &GalleryWindow, st: &mut Ui, which: u8) {
    let l = folder_lock(st, which);
    st.locking = Locking {
        which,
        then: String::new(),
    };
    let purpose = if l.on {
        plenty_ui::lock::Purpose::TurnOff
    } else {
        plenty_ui::lock::Purpose::TurnOn
    };
    crate::open_lock(win, purpose, &l);
}

/// The folder lock opened: what was waiting for it.
pub(crate) fn unlocked(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone, then: &str) {
    match then {
        "hidden_now" => {
            st.g.for_now.hidden = true;
            crate::screens::refresh_grid(win, st, phone);
        }
        "excluded_now" => {
            st.g.for_now.excluded = true;
            crate::screens::refresh_grid(win, st, phone);
        }
        "show_hidden" => {
            let _ = st.t().set(gk::SHOW_HIDDEN_MEDIA, serde_json::json!(true));
            st.g.relist = true;
            st.g.dirty = true;
            crate::show_settings(win, st, phone);
        }
        "" => {}
        page => {
            st.nav.open(page);
            crate::show_settings(win, st, phone);
        }
    }
}

// ---------------------------------------------------------------- the folder widget

/// The widget being set up: pick its folder.
pub(crate) fn widget_setup(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone, id: i32) {
    let albums: Vec<(String, String)> =
        gallery_logic::library::albums(&st.t(), phone, Default::default(), "")
            .into_iter()
            .filter(|a| a.path.starts_with('/'))
            .map(|a| (format!("{id}\u{1f}{}", a.path), a.name))
            .collect();
    if albums.is_empty() {
        say(win, Some(w("gn_photos_empty")));
        return;
    }
    choose(win, st, "widget_folder", &w("folder_on_widget"), albums, "");
}

/// A choice made here. Whether it was one.
pub(crate) fn chose(
    win: &GalleryWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    v: &str,
) -> bool {
    match what {
        "turn" => {
            if let (Some(p), Ok(q)) = (st.g.share.first().cloned(), v.parse::<i32>()) {
                turn(win, st, phone, &p, q);
            }
        }
        "widget_folder" => {
            let Some((id, folder)) = v.split_once('\u{1f}') else {
                return true;
            };
            let Ok(id) = id.parse::<i64>() else {
                return true;
            };
            let now = phone.now();
            let _ = st.t().set_widget(id, folder, now);
            phone.widgets_changed();
            phone.widget_setup_done();
        }
        _ => return false,
    }
    true
}

/// A line of words typed here. Whether it was one.
pub(crate) fn text_done(
    win: &GalleryWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    text: &str,
) -> bool {
    if what == "resize" {
        resize(win, st, phone, text);
        return true;
    }
    false
}

/// Wires the slideshow and the grid's pinch.
pub(crate) fn wire(
    win: &GalleryWindow,
    st: &std::rc::Rc<std::cell::RefCell<Ui>>,
    phone: &std::rc::Rc<dyn AppPhone>,
) {
    use crate::{on, take};
    on!(win, st, phone, on_sso_start, || {
        let mut s = take!(st);
        start_slideshow(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_ss_next, || {
        let mut s = take!(st);
        next_slide(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_ss_stop, || {
        let mut s = take!(st);
        stop_slideshow(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_g_pinched, |k| {
        let mut s = take!(st);
        pinched(&win, &mut s, phone.as_ref(), k);
    });
}
