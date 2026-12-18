//! Gallery's own Settings pages (handover §7) and what Plenty Core's shared pages need from Gallery: the main page in
//! the family order (Plenty Connect, Other ways to sync; Your data, Recycle bin, no Backups; **Gallery**: Viewing
//! photos, Videos and live photos, Editing, Sharing, Folders and albums, Hidden folders; Notifications; Permissions;
//! Look and feel; Privacy and security; Help, Send feedback, About, Plenty Software), each page with today's keys and
//! defaults and the rows that moved in from Fossify's old screen (§7.9).

use gallery::settings::{self as k, action, ext};
use plenty_ui::settings::{make, App, Need, NeedGroup, Page, Row, Section, Value};
use serde_json::json;

use crate::keep::{Kept, Problem};
use crate::w;

/// Viewing photos.
pub const VIEWING: &str = "gn_viewing";
/// Which details.
pub const DETAILS: &str = "gn_which_details";
/// Buttons under a photo.
pub const BUTTONS: &str = "gn_buttons";
/// Videos and live photos.
pub const VIDEOS: &str = "gn_videos";
/// Editing.
pub const EDITING: &str = "gn_editing";
/// Sharing.
pub const SHARING: &str = "gn_sharing";
/// Folders and albums.
pub const FOLDERS: &str = "gn_folders";
/// Left out folders.
pub const LEFT_OUT: &str = "gn_left_out";
/// Extra folders.
pub const EXTRA: &str = "gn_extra";
/// Hidden folders.
pub const HIDDEN: &str = "gn_hidden";

/// Which details' keys, one per bit in [`ext::ALL`]'s order.
const EXT_KEYS: [&str; 12] = [
    "ext_1", "ext_2", "ext_4", "ext_8", "ext_16", "ext_32", "ext_64", "ext_128", "ext_256",
    "ext_512", "ext_1024", "ext_2048",
];
/// Buttons under a photo's keys, one per bit in [`action::ALL`]'s order.
const ACT_KEYS: [&str; 15] = [
    "act_1",
    "act_2",
    "act_4",
    "act_8",
    "act_16",
    "act_32",
    "act_64",
    "act_128",
    "act_256",
    "act_512",
    "act_1024",
    "act_2048",
    "act_4096",
    "act_8192",
    "act_16384",
];

/// The app's Settings description.
pub fn app() -> App {
    App {
        name: "Plenty Gallery".into(),
        description: "Viewing, videos, editing, folders and sharing".into(),
        connect: true,
        other_sync: true,
        backups: false,
        bin: true,
        own: vec![make::section(
            Some("Gallery"),
            vec![
                make::opens("Viewing photos", "gn-photos-tab", VIEWING),
                make::opens("Videos and live photos", "gn-video", VIDEOS),
                make::opens("Editing", "edit", EDITING),
                make::opens("Sharing", "share", SHARING),
                make::opens("Folders and albums", "gn-folder", FOLDERS),
                make::opens("Hidden folders", "lock", HIDDEN),
            ],
        )],
        notifications: true,
        permissions: true,
        advanced: false,
        help_page: Some("https://github.com/plentysoftware/plenty-gallery#help".into()),
        version: crate::VERSION.into(),
        home_assistant: false,
        widgets: vec![make::action(
            "Add a folder widget",
            None,
            "add_widget",
            None,
            false,
        )],
        bottom_bar: true,
        // Gallery's file can be locked with a password, and holds no Plenty Connect details
        export: plenty_ui::settings::Export {
            password: true,
            connect: false,
        },
    }
}

/// About's credits: every crate in the app (none of Fossify's, Glide's or the others' code is in the rewrite).
pub fn credits() -> Vec<String> {
    [
        "Slint (GPL-3.0)",
        "image (MIT or Apache-2.0)",
        "zip (MIT)",
        "flate2 (MIT or Apache-2.0)",
        "rusqlite and SQLite (MIT; public domain)",
        "p256, sha2 and aes-gcm, RustCrypto (MIT or Apache-2.0)",
        "qrcode (MIT or Apache-2.0)",
        "jiff (MIT or Unlicense)",
        "serde_json (MIT or Apache-2.0)",
        "ureq and rustls (MIT or Apache-2.0)",
        "zxing-android-embedded (Apache-2.0)",
    ]
    .iter()
    .map(|s| (*s).to_string())
    .collect()
}

