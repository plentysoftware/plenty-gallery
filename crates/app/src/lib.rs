//! Plenty Gallery in Rust (design handover 1.1.0): the screens wired to Gallery's logic (`gallery-logic`), the engine
//! (`gallery`) and Plenty Core's pieces (`plenty-ui`, `plenty-shell`, `plenty-sync`, `plenty-photo`). What's kept is
//! shared with the shell's hooks (`kept`); the phone is reached only through [`AppPhone`].
//!
//! - this file: the phone, what's on screen, going back, Settings, the dialogs, Plenty Connect, App lock and the start;
//! - [`screens`]: Photos, Albums, Favourites, an album, picking several, the viewer, Share and Waiting for you.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use gallery::settings as gk;
use gallery_logic::keep::Kept;
use gallery_logic::phone::{jobs, Phone};
use gallery_logic::{fill, w, ACCENT, BAR};
use plenty_ui::settings::{ids, Page, Row, SyncNow, Value};
use plenty_ui::shared::{Ctx, Nav, Tapped};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

// Slint's generated code isn't held to Gallery's lints (it indexes and unwraps its own layout caches)
#[allow(
    clippy::all,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    missing_docs
)]
mod ui {
    slint::include_modules!();
}
pub use ui::*;

plenty_ui::slint_glue!(GalleryWindow, app_icon);
plenty_ui::colour_glue!(GalleryWindow, 6);
plenty_ui::lock_glue!(GalleryWindow);

#[cfg(target_os = "android")]
mod android;
mod doors;
mod editor;
mod extras;
pub mod kept;
mod othersync;
mod screens;
mod transfer;

pub(crate) use othersync::later;

/// Gallery's own icons (`ui/icons`, from the design pack's Icons), by name.
pub(crate) fn app_icon(name: &str) -> Option<&'static [u8]> {
    Some(match name {
        "gn-photos-tab" => include_bytes!("../ui/icons/gn-photos-tab.svg"),
        "gn-albums-tab" => include_bytes!("../ui/icons/gn-albums-tab.svg"),
        "gn-favourites-tab" => include_bytes!("../ui/icons/gn-favourites-tab.svg"),
        "gn-folder" => include_bytes!("../ui/icons/gn-folder.svg"),
        "gn-video" => include_bytes!("../ui/icons/gn-video.svg"),
        "gn-live" => include_bytes!("../ui/icons/gn-live.svg"),
        "gn-turn" => include_bytes!("../ui/icons/gn-turn.svg"),
        "gn-location" => include_bytes!("../ui/icons/gn-location.svg"),
        "gn-edit" => include_bytes!("../ui/icons/gn-edit.svg"),
        "gn-share" => include_bytes!("../ui/icons/gn-share.svg"),
        "gn-delete" => include_bytes!("../ui/icons/gn-delete.svg"),
        "gn-details" => include_bytes!("../ui/icons/gn-details.svg"),
        "gn-favourite-filled" => include_bytes!("../ui/icons/gn-favourite-filled.svg"),
        "gn-bring-it-back" => include_bytes!("../ui/icons/gn-bring-it-back.svg"),
        "gn-waiting-for-you" => include_bytes!("../ui/icons/gn-waiting-for-you.svg"),
        "gn-qr-code" => include_bytes!("../ui/icons/gn-qr-code.svg"),
        "gn-lock" => include_bytes!("../ui/icons/gn-lock.svg"),
        _ => return None,
    })
}

/// An icon (Gallery's own, else Plenty Core's) as Slint shows it.
pub(crate) fn icon(name: &str) -> slint::Image {
    app_icon(name)
        .or_else(|| plenty_ui::icons::svg(name))
        .and_then(|b| slint::Image::load_from_svg_data(b).ok())
        .unwrap_or_default()
}

/// The app's own icon, for the Settings main page's header card.
const APP_ICON: &[u8] = include_bytes!("../../../docs/icon.svg");

/// A file picked or handed in: its bytes, its name and its type.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Picked {
    /// What's in it.
    pub bytes: Vec<u8>,
    /// Its name, or "".
    pub name: String,
    /// Its type, or "".
    pub mime: String,
}

/// A picked address or scanned code, or None.
pub type GotText = Box<dyn FnOnce(Option<String>) + Send>;

/// A thumbnail handed back: (its path, JPEG bytes from the phone, or None).
pub type GotThumb = Box<dyn Fn(String, Option<Vec<u8>>) + Send>;

/// A picture decoded: (width, height, RGBA).
pub type Decoded = (u32, u32, Vec<u8>);

/// What the screens need from the phone besides what Gallery's logic needs (the shell on Android).
pub trait AppPhone: Phone {
    /// Is this app genuine? (About): Some(true) signed with the Plenty app key, Some(false) not, None unknown.
    fn genuine(&self) -> Option<bool> {
        None
    }
    /// Opens a link (the privacy policy, feedback, Help, a map).
    fn open_link(&self, _url: &str) {}
    /// One of Android's own settings pages (`notifications`, `app`, `accessibility`, `all_files`).
    fn open_system(&self, _page: &str) {}
    /// Hide from screenshots.
    fn secure_screen(&self, _on: bool) {}
    /// Starts noticing screenshot tries.
    fn watch_screenshots(&self) {}
    /// A screenshot was tried since last asked.
    fn screenshot_tried(&self) -> bool {
        false
    }
    /// The phone can say when a screenshot is tried.
    fn can_notice_screenshots(&self) -> bool {
        false
    }
    /// The first day of the week from the phone's calendar.
    fn first_day(&self, _country: Option<&str>) -> Option<i32> {
        None
    }
    /// The 24-hour clock on the phone.
    fn phone_24(&self) -> Option<bool> {
        None
    }
    /// The phone's country ("AU").
    fn country(&self) -> String {
        "AU".into()
    }
    /// Android's version, for feedback.
    fn android(&self) -> String {
        String::new()
    }
    /// Copies text.
    fn copy(&self, _text: &str) {}
    /// Android's share sheet with photos already on the phone.
    fn share_paths(&self, _paths: &[String]) -> Result<(), String> {
        Err(w("plenty_move_failed"))
    }
    /// Android's share sheet with a file made here (Transfer between devices' Share).
    fn share_bytes(&self, _name: &str, _mime: &str, _bytes: &[u8]) -> Result<(), String> {
        Err(w("plenty_move_failed"))
    }
    /// Saves a file where the person picks; `then` hears whether it was written.
    fn save_file(
        &self,
        _name: &str,
        _mime: &str,
        _bytes: Vec<u8>,
        then: Box<dyn FnOnce(bool) + Send>,
    ) {
        then(false);
    }
    /// Opens one file the person picks, of this type.
    fn pick_file(&self, _mime: &str, then: Box<dyn FnOnce(Option<Picked>) + Send>) {
        then(None);
    }
    /// Scans a QR code with the camera.
    fn scan_code(&self, _prompt: &str, then: GotText) {
        then(None);
    }
    /// Android's fingerprint prompt for App lock: 1 recognised, 0 cancelled, -1 none set up.
    fn ask_fingerprint(&self, then: Box<dyn FnOnce(i32) + Send>) {
        then(-1);
    }
    /// Asks for a permission (`media`, `notifications`, `camera`, `location`).
    fn ask(&self, _permission: &str) {}
    /// What Android allows now.
    fn allowed(&self) -> gallery_logic::pages::Allowed {
        gallery_logic::pages::Allowed::default()
    }
    /// Asks the home screen to place a folder widget; false when it can't.
    fn add_widget(&self) -> bool {
        false
    }
    /// Android handed the open app a new intent since this was last asked.
    fn new_opening(&self) -> Option<Option<String>> {
        None
    }
    /// This phone's Wi-Fi address and the app's package, for sending over the Wi-Fi.
    fn nearby(&self) -> Option<(String, String)> {
        None
    }
    /// This phone's name ("Pixel 9a").
    fn device_name(&self) -> String {
        "Phone".into()
    }
    /// Another Plenty app on this phone that's joined: its package and what it says.
    fn joined_here(&self) -> Option<(String, plenty_sync::family::Status)> {
        None
    }
    /// A join link for Gallery from another joined Plenty app on this phone.
    fn code_from(&self, _package: &str) -> Result<plenty_sync::link::JoinLink, String> {
        Err(w("plenty_connect_bad_link"))
    }
    /// Another app's name on the screen, from its package.
    fn app_label(&self, _package: &str) -> Option<String> {
        None
    }
    /// Thumbnails, away from the screen: `then` hears each (path, JPEG or None), in turn.
    fn thumbs(&self, wanted: Vec<(String, i64, bool)>, _size: u32, then: GotThumb) {
        for (path, _, _) in wanted {
            then(path, None);
        }
    }
    /// A picture decoded to a size, away from the screen.
    fn picture(&self, path: &str, max_side: u32, then: Box<dyn FnOnce(Option<Decoded>) + Send>) {
        then(decode_file(path, max_side));
    }
    /// Plays a video full screen.
    fn play(&self, _path: &str, _how: &plenty_shell::media::Play) -> bool {
        false
    }
    /// Where the last video stopped (ms); -1 when it couldn't be played.
    fn last_position(&self) -> i64 {
        0
    }
    /// Sets the wallpaper (1 home, 2 lock, 3 both).
    fn wallpaper(&self, _path: &str, _which: i32) -> bool {
        false
    }
    /// A video's length, sound and turn.
    fn video_info(&self, _path: &str) -> Option<plenty_shell::media::VideoInfo> {
        None
    }
    /// One moment of a video as a picture, away from the screen.
    fn frame(
        &self,
        _path: &str,
        _ms: i64,
        _max_side: u32,
        then: Box<dyn FnOnce(Option<Decoded>) + Send>,
    ) {
        then(None);
    }
    /// A new video from part of one (the video editor), away from the screen; Err names what went wrong.
    fn trim(
        &self,
        _source: &str,
        _out: &str,
        _how: plenty_shell::media::Trim,
        then: Box<dyn FnOnce(Result<(), String>) + Send>,
    ) {
        then(Err("error".into()));
    }
    /// Hands a PDF to Android's print screen.
    fn print_pdf(&self, _pdf: &std::path::Path, _title: &str) -> Result<(), String> {
        Err(plenty_shell::print::NONE_HERE.into())
    }
    /// Asks the home screen to pin a shortcut (its id, words and the place it opens); false when it can't.
    fn pin_shortcut(&self, _id: &str, _label: &str, _place: &str) -> bool {
        false
    }
    /// A widget's set-up is done: back to the home screen.
    fn widget_setup_done(&self) {}
    /// Keeps the screen on (a slideshow).
    fn keep_screen_on(&self, _on: bool) {}
    /// Hands files back to the app that asked (Pick, Get content, Edit, Crop); none: it was cancelled. Waits for
    /// Plenty Core's reply piece.
    fn reply(&self, _paths: &[String]) -> Result<(), String> {
        Err(w("gn_reply_waiting"))
    }
    /// Other ways to sync's place on this phone.
    fn sync_keep(&self) -> Option<Arc<plenty_sync::phone::keep::Keep>> {
        None
    }
    /// One sync with your other devices and the folder, away from the screen.
    fn other_sync(
        &self,
        _listen_ms: i64,
        _manual: bool,
        then: Box<dyn FnOnce(plenty_sync::phone::runner::Ran) + Send>,
    ) {
        then(plenty_sync::phone::runner::Ran::default());
    }
    /// Pairs with another device: shows this phone's code (`scanned` None) or uses one scanned.
    fn pair(
        &self,
        _scanned: Option<String>,
        _show: Box<dyn Fn(String) + Send + Sync>,
        _check: Box<dyn Fn(String, String) -> bool + Send + Sync>,
        _stop: Arc<std::sync::atomic::AtomicBool>,
        then: Box<dyn FnOnce(Result<String, plenty_sync::phone::runner::PairProblem>) + Send>,
    ) {
        then(Err(plenty_sync::phone::runner::PairProblem::NoWifi));
    }
    /// Pairings in the sister apps on this phone.
    fn pair_offers(
        &self,
        _mine: Vec<String>,
        then: Box<dyn FnOnce(Vec<plenty_sync::family::PairOffer>) + Send>,
    ) {
        then(Vec::new());
    }
    /// The sister apps using a pairing.
    fn pair_used_by(&self, _id: String, then: Box<dyn FnOnce(Vec<String>) + Send>) {
        then(Vec::new());
    }
    /// Unpairs `id` in every Plenty app here.
    fn unpair_everywhere(&self, _id: String) {}
    /// Stops syncing through the folder.
    fn stop_folder(&self) {}
    /// A backup password is kept (the folder's lock can use it).
    fn has_backup_password(&self) -> bool {
        false
    }
    /// A folder the person picks (its tree address).
    fn pick_folder(&self, then: GotText) {
        then(None);
    }
    /// The phone as Gallery's logic sees it, for work away from the screen.
    fn worker(&self) -> Box<dyn Phone + Send> {
        Box::new(kept::Quiet {
            zone: self.zone(),
            now: self.now(),
        })
    }
}

