//! On Android: the app's start, the shell's hooks (the background parcels round, the family door) and the phone's
//! side of [`gallery_logic::phone::Phone`] and [`crate::AppPhone`], all through Plenty Core's shell.

use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, OnceLock};

use gallery::media::Medium;
use gallery_logic::phone::{channels, jobs, Notice, Phone};
use plenty_shell::phone::Phone as ShellPhone;
use plenty_sync::calendar_bridge::Zone as _;
use plenty_sync::{AppInfo, Client, SystemClock};

use crate::kept;
use crate::{GalleryWindow, Picked};

/// The most read from one file picked.
const MAX_FILE: u64 = 200 * 1024 * 1024;

/// Plenty Connect's client, made once.
static CLIENT: OnceLock<Option<Arc<Client>>> = OnceLock::new();

fn now() -> i64 {
    crate::now_ms()
}

/// The client: its details in a plenty-store in the app's own folder (`connect`), signing with the Keystore key
/// 0.20.4 made, so a joined phone stays joined (Plenty Core's takeover reads 0.20.4's join details once).
fn client(p: &ShellPhone) -> Option<Arc<Client>> {
    CLIENT
        .get_or_init(|| {
            let files = p.files()?;
            let store = Arc::new(plenty_store::Store::open(&files.join("connect")).ok()?);
            if let Some(dir) = files.parent() {
                let left = plenty_store::takeover::read_left(dir, &["plenty_connect"]);
                if let Some(old) = left.prefs.get("plenty_connect") {
                    let old: std::collections::BTreeMap<String, serde_json::Value> =
                        old.iter().map(|(k, v)| (k.clone(), v.plain())).collect();
                    let n = plenty_sync::client::take_over(store.as_ref(), &old).unwrap_or(0);
                    p.log(&format!("connect: took over {n} details"));
                }
            }
            let key = plenty_shell::android::KeystoreKey::for_phone(
                p,
                &plenty_shell::key_alias(gallery_logic::APP),
            )
            .ok()?;
            let info = AppInfo {
                app: gallery_logic::APP.into(),
                version: gallery_logic::VERSION.into(),
                group: plenty_shell::phone::group(p),
                install: plenty_shell::phone::install(p),
            };
            Some(Arc::new(Client::new(
                info,
                Arc::new(plenty_sync::http::UreqHttp::new()),
                Arc::new(key),
                store,
                Arc::new(SystemClock),
            )))
        })
        .clone()
}

/// The shell's phone, as Gallery's screens and hooks ask of it.
#[derive(Clone, Copy)]
struct Android<'a>(&'a ShellPhone);

fn make_channels(p: &ShellPhone) {
    let _ = plenty_shell::notify::channel(
        p,
        channels::PARCELS,
        &gallery_logic::w("pg_parcel_channel"),
        false,
    );
    let _ = plenty_shell::notify::channel(
        p,
        channels::RECEIVED,
        &gallery_logic::w("gn_received_channel"),
        false,
    );
}

fn is_sealed_at<'a>(at: (&'a str, &'a str, &'a str)) -> plenty_shell::secret::Sealed<'a> {
    plenty_shell::secret::Sealed {
        file: at.0,
        alias: at.1,
        pref: at.2,
    }
}