/// What Android allows now.
#[derive(Debug, Clone, Copy, Default)]
pub struct Allowed {
    /// Photos and videos.
    pub media: bool,
    /// Only the photos and videos the person chose (Android 14's "Allow limited access").
    pub media_some: bool,
    /// All files.
    pub all_files: bool,
    /// Notifications.
    pub notifications: bool,
    /// Where photos were taken.
    pub location: bool,
    /// Change photos without asking (Android 12+).
    pub manage_media: bool,
    /// The camera (scanning a code).
    pub camera: bool,
}

fn t(k2: &Kept, title: &str, info: Option<&str>, key: &'static str, summary: Option<&str>) -> Row {
    make::toggle(title, info, key, k2.flag(key), summary)
}

fn n_across(n: i64) -> String {
    format!("{n} across")
}

fn viewing(kp: &Kept) -> Page {
    let mut viewing_rows = vec![
        t(kp, "Black behind photos", None, k::BLACK_BACKGROUND, None),
        t(
            kp,
            "Full brightness for photos",
            None,
            k::MAX_BRIGHTNESS,
            None,
        ),
        t(
            kp,
            "Hide the buttons when a photo opens",
            None,
            k::HIDE_SYSTEM_UI,
            None,
        ),
        t(
            kp,
            "Show details on photos",
            None,
            k::SHOW_EXTENDED_DETAILS,
            None,
        ),
    ];
    if kp.flag(k::SHOW_EXTENDED_DETAILS) {
        let n = ext::ALL
            .iter()
            .filter(|(b, _)| kp.number(k::EXTENDED_DETAILS) & b != 0)
            .count();
        viewing_rows.push(Row::Page {
            title: "Which details".into(),
            icon: "info",
            page: DETAILS.into(),
            summary: Some(format!("{n} chosen")),
        });
        viewing_rows.push(t(
            kp,
            "Hide details with the buttons",
            None,
            k::HIDE_EXTENDED_DETAILS,
            None,
        ));
    }
    let chosen: Vec<String> = action::chosen(kp.number(k::VISIBLE_BOTTOM_ACTIONS))
        .iter()
        .filter(|b| **b != action::ORIENTATION)
        .filter_map(|b| action::ALL.iter().find(|(x, _, _)| x == b))
        .map(|(_, key, _)| w(key))
        .collect();
    viewing_rows.push(Row::Page {
        title: "Buttons under a photo".into(),
        icon: "gn-photos-tab",
        page: BUTTONS.into(),
        summary: Some(chosen.join(", ")),
    });
    viewing_rows.push(t(kp, "Keep the screen on", None, k::KEEP_SCREEN_ON, None));
    viewing_rows.push(make::choice(
        "Turning the screen",
        None,
        k::SCREEN_ROTATION,
        vec![
            (Value::Int(0), "Like the rest of the phone".into()),
            (Value::Int(1), "Whichever way I hold it".into()),
            (Value::Int(2), "The way that fits the photo".into()),
        ],
        Value::Int(kp.number(k::SCREEN_ROTATION)),
    ));
    make::page(
        VIEWING,
        "Viewing photos",
        "The photo grid, memories, and looking at a photo",
        vec![
            make::section(
                Some("Photos"),
                vec![
                    make::choice(
                        "Photos across",
                        None,
                        k::COLUMNS,
                        (2..=6).map(|n| (Value::Int(n), n_across(n))).collect(),
                        Value::Int(kp.number(k::COLUMNS)),
                    ),
                    t(
                        kp,
                        "Memories",
                        None,
                        k::MEMORIES,
                        Some("Photos from this day in earlier years"),
                    ),
                    t(
                        kp,
                        "Fill the squares",
                        Some("Photos are cut to fill each square. Off shows the whole photo."),
                        k::CROP_THUMBNAILS,
                        None,
                    ),
                    t(kp, "Show file names", None, k::DISPLAY_FILE_NAMES, None),
                ],
            ),
            make::section(Some("Viewing a photo"), viewing_rows),
            make::section(
                Some("Zooming"),
                vec![
                    t(kp, "Zoom photos", None, k::ALLOW_ZOOMING_IMAGES, None),
                    t(
                        kp,
                        "Sharpest when zoomed in",
                        None,
                        k::SHOW_HIGHEST_QUALITY,
                        None,
                    ),
                    t(
                        kp,
                        "Zoom in all the way",
                        None,
                        k::ALLOW_ONE_TO_ONE_ZOOM,
                        None,
                    ),
                    t(
                        kp,
                        "Turn photos with two fingers",
                        None,
                        k::ALLOW_ROTATING_WITH_GESTURES,
                        None,
                    ),
                    t(
                        kp,
                        "Slide for brightness on photos",
                        None,
                        k::ALLOW_PHOTO_GESTURES,
                        None,
                    ),
                    t(kp, "Swipe down to close", None, k::ALLOW_DOWN_GESTURE, None),
                ],
            ),
        ],
    )
}

