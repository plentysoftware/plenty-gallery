//! Every setting Plenty Gallery's own pages change, with 0.20.4's key and default (handover §7; 0.20.4's
//! `PlentyPrefs.DEFAULTS` and Fossify's keys in the shared `Prefs` file), the numbers Fossify kept in them, and which
//! keys stay on this phone (0.20.4's `GallerySync.THIS_PHONE_ONLY`).

use serde_json::{json, Value};

/// Photos across (2 to 6).
pub const COLUMNS: &str = "plenty_gallery_columns";
/// When you save an edit: true saves a copy.
pub const EDIT_COPY: &str = "plenty_gallery_edit_copy";
/// Memories at the top of Photos.
pub const MEMORIES: &str = "plenty_gallery_memories";
/// Take out where photos were taken when sharing.
pub const STRIP_LOCATION: &str = "plenty_gallery_strip_location";
/// Live photos play when they open.
pub const LIVE_PHOTOS: &str = "plenty_gallery_live_photos";
/// Keep iPhone live videos with their photo.
pub const HIDE_LIVE_VIDEOS: &str = "plenty_gallery_hide_live_videos";
/// Save photos sent to you straight away (new in 1.1.0).
pub const SAVE_SHARED: &str = "plenty_gallery_save_shared";
/// …on mobile data too.
pub const SHARED_MOBILE_DATA: &str = "plenty_gallery_shared_mobile_data";
/// Photos waiting for you: notify (new).
pub const NOTIFY_PARCELS: &str = "plenty_gallery_notify_parcels";
/// Photos from your family (the older share): notify (new).
pub const NOTIFY_SHARES: &str = "plenty_gallery_notify_shares";
/// Chips on Photos, Favourites and an album: 0 all, 1 photos, 2 videos (remembered).
pub const CHIP: &str = "plenty_gallery_chip";