impl Phone for Android<'_> {
    fn now(&self) -> i64 {
        now()
    }
    fn zone(&self) -> String {
        plenty_shell::zone::PhoneZone::new(self.0).id()
    }
    fn seed(&self) -> Vec<u8> {
        let mut b = [0u8; 16];
        let _ = getrandom_fill(&mut b);
        b.to_vec()
    }
    fn app_dir(&self) -> Option<PathBuf> {
        self.0.files().and_then(|f| f.parent().map(PathBuf::from))
    }
    fn cache_dir(&self) -> Option<PathBuf> {
        self.0.cache()
    }
    fn storage_root(&self) -> String {
        "/storage/emulated/0".into()
    }
    fn media(&self) -> Vec<Medium> {
        plenty_shell::media::list(self.0)
            .into_iter()
            .map(|i| Medium {
                id: i.id,
                name: i.name,
                modified: i.modified,
                taken: i.taken,
                size: i.size,
                video: i.video,
                duration: i.duration,
                width: i.width,
                height: i.height,
                path: i.path,
            })
            .collect()
    }
    fn media_allowed(&self) -> bool {
        let has = |p| plenty_shell::permission::has(self.0, p);
        if plenty_shell::phone::sdk(self.0) >= 33 {
            has(plenty_shell::media::READ_IMAGES) || has(plenty_shell::media::READ_PICKED)
        } else {
            has(plenty_shell::media::READ_STORAGE)
        }
    }
    fn save_media(
        &self,
        source: &Path,
        name: &str,
        folder: &str,
        video: bool,
    ) -> Result<String, String> {
        let mime = plenty_photo::kinds::mime_of(name);
        plenty_shell::media::save(self.0, &source.to_string_lossy(), name, mime, folder, video)
    }
    fn scan(&self, paths: &[String]) {
        plenty_shell::media::scan(self.0, paths);
    }
    fn free_space(&self) -> Option<u64> {
        plenty_shell::media::free_space(self.0)
    }
    fn unmetered(&self) -> bool {
        plenty_shell::media::unmetered(self.0)
    }
    fn secret(&self, at: (&str, &str, &str)) -> Option<String> {
        is_sealed_at(at).get(self.0)
    }
    fn keep_secret(&self, at: (&str, &str, &str), value: &str) -> bool {
        is_sealed_at(at).set(self.0, Some(value)).is_ok()
    }
    fn client(&self) -> Option<Arc<Client>> {
        client(self.0)
    }
    fn show(&self, n: &Notice) {
        make_channels(self.0);
        let note = plenty_shell::notify::Note {
            id: n.id,
            channel: n.channel.clone(),
            title: n.title.clone(),
            text: n.text.clone(),
            actions: Vec::new(),
        };
        let _ = plenty_shell::notify::show_at(self.0, &note, Some(&n.open), &[]);
    }
    fn hide(&self, id: i32) {
        let _ = plenty_shell::notify::cancel(self.0, id);
    }
    fn notifications_allowed(&self) -> bool {
        plenty_shell::notify::allowed(self.0)
    }
    fn run_job(&self, job: &str, network: bool) {
        let _ = plenty_shell::background::schedule(
            self.0,
            job,
            plenty_shell::background::When::Once(0),
            network,
        );
    }
    fn widgets_changed(&self) {
        let _ = plenty_shell::widget::refresh_all(self.0);
    }
    fn run_later(&self, job: &str, secs: i64) {
        let _ = plenty_shell::background::schedule(
            self.0,
            job,
            plenty_shell::background::When::Once(secs.max(0)),
            false,
        );
    }
    fn every(&self, job: &str, minutes: i64) {
        if minutes > 0 {
            let _ = plenty_shell::background::schedule(
                self.0,
                &format!("{job}_every"),
                plenty_shell::background::When::Every(minutes.max(15)),
                job == jobs::SYNC,
            );
        } else {
            let _ = plenty_shell::background::cancel(self.0, &format!("{job}_every"));
        }
    }
    fn log(&self, line: &str) {
        self.0.log(line);
    }
}

/// Random bytes from the system.
fn getrandom_fill(b: &mut [u8]) -> std::io::Result<()> {
    use std::io::Read;
    std::fs::File::open("/dev/urandom")?.read_exact(b)
}

/// A picked file, read with the limit.
fn read_picked(p: &ShellPhone, address: &str) -> Option<Picked> {
    let bytes = plenty_shell::files::read(p, address).ok()?;
    if bytes.len() as u64 > MAX_FILE {
        return None;
    }
    let name = plenty_shell::files::display_name(p, address)
        .unwrap_or_else(|| plenty_shell::inbound::name_from_address(address));
    Some(Picked {
        bytes,
        mime: String::new(),
        name,
    })
}