fn which_details(kp: &Kept) -> Page {
    let bits = kp.number(k::EXTENDED_DETAILS);
    let rows = ext::ALL
        .iter()
        .zip(EXT_KEYS)
        .map(|((b, word), key)| make::toggle(&w(word), None, key, bits & b != 0, None))
        .collect();
    make::page(
        DETAILS,
        "Which details",
        "Shown over the bottom of a photo",
        vec![make::section(None, rows)],
    )
}

fn buttons(kp: &Kept) -> Page {
    let bits = kp.number(k::VISIBLE_BOTTOM_ACTIONS);
    let rows = action::ALL
        .iter()
        .zip(ACT_KEYS)
        // Turning the screen isn't offered until the shell can hold the turn
        .filter(|((b, _, _), _)| *b != action::ORIENTATION)
        .map(|((b, word, _), key)| make::toggle(&w(word), None, key, bits & b != 0, None))
        .collect();
    make::page(
        BUTTONS,
        "Buttons under a photo",
        "Up to 5; the rest are under ⋮",
        vec![make::section(None, rows)],
    )
}

fn videos(kp: &Kept) -> Page {
    make::page(
        VIDEOS,
        "Videos and live photos",
        "How videos, GIFs and live photos play",
        vec![
            make::section(
                Some("Videos"),
                vec![
                    t(kp, "Play videos when they open", None, k::AUTOPLAY_VIDEOS, None),
                    t(kp, "Play videos again when they end", None, k::LOOP_VIDEOS, None),
                    t(kp, "Pick up where you left off", None, k::REMEMBER_LAST_VIDEO_POSITION, None),
                    t(kp, "Slide for brightness and volume", None, k::ALLOW_VIDEO_GESTURES, None),
                    make::choice(
                        "Tapping a video",
                        None,
                        k::VIDEO_TAP_PLAYS,
                        vec![
                            (Value::Bool(false), "Shows the buttons".into()),
                            (Value::Bool(true), "Plays or pauses".into()),
                        ],
                        Value::Bool(kp.flag(k::VIDEO_TAP_PLAYS)),
                    ),
                    make::note("Short videos with no sound (most GIFs) always play on their own and go round and round, like a GIF."),
                ],
            ),
            make::section(
                Some("Live photos"),
                vec![
                    t(kp, "Play them when they open", None, k::LIVE_PHOTOS, None),
                    t(kp, "Keep iPhone live videos with their photo", None, k::HIDE_LIVE_VIDEOS, None),
                ],
            ),
            make::section(
                Some("What it can show"),
                vec![make::note(&w("pg_s_formats_note"))],
            ),
        ],
    )
}