/// Fill the squares.
pub const CROP_THUMBNAILS: &str = "crop_thumbnails";
/// Show file names.
pub const DISPLAY_FILE_NAMES: &str = "display_file_names";
/// Black behind photos.
pub const BLACK_BACKGROUND: &str = "dark_background";
/// Full brightness for photos.
pub const MAX_BRIGHTNESS: &str = "max_brightness";
/// Hide the buttons when a photo opens.
pub const HIDE_SYSTEM_UI: &str = "hide_system_ui";
/// Show details on photos.
pub const SHOW_EXTENDED_DETAILS: &str = "show_extended_details";
/// Which details (bits, [`ext`]).
pub const EXTENDED_DETAILS: &str = "extended_details";
/// Hide details with the buttons.
pub const HIDE_EXTENDED_DETAILS: &str = "hide_extended_details";
/// Buttons under a photo (bits, [`action`]).
pub const VISIBLE_BOTTOM_ACTIONS: &str = "visible_bottom_actions";
/// Keep the screen on.
pub const KEEP_SCREEN_ON: &str = "keep_screen_on";
/// Turning the screen: 0 like the rest of the phone, 1 whichever way I hold it, 2 the way that fits the photo.
pub const SCREEN_ROTATION: &str = "screen_rotation";
/// Zoom photos.
pub const ALLOW_ZOOMING_IMAGES: &str = "allow_zooming_images";
/// Sharpest when zoomed in.
pub const SHOW_HIGHEST_QUALITY: &str = "show_highest_quality";
/// Zoom in all the way.
pub const ALLOW_ONE_TO_ONE_ZOOM: &str = "allow_one_to_one_zoom";
/// Turn photos with two fingers.
pub const ALLOW_ROTATING_WITH_GESTURES: &str = "allow_rotating_with_gestures";
/// Slide for brightness on photos.
pub const ALLOW_PHOTO_GESTURES: &str = "allow_photo_gestures";
/// Swipe down to close.
pub const ALLOW_DOWN_GESTURE: &str = "allow_down_gesture";
/// Play videos when they open.
pub const AUTOPLAY_VIDEOS: &str = "autoplay_videos";
/// Play videos again when they end.
pub const LOOP_VIDEOS: &str = "loop_videos";
/// Pick up where you left off.
pub const REMEMBER_LAST_VIDEO_POSITION: &str = "remember_last_video_position";
/// Slide for brightness and volume.
pub const ALLOW_VIDEO_GESTURES: &str = "allow_video_gestures";
/// Tapping a video: false shows the buttons, true plays or pauses (Fossify's `open_videos_on_separate_screen` was
/// the old key next to it; this is Fossify's on-tap key).
pub const VIDEO_TAP_PLAYS: &str = "play_pause_on_video_tap";
/// Playback speed (remembered).
pub const PLAYBACK_SPEED: &str = "playback_speed";
/// Left out folders (paths, a string set).
pub const EXCLUDED_FOLDERS: &str = "excluded_folders";
/// Extra folders (paths, a string set).
pub const INCLUDED_FOLDERS: &str = "included_folders";
/// Show hidden folders.
pub const SHOW_HIDDEN_MEDIA: &str = "show_hidden_media";
/// Keep the date when moving.
pub const KEEP_LAST_MODIFIED: &str = "keep_last_modified";
/// Delete empty folders.
pub const DELETE_EMPTY_FOLDERS: &str = "delete_empty_folders";
/// Use the recycle bin.
pub const USE_RECYCLE_BIN: &str = "use_recycle_bin";
/// Sorting of albums (Fossify's numbers, [`sort`]).
pub const DIRECTORY_SORT_ORDER: &str = "directory_sort_order";
/// Sorting of photos.
pub const SORT_ORDER: &str = "sort_order";
/// Sorting of one folder: this, then its path.
pub const SORT_FOLDER_PREFIX: &str = "sort_folder_";
/// Grouping (Fossify's numbers, [`group`]).
pub const GROUP_BY: &str = "group_by";
/// Grouping of one folder: this, then its path.
pub const GROUP_FOLDER_PREFIX: &str = "group_folder_";
/// Pinned albums (paths).
pub const PINNED_FOLDERS: &str = "pinned_folders";
/// The album that opens first.
pub const DEFAULT_FOLDER: &str = "default_folder";
/// Album covers (Fossify's JSON list of {path, tmb}).
pub const ALBUM_COVERS: &str = "album_covers";
/// Slideshow: seconds each photo shows.
pub const SLIDESHOW_INTERVAL: &str = "slideshow_interval";
/// Slideshow: include videos.
pub const SLIDESHOW_INCLUDE_VIDEOS: &str = "slideshow_include_videos";
/// Slideshow: include GIFs.
pub const SLIDESHOW_INCLUDE_GIFS: &str = "slideshow_include_gifs";
/// Slideshow: random order.
pub const SLIDESHOW_RANDOM_ORDER: &str = "slideshow_random_order";
/// Slideshow: go backwards.
pub const SLIDESHOW_MOVE_BACKWARDS: &str = "slideshow_move_backwards";
/// Slideshow: animation (0 none, 1 slide, 2 fade).
pub const SLIDESHOW_ANIMATION: &str = "slideshow_animation";
/// Slideshow: start again at the end.
pub const SLIDESHOW_LOOP: &str = "loop_slideshow";
/// Show the widget's folder name.
pub const SHOW_WIDGET_FOLDER_NAME: &str = "show_widget_folder_name";
/// The hidden folders' lock is on (this phone only).
pub const HIDDEN_PROTECTION: &str = "password_protection";
/// The left-out folders' lock is on (this phone only).
pub const EXCLUDED_PROTECTION: &str = "excluded_password_protection";
/// Lock deleting for good.
pub const DELETE_PROTECTION: &str = "delete_password_protection";
/// When the bin was last tidied (ms, this phone only).
pub const LAST_BIN_CHECK: &str = "last_bin_check";