impl crate::AppPhone for Android<'static> {
    fn genuine(&self) -> Option<bool> {
        match plenty_privacy::genuine::verdict(&plenty_shell::signer::digests(self.0)) {
            plenty_privacy::genuine::Genuine::Yes => Some(true),
            plenty_privacy::genuine::Genuine::NotOurs => Some(false),
            plenty_privacy::genuine::Genuine::Unknown => None,
        }
    }
    fn open_link(&self, url: &str) {
        let _ = plenty_shell::files::open_link(self.0, url);
    }
    fn open_system(&self, page: &str) {
        let _ = plenty_shell::files::open_system(self.0, page);
    }
    fn secure_screen(&self, on: bool) {
        let _ = plenty_shell::files::secure_screen(self.0, on);
    }
    fn watch_screenshots(&self) {
        let _ = plenty_shell::files::watch_screenshots(self.0);
    }
    fn screenshot_tried(&self) -> bool {
        plenty_shell::files::screenshot_tried(self.0)
    }
    fn can_notice_screenshots(&self) -> bool {
        plenty_shell::files::can_notice_screenshots(self.0)
    }
    fn first_day(&self, country: Option<&str>) -> Option<i32> {
        plenty_shell::phone::first_day(self.0, country)
    }
    fn phone_24(&self) -> Option<bool> {
        Some(plenty_shell::phone::uses_24_hour(self.0))
    }
    fn country(&self) -> String {
        plenty_shell::phone::country(self.0).unwrap_or_else(|| "AU".into())
    }
    fn android(&self) -> String {
        format!("API {}", plenty_shell::phone::sdk(self.0))
    }
    fn copy(&self, text: &str) {
        let _ = plenty_shell::files::copy_text(self.0, "Plenty Gallery", text);
    }
    fn share_bytes(&self, name: &str, mime: &str, bytes: &[u8]) -> Result<(), String> {
        let path = plenty_shell::files::shared_file(self.0, name)
            .ok_or_else(|| gallery_logic::w("plenty_move_failed"))?;
        std::fs::write(&path, bytes).map_err(|_| gallery_logic::w("plenty_move_failed"))?;
        plenty_shell::files::share_files(self.0, &[(path, mime.to_string())], "Plenty Gallery")
    }
    fn share_paths(&self, paths: &[String]) -> Result<(), String> {
        let files: Vec<(PathBuf, String)> = paths
            .iter()
            .map(|p| {
                (
                    PathBuf::from(p),
                    plenty_photo::kinds::mime_of(p).to_string(),
                )
            })
            .collect();
        plenty_shell::files::share_files(self.0, &private_copies(self.0, files), "Plenty Gallery")
    }
    fn save_file(
        &self,
        name: &str,
        mime: &str,
        bytes: Vec<u8>,
        then: Box<dyn FnOnce(bool) + Send>,
    ) {
        let p = self.0;
        let pick = plenty_shell::files::Pick::Create(mime.into(), name.into());
        let _ = plenty_shell::files::pick(p, &pick, move |got| {
            then(
                got.is_some_and(|address| plenty_shell::files::write(p, &address, &bytes).is_ok()),
            );
        });
    }
    fn pick_file(&self, mime: &str, then: Box<dyn FnOnce(Option<Picked>) + Send>) {
        let p = self.0;
        let _ = plenty_shell::files::pick(
            p,
            &plenty_shell::files::Pick::Open(mime.into()),
            move |got| {
                then(got.and_then(|address| read_picked(p, &address)));
            },
        );
    }
    fn scan_code(&self, prompt: &str, then: crate::GotText) {
        let _ = plenty_shell::files::pick(
            self.0,
            &plenty_shell::files::Pick::Code(prompt.into()),
            then,
        );
    }
    fn ask_fingerprint(&self, then: Box<dyn FnOnce(i32) + Send>) {
        let title = plenty_ui::words::word("plenty_core_lock_fingerprint").to_string();
        let cancel = plenty_ui::words::word("cancel").to_string();
        let _ = plenty_shell::biometric::ask(self.0, &title, &cancel, move |a| {
            then(match a {
                plenty_shell::biometric::Answer::Yes => 1,
                plenty_shell::biometric::Answer::No => 0,
                plenty_shell::biometric::Answer::NotHere => -1,
            });
        });
    }
    fn ask(&self, permission: &str) {
        let new = plenty_shell::phone::sdk(self.0) >= 33;
        let list: Vec<&str> = match permission {
            // Android 14 and newer: asking again with the chosen-photos permission too brings back its choice
            // (choose more photos, or allow all), so limited access can be changed from Permissions
            "media" if plenty_shell::phone::sdk(self.0) >= 34 => vec![
                plenty_shell::media::READ_IMAGES,
                plenty_shell::media::READ_VIDEO,
                plenty_shell::media::READ_PICKED,
            ],
            "media" if new => vec![
                plenty_shell::media::READ_IMAGES,
                plenty_shell::media::READ_VIDEO,
            ],
            "media" => vec![plenty_shell::media::READ_STORAGE],
            "location" => vec![plenty_shell::media::MEDIA_LOCATION],
            "notifications" => vec![plenty_shell::permission::NOTIFICATIONS],
            "camera" => vec![plenty_shell::permission::CAMERA],
            _ => return,
        };
        let _ = plenty_shell::permission::ask(self.0, &list);
    }
    fn allowed(&self) -> gallery_logic::pages::Allowed {
        let has = |p| plenty_shell::permission::has(self.0, p);
        gallery_logic::pages::Allowed {
            media: self.media_allowed(),
            media_some: plenty_shell::phone::sdk(self.0) >= 34
                && !has(plenty_shell::media::READ_IMAGES)
                && has(plenty_shell::media::READ_PICKED),
            all_files: false,
            notifications: plenty_shell::notify::allowed(self.0),
            location: has(plenty_shell::media::MEDIA_LOCATION),
            manage_media: false,
            camera: has(plenty_shell::permission::CAMERA),
        }
    }
    fn new_opening(&self) -> Option<Option<String>> {
        plenty_shell::widget::took_new_intent(self.0).then(|| opened_place(self.0))
    }
    fn nearby(&self) -> Option<(String, String)> {
        let host = plenty_shell::net::local_address(self.0)?.to_string();
        Some((host, plenty_shell::phone::package(self.0)?))
    }
    fn device_name(&self) -> String {
        plenty_shell::phone::device_name(self.0)
    }
    fn joined_here(&self) -> Option<(String, plenty_sync::family::Status)> {
        plenty_shell::family::joined_here(self.0)
    }
    fn code_from(&self, package: &str) -> Result<plenty_sync::link::JoinLink, String> {
        let answer = plenty_shell::family::ask(self.0, package, "code", None, None);
        plenty_sync::family::code_from(answer.as_ref())
    }
    fn app_label(&self, package: &str) -> Option<String> {
        plenty_shell::family::app_label(self.0, package)
    }
    fn thumbs(&self, wanted: Vec<(String, i64, bool)>, size: u32, then: crate::GotThumb) {
        let p = self.0;
        std::thread::spawn(move || {
            for (path, id, video) in wanted {
                let got = if id > 0 {
                    plenty_shell::media::thumbnail(p, id, video, size)
                } else {
                    None
                };
                then(path, got);
            }
        });
    }
    fn picture(
        &self,
        path: &str,
        max_side: u32,
        then: Box<dyn FnOnce(Option<crate::Decoded>) + Send>,
    ) {
        let p = self.0;
        let path = path.to_string();
        std::thread::spawn(move || {
            let got = plenty_shell::media::picture(p, &path, max_side)
                .map(|pic| (pic.width, pic.height, pic.rgba))
                .or_else(|| crate::decode_file(&path, max_side));
            then(got);
        });
    }
    fn play(&self, path: &str, how: &plenty_shell::media::Play) -> bool {
        plenty_shell::media::play(self.0, path, how)
    }
    fn last_position(&self) -> i64 {
        plenty_shell::media::last_position(self.0)
    }
    fn video_info(&self, path: &str) -> Option<plenty_shell::media::VideoInfo> {
        plenty_shell::media::video_info(self.0, path)
    }
    fn frame(
        &self,
        path: &str,
        ms: i64,
        max_side: u32,
        then: Box<dyn FnOnce(Option<crate::Decoded>) + Send>,
    ) {
        let p = self.0;
        let path = path.to_string();
        std::thread::spawn(move || {
            let got = plenty_shell::media::frame(p, &path, ms, max_side)
                .map(|pic| (pic.width, pic.height, pic.rgba));
            then(got);
        });
    }
    fn trim(
        &self,
        source: &str,
        out: &str,
        how: plenty_shell::media::Trim,
        then: Box<dyn FnOnce(Result<(), String>) + Send>,
    ) {
        let p = self.0;
        let (source, out) = (source.to_string(), out.to_string());
        std::thread::spawn(move || then(plenty_shell::media::trim(p, &source, &out, &how)));
    }
    fn print_pdf(&self, pdf: &Path, title: &str) -> Result<(), String> {
        if !plenty_shell::print::available(self.0) {
            return Err(plenty_shell::print::NONE_HERE.into());
        }
        plenty_shell::print::print(self.0, pdf, title)
    }
    fn pin_shortcut(&self, id: &str, label: &str, place: &str) -> bool {
        let s = plenty_shell::shortcut::Shortcut::new(id, label, place);
        plenty_shell::shortcut::can_pin(self.0) && plenty_shell::shortcut::pin(self.0, &s)
    }
    fn widget_setup_done(&self) {
        plenty_shell::widget::done_setting_up(self.0);
    }
    fn keep_screen_on(&self, on: bool) {
        let _ = plenty_shell::screen::keep_on(self.0, on);
    }
    fn sync_keep(&self) -> Option<Arc<plenty_sync::phone::keep::Keep>> {
        sync_keep(self.0)
    }
    fn other_sync(
        &self,
        listen_ms: i64,
        manual: bool,
        then: Box<dyn FnOnce(plenty_sync::phone::runner::Ran) + Send>,
    ) {
        let p = self.0;
        std::thread::spawn(move || then(other_sync_here(p, listen_ms, manual)));
    }
    fn pair(
        &self,
        scanned: Option<String>,
        show: Box<dyn Fn(String) + Send + Sync>,
        check: Box<dyn Fn(String, String) -> bool + Send + Sync>,
        stop: Arc<std::sync::atomic::AtomicBool>,
        then: Box<dyn FnOnce(Result<String, plenty_sync::phone::runner::PairProblem>) + Send>,
    ) {
        use plenty_sync::phone::runner::{pair_scan, pair_show, PairProblem};
        let p = self.0;
        std::thread::spawn(move || {
            let (Some(keep), Ok(wifi)) = (sync_keep(p), plenty_shell::nearby::Wifi::new(p)) else {
                then(Err(PairProblem::NoWifi));
                return;
            };
            let name = plenty_shell::phone::device_name(p);
            let ask = |n: &str, c: &str| check(n.to_string(), c.to_string());
            let r = match scanned {
                Some(text) => pair_scan(&keep, gallery_logic::APP, &name, &wifi, &text, &ask, &now),
                None => pair_show(
                    &keep,
                    gallery_logic::APP,
                    &name,
                    &wifi,
                    &|l| show(l.to_string()),
                    &ask,
                    &stop,
                    &now,
                ),
            };
            then(r);
        });
    }
    fn pair_offers(
        &self,
        mine: Vec<String>,
        then: Box<dyn FnOnce(Vec<plenty_sync::family::PairOffer>) + Send>,
    ) {
        let p = self.0;
        std::thread::spawn(move || then(plenty_shell::family::pair_offers(p, &mine)));
    }
    fn pair_used_by(&self, id: String, then: Box<dyn FnOnce(Vec<String>) + Send>) {
        let p = self.0;
        std::thread::spawn(move || then(plenty_shell::family::pair_used_by(p, &id)));
    }
    fn unpair_everywhere(&self, id: String) {
        let p = self.0;
        std::thread::spawn(move || plenty_shell::family::unpair_everywhere(p, &id));
    }
    fn stop_folder(&self) {
        if let Some(keep) = sync_keep(self.0) {
            let tree = keep.status().folder;
            let folder = tree
                .as_deref()
                .map(|t| plenty_shell::files::TreeFolder::new(self.0, t));
            plenty_sync::phone::runner::stop_folder(
                &keep,
                gallery_logic::APP,
                folder
                    .as_ref()
                    .map(|f| f as &dyn plenty_sync::phone::folder::Folder),
            );
        }
    }
    fn has_backup_password(&self) -> bool {
        plenty_shell::secret::has_backup_password(self.0)
    }
    fn pick_folder(&self, then: crate::GotText) {
        let _ = plenty_shell::files::pick(self.0, &plenty_shell::files::Pick::Folder, then);
    }
    fn reply(&self, paths: &[String]) -> Result<(), String> {
        if paths.is_empty() {
            plenty_shell::reply::cancel(self.0);
            return Ok(());
        }
        // only what the asking app takes, and one unless it takes several
        let asked = plenty_shell::reply::asked(self.0);
        let mut list: Vec<String> = paths
            .iter()
            .filter(|p| {
                asked
                    .as_ref()
                    .is_none_or(|a| a.takes(plenty_photo::kinds::mime_of(p)))
            })
            .cloned()
            .collect();
        if asked.as_ref().is_some_and(|a| !a.multiple) {
            list.truncate(1);
        }
        if list.is_empty() {
            return Err(gallery_logic::w("pg_share_failed"));
        }
        let kinds: std::collections::BTreeSet<&str> = list
            .iter()
            .map(|p| plenty_photo::kinds::mime_of(p))
            .collect();
        let mime = match kinds.iter().next() {
            Some(m) if kinds.len() == 1 => (*m).to_string(),
            _ => "*/*".to_string(),
        };
        if plenty_shell::reply::give(self.0, &list, &mime, false) {
            Ok(())
        } else {
            Err(gallery_logic::w("pg_share_failed"))
        }
    }
    fn wallpaper(&self, path: &str, which: i32) -> bool {
        let on = match which {
            1 => plenty_shell::media::Wallpaper::Home,
            2 => plenty_shell::media::Wallpaper::Lock,
            _ => plenty_shell::media::Wallpaper::Both,
        };
        plenty_shell::media::wallpaper(self.0, path, on)
    }
    fn worker(&self) -> Box<dyn Phone + Send> {
        Box::new(*self)
    }
}