fn editing(kp: &Kept) -> Page {
    make::page(
        EDITING,
        "Editing",
        "How edited photos and videos are saved",
        vec![
            make::section(
                Some("Photos"),
                vec![make::choice(
                    "When you save an edit",
                    Some("A copy keeps the original as it was, beside it (or in Pictures › Plenty Gallery › Edited)."),
                    k::EDIT_COPY,
                    vec![
                        (Value::Bool(true), "Save a copy".into()),
                        (Value::Bool(false), "Change the original".into()),
                    ],
                    Value::Bool(kp.flag(k::EDIT_COPY)),
                )],
            ),
            make::section(
                Some("Videos"),
                vec![make::note("An edited video is always saved as a new video beside the original: the original is never changed.")],
            ),
        ],
    )
}

fn sharing(kp: &Kept) -> Page {
    let mut sent = vec![t(
        kp,
        "Save them straight away",
        Some("Photos and videos people send you through your Plenty Connect server are saved on this phone as soon as they arrive. Turn this off to choose each time in Waiting for you."),
        k::SAVE_SHARED,
        Some("Into Pictures › Shared with me, with no tap"),
    )];
    if kp.flag(k::SAVE_SHARED) {
        sent.push(t(
            kp,
            "On mobile data too",
            None,
            k::SHARED_MOBILE_DATA,
            Some("Off: they wait for Wi-Fi"),
        ));
    }
    sent.push(make::action(
        "Where they go",
        None,
        "where_shared",
        Some("Pictures › Shared with me"),
        false,
    ));
    sent.push(make::note("Only people on your own Plenty Connect server can send you photos. Turn this off to choose each time in Waiting for you."));
    make::page(
        SHARING,
        "Sharing",
        "Sending photos, and photos people send you",
        vec![
            make::section(Some("Photos sent to you"), sent),
            make::section(
                Some("Sending"),
                vec![t(
                    kp,
                    "Take out where they were taken",
                    Some("A copy without the location is sent. The photo itself is never changed or shrunk."),
                    k::STRIP_LOCATION,
                    None,
                )],
            ),
        ],
    )
}

fn folders(kp: &Kept) -> Page {
    let n = |key| kp.paths(key).len();
    make::page(
        FOLDERS,
        "Folders and albums",
        "Which folders show, moving files, and the recycle bin",
        vec![
            make::section(
                Some("Which folders show"),
                vec![
                    Row::Page {
                        title: "Left out folders".into(),
                        icon: "gn-folder",
                        page: LEFT_OUT.into(),
                        summary: Some(n(k::EXCLUDED_FOLDERS).to_string()),
                    },
                    t(
                        kp,
                        "Lock left out folders",
                        Some("Ask for App lock's PIN, pattern or fingerprint before they show"),
                        k::EXCLUDED_PROTECTION,
                        None,
                    ),
                    Row::Page {
                        title: "Extra folders".into(),
                        icon: "gn-folder",
                        page: EXTRA.into(),
                        summary: Some(n(k::INCLUDED_FOLDERS).to_string()),
                    },
                    t(kp, "Show hidden folders", None, k::SHOW_HIDDEN_MEDIA, None),
                ],
            ),
            make::section(
                Some("Files"),
                vec![
                    t(
                        kp,
                        "Keep the date when moving",
                        None,
                        k::KEEP_LAST_MODIFIED,
                        None,
                    ),
                    t(
                        kp,
                        "Delete empty folders",
                        None,
                        k::DELETE_EMPTY_FOLDERS,
                        None,
                    ),
                ],
            ),
            make::section(
                Some("Recycle bin"),
                vec![t(
                    kp,
                    "Use the recycle bin",
                    None,
                    k::USE_RECYCLE_BIN,
                    Some("Deleted photos wait 30 days"),
                )],
            ),
        ],
    )
}

/// The ids of the folder rows on a folder list page: `folder_<n>` by place.
pub const FOLDER_ROWS: [&str; 40] = [
    "folder_0",
    "folder_1",
    "folder_2",
    "folder_3",
    "folder_4",
    "folder_5",
    "folder_6",
    "folder_7",
    "folder_8",
    "folder_9",
    "folder_10",
    "folder_11",
    "folder_12",
    "folder_13",
    "folder_14",
    "folder_15",
    "folder_16",
    "folder_17",
    "folder_18",
    "folder_19",
    "folder_20",
    "folder_21",
    "folder_22",
    "folder_23",
    "folder_24",
    "folder_25",
    "folder_26",
    "folder_27",
    "folder_28",
    "folder_29",
    "folder_30",
    "folder_31",
    "folder_32",
    "folder_33",
    "folder_34",
    "folder_35",
    "folder_36",
    "folder_37",
    "folder_38",
    "folder_39",
];

