//! Plenty Gallery's engine: the facts and rules with no phone (design handover 1.1.0, today's 0.20.4 Kotlin as the
//! truth for every file and record shape).
//!
//! - [`settings`]: every setting's key and default, Fossify's numbers, what stays on this phone;
//! - [`media`]: which files show, the chips, sorting, albums;
//! - [`days`]: the grid by day or month, memories, search;
//! - [`motion`]: live photos and silent clips, as 0.20.4's `Motion`;
//! - [`bin`]: the recycle bin's 30 days and its copies' paths;
//! - [`pack`]: the parcel zip's name and rules, safe names;
//! - [`export`]: Your data's file both ways;
//! - [`albumsync`]: Other ways to sync's album records;
//! - [`edit`]: the photo editor's recipe, filters and sliders; the video editor's times;
//! - [`marks`]: the editor's Draw tab (pen, marker, arrow, line, box, circle, blur, the eraser);
//! - [`show`]: slideshow's order, Resize, pinching the grid;
//! - [`words`]: every word.

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

pub mod albumsync;
pub mod bin;
pub mod days;
pub mod edit;
pub mod export;
pub mod marks;
pub mod media;
pub mod motion;
pub mod pack;
pub mod settings;
pub mod show;
pub mod words;

/// The sources, for the words test.
#[cfg(test)]
pub(crate) const SOURCES: &[&str] = &[
    include_str!("albumsync.rs"),
    include_str!("bin.rs"),
    include_str!("days.rs"),
    include_str!("edit.rs"),
    include_str!("export.rs"),
    include_str!("marks.rs"),
    include_str!("media.rs"),
    include_str!("motion.rs"),
    include_str!("pack.rs"),
    include_str!("settings.rs"),
    include_str!("show.rs"),
];