/// The bits of Which details (Fossify's `EXT_*`).
pub mod ext {
    /// Name.
    pub const NAME: i64 = 1;
    /// Folder.
    pub const PATH: i64 = 2;
    /// Size.
    pub const SIZE: i64 = 4;
    /// Resolution.
    pub const RESOLUTION: i64 = 8;
    /// Date changed.
    pub const LAST_MODIFIED: i64 = 16;
    /// Date taken.
    pub const DATE_TAKEN: i64 = 32;
    /// Camera.
    pub const CAMERA_MODEL: i64 = 64;
    /// Camera settings.
    pub const EXIF_PROPERTIES: i64 = 128;
    /// Length.
    pub const DURATION: i64 = 256;
    /// Artist.
    pub const ARTIST: i64 = 512;
    /// Album.
    pub const ALBUM: i64 = 1024;
    /// Where it was taken.
    pub const GPS: i64 = 2048;
    /// 0.20.4's default: resolution, date changed, camera settings.
    pub const DEFAULT: i64 = RESOLUTION | LAST_MODIFIED | EXIF_PROPERTIES;
    /// (bit, word key) in the order Settings lists them.
    pub const ALL: &[(i64, &str)] = &[
        (NAME, "gn_ext_name"),
        (PATH, "gn_ext_folder"),
        (SIZE, "gn_ext_size"),
        (RESOLUTION, "gn_ext_resolution"),
        (LAST_MODIFIED, "gn_ext_changed"),
        (DATE_TAKEN, "gn_ext_taken"),
        (CAMERA_MODEL, "gn_ext_camera"),
        (EXIF_PROPERTIES, "gn_ext_camera_settings"),
        (DURATION, "gn_ext_length"),
        (ARTIST, "gn_ext_artist"),
        (ALBUM, "gn_ext_album"),
        (GPS, "gn_ext_place"),
    ];
}

/// The bits of Buttons under a photo (Fossify's `BOTTOM_ACTION_*`).
pub mod action {
    /// Favourite.
    pub const FAVOURITE: i64 = 1;
    /// Edit.
    pub const EDIT: i64 = 2;
    /// Share.
    pub const SHARE: i64 = 4;
    /// Delete.
    pub const DELETE: i64 = 8;
    /// Turn.
    pub const ROTATE: i64 = 16;
    /// Details.
    pub const DETAILS: i64 = 32;
    /// Turning the screen.
    pub const ORIENTATION: i64 = 64;
    /// Slideshow.
    pub const SLIDESHOW: i64 = 128;
    /// Show on map.
    pub const MAP: i64 = 256;
    /// Hide.
    pub const HIDE: i64 = 512;
    /// Rename.
    pub const RENAME: i64 = 1024;
    /// Set as.
    pub const SET_AS: i64 = 2048;
    /// Copy to.
    pub const COPY: i64 = 4096;
    /// Move to.
    pub const MOVE: i64 = 8192;
    /// Resize.
    pub const RESIZE: i64 = 16384;
    /// 0.20.4's default: favourite, edit, share, delete.
    pub const DEFAULT: i64 = FAVOURITE | EDIT | SHARE | DELETE;
    /// The most a person may choose.
    pub const MOST: usize = 5;
    /// (bit, word key, icon) in the order Settings lists them.
    pub const ALL: &[(i64, &str, &str)] = &[
        (FAVOURITE, "gn_act_favourite", "heart"),
        (EDIT, "gn_act_edit", "edit"),
        (SHARE, "gn_act_share", "share"),
        (DELETE, "gn_act_delete", "delete"),
        (ROTATE, "gn_act_turn", "gn-turn"),
        (DETAILS, "gn_act_details", "info"),
        (ORIENTATION, "gn_act_orientation", "gn-orientation"),
        (SLIDESHOW, "gn_act_slideshow", "gn-slideshow"),
        (MAP, "gn_act_map", "gn-location"),
        (HIDE, "gn_act_hide", "gn-hide"),
        (RENAME, "gn_act_rename", "edit"),
        (SET_AS, "gn_act_set_as", "gn-wallpaper"),
        (COPY, "gn_act_copy", "copy"),
        (MOVE, "gn_act_move", "gn-move"),
        (RESIZE, "gn_act_resize", "gn-resize"),
    ];