fn short(path: &str, root: &str) -> String {
    path.strip_prefix(root)
        .map(|r| r.trim_start_matches('/').to_string())
        .filter(|r| !r.is_empty())
        .unwrap_or_else(|| path.to_string())
}

#[allow(clippy::too_many_arguments)]
fn folder_list(
    id: &str,
    title: &str,
    line: &str,
    add: (&str, &'static str),
    list: &[String],
    root: &str,
    empty: &str,
    again: &str,
) -> Page {
    let rows = vec![make::action(add.0, None, add.1, None, false)];
    let items: Vec<Row> = list
        .iter()
        .zip(FOLDER_ROWS)
        .map(|(f, id)| make::action(&short(f, root), None, id, Some(again), false))
        .collect();
    let second = if items.is_empty() {
        vec![make::note(empty)]
    } else {
        items
    };
    make::page(
        id,
        title,
        line,
        vec![
            make::section(None, rows),
            make::section(Some(title), second),
        ],
    )
}

/// Gallery's own page, or None for Plenty Core's. `hidden` lists the folders with a `.nomedia` file; `root` is the
/// phone's storage.
pub fn page(kp: &Kept, id: &str, a: Allowed, hidden: &[String], root: &str) -> Option<Page> {
    Some(match id {
        VIEWING => viewing(kp),
        DETAILS => which_details(kp),
        BUTTONS => buttons(kp),
        VIDEOS => videos(kp),
        EDITING => editing(kp),
        SHARING => sharing(kp),
        FOLDERS => folders(kp),
        LEFT_OUT => folder_list(
            LEFT_OUT,
            "Left out folders",
            "Folders Plenty Gallery leaves out (other apps still see them)",
            ("Add a folder", "add_left_out"),
            &kp.paths(k::EXCLUDED_FOLDERS),
            root,
            "No folders are left out.",
            "Show again",
        ),
        EXTRA => folder_list(
            EXTRA,
            "Extra folders",
            "Folders Android's photo list misses, looked through too",
            ("Add a folder", "add_extra"),
            &kp.paths(k::INCLUDED_FOLDERS),
            root,
            "No extra folders.",
            "Take off",
        ),
        HIDDEN => {
            let mut p = folder_list(
                HIDDEN,
                "Hidden folders",
                "Folders with a .nomedia file, so other apps leave them out too",
                ("Hide a folder", "add_hidden"),
                hidden,
                root,
                "No folders are hidden.",
                "Show again",
            );
            p.sections.push(make::section(
                None,
                vec![t(
                    kp,
                    "Lock hidden folders",
                    None,
                    k::HIDDEN_PROTECTION,
                    Some("Ask for a PIN, pattern or fingerprint before they show"),
                )],
            ));
            p
        }
        plenty_ui::settings::ids::NOTIFICATIONS => notifications(kp, a),
        plenty_ui::settings::ids::PERMISSIONS => permissions(a),
        _ => return None,
    })
}

fn notifications(kp: &Kept, a: Allowed) -> Page {
    let mut rows = Vec::new();
    if !a.notifications {
        rows.push(make::action(
            plenty_ui::words::word("plenty_core_allow_notifications"),
            Some("For photos your family sends you."),
            "notifications",
            None,
            false,
        ));
    }
    rows.push(t(
        kp,
        "Photos waiting for you",
        None,
        k::NOTIFY_PARCELS,
        Some("When someone in your family sends you photos or videos"),
    ));
    rows.push(t(
        kp,
        "Photos from your family",
        None,
        k::NOTIFY_SHARES,
        Some("Sent the older way, from a phone without the newest Plenty Gallery"),
    ));
    let mut page =
        plenty_ui::settings::notifications(vec![make::section(Some("Gallery"), rows)], true);
    page.description = "When Plenty Gallery tells you about something".into();
    page
}

fn permissions(a: Allowed) -> Page {
    let mut page = plenty_ui::settings::permissions_grouped(
        &[NeedGroup {
            label: "Gallery".into(),
            needs: vec![
                Need {
                    id: "media",
                    title: "Photos and videos".into(),
                    why: w("pg_perm_photos_why"),
                    allowed: a.media,
                },
                Need {
                    id: "all_files",
                    title: "All files".into(),
                    why: w("pg_perm_all_files_why"),
                    allowed: a.all_files,
                },
                Need {
                    id: "notifications",
                    title: plenty_ui::words::word("plenty_perm_notifications").to_string(),
                    why: w("pg_perm_notifications_why"),
                    allowed: a.notifications,
                },
                Need {
                    id: "location",
                    title: "Where photos were taken".into(),
                    why: w("pg_perm_location_why"),
                    allowed: a.location,
                },
                Need {
                    id: "manage_media",
                    title: "Change photos without asking".into(),
                    why: w("pg_perm_manage_media_why"),
                    allowed: a.manage_media,
                },
                Need {
                    id: "camera",
                    title: plenty_ui::words::word("plenty_perm_camera").to_string(),
                    why: "Only for scanning a code (Receive photos, joining Plenty Connect)."
                        .into(),
                    allowed: a.camera,
                },
            ],
        }],
        Some("Plenty Gallery never asks for your contacts or microphone.".into()),
    );
    if a.media_some {
        some_photos_only(&mut page);
    }
    page
}

/// With limited access, Photos and videos says plainly it's some photos only, and that a tap chooses more or allows
/// them all (not "Allowed").
fn some_photos_only(page: &mut Page) {
    let why = w("gn_perm_some_photos_why");
    for row in page.sections.iter_mut().flat_map(|s| s.rows.iter_mut()) {
        let (line, base) = match row {
            Row::Lined { line, row } => (Some(line), row.as_mut()),
            other => (None, other),
        };
        if let Row::Action {
            id: "media",
            info,
            value,
            ..
        } = base
        {
            *value = Some(w("gn_perm_some_photos"));
            *info = Some(why.clone());
            if let Some(l) = line {
                *l = why.clone();
            }
        }
    }
}

fn set_bit(kp: &mut Kept, key: &str, bit: i64, on: bool) -> Result<(), Problem> {
    let now = kp.number(key);
    let v = if on { now | bit } else { now & !bit };
    let v = k::clamp(key, v);
    kp.set(key, json!(v))
}

/// A setting changed on one of Gallery's pages. Whether it was Gallery's.
pub fn set(kp: &mut Kept, key: &str, v: &Value) -> Result<bool, Problem> {
    if let Some(b) = key.strip_prefix("ext_").and_then(|b| b.parse::<i64>().ok()) {
        set_bit(kp, k::EXTENDED_DETAILS, b, matches!(v, Value::Bool(true)))?;
        return Ok(true);
    }
    if let Some(b) = key.strip_prefix("act_").and_then(|b| b.parse::<i64>().ok()) {
        let on = matches!(v, Value::Bool(true));
        if on && action::chosen(kp.number(k::VISIBLE_BOTTOM_ACTIONS)).len() >= action::MOST {
            return Err(Problem(w("gn_buttons_most")));
        }
        set_bit(kp, k::VISIBLE_BOTTOM_ACTIONS, b, on)?;
        return Ok(true);
    }
    let known = k::DEFAULTS.iter().any(|(d, _)| *d == key)
        || key == k::HIDDEN_PROTECTION
        || key == k::EXCLUDED_PROTECTION;
    if !known {
        return Ok(false);
    }
    let j = match v {
        Value::Bool(b) => json!(b),
        Value::Int(i) => json!(k::clamp(key, *i)),
        Value::Text(t) => json!(t),
    };
    kp.set(key, j)?;
    Ok(true)
}

/// Your data's own formats.
pub fn your_data() -> Vec<Section> {
    vec![make::section(
        Some("Gallery's own formats"),
        vec![
            make::note(&w("pg_data_note")),
            make::chooser_row(
                "Favourites, folders and settings",
                "A .json file Plenty Gallery (and 0.20.4) can bring back in",
                "export",
                "export_file",
            ),
            make::chooser_row(
                "Bring in a file",
                "Gallery's own .json, or a .zip of photos from another phone",
                "import",
                "import_file",
            ),
        ],
    )]
}

/// What this app sends to Plenty Connect: only photos you send to your family.
pub fn kinds() -> Vec<(String, String, bool)> {
    vec![(
        "photos".into(),
        "Photos you send to your family (nothing is backed up)".into(),
        true,
    )]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_main_page_and_gallerys_pages() {
        let main = plenty_ui::settings::main(&app());
        let titles: Vec<String> = main
            .sections
            .iter()
            .flat_map(|s| s.rows.iter().map(|r| r.title().to_string()))
            .collect();
        let at = |t: &str| titles.iter().position(|x| x == t).unwrap_or(usize::MAX);
        assert!(at("Viewing photos") < at("Notifications"));
        assert!(at("Hidden folders") < at("Notifications"));
        assert_eq!(at("Backups"), usize::MAX);
        let t = tempfile::tempdir().unwrap();
        let mut kp = Kept::open_in(t.path()).unwrap();
        for id in [
            VIEWING, VIDEOS, EDITING, SHARING, FOLDERS, LEFT_OUT, EXTRA, HIDDEN, DETAILS, BUTTONS,
        ] {
            assert!(
                page(&kp, id, Allowed::default(), &[], "/s").is_some(),
                "{id}"
            );
        }
        assert!(set(&mut kp, k::COLUMNS, &Value::Int(9)).unwrap());
        assert_eq!(kp.number(k::COLUMNS), 6);
        assert!(set(&mut kp, "ext_1", &Value::Bool(true)).unwrap());
        assert_eq!(kp.number(k::EXTENDED_DETAILS), ext::DEFAULT | 1);
        assert!(set(&mut kp, "act_16", &Value::Bool(true)).unwrap());
        assert!(set(&mut kp, "act_32", &Value::Bool(true)).is_err());
        assert!(!set(&mut kp, "nonsense", &Value::Bool(true)).unwrap());
        // Sharing's second row shows only with the first on
        let p = page(&kp, SHARING, Allowed::default(), &[], "/s").unwrap();
        assert_eq!(p.sections[0].rows.len(), 4);
        set(&mut kp, k::SAVE_SHARED, &Value::Bool(false)).unwrap();
        let p = page(&kp, SHARING, Allowed::default(), &[], "/s").unwrap();
        assert_eq!(p.sections[0].rows.len(), 3);
        let h = page(&kp, HIDDEN, Allowed::default(), &["/s/Secret".into()], "/s").unwrap();
        assert_eq!(h.sections[1].rows[0].title(), "Secret");
    }

    #[test]
    fn limited_photo_access_says_some_photos_only() {
        let value = |a: Allowed| {
            let p = permissions(a);
            p.sections
                .iter()
                .flat_map(|s| s.rows.iter())
                .find_map(|r| match r.base() {
                    Row::Action {
                        id: "media", value, ..
                    } => value.clone(),
                    _ => None,
                })
        };
        let all = value(Allowed {
            media: true,
            ..Allowed::default()
        });
        assert_ne!(all.as_deref(), Some("Some photos only"));
        let some = value(Allowed {
            media: true,
            media_some: true,
            ..Allowed::default()
        });
        assert_eq!(some.as_deref(), Some("Some photos only"));
        let p = permissions(Allowed {
            media: true,
            media_some: true,
            ..Allowed::default()
        });
        let line = p
            .sections
            .iter()
            .flat_map(|s| s.rows.iter())
            .find_map(|r| match r {
                Row::Lined { line, row }
                    if matches!(row.base(), Row::Action { id: "media", .. }) =>
                {
                    Some(line.clone())
                }
                _ => None,
            })
            .unwrap_or_default();
        assert!(line.contains("choose more"));
    }
}