/// A picture file decoded in Rust (the phone's decoders come first; this reads PNG, JPEG, WebP and GIF).
pub(crate) fn decode_file(path: &str, max_side: u32) -> Option<Decoded> {
    let meta = std::fs::metadata(path).ok()?;
    if meta.len() > 64 * 1024 * 1024 {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    decode_bytes(&bytes, max_side)
}

/// Picture bytes decoded in Rust, upright.
pub(crate) fn decode_bytes(bytes: &[u8], max_side: u32) -> Option<Decoded> {
    let p = plenty_ui::picture::decode(
        bytes,
        &plenty_ui::picture::Read {
            max_side,
            upright: true,
        },
    )
    .ok()?;
    Some((p.width, p.height, p.to_rgba()))
}

/// RGBA as Slint shows it.
pub(crate) fn image_of(d: &Decoded) -> slint::Image {
    let buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(&d.2, d.0, d.1);
    slint::Image::from_rgba8(buf)
}

/// Where Back goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Place {
    /// The tabs.
    Tabs,
    /// An album (its folder).
    Album(String),
    /// The viewer.
    Viewer,
    /// Share.
    Share,
    /// Waiting for you.
    Waiting,
    /// Settings.
    Settings,
    /// The recycle bin.
    Bin,
    /// The photo editor.
    Editor,
    /// The video editor.
    VideoEditor,
    /// Slideshow.
    Slideshow,
}

/// What Undo brings back: binned photos, by where each was.
pub(crate) type Undo = Vec<String>;

/// What's on screen besides what's kept.
pub(crate) struct Ui {
    /// Is this app genuine? (About), asked once at the start.
    genuine: Option<bool>,
    pub(crate) k: Arc<Mutex<Kept>>,
    pub(crate) nav: Nav,
    pub(crate) places: Vec<Place>,
    pub(crate) here: Place,
    pub(crate) undo: Option<Undo>,
    pub(crate) choosing: Option<(String, Vec<String>)>,
    pub(crate) confirming: Option<String>,
    pub(crate) text_for: String,
    pub(crate) menu_for: String,
    pub(crate) menu_values: Vec<String>,
    pub(crate) country: String,
    pub(crate) ss_back: i32,
    pub(crate) pdate: plenty_ui::pick::Date,
    pub(crate) date_for: String,
    pub(crate) join_link: Option<plenty_sync::link::JoinLink>,
    pub(crate) pass_for: String,
    pub(crate) sync_now: SyncNow,
    pub(crate) welcome: Option<(String, plenty_sync::family::Status)>,
    pub(crate) first_day: std::cell::Cell<Option<i32>>,
    pub(crate) g: screens::Shown,
    pub(crate) ed: editor::Editing,
    pub(crate) ss: extras::Showing,
    pub(crate) locking: extras::Locking,
}

impl Ui {
    pub(crate) fn t(&self) -> std::sync::MutexGuard<'_, Kept> {
        kept::lock(&self.k)
    }

    pub(crate) fn region(&self, phone: &dyn AppPhone) -> plenty_ui::region::Region {
        let r = plenty_ui::region::Region::new(
            self.t().state.shared.region.clone(),
            &self.country,
            None,
            phone.phone_24(),
        );
        let day = if r.follows_phone() {
            phone.first_day(None)
        } else {
            phone.first_day(Some(r.country()))
        };
        let r = r.with_phone_first_day(day);
        self.first_day.set(Some(r.defaults().first_day));
        r
    }

    pub(crate) fn joined(phone: &dyn AppPhone) -> bool {
        phone.client().is_some_and(|c| c.is_joined())
    }

    fn ctx(&self, phone: &dyn AppPhone) -> Ctx {
        let t = self.t();
        Ctx {
            app: gallery_logic::pages::app(),
            bar: BAR,
            accent: ACCENT,
            phone_country: self.country.clone(),
            today: today(phone),
            licence: "GPL-3.0-only".into(),
            credits: gallery_logic::pages::credits(),
            internet: true,
            your_data: gallery_logic::pages::your_data(),
            lock: (t.state.lock.on, t.state.lock.after_ms),
            online: Vec::new(),
            phone_first_day: self.first_day.get(),
            privacy: privacy_now(self.genuine),
        }
    }
}

pub(crate) fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn today(phone: &dyn AppPhone) -> (i32, u32, u32) {
    let d = gallery_logic::phone::today(phone);
    (i32::from(d.year()), d.month() as u32, d.day() as u32)
}

pub(crate) fn strings(v: Vec<String>) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(
        v.into_iter().map(SharedString::from).collect::<Vec<_>>(),
    ))
}

/// A message at the foot (no Undo).
pub(crate) fn say(win: &GalleryWindow, text: Option<String>) {
    if let Some(t) = text.filter(|t| !t.is_empty()) {
        win.set_can_undo(false);
        win.set_message(t.into());
    }
}

/// A message with Undo (photos went in the bin).
pub(crate) fn say_undo(win: &GalleryWindow, st: &mut Ui, text: &str, undo: Undo) {
    st.undo = Some(undo);
    win.set_can_undo(true);
    win.set_message(text.into());
}

/// Opens a menu of (words, value, red) for `what`.
pub(crate) fn menu(
    win: &GalleryWindow,
    st: &mut Ui,
    what: &str,
    items: Vec<(String, String, bool)>,
) {
    let m: Vec<MenuItem> = items
        .iter()
        .map(|(t, _, danger)| MenuItem {
            title: t.clone().into(),
            line: SharedString::new(),
            ticked: false,
            danger: *danger,
        })
        .collect();
    st.menu_for = what.into();
    st.menu_values = items.into_iter().map(|(_, v, _)| v).collect();
    win.set_menu_items(ModelRc::new(VecModel::from(m)));
    win.set_menu_at_action(false);
    win.set_menu(1);
}

/// A choice dialog of (value, words) for `what`, with `now` chosen.
pub(crate) fn choose(
    win: &GalleryWindow,
    st: &mut Ui,
    what: &str,
    title: &str,
    options: Vec<(String, String)>,
    now: &str,
) {
    win.set_choice_title(title.into());
    win.set_choice_index(options.iter().position(|(v, _)| v == now).unwrap_or(0) as i32);
    win.set_choice_options(strings(options.iter().map(|(_, n)| n.clone()).collect()));
    st.choosing = Some((what.into(), options.into_iter().map(|(v, _)| v).collect()));
    win.set_dialog(1);
}

/// "Are you sure?" with the main button's words.
#[allow(clippy::too_many_arguments)]
pub(crate) fn confirm(
    win: &GalleryWindow,
    st: &mut Ui,
    what: &str,
    title: &str,
    body: &str,
    button: &str,
    cancel: &str,
    danger: bool,
) {
    st.confirming = Some(what.into());
    win.set_confirm_title(title.into());
    win.set_confirm_body(body.into());
    win.set_confirm_button(button.into());
    win.set_confirm_cancel(cancel.into());
    win.set_confirm_danger(danger);
    win.set_dialog(5);
}