/// Gallery's background jobs: the parcels round (Shared with me), and looking again for new photos.
fn background_hook(job: &str, p: &ShellPhone) -> bool {
    // offline mode, the proxy and What this app sent hold for a job run without the app open too
    crate::sent_dir(p.files());
    let _ = crate::apply_outside(&kept::lock(&kept::kept(&Android(p))).state.shared);
    let phone = Android(p);
    if job.starts_with(jobs::SYNC) {
        kept::round(&phone);
    } else if job == jobs::OTHER {
        other_sync_here(p, plenty_sync::phone::runner::BACKGROUND_MS, false);
        if let Some(keep) = sync_keep(p) {
            let k = kept::kept(&phone);
            let minutes = kept::lock(&k).state.own.every();
            gallery_logic::devices::schedule(&phone, &keep, minutes);
        }
        kept::refresh_ui();
    } else if job == jobs::WIDGETS {
        let _ = plenty_shell::widget::refresh_all(p);
    } else if job.starts_with(jobs::NEW_PHOTOS) {
        let k = kept::kept(&phone);
        let mut t = kept::lock(&k);
        gallery_logic::library::refresh(&mut t, &phone);
        let _ = gallery_logic::act::tidy_bin(&mut t, &phone);
        drop(t);
        let _ = plenty_shell::widget::refresh_all(p);
        kept::refresh_ui();
    }
    true
}

