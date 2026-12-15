//! What's kept, once for the whole process: the screens, the background parcels round and the widget all share one
//! copy behind a lock, so a change in one is never lost to another. A hook that changes something asks the open
//! screen (if any) to show it again.

use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

use gallery_logic::keep::Kept;
use gallery_logic::phone::Phone;

static KEPT: OnceLock<Arc<Mutex<Kept>>> = OnceLock::new();

/// What's kept, opened (and 0.20.4's files taken over) the first time.
pub fn kept(phone: &dyn Phone) -> Arc<Mutex<Kept>> {
    KEPT.get_or_init(|| {
        let dir = phone.data_dir().unwrap_or_else(|| {
            std::env::temp_dir()
                .join("plenty-gallery-computer")
                .join("files")
                .join("rust")
        });
        let mut k = match Kept::open_in(&dir) {
            Ok(k) => k,
            Err(_) => match Kept::open_in(&dir.with_extension("spare")) {
                Ok(k) => k,
                Err(_) => {
                    phone.log("kept: nothing could be opened");
                    std::process::abort();
                }
            },
        };
        if let Some(app) = phone.app_dir() {
            match gallery_logic::takeover::run(&mut k, &app, phone.now()) {
                Ok(Some(m)) => phone.log(&format!(
                    "takeover: {} settings, {} favourites, {} dates, {} widgets, {} in the bin",
                    m.settings, m.favourites, m.dates, m.widgets, m.binned
                )),
                Ok(None) => {}
                Err(p) => phone.log(&format!("takeover: stopped ({} words)", p.0.len())),
            }
        }
        Arc::new(Mutex::new(k))
    })
    .clone()
}

/// The lock (a poisoned one is taken anyway: what's kept is written whole each time).
pub fn lock(k: &Mutex<Kept>) -> MutexGuard<'_, Kept> {
    k.lock().unwrap_or_else(|e| e.into_inner())
}

thread_local! {
    static HOOKED: RefCell<Option<Box<dyn Fn()>>> = const { RefCell::new(None) };
}

/// What the open screen does when a hook changed something.
pub fn on_hooked(f: Box<dyn Fn()>) {
    HOOKED.with(|h| *h.borrow_mut() = Some(f));
}

/// Asks the open screen to show what's kept again.
pub fn refresh_ui() {
    let _ = slint::invoke_from_event_loop(|| {
        HOOKED.with(|h| {
            if let Ok(h) = h.try_borrow() {
                if let Some(f) = h.as_ref() {
                    f();
                }
            }
        });
    });
}

/// A phone for work away from the screen on a computer: the time and zone only.
pub struct Quiet {
    /// The zone.
    pub zone: String,
    /// Now.
    pub now: i64,
}

impl Phone for Quiet {
    fn now(&self) -> i64 {
        self.now
    }
    fn zone(&self) -> String {
        self.zone.clone()
    }
    fn seed(&self) -> Vec<u8> {
        self.now.to_le_bytes().to_vec()
    }
    fn app_dir(&self) -> Option<PathBuf> {
        None
    }
}

/// The background parcels round (Shared with me), then the screen is told.
pub fn round(phone: &dyn Phone) {
    let k = kept(phone);
    let r = {
        let mut t = lock(&k);
        gallery_logic::connect::round(&mut t, phone)
    };
    let mut saved = r.saved;
    // the older family share, for photos sent from a Gallery without an inbox key
    if let Some(c) = phone.client().filter(|c| c.is_joined()) {
        let notify = lock(&k).flag(gallery::settings::NOTIFY_PARCELS);
        if let Ok(n) = gallery_logic::older::round(phone, &c, notify) {
            saved += n;
        }
    }
    if saved > 0 {
        let mut t = lock(&k);
        gallery_logic::library::refresh(&mut t, phone);
    }
    refresh_ui();
}