    /// The bits chosen, in Settings' order.
    pub fn chosen(bits: i64) -> Vec<i64> {
        ALL.iter()
            .map(|(b, _, _)| *b)
            .filter(|b| bits & b != 0)
            .collect()
    }
}

/// Fossify's sort numbers.
pub mod sort {
    /// By name.
    pub const NAME: i64 = 1;
    /// By date changed.
    pub const DATE_MODIFIED: i64 = 2;
    /// By size.
    pub const SIZE: i64 = 4;
    /// By date taken.
    pub const DATE_TAKEN: i64 = 8;
    /// By ending.
    pub const EXTENSION: i64 = 16;
    /// By path.
    pub const PATH: i64 = 32;
    /// Random.
    pub const RANDOM: i64 = 16384;
    /// Numbers in names in order.
    pub const NUMERIC: i64 = 32768;
    /// Your own order.
    pub const CUSTOM: i64 = 131072;
    /// The other way round.
    pub const DESCENDING: i64 = 1024;
    /// 0.20.4's default for albums and photos: newest change first.
    pub const DEFAULT: i64 = DATE_MODIFIED | DESCENDING;
}

/// Fossify's group numbers.
pub mod group {
    /// Not grouped.
    pub const NONE: i64 = 1;
    /// By day changed.
    pub const LAST_MODIFIED_DAILY: i64 = 2;
    /// By day taken.
    pub const DATE_TAKEN_DAILY: i64 = 4;
    /// By kind.
    pub const FILE_TYPE: i64 = 8;
    /// By ending.
    pub const EXTENSION: i64 = 16;
    /// By folder.
    pub const FOLDER: i64 = 32;
    /// By month changed.
    pub const LAST_MODIFIED_MONTHLY: i64 = 64;
    /// By month taken.
    pub const DATE_TAKEN_MONTHLY: i64 = 128;
    /// The other way round.
    pub const DESCENDING: i64 = 1024;
    /// Show the count.
    pub const SHOW_COUNT: i64 = 2048;
    /// The rewrite's default: by day taken, newest first (handover §5.3).
    pub const DEFAULT: i64 = DATE_TAKEN_DAILY | DESCENDING;
}

/// A setting's default.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Default {
    /// A switch.
    Bool(bool),
    /// A number.
    Int(i64),
}