/// A line of words asked for in a Plenty dialog.
#[allow(clippy::too_many_arguments)]
pub(crate) fn ask_text(
    win: &GalleryWindow,
    st: &mut Ui,
    what: &str,
    title: &str,
    body: &str,
    label: &str,
    now: &str,
    main: &str,
) {
    st.text_for = what.into();
    win.set_text_title(title.into());
    win.set_text_body(body.into());
    win.set_text_label(label.into());
    win.set_text_hint(SharedString::new());
    win.set_text_text(now.into());
    win.set_text_problem(SharedString::new());
    win.set_text_main(main.into());
    win.set_text_cancel(w("cancel").into());
    win.set_text_decimal(false);
    win.set_dialog(22);
}

// ---------------------------------------------------------------- going back

/// Opens a screen from where we are (Back comes here).
pub(crate) fn push(st: &mut Ui, next: Place) {
    let here = std::mem::replace(&mut st.here, next);
    st.places.push(here);
}

/// Back to where we came from.
pub(crate) fn go_back(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let place = st.places.pop().unwrap_or(Place::Tabs);
    show_place(win, st, phone, place);
}

/// Shows a place (forgetting what was in front).
pub(crate) fn show_place(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone, place: Place) {
    st.here = place.clone();
    match place {
        Place::Tabs => {
            st.places.clear();
            screens::show_main(win, st, phone);
            win.set_screen(0);
        }
        Place::Album(folder) => screens::show_album(win, st, phone, &folder),
        Place::Viewer => screens::show_viewer(win, st, phone),
        Place::Share => win.set_screen(12),
        Place::Waiting => screens::show_waiting(win, st, phone),
        Place::Settings => {
            show_settings(win, st, phone);
            win.set_screen(1);
        }
        Place::Bin => {
            show_bin(win, st, phone);
            win.set_screen(5);
        }
        Place::Editor => win.set_screen(14),
        Place::VideoEditor => win.set_screen(15),
        Place::Slideshow => win.set_screen(16),
    }
}

/// Back to the tabs, on `tab`.
pub(crate) fn to_tabs(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone, tab: i32) {
    st.places.clear();
    st.here = Place::Tabs;
    win.set_tab(tab);
    screens::show_main(win, st, phone);
    win.set_screen(0);
}

// ---------------------------------------------------------------- Settings

/// The pages Gallery fills, or None for Plenty Core to build.
fn own_page(st: &Ui, phone: &dyn AppPhone, id: &str) -> Option<Page> {
    let client = phone.client();
    let joined = client.as_ref().is_some_and(|c| c.is_joined());
    {
        let t = st.t();
        let paths: Vec<String> = t.media.iter().map(|m| m.path.clone()).collect();
        let root = phone.storage_root();
        let hidden = gallery_logic::library::hidden_folders(&paths, &root);
        if let Some(p) = gallery_logic::pages::page(&t, id, phone.allowed(), &hidden, &root) {
            return Some(p);
        }
    }
    if let Some(p) = othersync::page(st, phone, id) {
        return Some(p);
    }
    let t = st.t();
    match id {
        ids::CONNECT => {
            let c = client.as_ref();
            let welcome = if joined {
                None
            } else {
                st.welcome.as_ref().map(|(_, s)| {
                    (
                        s.person.clone().unwrap_or_default(),
                        s.house.clone().unwrap_or_default(),
                    )
                })
            };
            Some(plenty_ui::settings::connect(
                &plenty_ui::settings::Connect {
                    description: Some("Send photos and videos to your family".into()),
                    note: Some(w("pg_connect_note")),
                    joined,
                    needs_rejoin: c.is_some_and(|c| c.needs_rejoin()),
                    server: c.and_then(|c| c.server_name()),
                    person: c.and_then(|c| c.person_name()),
                    device: c.and_then(|c| c.device_name()),
                    home: c.and_then(|c| c.home()),
                    away: c.and_then(|c| c.away()),
                    encrypted: match c {
                        Some(c) if c.needs_rejoin() => plenty_ui::settings::Encrypted::Rejoin,
                        Some(c) if c.is_key_checked() => plenty_ui::settings::Encrypted::Yes,
                        Some(c) if c.is_encrypted() => plenty_ui::settings::Encrypted::Unchecked,
                        _ => plenty_ui::settings::Encrypted::No,
                    },
                    last_sync: t.state.own.last_sync,
                    now: phone.now(),
                    last_problem: t.state.own.last_problem.clone(),
                    sync_now: st.sync_now.clone(),
                    waiting_for: None,
                    every: 15,
                    kinds: gallery_logic::pages::kinds(),
                    stays_here: Vec::new(),
                    welcome_back: welcome,
                },
            ))
        }
        _ => None,
    }
}

pub(crate) fn show_settings(win: &GalleryWindow, st: &Ui, phone: &dyn AppPhone) {
    let _ = st.region(phone);
    let cx = st.ctx(phone);
    let (page, ic) = {
        let s = st.t().state.shared.clone();
        let own = |id: &str| own_page(st, phone, id);
        (
            st.nav.page(&s, &cx, &own),
            st.nav.header_icon(&s, &cx, &own),
        )
    };
    win.set_settings_title(page.title.clone().into());
    win.set_settings_header(
        if st.nav.query.trim().is_empty() {
            if st.nav.stack.is_empty() {
                "Gallery".to_string()
            } else {
                page.title.clone()
            }
        } else {
            String::new()
        }
        .into(),
    );
    win.set_settings_line(page.description.clone().into());
    let (img, has, is_app) = settings_header_icon(&ic, APP_ICON);
    win.set_settings_header_icon(img);
    win.set_settings_has_header_icon(has);
    win.set_settings_header_is_app(is_app);
    win.set_settings_sections(settings_sections(&page));
}

/// The recycle bin: each photo with its days left.
pub(crate) fn show_bin(win: &GalleryWindow, st: &Ui, phone: &dyn AppPhone) {
    let now = phone.now();
    let t = st.t();
    let items: Vec<BinItem> = t
        .bin
        .iter()
        .map(|b| BinItem {
            title: b
                .from
                .rsplit('/')
                .next()
                .unwrap_or(&b.from)
                .to_string()
                .into(),
            line: gallery_logic::count("gn_days_left", gallery::bin::days_left(b.at, now)).into(),
        })
        .collect();
    win.set_bin_items(ModelRc::new(VecModel::from(items)));
    let bw = plenty_ui::bin::words();
    win.set_bin_title(bw.title.into());
    win.set_bin_explain(w("gn_bin_explain").into());
    win.set_bin_nothing(bw.nothing.into());
    win.set_bin_empty_label(bw.empty.into());
    win.set_bin_restore(bw.restore.into());
    win.set_bin_use(t.flag(gk::USE_RECYCLE_BIN));
    win.set_bin_use_label(bw.use_label.into());
    win.set_bin_use_info(bw.use_info.into());
    win.set_bin_export_label(bw.export.into());
}

pub(crate) fn apply_look(win: &GalleryWindow, st: &Ui) {
    let t = st.t();
    let c = &t.state.shared.choices;
    apply_theme(win, c, true, BAR, ACCENT);
    win.set_long_messages(c.long_messages);
    win.set_tab_labels(c.tab_labels == 0);
}

/// A Settings value: Gallery's own, or a shared one.
fn set_value(
    win: &GalleryWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    key: &str,
    v: &Value,
    row: Option<&Row>,
) {
    if row.and_then(Row::sends_kind).is_some() {
        return;
    }
    if key == "unlock_timeout_duration_ms" {
        if let Value::Int(ms) = v {
            let mut t = st.t();
            t.state.lock.after_ms = (*ms).max(0);
            let _ = t.save_state();
        }
        return;
    }
    if key == gk::HIDDEN_PROTECTION || key == gk::EXCLUDED_PROTECTION {
        extras::toggle_folder_lock(win, st, if key == gk::HIDDEN_PROTECTION { 1 } else { 2 });
        return;
    }
    if key == gk::SHOW_HIDDEN_MEDIA
        && matches!(v, Value::Bool(true))
        && extras::locked(win, st, 1, "show_hidden")
    {
        return;
    }
    if key == gk::USE_RECYCLE_BIN && matches!(v, Value::Bool(false)) {
        let (title, body, button, cancel) = plenty_ui::bin::turn_off();
        confirm(win, st, "bin_off", &title, &body, &button, &cancel, true);
        return;
    }
    let mine = {
        let mut t = st.t();
        gallery_logic::pages::set(&mut t, key, v)
    };
    match mine {
        Ok(true) => {
            if key == gk::NOTIFY_PARCELS
                && matches!(v, Value::Bool(true))
                && !phone.notifications_allowed()
            {
                phone.ask("notifications");
            }
            if key == gk::SHOW_HIDDEN_MEDIA || key == gk::HIDE_LIVE_VIDEOS {
                st.g.dirty = true;
            }
            if key == gk::SAVE_SHARED && matches!(v, Value::Bool(true)) {
                phone.run_job(jobs::SYNC, true);
            }
            return;
        }
        Err(p) => {
            say(win, Some(p.0));
            return;
        }
        Ok(false) => {}
    }
    let changed = {
        let mut t = st.t();
        let c = t.state.shared.set(key, v);
        if c && key == "plenty_secure_screen" {
            t.state.shared.screenshots_asked = true;
        }
        if c {
            let _ = t.save_state();
        }
        c
    };
    if changed {
        if key == "plenty_secure_screen" {
            phone.secure_screen(st.t().state.shared.hide_screens);
        }
        if key == "plenty_offline"
            || key == "plenty_proxy"
            || key.starts_with("plenty_share")
            || key == "plenty_plain_names"
        {
            let problem = apply_outside(&st.t().state.shared);
            if problem.is_some() {
                say(win, problem);
            }
        }
        if key == "plenty_widget_style" || key == "plenty_bar_color" || key == "plenty_accent_color"
        {
            phone.widgets_changed();
        }
        apply_look(win, st);
    }
}

thread_local! {
    /// Files handed back from a picker, for `file_in`.
    static FILE_IN: RefCell<Vec<Picked>> = const { RefCell::new(Vec::new()) };
}