/// Other ways to sync's place (0.20.4's `<no-backup>/plenty_sync`), made once, 0.20.4's status taken over.
fn sync_keep(p: &ShellPhone) -> Option<Arc<plenty_sync::phone::keep::Keep>> {
    static KEEP: OnceLock<Arc<plenty_sync::phone::keep::Keep>> = OnceLock::new();
    if let Some(k) = KEEP.get() {
        return Some(k.clone());
    }
    let dir = p.no_backup()?.join("plenty_sync");
    let sealer = plenty_shell::secret::KeystoreSealer::sync(p).ok()?;
    let keep = plenty_sync::phone::keep::Keep::new(dir, Box::new(sealer));
    if !keep.has_status() {
        let xml = p
            .files()
            .and_then(|f| {
                f.parent()
                    .map(|d| d.join("shared_prefs/plenty_connect_othersync.xml"))
            })
            .and_then(|f| std::fs::read_to_string(f).ok());
        let prefs: serde_json::Map<String, serde_json::Value> = xml
            .and_then(|x| plenty_store::takeover::read_prefs(&x).ok())
            .map(|m| m.iter().map(|(k, v)| (k.clone(), v.plain())).collect())
            .unwrap_or_default();
        keep.take_over(&prefs);
    }
    Some(KEEP.get_or_init(|| Arc::new(keep)).clone())
}

