//! What Gallery's logic asks of the phone. On Android the app's `android.rs` answers through Plenty Core's shell; in
//! tests, `fake` answers and remembers what was asked. Everything has a harmless default.

use std::path::PathBuf;

use gallery::media::Medium;

/// The phone, as Gallery's logic sees it.
pub trait Phone {
    /// Now, in ms since 1970.
    fn now(&self) -> i64;
    /// The phone's time zone (an IANA name, "Australia/Brisbane").
    fn zone(&self) -> String;
    /// Random bytes (the shell's random source; tests give fixed ones).
    fn seed(&self) -> Vec<u8>;
    /// The app's own folder (holding 0.20.4's `files/`, `databases/` and `shared_prefs/`), or None on a computer.
    fn app_dir(&self) -> Option<PathBuf>;
    /// Where the Rust app keeps its store (`files/rust` in the app's folder on the phone).
    fn data_dir(&self) -> Option<PathBuf> {
        self.app_dir().map(|d| d.join("files").join("rust"))
    }
    /// The app's files folder (0.20.4's bin copies live in it).
    fn files_dir(&self) -> Option<PathBuf> {
        self.app_dir().map(|d| d.join("files"))
    }
    /// The app's cache folder.
    fn cache_dir(&self) -> Option<PathBuf> {
        self.app_dir().map(|d| d.join("cache"))
    }
    /// The phone's storage ("/storage/emulated/0").
    fn storage_root(&self) -> String {
        "/storage/emulated/0".into()
    }
    /// Every photo and video in Android's media index.
    fn media(&self) -> Vec<Medium> {
        Vec::new()
    }
    /// Whether Gallery may see the photos.
    fn media_allowed(&self) -> bool {
        true
    }
    /// Saves a copy of `source` into `folder` under the storage ("Pictures/Shared with me"); where it went.
    fn save_media(
        &self,
        _source: &std::path::Path,
        _name: &str,
        _folder: &str,
        _video: bool,
    ) -> Result<String, String> {
        Err(crate::w("plenty_move_failed"))
    }
    /// Tells Android's media index these files changed, came or went.
    fn scan(&self, _paths: &[String]) {}
    /// Free room on the phone (bytes), or None when it isn't known.
    fn free_space(&self) -> Option<u64> {
        None
    }
    /// On Wi-Fi or another connection that isn't metered.
    fn unmetered(&self) -> bool {
        true
    }
    /// A secret kept sealed by the Keystore (the inbox key's private half): (file, alias, entry).
    fn secret(&self, _at: (&str, &str, &str)) -> Option<String> {
        None
    }
    /// Keeps a secret sealed by the Keystore.
    fn keep_secret(&self, _at: (&str, &str, &str), _value: &str) -> bool {
        false
    }
    /// Plenty Connect's client (None on a computer).
    fn client(&self) -> Option<std::sync::Arc<plenty_sync::Client>> {
        None
    }
    /// Shows a notification.
    fn show(&self, _notice: &Notice) {}
    /// Takes a notification away.
    fn hide(&self, _id: i32) {}
    /// Whether Gallery may show notifications at all.
    fn notifications_allowed(&self) -> bool {
        true
    }
    /// Runs a background job soon, on a network when `network`.
    fn run_job(&self, _job: &str, _network: bool) {}
    /// Runs a background job once, after `secs` seconds.
    fn run_later(&self, _job: &str, _secs: i64) {}
    /// Runs a background job every `minutes` (0: stops it).
    fn every(&self, _job: &str, _minutes: i64) {}
    /// The folder widgets changed: draw them again.
    fn widgets_changed(&self) {}
    /// A line in the phone's log: ids and counts only, never a photo's name.
    fn log(&self, _line: &str) {}
}

/// The phone's time zone, as jiff knows it (UTC when the name isn't known).
pub fn tz(phone: &dyn Phone) -> jiff::tz::TimeZone {
    jiff::tz::TimeZone::get(&phone.zone()).unwrap_or(jiff::tz::TimeZone::UTC)
}

/// Today, on the phone.
pub fn today(phone: &dyn Phone) -> jiff::civil::Date {
    gallery::days::day_of(phone.now(), &tz(phone))
}

/// A notification.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Notice {
    /// The app's own number for it: showing the same number again replaces it.
    pub id: i32,
    /// Its channel (0.20.4's ids: `gallery_parcels`, `gallery_received`).
    pub channel: String,
    /// Its title.
    pub title: String,
    /// Its words.
    pub text: String,
    /// The place a tap opens.
    pub open: String,
    /// Progress (done, of) for a running pick-up.
    pub progress: Option<(u32, u32)>,
}

/// The notification channels, as 0.20.4 named them (so the phone's own settings for them stay).
pub mod channels {
    /// Photos waiting for you.
    pub const PARCELS: &str = "gallery_parcels";
    /// Photos from your family (saved, and the older share).
    pub const RECEIVED: &str = "gallery_received";
}

/// The background jobs.
pub mod jobs {
    /// The parcels round (every 15 minutes, and every 5 while the app is open).
    pub const SYNC: &str = "sync";
    /// Looking again for new photos (after a restart, as 0.20.4's `NewPhotoFetcher`).
    pub const NEW_PHOTOS: &str = "new_photos";
    /// Sync with your other devices and through a folder (Other ways to sync).
    pub const OTHER: &str = "other_sync";
    /// Drawing the folder widgets again.
    pub const WIDGETS: &str = "widgets";
}