/// Hands files back to the screen's thread, then `file_in(tag)` takes them.
pub(crate) fn hand_in(win: &slint::Weak<GalleryWindow>, tag: &str, got: Vec<Picked>) {
    let w3 = win.clone();
    let tag = tag.to_string();
    let _ = slint::invoke_from_event_loop(move || {
        if let Some(win) = w3.upgrade() {
            FILE_IN.with(|f| *f.borrow_mut() = got);
            win.invoke_file_in(tag.into());
        }
    });
}

/// The files handed back for `file_in`.
pub(crate) fn taken_in() -> Vec<Picked> {
    FILE_IN.with(|f| std::mem::take(&mut *f.borrow_mut()))
}

pub(crate) fn ask_password(win: &GalleryWindow, title: &str, body: &str, main: &str) {
    win.set_pw_title(title.into());
    win.set_pw_body(body.into());
    win.set_pw_label(w("plenty_protect_password").into());
    win.set_pw_problem(SharedString::new());
    win.set_pw_main(main.into());
    win.set_pw_cancel(w("cancel").into());
    win.set_pw_text(SharedString::new());
    win.set_dialog(14);
}

/// What the app does as it's left (false) and comes back (true).
type Life = RefCell<Option<Box<dyn Fn(bool)>>>;

// ---------------------------------------------------------------- Plenty Connect

fn show_join(
    win: &GalleryWindow,
    link: &plenty_sync::link::JoinLink,
    person: Option<&str>,
    state: &plenty_ui::join::State,
) {
    let v = plenty_ui::join::view(
        link.home.as_deref(),
        link.away.as_deref(),
        link.fingerprint.is_some(),
        person,
        state,
    );
    win.set_j_bar(w("plenty_connect").into());
    win.set_j_title(v.title.into());
    win.set_j_house(v.house.into());
    win.set_j_text(v.text.into());
    win.set_j_home_label(v.home.0.into());
    win.set_j_home(v.home.1.into());
    win.set_j_away_label(v.away.0.into());
    win.set_j_away(v.away.1.into());
    win.set_j_checked(v.checked_line.into());
    win.set_j_hint(v.name_hint.into());
    win.set_j_note(v.name_note.into());
    win.set_j_locked(v.locked_name.is_some());
    if let Some(n) = v.locked_name {
        win.set_j_name(n.into());
    }
    win.set_j_show_name(v.show_name);
    win.set_j_button(v.button.into());
    win.set_j_enabled(v.enabled);
    win.set_j_busy(matches!(
        state,
        plenty_ui::join::State::Joining | plenty_ui::join::State::Checking
    ));
    win.set_j_status(v.status.into());
}

/// A join link scanned or pasted: the join screen, with the household's name fetched away from the screen.
fn start_join(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone, text: &str) {
    let Some(link) = plenty_sync::link::JoinLink::parse(text.trim()) else {
        say(win, Some(w("plenty_connect_bad_link")));
        return;
    };
    st.join_link = Some(link.clone());
    show_join(win, &link, None, &plenty_ui::join::State::Checking);
    win.set_screen(7);
    let Some(c) = phone.client() else { return };
    let weak = win.as_weak();
    std::thread::spawn(move || {
        let preview = c.preview(&link).ok().flatten();
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(win) = weak.upgrade() {
                let person = preview.as_ref().and_then(|v| v.person.clone());
                show_join(
                    &win,
                    &link,
                    person.as_deref(),
                    &plenty_ui::join::State::Ready {
                        house: preview.map(|v| v.house),
                    },
                );
            }
        });
    });
}

/// Joins with the link, then the first round runs.
fn join(
    win: &GalleryWindow,
    phone: &dyn AppPhone,
    link: plenty_sync::link::JoinLink,
    name: Option<String>,
    first_open: bool,
) {
    let Some(c) = phone.client() else {
        say(win, Some(w("plenty_move_failed")));
        return;
    };
    let device = phone.device_name();
    let weak = win.as_weak();
    let shown_link = link.clone();
    std::thread::spawn(move || {
        let result = c
            .join(&link, &device, name.as_deref())
            .and_then(|_| c.hello())
            .map(|_| c.server_name().unwrap_or_default())
            .map_err(|e| e.message);
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(win) = weak.upgrade() {
                let state = match result {
                    Ok(house) => {
                        win.invoke_synced();
                        plenty_ui::join::State::Joined { house }
                    }
                    Err(e) => plenty_ui::join::State::Failed(e),
                };
                if first_open {
                    win.set_screen(7);
                }
                show_join(&win, &shown_link, None, &state);
            }
        });
    });
}

// ---------------------------------------------------------------- start

/// Wires a callback: the window, what's on screen (borrowed only if it's free: a callback that comes while another
/// is still running does nothing, rather than crash), and the phone.
macro_rules! on {
    ($win:ident, $st:ident, $phone:ident, $set:ident, || $body:block) => {
        on!($win, $st, $phone, $set, | | $body)
    };
    ($win:ident, $st:ident, $phone:ident, $set:ident, |$($arg:pat_param),*| $body:block) => {{
        let w2 = $win.as_weak();
        let $st = $st.clone();
        let $phone = $phone.clone();
        $win.$set(move |$($arg),*| {
            let Some($win) = w2.upgrade() else { return };
            let _ = (&$win, &$st, &$phone);
            $body
        });
    }};
}
pub(crate) use on;

/// Borrows what's on screen for a callback, or returns (it's busy in another callback).
macro_rules! take {
    ($st:ident) => {
        match $st.try_borrow_mut() {
            Ok(s) => s,
            Err(_) => return,
        }
    };
}
pub(crate) use take;

thread_local! {
    static LIFE: Life = const { RefCell::new(None) };
}

/// Android's Stop (false) and Start (true), from the app's start-up (android.rs).
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
pub(crate) fn lifecycle(back: bool) {
    LIFE.with(|l| {
        if let Ok(l) = l.try_borrow() {
            if let Some(f) = l.as_ref() {
                f(back);
            }
        }
    });
}

/// Where Android's app-settings button opens the app.
pub const SETTINGS_PLACE: &str = "settings";
/// Where a `plentyconnect://join` link opens the app: this, then the link.
pub const JOIN_PLACE: &str = "join_link:";
/// Where a photo handed in by another app opens (View): this, then its path or address.
pub const VIEW_PLACE: &str = "view:";
/// Picking for another app (Pick, Get content).
pub const PICK_PLACE: &str = "pick";

/// Where the app was asked to open: a notice (`waiting`, `shared_with_me`), Settings, a photo to view, picking.
fn open_at(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone, place: &str) {
    match place {
        "waiting" => {
            to_tabs(win, st, phone, 0);
            screens::open_waiting(win, st, phone);
        }
        "shared_with_me" => {
            to_tabs(win, st, phone, 1);
            let folder = format!(
                "{}/{}",
                phone.storage_root(),
                gallery_logic::connect::SHARED_WITH_ME
            );
            screens::open_album(win, st, phone, &folder);
        }
        SETTINGS_PLACE => {
            st.nav = Nav::default();
            push(st, Place::Settings);
            show_settings(win, st, phone);
            win.set_screen(1);
        }
        PICK_PLACE => {
            st.g.for_app = true;
            to_tabs(win, st, phone, 0);
        }
        _ => {
            if let Some(p) = place.strip_prefix(VIEW_PLACE) {
                screens::view_one(win, st, phone, p);
            } else if let Some(folder) = place.strip_prefix(extras::ALBUM_PLACE) {
                to_tabs(win, st, phone, 1);
                screens::open_album(win, st, phone, folder);
            } else if let Some(id) = plenty_shell::widget::setting_up(place) {
                to_tabs(win, st, phone, 1);
                extras::widget_setup(win, st, phone, id);
            } else if let Some(p) = place.strip_prefix(doors::EDIT_PLACE) {
                editor::open(win, st, phone, p);
                st.ed.reply = true;
            } else if let Some(p) = place.strip_prefix(doors::CROP_PLACE) {
                editor::open_crop(win, st, phone, p);
            } else if let Some(p) = place.strip_prefix(doors::WALLPAPER_PLACE) {
                screens::view_one(win, st, phone, p);
                doors::wallpaper(win, st, p);
            } else if place.starts_with('/') {
                // 0.20.4's pinned shortcuts and widgets: a folder (its "directory") or a photo (its "path")
                if std::path::Path::new(place).is_dir() {
                    to_tabs(win, st, phone, 1);
                    screens::open_album(win, st, phone, place);
                } else {
                    screens::view_one(win, st, phone, place);
                }
            }
        }
    }
}