/// One sync with your other devices and the folder, here and now.
fn other_sync_here(
    p: &ShellPhone,
    listen_ms: i64,
    manual: bool,
) -> plenty_sync::phone::runner::Ran {
    let (Some(keep), Ok(wifi)) = (sync_keep(p), plenty_shell::nearby::Wifi::new(p)) else {
        return plenty_sync::phone::runner::Ran::default();
    };
    let phone = Android(p);
    let k = kept::kept(&phone);
    let open = |tree: &str| -> Option<Box<dyn plenty_sync::phone::folder::Folder + '_>> {
        Some(Box::new(plenty_shell::files::TreeFolder::new(p, tree)))
    };
    let password = || plenty_shell::secret::backup_password(p);
    let name = plenty_shell::phone::device_name(p);
    let ran = gallery_logic::devices::run(
        &phone, &k, &keep, &wifi, &open, &password, &name, listen_ms, manual,
    );
    if ran.changed > 0 {
        kept::refresh_ui();
    }
    ran
}

/// The folder widget (0.20.4's `MyWidgetProvider`, its rows in `gallery.db` taken over): the folder's newest photo,
/// its name (Show the folder's name), in Widget style; a tap opens the album. Not set up yet: a tap picks the folder.
fn widget_hook(
    widget: i32,
    _tap: Option<&str>,
    p: &ShellPhone,
) -> Option<plenty_shell::widget::WidgetView> {
    use plenty_shell::widget::{Backdrop, WidgetView};
    let phone = Android(p);
    let k = kept::kept(&phone);
    let (folder, show_name, style) = {
        let t = kept::lock(&k);
        (
            t.widgets.get(&i64::from(widget)).cloned(),
            t.flag(gallery::settings::SHOW_WIDGET_FOLDER_NAME),
            t.state.shared.choices.widget_style,
        )
    };
    let back = match style {
        1 => Backdrop::Light,
        2 => Backdrop::Dark,
        _ => Backdrop::App(gallery_logic::BAR),
    };
    let v = WidgetView::new("widget").backdrop("widget_background", back);
    let Some(folder) = folder else {
        return Some(
            v.text("widget_folder_name", &gallery_logic::w("folder_on_widget"))
                .text_colour("widget_folder_name", back.text())
                .open("widget_holder", &format!("widget_setup:{widget}")),
        );
    };
    let name = folder.rsplit('/').next().unwrap_or(&folder).to_string();
    let newest = phone
        .media()
        .into_iter()
        .filter(|m| !m.video && m.folder() == folder)
        .max_by_key(|m| if m.taken > 0 { m.taken } else { m.modified });
    let mut v = v
        .text("widget_folder_name", &name)
        .text_colour("widget_folder_name", back.text())
        .shown("widget_folder_name", show_name)
        .spoken("widget_holder", &name)
        .open(
            "widget_holder",
            &format!("{}{folder}", crate::extras::ALBUM_PLACE),
        );
    if let Some(m) = newest {
        v = v.photo("widget_imageview", &m.path);
    }
    Some(v)
}

