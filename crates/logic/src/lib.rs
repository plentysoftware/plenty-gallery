//! Plenty Gallery's app logic, with no screens: what the Slint app (`crates/app`) and the shell's hooks (the
//! background parcels round, the boot job) use.
//!
//! - [`phone::Phone`]: everything the logic asks of the phone (the shell on Android, `fake` in tests).
//! - [`keep`]: what's kept, in Plenty Core's store: favourites, fixed dates taken, widgets and the bin's entries (each
//!   as 0.20.4 kept them in `gallery.db`), the settings and this phone's own state beside it (`gallery-app.json`).
//! - [`takeover`]: 0.20.4's files read once and moved in (handover §9); the old files are only read.
//! - [`library`]: the photos and albums from Android's media index, with left-out, extra and hidden folders.
//! - [`act`]: the changes people make: favourites, deleting to Gallery's own bin with Undo, bringing back, rename,
//!   copy, move, hide and leave out folders.
//! - [`connect`]: sealed parcels (Shared with me, Waiting for you, sending to family).
//! - [`older`]: the older family share (0.20.4's `PhotoShares`) for people without an inbox key.
//! - [`edits`]: saving what the editors made, Turn, Resize and Print's page.
//! - [`devices`]: Other ways to sync (albums' favourites and settings with your other device, or a folder).
//! - [`data`]: Your data (the file both ways, a .zip of photos, What's stored, Reset all settings).
//! - [`pages`]: Gallery's own Settings pages and the main page's parts.

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

pub mod act;
pub mod connect;
pub mod data;
pub mod devices;
pub mod edits;
pub mod keep;
pub mod library;
pub mod older;
pub mod pages;
pub mod phone;
pub mod takeover;

#[cfg(test)]
pub mod fake;

/// The app colour (handover §3).
pub const BAR: u32 = 0x2A2F36;
/// The accent.
pub const ACCENT: u32 = 0xE0603F;
/// The app's name to Plenty Connect, its parcels and backups.
pub const APP: &str = "gallery";
/// The app's ID.
pub const APP_ID: &str = "org.plentysoftware.gallery";
/// The version.
pub const VERSION: &str = "0.21.0";
/// Where 0.20.4 sealed the inbox key's private half: (preferences file, Keystore alias, entry). The shell's `Sealed`
/// opens the same format in place, so parcels already sealed to this phone still open.
pub const INBOX_KEY: (&str, &str, &str) = (
    "plenty_gallery_parcel_keys",
    "plenty_gallery_parcel_keys",
    "secret_parcel_inbox_private",
);

/// A word: Gallery's own (the engine's words), else Plenty Core's.
pub fn w(key: &str) -> String {
    if gallery::words::has(key) {
        gallery::words::w(key)
    } else {
        plenty_ui::words::word(key).to_string()
    }
}

/// A word with its blanks filled (`%s`, `%1$s`, `%d`).
pub fn fill(key: &str, args: &[&str]) -> String {
    gallery::words::fill_text(&w(key), args)
}

/// A counted word (`key#one` or `key#other`).
pub fn count(key: &str, n: i64) -> String {
    gallery::words::count(key, n)
}