/// Runs the app in `win`, opened at `opened_at`.
pub fn run(win: &GalleryWindow, phone: Rc<dyn AppPhone>, opened_at: Option<String>) {
    phone.log("start");
    let k = kept::kept(phone.as_ref());
    let st = Rc::new(RefCell::new(Ui {
        genuine: phone.genuine(),
        k: k.clone(),
        nav: Nav::default(),
        places: Vec::new(),
        here: Place::Tabs,
        undo: None,
        choosing: None,
        confirming: None,
        text_for: String::new(),
        menu_for: String::new(),
        menu_values: Vec::new(),
        country: phone.country(),
        ss_back: 0,
        pdate: plenty_ui::pick::Date::new(2026, 12, 16),
        date_for: String::new(),
        join_link: None,
        pass_for: String::new(),
        sync_now: SyncNow::Idle,
        welcome: None,
        first_day: std::cell::Cell::new(None),
        g: screens::Shown::default(),
        ed: editor::Editing::default(),
        ss: extras::Showing::default(),
        locking: extras::Locking::default(),
    }));
    // offline mode, the proxy, What this app sent and the sharing switches, from the start
    let _ = apply_outside(&st.borrow().t().state.shared);
    {
        let mut t = kept::lock(&k);
        let _ = gallery_logic::act::tidy_bin(&mut t, phone.as_ref());
    }
    let first = !kept::lock(&k).state.welcomed;
    {
        let s = st.borrow();
        apply_look(win, &s);
        if Ui::joined(phone.as_ref()) {
            phone.every(jobs::SYNC, 15);
            phone.run_job(jobs::SYNC, true);
        }
    }
    words(win);
    phone.watch_screenshots();
    if st.borrow().t().state.shared.hide_screens {
        phone.secure_screen(true);
    }
    welcome_words(win);
    if first {
        let here = phone.joined_here().filter(|_| !Ui::joined(phone.as_ref()));
        if let Some((pkg, status)) = here {
            let jh = plenty_ui::first_open::JoinedHere {
                app: phone
                    .app_label(&pkg)
                    .unwrap_or_else(|| "Plenty Connect".into()),
                house: status.house.clone().unwrap_or_default(),
                person: status.person.clone(),
            };
            let syncs = vec!["Photos you send to your family (nothing is backed up)".to_string()];
            let uc = plenty_ui::first_open::use_connect(&jh, "Gallery", &syncs);
            win.set_fo_title(uc.title.into());
            win.set_fo_body(
                format!(
                    "{} lets you send photos and videos to your family, sealed so the server can't see them.",
                    status.house.clone().unwrap_or_default()
                )
                .into(),
            );
            win.set_fo_tagline(SharedString::new());
            win.set_fo_main(uc.main.into());
            win.set_fo_second(uc.second.into());
            win.set_fo_card_title(uc.card_title.into());
            win.set_fo_card_lines(strings(uc.card_lines));
            st.borrow_mut().welcome = Some((pkg, status));
            win.set_screen(8);
        } else {
            win.set_screen(2);
        }
    } else {
        let mut s = st.borrow_mut();
        to_tabs(win, &mut s, phone.as_ref(), 0);
    }
    wire(win, &st, &phone);
    editor::wire(win, &st, &phone);
    extras::wire(win, &st, &phone);
    othersync::set_screen(win, &st, &phone);
    othersync::schedule(phone.as_ref(), st.borrow().t().state.own.every());
    handle_opened(
        win,
        &mut st.borrow_mut(),
        phone.as_ref(),
        opened_at.as_deref(),
        first,
    );
    let lock = st.borrow().t().state.lock.clone();
    if lock.locks(now_ms()) {
        open_lock(win, plenty_ui::lock::Purpose::Open, &lock);
    }
}

/// First open's one screen (handover §5.13).
fn welcome_words(win: &GalleryWindow) {
    let fo = plenty_ui::first_open::one_screen_join(
        "Plenty Gallery",
        "Your photos and videos stay on this phone. Nothing is uploaded, ever: only the ones you choose to send go anywhere. No ads, no tracking, no account.",
    );
    win.set_fo_title(fo.title.into());
    win.set_fo_body(fo.body.into());
    win.set_fo_tagline(SharedString::new());
    win.set_fo_main("Start fresh".into());
    win.set_fo_second(fo.second.into());
    win.set_fo_third(fo.third.into());
    win.set_fo_link(fo.link.into());
}

/// What the app was opened with: a join link or a place (`open_at`).
fn handle_opened(
    win: &GalleryWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    opened_at: Option<&str>,
    first: bool,
) {
    if let Some(link) = opened_at.and_then(|p| p.strip_prefix(JOIN_PLACE)) {
        start_join(win, st, phone, link);
    } else if let Some(place) = opened_at {
        // a photo another app hands in opens even before first open
        if !first
            || place.starts_with(VIEW_PLACE)
            || place.starts_with(doors::EDIT_PLACE)
            || place.starts_with(doors::CROP_PLACE)
            || place.starts_with(doors::WALLPAPER_PLACE)
        {
            open_at(win, st, phone, place);
        }
    }
}

/// Back in front with something new from Android: handled as at start.
fn opened_again(win: &GalleryWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    let Some(opened) = phone.new_opening() else {
        return;
    };
    let Ok(mut s) = st.try_borrow_mut() else {
        return;
    };
    let first = !s.t().state.welcomed;
    handle_opened(win, &mut s, phone.as_ref(), opened.as_deref(), first);
}

fn words(win: &GalleryWindow) {
    win.set_w_settings("Settings".into());
    win.set_w_more("More options".into());
    win.set_w_back(w("plenty_core_back").into());
    win.set_w_use(w("plenty_sync_offer_use").into());
    let (save_title, save, _, dont) = plenty_ui::form::save_changes();
    win.set_w_save_title(save_title.into());
    win.set_w_save(save.into());
    win.set_w_dont_save(dont.into());
    win.set_w_cancel(w("cancel").into());
    win.set_confirm_cancel(w("cancel").into());
    win.set_qr_done(w("plenty_done").into());
    win.set_ss_title(w("plenty_core_screenshots_blocked_title").into());
    win.set_ss_body(fill("plenty_core_screenshots_blocked_body", &["Plenty Gallery"]).into());
    win.set_ss_question(fill("plenty_core_screenshots_allow_title", &["Plenty Gallery"]).into());
    win.set_ss_question_body(w("plenty_core_screenshots_allow_body").into());
    win.set_ss_allow(w("plenty_core_screenshots_allow").into());
    win.set_ss_keep_off(w("plenty_core_screenshots_keep_off").into());
    let tabs: Vec<Tab> = [
        ("Photos", "gn-photos-tab"),
        ("Albums", "gn-albums-tab"),
        ("Favourites", "gn-favourites-tab"),
    ]
    .iter()
    .map(|(label, i)| Tab {
        label: (*label).into(),
        icon: icon(i),
        action: false,
    })
    .collect();
    win.set_tabs(ModelRc::new(VecModel::from(tabs)));
    screens::words(win);
}

/// Shows whatever's on screen again (after a hook, a round, coming back).
pub(crate) fn refresh(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone) {
    match win.get_screen() {
        0 | 11 => {
            st.g.dirty = true;
            screens::refresh_grid(win, st, phone);
        }
        13 => screens::show_waiting(win, st, phone),
        1 => show_settings(win, st, phone),
        5 => show_bin(win, st, phone),
        _ => {}
    }
}

fn wire(win: &GalleryWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    screens::wire(win, st, phone);
    wire_dialogs(win, st, phone);
    wire_settings(win, st, phone);
    wire_start(win, st, phone);
    {
        let w2 = win.as_weak();
        let st2 = st.clone();
        let phone2 = phone.clone();
        kept::on_hooked(Box::new(move || {
            let Some(win) = w2.upgrade() else { return };
            let Ok(mut s) = st2.try_borrow_mut() else {
                return;
            };
            if s.sync_now == SyncNow::Syncing {
                let problem = s.t().state.own.last_problem.clone();
                s.sync_now = match problem {
                    Some(p) => SyncNow::Failed(p),
                    None => SyncNow::Synced,
                };
            }
            if win.get_dialog() == 0 && win.get_menu() == 0 {
                refresh(&win, &mut s, phone2.as_ref());
            }
        }));
    }
}

fn wire_dialogs(win: &GalleryWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    on!(win, st, phone, on_dialog_back, || {
        let d = win.get_dialog();
        if let Ok(mut s) = st.try_borrow_mut() {
            if d == 5 {
                s.confirming = None;
            }
            if d == 1 {
                s.choosing = None;
            }
        }
        win.set_dialog(0);
    });
    on!(win, st, phone, on_menu_picked, |i| {
        win.set_menu(0);
        let mut s = take!(st);
        let what = std::mem::take(&mut s.menu_for);
        let values = std::mem::take(&mut s.menu_values);
        let Some(v) = usize::try_from(i).ok().and_then(|i| values.get(i)).cloned() else {
            return;
        };
        screens::menu_picked(&win, &mut s, phone.as_ref(), &what, &v);
    });
    on!(win, st, phone, on_chose, |i| {
        let mut s = take!(st);
        if let Some((what, values)) = s.choosing.take() {
            let Some(v) = usize::try_from(i).ok().and_then(|i| values.get(i)).cloned() else {
                return;
            };
            screens::chose(&win, &mut s, phone.as_ref(), &what, &v);
            return;
        }
        let picked = s.nav.chose(usize::try_from(i).ok());
        if let Some((key, v)) = picked {
            set_value(&win, &mut s, phone.as_ref(), &key, &v, None);
            show_settings(&win, &s, phone.as_ref());
        }
    });
    on!(win, st, phone, on_confirmed, || {
        let mut s = take!(st);
        let what = s.confirming.take().unwrap_or_default();
        confirmed(&win, &mut s, phone.as_ref(), &what);
    });
    on!(win, st, phone, on_confirm_cancelled, || {
        let mut s = take!(st);
        let was = s.confirming.take();
        if let Some(w) = was.as_deref() {
            if editor::cancelled(&win, &mut s, phone.as_ref(), w) {
                return;
            }
        }
        othersync::cancelled(was.as_deref());
    });
    on!(win, st, phone, on_text_done, |text| {
        let mut s = take!(st);
        let what = std::mem::take(&mut s.text_for);
        win.set_dialog(0);
        if what == "join" {
            start_join(&win, &mut s, phone.as_ref(), &text);
            return;
        }
        screens::text_done(&win, &mut s, phone.as_ref(), &what, &text);
    });
    on!(win, st, phone, on_text_cancelled, || {
        take!(st).text_for.clear();
    });
    on!(win, st, phone, on_tp_stepped, |_p, _by| {});
    on!(win, st, phone, on_tp_half, |_pm| {});
    on!(win, st, phone, on_tp_use, || {});
    on!(win, st, phone, on_tp_other_pressed, || {});
    on!(win, st, phone, on_dp_stepped, |p, by| {
        let mut s = take!(st);
        s.pdate.step(p, by);
        let shown = s.pdate.shown();
        win.set_dp_day(shown.day.into());
        win.set_dp_month(shown.month.into());
        win.set_dp_year(shown.year.into());
        win.set_dp_words(shown.words.into());
    });
    on!(win, st, phone, on_dp_use, || {
        let mut s = take!(st);
        let what = std::mem::take(&mut s.date_for);
        screens::date_picked(&win, &mut s, phone.as_ref(), &what);
    });
    on!(win, st, phone, on_so_another_way, || {
        win.set_dialog(0);
        othersync::code_closed();
    });
    on!(win, st, phone, on_so_closed, || {
        othersync::code_closed();
    });
    on!(win, st, phone, on_pw_done, |text| {
        let mut s = take!(st);
        let what = s.pass_for.clone();
        if what == transfer::UNLOCK {
            transfer::unlock(&win, &mut s, phone.as_ref(), &text);
            return;
        }
        if what == "folder_pw" {
            win.set_dialog(0);
            s.pass_for.clear();
            if !text.is_empty() {
                othersync::folder_password(&win, &s, phone.as_ref(), &text);
            }
            return;
        }
        if let Some(kind) = what.strip_prefix("copy:").map(str::to_string) {
            win.set_dialog(0);
            take_copy(
                &win,
                &mut s,
                phone.as_ref(),
                &kind,
                Some(text.to_string()).filter(|p| !p.is_empty()),
            );
        }
    });
    on!(win, st, phone, on_pw_cancelled, || {
        let mut s = take!(st);
        if s.pass_for == transfer::UNLOCK {
            transfer::forget();
            s.pass_for.clear();
            return;
        }
        if let Some(kind) = s.pass_for.strip_prefix("copy:").map(str::to_string) {
            take_copy(&win, &mut s, phone.as_ref(), &kind, None);
        }
    });
    on!(win, st, phone, on_undo, || {
        let mut s = take!(st);
        let Some(list) = s.undo.take() else { return };
        let back = {
            let mut t = s.t();
            gallery_logic::act::bring_back_all(&mut t, phone.as_ref(), &list).unwrap_or(0)
        };
        win.set_message(SharedString::new());
        if back < list.len() {
            // still in the bin: say so, rather than let Undo look as if it worked
            say(&win, Some(w("plenty_bin_restore_failed")));
        }
        s.g.dirty = true;
        refresh(&win, &mut s, phone.as_ref());
    });
}