/// Every setting on Gallery's own pages with its default (0.20.4's `PlentyPrefs.DEFAULTS`, the rows that moved in
/// from Fossify's old screen with Fossify's own defaults, and 1.1.0's new rows).
pub const DEFAULTS: &[(&str, Default)] = &[
    (COLUMNS, Default::Int(4)),
    (EDIT_COPY, Default::Bool(true)),
    (MEMORIES, Default::Bool(true)),
    (STRIP_LOCATION, Default::Bool(true)),
    (LIVE_PHOTOS, Default::Bool(true)),
    (HIDE_LIVE_VIDEOS, Default::Bool(true)),
    (SAVE_SHARED, Default::Bool(true)),
    (SHARED_MOBILE_DATA, Default::Bool(false)),
    (NOTIFY_PARCELS, Default::Bool(true)),
    (NOTIFY_SHARES, Default::Bool(true)),
    (CHIP, Default::Int(0)),
    (CROP_THUMBNAILS, Default::Bool(true)),
    (DISPLAY_FILE_NAMES, Default::Bool(false)),
    (BLACK_BACKGROUND, Default::Bool(true)),
    (MAX_BRIGHTNESS, Default::Bool(false)),
    (HIDE_SYSTEM_UI, Default::Bool(false)),
    (SHOW_EXTENDED_DETAILS, Default::Bool(false)),
    (EXTENDED_DETAILS, Default::Int(ext::DEFAULT)),
    (HIDE_EXTENDED_DETAILS, Default::Bool(true)),
    (VISIBLE_BOTTOM_ACTIONS, Default::Int(action::DEFAULT)),
    (KEEP_SCREEN_ON, Default::Bool(true)),
    (SCREEN_ROTATION, Default::Int(0)),
    (ALLOW_ZOOMING_IMAGES, Default::Bool(true)),
    (SHOW_HIGHEST_QUALITY, Default::Bool(false)),
    (ALLOW_ONE_TO_ONE_ZOOM, Default::Bool(false)),
    (ALLOW_ROTATING_WITH_GESTURES, Default::Bool(true)),
    (ALLOW_PHOTO_GESTURES, Default::Bool(false)),
    (ALLOW_DOWN_GESTURE, Default::Bool(true)),
    (AUTOPLAY_VIDEOS, Default::Bool(false)),
    (LOOP_VIDEOS, Default::Bool(false)),
    (REMEMBER_LAST_VIDEO_POSITION, Default::Bool(false)),
    (ALLOW_VIDEO_GESTURES, Default::Bool(true)),
    (VIDEO_TAP_PLAYS, Default::Bool(false)),
    (SHOW_HIDDEN_MEDIA, Default::Bool(false)),
    (KEEP_LAST_MODIFIED, Default::Bool(true)),
    (DELETE_EMPTY_FOLDERS, Default::Bool(false)),
    (USE_RECYCLE_BIN, Default::Bool(true)),
    (DIRECTORY_SORT_ORDER, Default::Int(sort::DEFAULT)),
    (SORT_ORDER, Default::Int(sort::DEFAULT)),
    (GROUP_BY, Default::Int(group::DEFAULT)),
    (SLIDESHOW_INTERVAL, Default::Int(5)),
    (SLIDESHOW_INCLUDE_VIDEOS, Default::Bool(false)),
    (SLIDESHOW_INCLUDE_GIFS, Default::Bool(false)),
    (SLIDESHOW_RANDOM_ORDER, Default::Bool(false)),
    (SLIDESHOW_MOVE_BACKWARDS, Default::Bool(false)),
    (SLIDESHOW_ANIMATION, Default::Int(1)),
    (SLIDESHOW_LOOP, Default::Bool(false)),
    (SHOW_WIDGET_FOLDER_NAME, Default::Bool(true)),
    (DELETE_PROTECTION, Default::Bool(false)),
];

/// Settings 0.20.4 had that the rewrite drops (handover §7.9): read on takeover, then forgotten.
pub const DROPPED: &[&str] = &[
    "allow_instant_change",
    "animate_gifs",
    "file_loading_priority",
    "ultra_hdr_rendering",
    "show_notch",
    "open_videos_on_separate_screen",
    "enable_pull_to_refresh",
    "search_all_files_by_default",
    "scroll_horizontally",
    "folder_thumbnail_style",
    "file_rounded_corners",
    "skip_delete_confirmation",
    "show_recycle_bin_last",
    "show_recycle_bin_at_folders",
    "view_type_folders",
    "view_type_files",
    "media_column_cnt",
    "dir_column_cnt",
];

/// A setting's default, or None for a key Gallery doesn't know.
pub fn default_of(key: &str) -> Option<Value> {
    DEFAULTS
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, d)| match d {
            Default::Bool(b) => json!(b),
            Default::Int(i) => json!(i),
        })
}