/// After a restart (0.20.4's `BootCompletedReceiver`, kept by name): look again for new photos, empty the bin of
/// what's over 30 days, draw the widgets, and plan the next sync with your other devices.
fn alarm_hook(event: &plenty_shell::alarm::Event, p: &ShellPhone) {
    use plenty_shell::alarm::{Event, Reset};
    if let Event::Reset {
        why: Reset::Boot | Reset::Updated,
    } = event
    {
        let phone = Android(p);
        phone.run_job(jobs::NEW_PHOTOS, false);
        if let Some(keep) = sync_keep(p) {
            let k = kept::kept(&phone);
            let minutes = kept::lock(&k).state.own.every();
            gallery_logic::devices::schedule(&phone, &keep, minutes);
        }
    }
}

/// Gallery's family door: other Plenty apps here ask whether it's joined, ask it to sync, for a join code, to join
/// or leave.
struct GalleryDoor<'a>(&'a ShellPhone);

impl plenty_sync::family::Door for GalleryDoor<'_> {
    fn status(&self) -> plenty_sync::family::Status {
        let c = client(self.0);
        plenty_sync::family::Status {
            joined: c.as_ref().is_some_and(|c| c.is_joined()),
            server: c.as_ref().and_then(|c| c.server_id()),
            house: c.as_ref().and_then(|c| c.server_name()),
            person: c.as_ref().and_then(|c| c.person_name()),
            device: c.as_ref().and_then(|c| c.device_name()),
            last_sync: 0,
            problem: None,
            can: Vec::new(),
            group: plenty_shell::phone::group(self.0),
        }
    }
    fn can_sync_now(&self) -> bool {
        true
    }
    fn sync(&self, _resync: bool) {
        let _ = plenty_shell::background::schedule(
            self.0,
            jobs::SYNC,
            plenty_shell::background::When::Once(0),
            true,
        );
    }
    fn code(&self, app: &str) -> Result<Option<String>, String> {
        let c = client(self.0).ok_or_else(|| "not joined".to_string())?;
        let codes = c.join_codes(&[app]).map_err(|e| e.message)?;
        Ok(codes.into_iter().find(|(a, _)| a == app).map(|(_, l)| l))
    }
    fn join(
        &self,
        link: &plenty_sync::link::JoinLink,
        device: &str,
        _interval: Option<i32>,
    ) -> Result<(), String> {
        let c = client(self.0).ok_or_else(|| "no client".to_string())?;
        let name = if device.is_empty() {
            plenty_shell::phone::device_name(self.0)
        } else {
            device.to_string()
        };
        c.join(link, &name, None).map_err(|e| e.message)?;
        let _ = plenty_shell::background::schedule(
            self.0,
            jobs::SYNC,
            plenty_shell::background::When::Once(0),
            true,
        );
        Ok(())
    }
    fn leave(&self) {
        if let Some(c) = client(self.0) {
            let _ = c.leave(false);
        }
        kept::refresh_ui();
    }
    fn pairings(&self) -> Vec<plenty_sync::family::Pairing> {
        Vec::new()
    }
    fn unpair(&self, _id: &str) -> bool {
        false
    }
    fn interval(&self, _minutes: i32) {}
}

/// Where the screen's intent asks the app to open: a notice's place, a join link, Settings, a photo to view.
fn opened_place(phone: &ShellPhone) -> Option<String> {
    let action = plenty_shell::widget::opened_action(phone).unwrap_or_default();
    match action.as_str() {
        "android.intent.action.PICK" | "android.intent.action.GET_CONTENT" => {
            return Some(crate::PICK_PLACE.to_string())
        }
        "android.intent.action.EDIT" => {
            return viewed(phone).map(|p| format!("{}{p}", crate::doors::EDIT_PLACE))
        }
        "com.android.camera.action.CROP" => {
            return viewed(phone).map(|p| format!("{}{p}", crate::doors::CROP_PLACE))
        }
        "android.intent.action.ATTACH_DATA" => {
            return viewed(phone).map(|p| format!("{}{p}", crate::doors::WALLPAPER_PLACE))
        }
        // the home screen's Wallpapers: Photos, where Set as puts one on
        "android.intent.action.SET_WALLPAPER" => return None,
        _ => {}
    }
    // 0.20.4's pinned shortcuts and widgets carry "directory" (a folder) or "path" (a photo)
    plenty_shell::widget::opened_at(phone, &["directory", "path"])
        .or_else(|| {
            plenty_shell::widget::opened_link(phone, "plentyconnect")
                .map(|l| format!("{}{l}", crate::JOIN_PLACE))
        })
        .or_else(|| {
            (plenty_shell::widget::opened_action(phone).as_deref()
                == Some(plenty_shell::widget::SETTINGS_ACTION))
            .then(|| crate::SETTINGS_PLACE.to_string())
        })
        .or_else(|| viewed(phone).map(|p| format!("{}{p}", crate::VIEW_PLACE)))
}