/// Transfer between devices' copy (Gallery's file): to a file, or through the share sheet; locked when a password was
/// given.
fn take_copy(
    win: &GalleryWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    kind: &str,
    password: Option<String>,
) {
    let (mut name, plain) = gallery_logic::data::export_file(&st.t(), phone);
    let bytes = match password {
        Some(p) => match plenty_crypto::locked::lock(&p, &plain, plenty_crypto::locked::ROUNDS) {
            Ok(b) => {
                name.push_str(".locked");
                b
            }
            Err(_) => {
                say(win, Some(w("plenty_move_failed")));
                return;
            }
        },
        None => plain,
    };
    // Share: Android's share sheet (it saved a file before, like Save to a folder)
    if kind == "move_share" {
        if let Err(e) = phone.share_bytes(&name, "application/json", &bytes) {
            say(win, Some(e));
        }
        return;
    }
    save_then_say(
        win,
        phone,
        &name,
        "application/json",
        bytes,
        &w("plenty_settings_saved"),
    );
}

/// Saves a file where the person picks, then says `said`.
pub(crate) fn save_then_say(
    win: &GalleryWindow,
    phone: &dyn AppPhone,
    name: &str,
    mime: &str,
    bytes: Vec<u8>,
    said: &str,
) {
    let w3 = win.as_weak();
    let said = said.to_string();
    phone.save_file(
        name,
        mime,
        bytes,
        Box::new(move |ok| {
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(win) = w3.upgrade() {
                    win.set_can_undo(false);
                    win.set_message(
                        if ok {
                            said
                        } else {
                            "That couldn't be saved.".to_string()
                        }
                        .into(),
                    );
                }
            });
        }),
    );
}

fn confirmed(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone, what: &str) {
    if screens::confirmed(win, st, phone, what)
        || editor::confirmed(win, st, phone, what)
        || othersync::confirmed(win, st, phone, what)
    {
        return;
    }
    match what {
        "leave" | "leave_all" => {
            let Some(c) = phone.client() else { return };
            let all = what == "leave_all";
            let weak = win.as_weak();
            std::thread::spawn(move || {
                let r = c.leave(all).map_err(|e| e.message);
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(win) = weak.upgrade() {
                        win.set_message(
                            r.map(|_| w("plenty_connect_left_keep"))
                                .unwrap_or_else(|e| e)
                                .into(),
                        );
                        win.invoke_tick();
                    }
                });
            });
            phone.every(jobs::SYNC, 0);
        }
        "bin_off" => {
            {
                let mut t = st.t();
                let _ = gallery_logic::act::bin_off(&mut t, phone);
            }
            if win.get_screen() == 5 {
                show_bin(win, st, phone);
            } else {
                show_settings(win, st, phone);
            }
        }
        "empty_bin" => {
            {
                let mut t = st.t();
                let _ = gallery_logic::act::empty_bin(&mut t, phone);
            }
            show_bin(win, st, phone);
        }
        "reset" => {
            {
                let mut t = st.t();
                let _ = gallery_logic::act::reset_settings(&mut t);
            }
            apply_look(win, st);
            phone.secure_screen(st.t().state.shared.hide_screens);
            show_settings(win, st, phone);
        }
        "" => {}
        other => {
            let app = st.ctx(phone).app;
            if let Some(d) = plenty_ui::actions::action(other, &app, &phone.android()) {
                do_action(win, st, phone, d);
            }
        }
    }
}

fn do_action(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone, d: plenty_ui::actions::Do) {
    use plenty_ui::actions::{Do, System};
    match d {
        Do::Open(url) => phone.open_link(&url),
        Do::Copy(text) => {
            phone.copy(&text);
            say(win, Some(w("plenty_crash_copied")));
        }
        Do::System(s) => phone.open_system(match s {
            System::Accessibility => "accessibility",
            System::Notifications => "notifications",
            System::AppDetails => "app",
        }),
        Do::Confirm {
            title,
            body,
            button,
            danger,
            then,
        } => {
            confirm(win, st, &then, &title, &body, &button, &w("cancel"), danger);
        }
        Do::ResetSettings => {
            {
                let mut t = st.t();
                let _ = gallery_logic::act::reset_settings(&mut t);
            }
            apply_look(win, st);
            phone.secure_screen(st.t().state.shared.hide_screens);
            show_settings(win, st, phone);
        }
    }
}

fn settings_action(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    if id == plenty_ui::privacy::CLEAR_SENT {
        clear_sent();
        return;
    }
    if othersync::action(win, st, phone, id)
        || transfer::action(win, st, phone, id)
        || screens::settings_action(win, st, phone, id)
    {
        return;
    }
    match id {
        "scan" | "connect_scan" => {
            let w3 = win.as_weak();
            phone.scan_code(
                &w("plenty_scan_join_prompt"),
                Box::new(move |code| {
                    let Some(code) = code else { return };
                    let _ = slint::invoke_from_event_loop(move || {
                        if let Some(win) = w3.upgrade() {
                            win.invoke_file_in(format!("join:{code}").into());
                        }
                    });
                }),
            );
        }
        "paste" => ask_text(
            win,
            st,
            "join",
            &w("plenty_connect_paste"),
            "",
            &w("plenty_connect_paste"),
            "",
            &w("plenty_sync_offer_use"),
        ),
        "connect_this" => {
            if let Some((pkg, _)) = st.welcome.clone() {
                match phone.code_from(&pkg) {
                    Ok(link) => join(win, phone, link, None, false),
                    Err(e) => say(win, Some(e)),
                }
            }
        }
        "sync_now" => {
            st.sync_now = SyncNow::Syncing;
            phone.run_job(jobs::SYNC, true);
        }
        "leave" => confirm(
            win,
            st,
            "leave",
            &w("plenty_connect_leave"),
            &w("plenty_connect_leave_one_confirm").replace("%1$s", &w("plenty_connect")),
            &w("plenty_connect_leave"),
            &w("cancel"),
            true,
        ),
        "leave_all" => confirm(
            win,
            st,
            "leave_all",
            &w("plenty_connect_leave_all"),
            &w("plenty_connect_leave_all_info"),
            &w("plenty_connect_leave_all"),
            &w("cancel"),
            true,
        ),
        "move_save" | "move_share" => {
            st.pass_for = format!("copy:{id}");
            ask_password(
                win,
                &w("plenty_protect_title"),
                &w("plenty_protect_body"),
                &w("ok"),
            );
            win.set_pw_cancel(w("plenty_protect_skip").into());
        }
        "whats_stored" => {
            let body = gallery_logic::data::whats_stored(&st.t(), phone);
            confirm(
                win,
                st,
                "",
                &w("plenty_whats_stored"),
                &body,
                &w("ok"),
                "",
                false,
            );
        }
        "add_widget" => {
            if !phone.add_widget() {
                say(
                    win,
                    Some("Touch and hold the home screen, then Widgets, then Gallery.".into()),
                );
            }
        }
        "notifications" => {
            if phone.notifications_allowed() {
                phone.open_system("notifications");
            } else {
                phone.ask("notifications");
            }
        }
        // Permissions' rows (Standard 8.9): one not allowed yet asks; one already allowed opens Android's page for
        // the app, where it can be changed (a tap on "Where photos were taken, Allowed" did nothing)
        "media" | "location" | "camera" => {
            let a = phone.allowed();
            let allowed = match id {
                "media" => a.media && !a.media_some,
                "location" => a.location,
                _ => a.camera,
            };
            if allowed {
                phone.open_system("app");
            } else {
                phone.ask(id);
            }
        }
        "all_files" | "manage_media" => phone.open_system(id),
        "android_permissions" => phone.open_system("app"),
        "app_lock" => {
            let lock = st.t().state.lock.clone();
            let purpose = if lock.on {
                plenty_ui::lock::Purpose::TurnOff
            } else {
                plenty_ui::lock::Purpose::TurnOn
            };
            open_lock(win, purpose, &lock);
        }
        "bin" => {
            push(st, Place::Bin);
            show_bin(win, st, phone);
            win.set_screen(5);
        }
        other => {
            let app = st.ctx(phone).app;
            if let Some(d) = plenty_ui::actions::action(other, &app, &phone.android()) {
                do_action(win, st, phone, d);
            }
        }
    }
}