/// Keeps a setting's value in its range (a file from elsewhere can say anything).
pub fn clamp(key: &str, v: i64) -> i64 {
    match key {
        COLUMNS => v.clamp(2, 6),
        SCREEN_ROTATION => v.clamp(0, 2),
        CHIP => v.clamp(0, 2),
        SLIDESHOW_INTERVAL => v.clamp(1, 300),
        SLIDESHOW_ANIMATION => v.clamp(0, 2),
        EXTENDED_DETAILS => v & 0xFFF,
        VISIBLE_BOTTOM_ACTIONS => {
            let mut kept = 0;
            for b in action::chosen(v).into_iter().take(action::MOST) {
                kept |= b;
            }
            kept
        }
        _ => v,
    }
}

/// Keys that never leave this phone: not in a settings file sent to another device, nor synced (0.20.4's
/// `GallerySync.THIS_PHONE_ONLY`: paths, folders, locks, column counts, "last_" and "was_" marks, widgets and the rest).
pub fn is_this_phone_only(key: &str) -> bool {
    let k = key.to_lowercase();
    const ANYWHERE: &[&str] = &[
        "path",
        "uri",
        "tree",
        "folder",
        "otg",
        "volume",
        "internal_storage",
        "external_storage",
        "device",
        "column",
        "temporarily",
        "protected",
        "password",
        "spam",
        "ever_shown",
        "tooltip",
        "wallpaper",
        "widget",
    ];
    const STARTS: &[&str] = &[
        "sd_",
        "was_",
        "last_",
        "temp_",
        "plenty_connect",
        "plenty_welcome",
    ];
    ANYWHERE.iter().any(|p| k.contains(p))
        || STARTS.iter().any(|p| k.starts_with(p))
        || k.ends_with("_cnt")
}

#[cfg(test)]
mod tests {
    use super::*;

    // 0.20.4's Gallery0200Test.everySettingHasADefault
    #[test]
    fn every_setting_has_a_default() {
        assert_eq!(default_of(COLUMNS), Some(json!(4)));
        assert_eq!(default_of(EDIT_COPY), Some(json!(true)));
        assert_eq!(default_of("use_recycle_bin"), Some(json!(true)));
        assert_eq!(default_of("dark_background"), Some(json!(true)));
        assert_eq!(default_of(VISIBLE_BOTTOM_ACTIONS), Some(json!(15)));
        assert_eq!(default_of(EXTENDED_DETAILS), Some(json!(8 | 16 | 128)));
        assert_eq!(default_of("nonsense"), None);
        let mut keys: Vec<_> = DEFAULTS.iter().map(|(k, _)| *k).collect();
        keys.sort();
        let n = keys.len();
        keys.dedup();
        assert_eq!(keys.len(), n);
    }

    // 0.20.4's BinAndSyncTest.onlyYourSettingsGoToTheServer
    #[test]
    fn only_your_settings_leave_the_phone() {
        for k in [
            "plenty_accent_color",
            "loop_videos",
            "plenty_gallery_live_photos",
        ] {
            assert!(!is_this_phone_only(k), "{k}");
        }
        for k in [
            "plenty_gallery_columns",
            "media_column_cnt",
            "temp_folder_path",
            "last_bin_check",
            "app_password_hash",
            "was_plenty_gallery_prefs_moved",
            "default_folder",
            "excluded_folders",
            "excluded_password_protection",
        ] {
            assert!(is_this_phone_only(k), "{k}");
        }
    }

    #[test]
    fn values_stay_in_range() {
        assert_eq!(clamp(COLUMNS, 9), 6);
        assert_eq!(clamp(COLUMNS, 0), 2);
        assert_eq!(clamp(SCREEN_ROTATION, 7), 2);
        // up to five buttons, in Settings' order
        assert_eq!(clamp(VISIBLE_BOTTOM_ACTIONS, 0x7FFF), 1 | 2 | 4 | 8 | 16);
        assert_eq!(action::chosen(action::DEFAULT), vec![1, 2, 4, 8]);
    }
}