/// A photo or video another app asked Gallery to show (View): a file path, or a copy in the cache of what a
/// `content://` address holds (never one of Gallery's own files: the shell's `inbound::allowed` rule).
fn viewed(phone: &ShellPhone) -> Option<String> {
    let link = plenty_shell::widget::opened_link(phone, "content")
        .or_else(|| plenty_shell::widget::opened_link(phone, "file"))?;
    if !plenty_shell::inbound::allowed(phone, Some(&link)) {
        return None;
    }
    if let Some(path) = link.strip_prefix("file://") {
        return Some(path.to_string());
    }
    let name =
        plenty_shell::files::display_name(phone, &link).unwrap_or_else(|| "photo.jpg".into());
    let dir = phone.cache()?.join("viewed");
    let _ = std::fs::create_dir_all(&dir);
    let out = dir.join(gallery::pack::safe(&name, "photo.jpg"));
    let mut f = plenty_shell::files::open_read(phone, &link).ok()?;
    let mut o = std::fs::File::create(&out).ok()?;
    std::io::copy(&mut std::io::Read::take(&mut f, MAX_FILE), &mut o).ok()?;
    Some(out.to_string_lossy().to_string())
}

fn door_hook(p: &ShellPhone) -> Option<Box<dyn plenty_sync::family::Door + '_>> {
    Some(Box::new(GalleryDoor(p)))
}

// The name android-activity's NativeActivity looks for (reviewed: it only starts the app).
#[allow(unsafe_code)]
#[no_mangle]
fn android_main(app: slint::android::AndroidApp) {
    let app2 = app.clone();
    let listened = slint::android::init_with_event_listener(app, |e| {
        use slint::android::android_activity::{MainEvent, PollEvent};
        match e {
            PollEvent::Main(MainEvent::Stop) => crate::lifecycle(false),
            PollEvent::Main(MainEvent::Start) | PollEvent::Main(MainEvent::Resume { .. }) => {
                crate::lifecycle(true)
            }
            _ => {}
        }
    });
    if listened.is_err() {
        return;
    }
    let Ok(phone) = ShellPhone::kept(&app2) else {
        return;
    };
    crate::sent_dir(phone.files());
    make_channels(phone);
    let opened = opened_place(phone);
    if let Ok(w) = GalleryWindow::new() {
        crate::run(&w, Rc::new(Android(phone)), opened);
        let _ = slint::ComponentHandle::run(&w);
    }
}

/// No buttons on Gallery's notices: a tap opens the app at its place.
fn notification_hook(_action: &str, _note: i32, _p: &ShellPhone) {}

plenty_shell::app_hooks! {
    background: background_hook,
    door: door_hook,
    notification: notification_hook,
    widget: widget_hook,
    alarm: alarm_hook,
}

/// Share privately and plain file names (Privacy and security, both on to start): each file goes out as a copy with
/// the location and hidden details taken out, named plainly ("photo-1.jpg"). A file that can't be cleaned goes as it
/// is. With both off, the files go as they are.
fn private_copies(
    p: &ShellPhone,
    files: Vec<(std::path::PathBuf, String)>,
) -> Vec<(std::path::PathBuf, String)> {
    let (strip, plain) = crate::share_switches();
    if !strip && !plain {
        return files;
    }
    files
        .into_iter()
        .enumerate()
        .map(|(i, (path, mime))| {
            let original = path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            let n = u32::try_from(i + 1).unwrap_or(1);
            let name = plenty_privacy::names::shared_name(plain, &original, n);
            let Some(to) = plenty_shell::files::shared_file(p, &name) else {
                return (path, mime);
            };
            let done = if to == path {
                // already the shared copy: cleaned where it is
                !strip
                    || std::fs::read(&path)
                        .ok()
                        .and_then(|b| plenty_privacy::strip::strip_bytes(&b, &original).ok())
                        .is_some_and(|(clean, _)| std::fs::write(&path, clean).is_ok())
            } else if strip {
                plenty_privacy::strip::strip_file(&path, &to, &original).is_ok()
            } else {
                std::fs::copy(&path, &to).is_ok()
            };
            if done {
                (to, mime)
            } else {
                (path, mime)
            }
        })
        .collect()
}