fn wire_settings(win: &GalleryWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    on!(win, st, phone, on_open_settings, || {
        let mut s = take!(st);
        s.nav = Nav::default();
        push(&mut s, Place::Settings);
        show_settings(&win, &s, phone.as_ref());
        win.set_screen(1);
    });
    on!(win, st, phone, on_settings_back, || {
        let mut s = take!(st);
        if s.nav.back() {
            show_settings(&win, &s, phone.as_ref());
        } else {
            go_back(&win, &mut s, phone.as_ref());
        }
    });
    on!(win, st, phone, on_settings_searched, |q| {
        let mut s = take!(st);
        s.nav.query = q.to_string();
        show_settings(&win, &s, phone.as_ref());
    });
    on!(win, st, phone, on_settings_toggled, |sec, r, _on| {
        let mut s = take!(st);
        let cx = s.ctx(phone.as_ref());
        let row = {
            let sh = s.t().state.shared.clone();
            let s2 = &*s;
            s2.nav.row(
                &sh,
                &cx,
                &|id| own_page(s2, phone.as_ref(), id),
                sec as usize,
                r as usize,
            )
        };
        if let Some(row) = row {
            if let Tapped::Set(k, v) = s.nav.tap(&row) {
                set_value(&win, &mut s, phone.as_ref(), &k, &v, Some(&row));
            }
        }
        if win.get_screen() == 1 {
            show_settings(&win, &s, phone.as_ref());
        }
    });
    on!(win, st, phone, on_settings_tapped, |sec, r| {
        let mut s = take!(st);
        let cx = s.ctx(phone.as_ref());
        let row = {
            let sh = s.t().state.shared.clone();
            let s2 = &*s;
            s2.nav.row(
                &sh,
                &cx,
                &|id| own_page(s2, phone.as_ref(), id),
                sec as usize,
                r as usize,
            )
        };
        let Some(row) = row else { return };
        match s.nav.tap(&row) {
            Tapped::Opened => {
                let opened = s.nav.stack.last().cloned().unwrap_or_default();
                let which = match opened.as_str() {
                    gallery_logic::pages::HIDDEN => 1,
                    gallery_logic::pages::LEFT_OUT => 2,
                    _ => 0,
                };
                if which != 0 && extras::folder_lock(&s, which).on {
                    s.nav.stack.pop();
                    extras::locked(&win, &mut s, which, &opened);
                    show_settings(&win, &s, phone.as_ref());
                    return;
                }
                let privacy = s.nav.stack.last().map(String::as_str) == Some(ids::PRIVACY);
                if privacy
                    && s.t().state.shared.ask_about_screenshots()
                    && !phone.can_notice_screenshots()
                {
                    s.ss_back = 1;
                    win.set_screen(9);
                }
            }
            Tapped::Choose {
                title,
                options,
                chosen,
            } => {
                win.set_choice_title(title.into());
                win.set_choice_index(chosen as i32);
                win.set_choice_options(strings(options));
                win.set_dialog(1);
            }
            Tapped::Set(k, v) => set_value(&win, &mut s, phone.as_ref(), &k, &v, Some(&row)),
            Tapped::Action(id) => {
                if !othersync::row_action(&win, &mut s, phone.as_ref(), &id, r as usize) {
                    settings_action(&win, &mut s, phone.as_ref(), &id);
                }
            }
            Tapped::Colour => {
                if let Row::Colour {
                    title,
                    key,
                    palette,
                    chosen,
                    ..
                } = row.base().clone()
                {
                    open_colour(&win, &title, key, &palette, chosen);
                }
            }
            // Transfer between devices' buttons and What's stored (Plenty Core 0.32.0): Gallery's answers
            Tapped::Move(m) => settings_action(&win, &mut s, phone.as_ref(), m.id()),
            // Help and About's links (Plenty Software, Help, the privacy policy)
            Tapped::Open(url) => phone.open_link(&url),
            Tapped::Nothing => {}
        }
        if win.get_screen() == 1 {
            show_settings(&win, &s, phone.as_ref());
        }
    });
    {
        let w2 = win.as_weak();
        let st2 = st.clone();
        let phone2 = phone.clone();
        wire_colour(win, move |key, c| {
            if let Some(win) = w2.upgrade() {
                let Ok(mut s) = st2.try_borrow_mut() else {
                    return;
                };
                set_value(
                    &win,
                    &mut s,
                    phone2.as_ref(),
                    key,
                    &Value::Int(i64::from(c)),
                    None,
                );
                show_settings(&win, &s, phone2.as_ref());
            }
        });
    }
    on!(win, st, phone, on_bin_restored, |i| {
        let mut s = take!(st);
        let from = s
            .t()
            .bin
            .get(usize::try_from(i).unwrap_or(usize::MAX))
            .map(|b| b.from.clone());
        if let Some(from) = from {
            let r = {
                let mut t = s.t();
                gallery_logic::act::bring_back(&mut t, phone.as_ref(), &from)
            };
            if !matches!(r, Ok(true)) {
                say(&win, Some(w("plenty_bin_restore_failed")));
            } else {
                say(&win, Some(gallery_logic::count("pg_bin_restored", 1)));
            }
        }
        s.g.dirty = true;
        show_bin(&win, &s, phone.as_ref());
    });
    on!(win, st, phone, on_bin_emptied, || {
        let mut s = take!(st);
        let n = s.t().bin.len() as i64;
        confirm(
            &win,
            &mut s,
            "empty_bin",
            &gallery_logic::count("pg_bin_delete_q", n),
            &w("plenty_bin_empty_sure"),
            &w("plenty_bin_empty"),
            &w("cancel"),
            true,
        );
    });
    on!(win, st, phone, on_bin_use_toggled, |on| {
        let mut s = take!(st);
        if on {
            let _ = s.t().set(gk::USE_RECYCLE_BIN, serde_json::json!(true));
            show_bin(&win, &s, phone.as_ref());
        } else {
            let (title, body, button, cancel) = plenty_ui::bin::turn_off();
            confirm(
                &win, &mut s, "bin_off", &title, &body, &button, &cancel, true,
            );
            win.set_bin_use(true);
        }
    });
    on!(win, st, phone, on_bin_export, || {
        let s = take!(st);
        let text = serde_json::Value::Array(
            s.t()
                .bin
                .iter()
                .map(|b| serde_json::json!({"from": b.from, "at": b.at, "video": b.video}))
                .collect(),
        )
        .to_string();
        phone.save_file(
            "plenty-gallery-bin.json",
            "application/json",
            text.into_bytes(),
            Box::new(|_| {}),
        );
    });
    on!(win, st, phone, on_bin_back, || {
        let mut s = take!(st);
        go_back(&win, &mut s, phone.as_ref());
    });
    // a file or a code handed back from a picker
    on!(win, st, phone, on_file_in, |tag| {
        let mut s = take!(st);
        let tag = tag.to_string();
        if let Some(code) = tag.strip_prefix("join:") {
            start_join(&win, &mut s, phone.as_ref(), code);
            return;
        }
        screens::file_in(&win, &mut s, phone.as_ref(), &tag);
    });
}

