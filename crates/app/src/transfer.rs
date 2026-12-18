//! Settings › Your data › Transfer between devices (Plenty Core 0.32.0's `Tapped::Move`): Save to a folder and Share
//! are Gallery's copy (`take_copy`, with or without a password); this answers the other three, which did nothing
//! before 0.22.0 (the alignment findings, 17 Dec 2026): Send to a device nearby (Gallery's file offered once over the
//! Wi-Fi with a code to scan), From a file, and Scan another device's code. A file brought in goes through
//! `gallery_logic::data::import`, as Your data's Bring in does; a locked one asks for its password first.

use std::cell::RefCell;

use plenty_ui::words::{fill, word};
use slint::{ComponentHandle, SharedString};

use crate::{ask_password, hand_in, say, AppPhone, GalleryWindow, Picked, Ui};

thread_local! {
    /// A locked file brought in, waiting for its password.
    static LOCKED: RefCell<Option<Vec<u8>>> = const { RefCell::new(None) };
}

/// What `pass_for` says while a locked file's password is asked for.
pub(crate) const UNLOCK: &str = "move_unlock";

/// One of Transfer between devices' buttons Gallery answers here; false when `id` isn't one.
pub(crate) fn action(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) -> bool {
    match id {
        "move_nearby" => nearby(win, st, phone),
        "move_from_file" => {
            let w3 = win.as_weak();
            phone.pick_file(
                "*/*",
                Box::new(move |got| {
                    if let Some(got) = got {
                        hand_in(&w3, "move:", vec![got]);
                    }
                }),
            );
        }
        "move_scan" => scan(win, phone),
        _ => return false,
    }
    true
}

/// Send to a device nearby: Gallery's file offered once over the Wi-Fi, its code shown for the other device.
fn nearby(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some((host, package)) = phone.nearby() else {
        say(win, Some(word("plenty_move_no_wifi").to_string()));
        return;
    };
    let (_, bytes) = gallery_logic::data::export_file(&st.t(), phone);
    match plenty_backup::lan::send(&host, &package, "Plenty Gallery", bytes) {
        Ok((offer, sender)) => {
            if let Some((wd, ht, px)) = plenty_ui::qr::rgba(&offer.link(), 6) {
                let buf =
                    slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(&px, wd, ht);
                win.set_qr(slint::Image::from_rgba8(buf));
            }
            win.set_qr_title(word("plenty_move_nearby").into());
            win.set_qr_label(word("plenty_move_nearby_qr").into());
            win.set_qr_hint(fill("plenty_move_nearby_hint", &["Plenty Gallery"]).into());
            win.set_dialog(9);
            let w3 = win.as_weak();
            std::thread::spawn(move || {
                let sent = sender.join().unwrap_or(false);
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(win) = w3.upgrade() {
                        if win.get_dialog() == 9 {
                            win.set_dialog(0);
                        }
                        if sent {
                            say(&win, Some(word("plenty_move_nearby_done").to_string()));
                        }
                    }
                });
            });
        }
        Err(_) => say(win, Some(word("plenty_move_no_wifi").to_string())),
    }
}

/// Scan another device's code: what it offers is fetched over the Wi-Fi and brought in as a file would be.
fn scan(win: &GalleryWindow, phone: &dyn AppPhone) {
    let package = phone.nearby().map(|(_, p)| p).unwrap_or_default();
    let w3 = win.as_weak();
    phone.scan_code(
        word("plenty_scan_receive_prompt"),
        Box::new(move |code| {
            let Some(code) = code else { return };
            let tell = |w3: slint::Weak<GalleryWindow>, text: String| {
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(win) = w3.upgrade() {
                        say(&win, Some(text));
                    }
                });
            };
            let Some(offer) = plenty_backup::lan::Offer::parse(&code) else {
                tell(w3, fill("plenty_move_not_understood", &["Plenty Gallery"]));
                return;
            };
            if !offer.app.is_empty()
                && offer.app.trim_end_matches(".debug") != package.trim_end_matches(".debug")
            {
                let who = if offer.name.is_empty() {
                    offer.app.clone()
                } else {
                    offer.name.clone()
                };
                tell(w3, fill("plenty_move_other_app", &[&who]));
                return;
            }
            std::thread::spawn(move || {
                let mut got = Vec::new();
                match plenty_backup::lan::receive(&offer, &mut got) {
                    Ok(()) => hand_in(
                        &w3,
                        "move:",
                        vec![Picked {
                            bytes: got,
                            name: "plenty-gallery.json".into(),
                            mime: "application/json".into(),
                        }],
                    ),
                    Err(e) => tell(w3, e.to_string()),
                }
            });
        }),
    );
}

/// A file from From a file or another device: brought in, or its password asked for first when it's locked.
pub(crate) fn taken(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone, bytes: Vec<u8>) {
    if plenty_crypto::locked::is_locked(&bytes) {
        LOCKED.with(|l| *l.borrow_mut() = Some(bytes));
        st.pass_for = UNLOCK.into();
        ask_password(
            win,
            word("plenty_protect_open_title"),
            &fill("plenty_protect_open_body", &["the file"]),
            word("plenty_protect_open"),
        );
        return;
    }
    let r = {
        let mut t = st.t();
        gallery_logic::data::import(&mut t, phone, &bytes)
    };
    say(win, Some(r.unwrap_or_else(|e| e.0)));
}

/// The locked file's password was typed: opened and brought in, or asked again when it's wrong.
pub(crate) fn unlock(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone, password: &str) {
    let Some(bytes) = LOCKED.with(|l| l.borrow().clone()) else {
        win.set_dialog(0);
        st.pass_for.clear();
        return;
    };
    match plenty_crypto::locked::unlock(&bytes, password) {
        Ok(plain) => {
            LOCKED.with(|l| *l.borrow_mut() = None);
            win.set_dialog(0);
            st.pass_for.clear();
            taken(win, st, phone, plain);
        }
        Err(_) => win.set_pw_problem(SharedString::from(word("plenty_protect_wrong"))),
    }
}

/// The password wasn't given: the locked file is let go.
pub(crate) fn forget() {
    LOCKED.with(|l| *l.borrow_mut() = None);
}