fn wire_start(win: &GalleryWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    on!(win, st, phone, on_fo_start, || {
        let mut s = take!(st);
        {
            let mut t = s.t();
            t.state.welcomed = true;
            let _ = t.save_state();
        }
        if !phone.media_allowed() {
            phone.ask("media");
        }
        to_tabs(&win, &mut s, phone.as_ref(), 0);
    });
    on!(win, st, phone, on_fo_backup, || {
        let w3 = win.as_weak();
        phone.pick_file(
            "*/*",
            Box::new(move |got| {
                if let Some(got) = got {
                    hand_in(&w3, "first:", vec![got]);
                }
            }),
        );
    });
    on!(win, st, phone, on_fo_join, || {
        let mut s = take!(st);
        settings_action(&win, &mut s, phone.as_ref(), "scan");
    });
    on!(win, st, phone, on_fo_link_pressed, || {
        phone.open_link(plenty_ui::first_open::PRIVACY_URL);
    });
    on!(win, st, phone, on_uc_yes, || {
        let mut s = take!(st);
        let Some((pkg, _)) = s.welcome.clone() else {
            return;
        };
        match phone.code_from(&pkg) {
            Ok(link) => {
                s.join_link = Some(link.clone());
                join(&win, phone.as_ref(), link, None, true);
            }
            Err(e) => {
                say(&win, Some(e));
                welcome_words(&win);
                win.set_screen(2);
            }
        }
    });
    on!(win, st, phone, on_uc_no, || {
        welcome_words(&win);
        win.set_screen(2);
    });
    on!(win, st, phone, on_join_back, || {
        let mut s = take!(st);
        let welcomed = s.t().state.welcomed;
        if welcomed {
            s.nav = Nav::default();
            s.nav.open(ids::CONNECT);
            show_settings(&win, &s, phone.as_ref());
            win.set_screen(1);
        } else {
            win.set_screen(2);
        }
    });
    on!(win, st, phone, on_join_pressed, || {
        let mut s = take!(st);
        let Some(link) = s.join_link.clone() else {
            return;
        };
        if win.get_j_button() == plenty_ui::words::word("plenty_got_it") {
            let welcomed = s.t().state.welcomed;
            if welcomed {
                s.nav = Nav::default();
                s.nav.open(ids::CONNECT);
                show_settings(&win, &s, phone.as_ref());
                win.set_screen(1);
            } else {
                {
                    let mut t = s.t();
                    t.state.welcomed = true;
                    let _ = t.save_state();
                }
                to_tabs(&win, &mut s, phone.as_ref(), 0);
            }
            return;
        }
        let name = win.get_j_name().trim().to_string();
        let given = if win.get_j_locked() || name.is_empty() {
            None
        } else {
            Some(name)
        };
        show_join(&win, &link, None, &plenty_ui::join::State::Joining);
        join(&win, phone.as_ref(), link, given, false);
    });
    on!(win, st, phone, on_synced, || {
        phone.every(jobs::SYNC, 15);
        phone.run_job(jobs::SYNC, true);
    });
    on!(win, st, phone, on_tick, || {
        if let Ok(mut s) = st.try_borrow_mut() {
            if win.get_menu() == 0 && win.get_dialog() == 0 {
                refresh(&win, &mut s, phone.as_ref());
            }
        }
    });
    // App lock
    {
        let st_get = st.clone();
        let st_put = st.clone();
        let w2 = win.as_weak();
        let phone2 = phone.clone();
        let phone3 = phone.clone();
        wire_lock(
            win,
            move || {
                st_get
                    .try_borrow()
                    .map(|s| {
                        if s.locking.which != 0 {
                            extras::folder_lock(&s, s.locking.which)
                        } else {
                            s.t().state.lock.clone()
                        }
                    })
                    .unwrap_or_default()
            },
            move |lock, outcome| {
                let Ok(mut s) = st_put.try_borrow_mut() else {
                    return;
                };
                let which = s.locking.which;
                if which != 0 {
                    // a folder lock: kept under its own keys, and what waited for it carries on once it opens
                    let tries_only = matches!(
                        outcome,
                        Some(
                            plenty_ui::lock::Outcome::Wrong(_) | plenty_ui::lock::Outcome::Wait(_)
                        )
                    );
                    if !tries_only {
                        extras::keep_folder_lock(&s, which, &lock);
                    }
                    if let Some(win) = w2.upgrade() {
                        match outcome {
                            Some(plenty_ui::lock::Outcome::Opened) => {
                                let then = std::mem::take(&mut s.locking).then;
                                extras::unlocked(&win, &mut s, phone3.as_ref(), &then);
                            }
                            Some(plenty_ui::lock::Outcome::On(said)) => {
                                s.locking = extras::Locking::default();
                                win.set_message(said.as_str().into());
                            }
                            Some(plenty_ui::lock::Outcome::Off) | None => {
                                s.locking = extras::Locking::default()
                            }
                            _ => {}
                        }
                        if win.get_screen() == 1 {
                            show_settings(&win, &s, phone3.as_ref());
                        }
                    }
                    return;
                }
                {
                    let mut t = s.t();
                    t.state.lock = lock;
                    let _ = t.save_state();
                }
                if let Some(win) = w2.upgrade() {
                    if let Some(plenty_ui::lock::Outcome::On(said)) = outcome {
                        win.set_message(said.as_str().into());
                    }
                    if win.get_screen() == 1 {
                        show_settings(&win, &s, phone3.as_ref());
                    }
                }
            },
            move |then| phone2.ask_fingerprint(Box::new(move |a| then(a == 1))),
        );
    }
    {
        let w2 = win.as_weak();
        let st_life = st.clone();
        let phone2 = phone.clone();
        LIFE.with(|l| {
            *l.borrow_mut() = Some(Box::new(move |back| {
                let Some(win) = w2.upgrade() else { return };
                let now = now_ms();
                let Ok(mut s) = st_life.try_borrow_mut() else {
                    return;
                };
                if back {
                    let lock = s.t().state.lock.clone();
                    if !win.get_lock_shown() && lock.locks(now) {
                        open_lock(&win, plenty_ui::lock::Purpose::Open, &lock);
                        return;
                    }
                    // back from Android's photo permission, the camera app or a video: look again
                    s.g.relist = true;
                    if win.get_dialog() == 0 && win.get_menu() == 0 {
                        refresh(&win, &mut s, phone2.as_ref());
                    }
                    screens::came_back(&win, &mut s, phone2.as_ref());
                    drop(s);
                    opened_again(&win, &st_life, &phone2);
                } else if !win.get_lock_shown() {
                    let mut t = s.t();
                    t.state.lock.left(now);
                    let _ = t.save_state();
                }
            }));
        });
    }
    on!(win, st, phone, on_check_screenshot, || {
        let Ok(s) = st.try_borrow() else { return };
        let ask = s.t().state.shared.ask_about_screenshots();
        drop(s);
        if !ask || !phone.screenshot_tried() {
            return;
        }
        if let Ok(mut s) = st.try_borrow_mut() {
            s.ss_back = win.get_screen();
        }
        win.set_screen(9);
    });
    for allow in [true, false] {
        let w2 = win.as_weak();
        let st = st.clone();
        let phone = phone.clone();
        let answer = move || {
            let Some(win) = w2.upgrade() else { return };
            let Ok(s) = st.try_borrow() else { return };
            let hide = {
                let mut t = s.t();
                t.state.shared.answer_screenshots(allow);
                let _ = t.save_state();
                t.state.shared.hide_screens
            };
            phone.secure_screen(hide);
            win.set_screen(s.ss_back);
            if s.ss_back == 1 {
                show_settings(&win, &s, phone.as_ref());
            }
        };
        if allow {
            win.on_ss_allowed(answer);
        } else {
            win.on_ss_kept_off(answer);
        }
    }
    on!(win, st, phone, on_screen_back, || {
        let mut s = take!(st);
        go_back(&win, &mut s, phone.as_ref());
    });
}

/// Used by the hooks: the thumbnails cache and pending set types.
pub(crate) type Thumbs = HashMap<String, slint::Image>;
/// Thumbnails asked for and not back yet.
pub(crate) type Pending = HashSet<String>;

// ---------------------------------------------------------------- the privacy round

/// What this app sent's list, in the app's files folder (never synced or sent).
const SENT_FILE: &str = "privacy-sent.json";
static SENT_DIR: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();
/// Share privately and plain file names, as last set (read where files are shared).
static SHARE_SWITCHES: std::sync::Mutex<(bool, bool)> = std::sync::Mutex::new((true, true));

/// Where What this app sent's list is kept: the app's files folder (from the phone, once).
pub(crate) fn sent_dir(dir: Option<std::path::PathBuf>) {
    if let Some(d) = dir {
        let _ = SENT_DIR.set(d);
    }
}

/// Offline mode and the proxy from the settings, What this app sent's recorder, and the sharing switches: at the
/// start, when they change, and before a background job. A proxy that can't be used is refused and said.
pub(crate) fn apply_outside(shared: &plenty_ui::shared::Shared) -> Option<String> {
    if let Ok(mut s) = SHARE_SWITCHES.lock() {
        *s = (shared.share_privately, shared.plain_names);
    }
    let problem = plenty_sync::outside::set(shared.offline, &shared.proxy)
        .err()
        .map(|e| e.to_string());
    plenty_sync::outside::set_recorder(SENT_DIR.get().map(|d| {
        let p = d.join(SENT_FILE);
        Box::new(move |address: &str| {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| i64::try_from(d.as_millis()).unwrap_or(0))
                .unwrap_or(0);
            let _ = plenty_privacy::sent::record_in(&p, address, now);
        }) as Box<dyn Fn(&str) + Send + Sync>
    }));
    problem
}

/// (Share privately, plain file names), as last set.
#[allow(dead_code)]
pub(crate) fn share_switches() -> (bool, bool) {
    SHARE_SWITCHES.lock().map(|s| *s).unwrap_or((true, true))
}

/// What this app sent's Clear this list.
fn clear_sent() {
    if let Some(d) = SENT_DIR.get() {
        let _ = std::fs::remove_file(d.join(SENT_FILE));
    }
}

/// The privacy round's pieces this app turns on (Plenty Core's docs/PRIVACY-ROUND.md), Is this app genuine? and
/// What this app sent: Gallery goes online for Plenty Connect and sending photos; it shares photos and videos.
fn privacy_now(genuine: Option<bool>) -> plenty_ui::privacy::Privacy {
    let sent = SENT_DIR
        .get()
        .map(|d| plenty_privacy::sent::SentLog::load(&d.join(SENT_FILE)).summary())
        .unwrap_or_default()
        .into_iter()
        .map(|x| plenty_ui::privacy::SentLine {
            host: x.host,
            times: x.times,
            last: x.last,
        })
        .collect();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_millis()).unwrap_or(0))
        .unwrap_or(0);
    let offset = jiff::Timestamp::from_millisecond(now)
        .ok()
        .and_then(|t| {
            zone_name()
                .and_then(|z| jiff::tz::TimeZone::get(&z).ok())
                .map(|tz| t.to_zoned(tz))
        })
        .map(|z| i64::from(z.offset().seconds()) * 1000)
        .unwrap_or(0);
    plenty_ui::privacy::Privacy {
        pieces: plenty_ui::privacy::Pieces {
            offline: true,
            proxy: true,
            sent: true,
            share_privately: true,
            plain_names: true,
            ..Default::default()
        },
        genuine,
        sent,
        now: (now, offset),
    }
}

#[allow(non_snake_case)]
fn zone_name() -> Option<String> {
    None
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
mod tests {
    /// Every word the app asks Plenty Core or Gallery for by name is there.
    #[test]
    fn every_word_asked_for_is_there() {
        let sources = [
            include_str!("lib.rs"),
            include_str!("screens.rs"),
            include_str!("editor.rs"),
            include_str!("extras.rs"),
            include_str!("doors.rs"),
            include_str!("othersync.rs"),
        ];
        let mut missing = Vec::new();
        for s in sources {
            for call in ["w(\"", "fill(\"", "word(\"", "count(\""] {
                for (at, _) in s.match_indices(call) {
                    let before = s.get(..at).and_then(|b| b.chars().last());
                    if before.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_') {
                        continue;
                    }
                    let part = s.get(at + call.len()..).unwrap_or("");
                    let key: String = part
                        .chars()
                        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                        .collect();
                    let known = plenty_ui::words::has(&key)
                        || gallery::words::has(&key)
                        || gallery::words::has(&format!("{key}#other"));
                    if !key.is_empty() && !known {
                        missing.push(key);
                    }
                }
            }
        }
        missing.sort();
        missing.dedup();
        assert!(missing.is_empty(), "missing words: {missing:?}");
    }

    /// Gallery's own icons are all there.
    #[test]
    fn icons() {
        for n in [
            "gn-photos-tab",
            "gn-albums-tab",
            "gn-favourites-tab",
            "gn-live",
        ] {
            assert!(super::app_icon(n).is_some(), "{n}");
        }
    }
}
