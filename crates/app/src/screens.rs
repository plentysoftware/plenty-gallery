//! Photos, Albums, Favourites, an album, picking several, the viewer, Share and Waiting for you (handover §5).

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;

use gallery::media::{Album, Medium};
use gallery::settings::{self as gk, action};
use gallery_logic::library::{self, ForNow, Grid};
use gallery_logic::{count, fill, w};
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};

use crate::{
    choose, confirm, go_back, hand_in, icon, image_of, menu, on, push, say, say_undo, show_bin,
    show_settings, take, ARow, ATile, AppPhone, GCell, GMemory, GRow, GalleryWindow, Pending,
    Place, SPerson, Thumbs, Ui, VButton, WCard,
};

/// The thumbnails' size (pixels on the short side).
const THUMB: u32 = 320;
/// The most thumbnails kept while the app is open.
const KEEP_THUMBS: usize = 1500;

/// What the grid and the other screens show now.
#[derive(Default)]
pub(crate) struct Shown {
    /// The search.
    pub query: String,
    /// The chip on Photos, Favourites and an album.
    pub chip: i64,
    /// Everything in the grid, in order.
    pub items: Vec<Medium>,
    /// Each grid row's places in `items` (empty for a heading).
    pub rows: Vec<Vec<usize>>,
    /// Each row's kind (0 heading, 1 photos, 2 memories, 3 the space at the end).
    pub kinds: Vec<i32>,
    /// The memories.
    pub memories: Vec<library::Remembered>,
    /// The grid's model, for thumbnails coming in.
    pub model: Option<Rc<VecModel<GRow>>>,
    /// The albums shown (and the bin's tile last).
    pub albums: Vec<Album>,
    /// The album on screen.
    pub album: String,
    /// Picked photos (paths) or albums (folders).
    pub picked: BTreeSet<String>,
    /// Picking albums rather than photos.
    pub picking_albums: bool,
    /// Picking for another app.
    pub for_app: bool,
    /// What's shown "for now".
    pub for_now: ForNow,
    /// The viewer's list and where it is.
    pub viewer: Vec<Medium>,
    /// The viewer's place.
    pub at: usize,
    /// The viewer was opened from the bin.
    pub from_bin: bool,
    /// The viewer's buttons (their bits).
    pub buttons: Vec<i64>,
    /// Thumbnails kept.
    pub thumbs: Thumbs,
    /// Thumbnails asked for.
    pub pending: Pending,
    /// The grid's width and columns, for which rows are on screen.
    pub width: f32,
    /// Photos across.
    pub cols: usize,
    /// The list needs reading again from the phone.
    pub relist: bool,
    /// The grid needs building again.
    pub dirty: bool,
    /// Share's photos.
    pub share: Vec<String>,
    /// Share's people.
    pub people: Vec<plenty_sync::parcels::Person>,
    /// Who's picked on Share.
    pub to: BTreeSet<usize>,
    /// Waiting for you's parcels.
    pub parcels: Vec<gallery_logic::connect::Parcel>,
    /// A video being played (to pick up where it left off).
    pub playing: String,
}

pub(crate) fn words(win: &GalleryWindow) {
    win.set_w_share(w("pg_share").into());
    win.set_w_favourite(w("gn_act_favourite").into());
    win.set_w_delete(w("pg_delete").into());
    win.set_w_end_picking(w("gn_end_picking").into());
    win.set_w_turn(w("gn_act_turn").into());
    win.set_w_details(w("gn_act_details").into());
    win.set_w_play(w("gn_play").into());
    win.set_w_live(w("pg_live").into());
    win.set_w_see_them(w("gn_see_them").into());
    win.set_w_turn_down(w("pg_parcel_turn_down").into());
    win.set_w_save(w("pg_parcel_save").into());
    win.set_s_family_label(w("pg_share_family").into());
    win.set_s_nearby_label(w("pg_share_nearby").into());
    win.set_s_qr(w("pg_share_qr").into());
    win.set_s_qr_info(w("pg_share_qr_info").into());
    win.set_s_other_label(w("pg_share_other").into());
    win.set_s_apps(w("pg_share_apps").into());
    win.set_s_apps_info(w("pg_share_apps_info").into());
    win.set_s_strip(w("gn_strip_location").into());
    win.set_w_empty(w("pg_parcel_nothing").into());
    win.set_w_note(w("gn_waiting_note").into());
    win.set_for_app_label(w("gn_use_these").into());
}

fn initials(name: &str) -> String {
    name.split_whitespace()
        .filter_map(|p| p.chars().next())
        .take(2)
        .collect::<String>()
        .to_uppercase()
}

fn spoken(m: &Medium, fav: bool) -> String {
    let mut s = if m.video {
        format!("{}, {}", w("gn_video"), m.length())
    } else {
        w("gn_photo")
    };
    s.push_str(&format!(", {}", m.name));
    if fav {
        s.push_str(&format!(", {}", w("gn_favourite_word")));
    }
    s
}

fn badge(m: &Medium) -> String {
    if m.video {
        m.length()
    } else if m.is_gif() {
        "GIF".into()
    } else {
        String::new()
    }
}

/// The grid's cells, from what's kept and the thumbnails at hand.
fn cell(st: &Ui, m: &Medium, fav: bool, names: bool) -> GCell {
    let thumb = st.g.thumbs.get(&m.path).cloned();
    GCell {
        has_thumb: thumb.is_some(),
        thumb: thumb.unwrap_or_default(),
        badge: badge(m).into(),
        fav,
        picked: st.g.picked.contains(&m.path),
        name: if names {
            m.name.clone().into()
        } else {
            SharedString::new()
        },
        spoken: spoken(m, fav).into(),
    }
}

/// Lists again from the phone when it's time (first time, coming back, after changes).
fn listed(st: &mut Ui, phone: &dyn AppPhone) {
    let stale = {
        let t = st.t();
        t.listed_at == 0
    };
    if stale || st.g.relist {
        st.g.relist = false;
        let mut t = st.t();
        library::refresh(&mut t, phone);
    }
}

/// Builds the grid's rows from a Grid.
fn set_grid(win: &GalleryWindow, st: &mut Ui, grid: Grid) {
    let (cols, names, fill_squares) = {
        let t = st.t();
        (
            usize::try_from(t.number(gk::COLUMNS))
                .unwrap_or(4)
                .clamp(2, 6),
            t.flag(gk::DISPLAY_FILE_NAMES),
            t.flag(gk::CROP_THUMBNAILS),
        )
    };
    st.g.cols = cols;
    st.g.items.clear();
    st.g.rows.clear();
    st.g.kinds.clear();
    let favs = st.t().favourites.clone();
    let mut rows: Vec<GRow> = Vec::new();
    if !grid.memories.is_empty() {
        rows.push(GRow {
            kind: 2,
            title: SharedString::new(),
            cells: ModelRc::default(),
        });
        st.g.rows.push(Vec::new());
        st.g.kinds.push(2);
    }
    for sec in &grid.sections {
        if !sec.heading.is_empty() {
            rows.push(GRow {
                kind: 0,
                title: sec.heading.clone().into(),
                cells: ModelRc::default(),
            });
            st.g.rows.push(Vec::new());
            st.g.kinds.push(0);
        }
        for chunk in sec.items.chunks(cols) {
            let mut idx = Vec::new();
            let mut cells = Vec::new();
            for m in chunk {
                idx.push(st.g.items.len());
                cells.push(cell(st, m, favs.contains(&m.path), names));
                st.g.items.push(m.clone());
            }
            // a short last row keeps squares the same size
            while cells.len() < cols {
                cells.push(GCell::default());
            }
            rows.push(GRow {
                kind: 1,
                title: SharedString::new(),
                cells: ModelRc::new(VecModel::from(cells)),
            });
            st.g.rows.push(idx);
            st.g.kinds.push(1);
        }
    }
    rows.push(GRow {
        kind: 3,
        title: SharedString::new(),
        cells: ModelRc::default(),
    });
    st.g.rows.push(Vec::new());
    st.g.kinds.push(3);
    let mems: Vec<GMemory> = grid
        .memories
        .iter()
        .map(|m| {
            let thumb = m.cover().and_then(|c| st.g.thumbs.get(&c.path).cloned());
            GMemory {
                title: m.title.clone().into(),
                has_thumb: thumb.is_some(),
                thumb: thumb.unwrap_or_default(),
            }
        })
        .collect();
    st.g.memories = grid.memories;
    let model = Rc::new(VecModel::from(rows));
    win.set_g_rows(ModelRc::from(model.clone()));
    win.set_g_memories(ModelRc::new(VecModel::from(mems)));
    win.set_g_fill(fill_squares);
    st.g.model = Some(model);
}

fn chips() -> Vec<String> {
    vec![w("gn_chip_all"), w("gn_chip_photos"), w("gn_chip_videos")]
}

/// The main screen for the tab on show.
pub(crate) fn show_main(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone) {
    st.g.dirty = true;
    refresh_grid(win, st, phone);
}

/// Shows the tabs' (or an album's) content again.
pub(crate) fn refresh_grid(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone) {
    listed(st, phone);
    let tab = win.get_tab();
    let in_album = win.get_screen() == 11;
    let allowed = phone.media_allowed();
    win.set_for_app(st.g.for_app);
    win.set_picking(!st.g.picked.is_empty() || (st.g.picking_albums && !st.g.picked.is_empty()));
    win.set_pick_albums(st.g.picking_albums);
    let q = st.g.query.clone();
    let chip = st.g.chip;
    let now = st.g.for_now;
    win.set_bare(false);
    if in_album {
        let folder = st.g.album.clone();
        let grid = library::album(&st.t(), phone, now, &folder, &q, chip);
        win.set_g_empty(
            if grid.is_empty() {
                w("gn_album_empty")
            } else {
                String::new()
            }
            .into(),
        );
        set_grid(win, st, grid);
        let title = win.get_al_title();
        win.set_search_hint(fill("gn_search_in", &[title.as_str()]).into());
        win.set_chips(crate::strings(chips()));
        win.set_has_sort(true);
    } else {
        match tab {
            1 => {
                win.set_main_title(w("gn_albums").into());
                win.set_search_hint(w("gn_search_albums").into());
                win.set_chips(crate::strings(Vec::new()));
                win.set_has_sort(true);
                show_albums(win, st, phone);
            }
            2 => {
                win.set_main_title(w("pg_favourites").into());
                win.set_search_hint(w("gn_search_favourites").into());
                win.set_chips(crate::strings(chips()));
                win.set_has_sort(false);
                let grid = library::favourites(&st.t(), phone, now, &q, chip);
                win.set_g_empty(
                    if grid.is_empty() {
                        w("gn_favourites_empty")
                    } else {
                        String::new()
                    }
                    .into(),
                );
                win.set_g_empty_button(SharedString::new());
                set_grid(win, st, grid);
            }
            _ => {
                win.set_main_title(w("gn_photos").into());
                win.set_search_hint(w("gn_search_photos").into());
                win.set_chips(crate::strings(chips()));
                win.set_has_sort(false);
                let grid = library::photos(&st.t(), phone, now, &q, chip);
                // nothing here at all: one line (and Allow), no search or chips (Standard §6.2)
                if !allowed || (grid.is_empty() && q.is_empty() && chip == 0) {
                    win.set_bare(true);
                    win.set_chips(crate::strings(Vec::new()));
                }
                if !allowed {
                    win.set_g_empty(w("gn_needs_access").into());
                    win.set_g_empty_button(w("gn_allow_access").into());
                } else if grid.is_empty() {
                    win.set_g_empty(
                        if q.is_empty() {
                            w("gn_photos_empty")
                        } else {
                            w("gn_nothing_found")
                        }
                        .into(),
                    );
                    win.set_g_empty_button(SharedString::new());
                } else {
                    win.set_g_empty(SharedString::new());
                }
                set_grid(win, st, grid);
                waiting_card(win, st);
            }
        }
    }
    win.set_chip(i32::try_from(chip).unwrap_or(0));
    update_pick_bar(win, st);
    st.g.dirty = false;
    let (y, h) = (0.0, 2000.0);
    want_thumbs(win, st, phone, y, h);
}

fn waiting_card(win: &GalleryWindow, st: &Ui) {
    let n = st.g.parcels.len();
    win.set_wc_shown(n > 0);
    win.set_wc_title(w("pg_parcel_waiting").into());
    if let Some(p) = st.g.parcels.first() {
        if n == 1 {
            win.set_wc_line(p.title().into());
        } else {
            let names: BTreeSet<&str> =
                st.g.parcels
                    .iter()
                    .map(|p| p.waiting.from_name.as_str())
                    .collect();
            let names: Vec<&str> = names.into_iter().collect();
            win.set_wc_line(fill("gn_sends_from", &[&n.to_string(), &names.join(" and ")]).into());
        }
    }
}

fn show_albums(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let q = st.g.query.clone();
    let list = library::albums(&st.t(), phone, st.g.for_now, &q);
    let use_bin = st.t().flag(gk::USE_RECYCLE_BIN);
    let bin_n = st.t().bin.len();
    st.g.albums = list;
    let mut tiles: Vec<ATile> =
        st.g.albums
            .iter()
            .map(|a| {
                let thumb = st.g.thumbs.get(&a.cover).cloned();
                ATile {
                    name: a.name.clone().into(),
                    line: count("pg_n_items", a.count as i64).into(),
                    has_thumb: thumb.is_some(),
                    thumb: thumb.unwrap_or_default(),
                    bin: false,
                    pinned: a.pinned,
                    picked: st.g.picked.contains(&a.path),
                }
            })
            .collect();
    if use_bin && q.is_empty() {
        tiles.push(ATile {
            name: w("pg_recycle_bin").into(),
            line: count("pg_n_items", bin_n as i64).into(),
            thumb: slint::Image::default(),
            has_thumb: false,
            bin: true,
            pinned: false,
            picked: false,
        });
    }
    let rows: Vec<ARow> = tiles
        .chunks(2)
        .map(|c| ARow {
            tiles: ModelRc::new(VecModel::from(c.to_vec())),
        })
        .collect();
    win.set_a_empty(
        if rows.is_empty() {
            w("gn_photos_empty")
        } else {
            String::new()
        }
        .into(),
    );
    win.set_a_rows(ModelRc::new(VecModel::from(rows)));
    // the covers' thumbnails
    let wanted: Vec<(String, i64, bool)> =
        st.g.albums
            .iter()
            .filter(|a| !st.g.thumbs.contains_key(&a.cover) && !st.g.pending.contains(&a.cover))
            .filter_map(|a| {
                let t = st.t();
                t.media
                    .iter()
                    .find(|m| m.path == a.cover)
                    .map(|m| (m.path.clone(), m.id, m.video))
            })
            .collect();
    ask_thumbs(win, st, phone, wanted);
}

/// Which rows are on screen (from the scroll), and their thumbnails asked for.
pub(crate) fn want_thumbs(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone, y: f32, h: f32) {
    let cols = st.g.cols.max(1) as f32;
    let width = if st.g.width > 0.0 { st.g.width } else { 400.0 };
    let row_h = width / cols;
    let (from, to) = (y - h, y + 2.0 * h);
    let mut at = 0.0f32;
    let mut wanted = Vec::new();
    let mut mems = Vec::new();
    for (i, kind) in st.g.kinds.iter().enumerate() {
        let hgt = match kind {
            0 => 40.0,
            1 => row_h,
            2 => 196.0,
            _ => 0.0,
        };
        if at + hgt >= from && at <= to {
            if *kind == 2 {
                mems =
                    st.g.memories
                        .iter()
                        .filter_map(|m| m.cover().cloned())
                        .collect();
            }
            for idx in st.g.rows.get(i).cloned().unwrap_or_default() {
                if let Some(m) = st.g.items.get(idx) {
                    if !st.g.thumbs.contains_key(&m.path) && !st.g.pending.contains(&m.path) {
                        wanted.push((m.path.clone(), m.id, m.video));
                    }
                }
            }
        }
        at += hgt;
        if at > to {
            break;
        }
    }
    for m in mems {
        if !st.g.thumbs.contains_key(&m.path) && !st.g.pending.contains(&m.path) {
            wanted.push((m.path.clone(), m.id, m.video));
        }
    }
    ask_thumbs(win, st, phone, wanted);
}

thread_local! {
    /// Thumbnails decoded away from the screen, waiting to be shown.
    static THUMBS_IN: RefCell<Vec<(String, Option<crate::Decoded>)>> = const { RefCell::new(Vec::new()) };
    /// The viewer's picture, decoded away from the screen.
    static PICTURE_IN: RefCell<Option<(String, Option<crate::Decoded>)>> = const { RefCell::new(None) };
}

fn ask_thumbs(
    win: &GalleryWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    wanted: Vec<(String, i64, bool)>,
) {
    if wanted.is_empty() {
        return;
    }
    for (p, _, _) in &wanted {
        st.g.pending.insert(p.clone());
    }
    let weak = win.as_weak();
    phone.thumbs(
        wanted,
        THUMB,
        Box::new(move |path, jpeg| {
            let decoded = jpeg
                .as_deref()
                .and_then(|b| crate::decode_bytes(b, THUMB * 2))
                .or_else(|| {
                    if plenty_photo::kinds::is_video(&path) {
                        None
                    } else {
                        crate::decode_file(&path, THUMB)
                    }
                });
            let weak = weak.clone();
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(win) = weak.upgrade() {
                    THUMBS_IN.with(|t| t.borrow_mut().push((path, decoded)));
                    win.invoke_thumbs_ready();
                }
            });
        }),
    );
}

/// Thumbnails that came in: kept, and put in the grid (or the albums) where they belong.
fn thumbs_came(win: &GalleryWindow, st: &mut Ui) {
    let got: Vec<(String, Option<crate::Decoded>)> =
        THUMBS_IN.with(|t| std::mem::take(&mut *t.borrow_mut()));
    if got.is_empty() {
        return;
    }
    if st.g.thumbs.len() > KEEP_THUMBS {
        st.g.thumbs.clear();
    }
    let mut changed = BTreeSet::new();
    for (path, d) in got {
        st.g.pending.remove(&path);
        if let Some(d) = d {
            st.g.thumbs.insert(path.clone(), image_of(&d));
            changed.insert(path);
        }
    }
    if changed.is_empty() {
        return;
    }
    if let Some(model) = st.g.model.clone() {
        for (ri, idx) in st.g.rows.iter().enumerate() {
            if idx.iter().any(|i| {
                st.g.items
                    .get(*i)
                    .is_some_and(|m| changed.contains(&m.path))
            }) {
                if let Some(row) = model.row_data(ri) {
                    let mut cells: Vec<GCell> = row.cells.iter().collect();
                    for (ci, i) in idx.iter().enumerate() {
                        if let (Some(m), Some(c)) = (st.g.items.get(*i), cells.get_mut(ci)) {
                            if let Some(img) = st.g.thumbs.get(&m.path) {
                                c.thumb = img.clone();
                                c.has_thumb = true;
                            }
                        }
                    }
                    model.set_row_data(
                        ri,
                        GRow {
                            cells: ModelRc::new(VecModel::from(cells)),
                            ..row
                        },
                    );
                }
            }
        }
    }
    if !st.g.memories.is_empty() {
        let mems: Vec<GMemory> =
            st.g.memories
                .iter()
                .map(|m| {
                    let thumb = m.cover().and_then(|c| st.g.thumbs.get(&c.path).cloned());
                    GMemory {
                        title: m.title.clone().into(),
                        has_thumb: thumb.is_some(),
                        thumb: thumb.unwrap_or_default(),
                    }
                })
                .collect();
        win.set_g_memories(ModelRc::new(VecModel::from(mems)));
    }
    if win.get_screen() == 0 && win.get_tab() == 1 {
        let rows: Vec<ARow> = win
            .get_a_rows()
            .iter()
            .map(|r| {
                let tiles: Vec<ATile> = r.tiles.iter().collect();
                ARow {
                    tiles: ModelRc::new(VecModel::from(tiles)),
                }
            })
            .collect();
        let mut i = 0usize;
        let rows: Vec<ARow> = rows
            .into_iter()
            .map(|r| {
                let tiles: Vec<ATile> = r
                    .tiles
                    .iter()
                    .map(|mut t| {
                        if let Some(a) = st.g.albums.get(i) {
                            if let Some(img) = st.g.thumbs.get(&a.cover) {
                                t.thumb = img.clone();
                                t.has_thumb = true;
                            }
                        }
                        i += 1;
                        t
                    })
                    .collect();
                ARow {
                    tiles: ModelRc::new(VecModel::from(tiles)),
                }
            })
            .collect();
        win.set_a_rows(ModelRc::new(VecModel::from(rows)));
    }
}

fn update_pick_bar(win: &GalleryWindow, st: &Ui) {
    let n = st.g.picked.len();
    win.set_picking(n > 0);
    win.set_pick_count(fill("gn_n_picked", &[&n.to_string()]).into());
    let t = st.t();
    let favs = &t.favourites;
    win.set_pick_all_fav(n > 0 && st.g.picked.iter().all(|p| favs.contains(p)));
    win.set_pick_albums(st.g.picking_albums);
}

/// Opens an album.
pub(crate) fn open_album(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone, folder: &str) {
    push(st, Place::Album(folder.to_string()));
    show_album(win, st, phone, folder);
}

pub(crate) fn show_album(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone, folder: &str) {
    st.g.album = folder.to_string();
    st.g.query.clear();
    st.g.picked.clear();
    win.set_main_search(SharedString::new());
    win.set_al_title(folder.rsplit('/').next().unwrap_or(folder).into());
    win.set_screen(11);
    refresh_grid(win, st, phone);
}

/// The viewer through `list`, at `at`.
fn open_viewer(
    win: &GalleryWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    list: Vec<Medium>,
    at: usize,
    from_bin: bool,
) {
    st.g.viewer = list;
    st.g.at = at.min(st.g.viewer.len().saturating_sub(1));
    st.g.from_bin = from_bin;
    push(st, Place::Viewer);
    show_viewer(win, st, phone);
}

/// Opens one photo another app handed in.
pub(crate) fn view_one(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone, path: &str) {
    let name = path.rsplit('/').next().unwrap_or(path).to_string();
    let m = Medium {
        path: path.to_string(),
        name,
        video: plenty_photo::kinds::is_video(path),
        ..Default::default()
    };
    open_viewer(win, st, phone, vec![m], 0, false);
}

pub(crate) fn show_viewer(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(m) = st.g.viewer.get(st.g.at).cloned() else {
        go_back(win, st, phone);
        return;
    };
    let (black, hide_ui, show_details, ext_bits, bits, live_on) = {
        let t = st.t();
        (
            t.flag(gk::BLACK_BACKGROUND),
            t.flag(gk::HIDE_SYSTEM_UI),
            t.flag(gk::SHOW_EXTENDED_DETAILS),
            t.number(gk::EXTENDED_DETAILS),
            t.number(gk::VISIBLE_BOTTOM_ACTIONS),
            t.flag(gk::LIVE_PHOTOS),
        )
    };
    let fav = st.t().favourites.contains(&m.path);
    win.set_v_title(m.name.clone().into());
    win.set_v_black(black);
    win.set_v_bars(!hide_ui);
    win.set_v_zoom(1.0);
    win.set_v_ox(0.0);
    win.set_v_oy(0.0);
    {
        let t = st.t();
        win.set_v_can_zoom(t.flag(gk::ALLOW_ZOOMING_IMAGES));
        win.set_v_max_zoom(if t.flag(gk::ALLOW_ONE_TO_ONE_ZOOM) {
            8.0
        } else {
            4.0
        });
    }
    win.set_v_fav(fav);
    win.set_v_video(m.video);
    win.set_v_many(st.g.viewer.len() > 1);
    win.set_v_spoken(spoken(&m, fav).into());
    let live = !m.video && gallery::motion::find(std::path::Path::new(&m.path)).is_some();
    win.set_v_live(live);
    // the buttons under the photo
    let list: Vec<i64> = if st.g.from_bin {
        vec![-1, -2]
    } else {
        // Turning the screen isn't offered until the shell can hold the turn
        action::chosen(bits)
            .into_iter()
            .filter(|b| *b != action::ORIENTATION)
            .collect()
    };
    let buttons: Vec<VButton> = list
        .iter()
        .map(|b| match b {
            -1 => VButton {
                label: w("pg_bin_restore").into(),
                icon: icon("gn-bring-it-back"),
            },
            -2 => VButton {
                label: w("pg_bin_delete").into(),
                icon: icon("bin"),
            },
            _ => {
                let (_, key, ic) = action::ALL
                    .iter()
                    .find(|(x, _, _)| x == b)
                    .copied()
                    .unwrap_or((0, "", ""));
                let ic = if *b == action::FAVOURITE && fav {
                    "heart-filled"
                } else {
                    ic
                };
                let ic = match ic {
                    "delete" => "bin",
                    other => other,
                };
                VButton {
                    label: w(key).into(),
                    icon: icon(ic),
                }
            }
        })
        .collect();
    st.g.buttons = list;
    win.set_v_buttons(ModelRc::new(VecModel::from(buttons)));
    win.set_v_details_line(
        if show_details {
            details_line(&m, ext_bits, phone)
        } else {
            String::new()
        }
        .into(),
    );
    // the picture: the thumbnail at once, then the full one
    let quick = st.g.thumbs.get(&m.path).cloned();
    win.set_v_has_photo(quick.is_some());
    win.set_v_photo(quick.unwrap_or_default());
    win.set_screen(10);
    let weak = win.as_weak();
    let path = m.path.clone();
    let side = if st.t().flag(gk::SHOW_HIGHEST_QUALITY) {
        4096
    } else {
        2048
    };
    if m.video {
        let wanted = vec![(m.path.clone(), m.id, true)];
        ask_thumbs(win, st, phone, wanted);
    } else {
        phone.picture(
            &m.path,
            side,
            Box::new(move |d| {
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(win) = weak.upgrade() {
                        PICTURE_IN.with(|p| *p.borrow_mut() = Some((path, d)));
                        win.invoke_picture_ready();
                    }
                });
            }),
        );
    }
    // a live photo plays with Live (inline playing on open, with Play them when they open, is part B's)
    let _ = live_on;
    if m.video && st.t().flag(gk::AUTOPLAY_VIDEOS) {
        play_video(win, st, phone, &m);
    }
}

fn details_line(m: &Medium, bits: i64, phone: &dyn AppPhone) -> String {
    use gk::ext;
    let mut parts = Vec::new();
    let exif = std::fs::File::open(&m.path).ok().and_then(|f| {
        use std::io::Read;
        let mut head = vec![0u8; 256 * 1024];
        let n = f.take(256 * 1024).read(&mut head).ok()?;
        head.truncate(n);
        plenty_photo::exif::read(&head)
    });
    if bits & ext::NAME != 0 {
        parts.push(m.name.clone());
    }
    if bits & ext::PATH != 0 {
        parts.push(m.folder().to_string());
    }
    if bits & ext::SIZE != 0 {
        parts.push(gallery_logic::connect::size_words(m.size));
    }
    if bits & ext::RESOLUTION != 0 && m.width > 0 {
        parts.push(format!("{} × {}", m.width, m.height));
    }
    let tz = gallery_logic::phone::tz(phone);
    let today = gallery_logic::phone::today(phone);
    if bits & ext::LAST_MODIFIED != 0 && m.modified > 0 {
        parts.push(gallery::days::day_heading(
            gallery::days::day_of(m.modified, &tz),
            today,
        ));
    }
    // the date taken from Android's index, else from the photo's own EXIF (an index without one shows the
    // modified day above, as 0.20.4 did)
    let taken_day = if m.taken > 0 {
        Some(gallery::days::day_of(m.taken, &tz))
    } else {
        exif.as_ref()
            .and_then(|e| e.taken)
            .and_then(gallery::days::exif_day)
    };
    if bits & ext::DATE_TAKEN != 0 {
        if let Some(d) = taken_day {
            parts.push(gallery::days::day_heading(d, today));
        }
    }
    if let Some(e) = &exif {
        if bits & ext::CAMERA_MODEL != 0 {
            if let Some(c) = e.camera() {
                parts.push(c);
            }
        }
        if bits & ext::EXIF_PROPERTIES != 0 {
            if let Some(s) = e.settings_line() {
                parts.push(s);
            }
        }
        if bits & ext::GPS != 0 {
            if let Some((la, lo)) = e.place {
                parts.push(format!("{la:.4}, {lo:.4}"));
            }
        }
    }
    if bits & ext::DURATION != 0 && m.video {
        parts.push(m.length());
    }
    parts.join(" · ")
}

/// The full Details dialog.
fn show_details(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(m) = st.g.viewer.get(st.g.at).cloned() else {
        return;
    };
    let line = details_line(&m, 0xFFF, phone).replace(" · ", "\n");
    confirm(
        win,
        st,
        "",
        &w("gn_act_details"),
        &line,
        &w("ok"),
        "",
        false,
    );
}

fn picture_came(win: &GalleryWindow, st: &mut Ui) {
    let Some((path, d)) = PICTURE_IN.with(|p| p.borrow_mut().take()) else {
        return;
    };
    if st.g.viewer.get(st.g.at).map(|m| m.path.as_str()) != Some(path.as_str()) {
        return;
    }
    if let Some(d) = d {
        win.set_v_photo(image_of(&d));
        win.set_v_has_photo(true);
    }
}

fn play_video(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone, m: &Medium) {
    let (looping, remember, speed) = {
        let t = st.t();
        (
            t.flag(gk::LOOP_VIDEOS),
            t.flag(gk::REMEMBER_LAST_VIDEO_POSITION),
            t.setting(gk::PLAYBACK_SPEED)
                .and_then(|v| v.as_f64())
                .unwrap_or(1.0) as f32,
        )
    };
    let start = if remember {
        st.t()
            .state
            .settings
            .get(&format!("last_video_position_{}", m.path))
            .and_then(|v| v.as_i64())
            .unwrap_or(0)
    } else {
        0
    };
    st.g.playing = m.path.clone();
    let ok = phone.play(
        &m.path,
        &plenty_shell::media::Play {
            title: m.name.clone(),
            speed: speed.clamp(0.25, 4.0),
            looping,
            mute: false,
            start_ms: start,
        },
    );
    if !ok {
        say(win, Some(w("gn_cant_play")));
    }
}

fn play_live(st: &mut Ui, phone: &dyn AppPhone, m: &Medium, quiet: bool) {
    let Some(clip) = gallery::motion::find(std::path::Path::new(&m.path)) else {
        return;
    };
    let path = match clip {
        gallery::motion::Clip::Pair(p) => p.to_string_lossy().to_string(),
        gallery::motion::Clip::Inside { start, end } => {
            let Some(cache) = phone.cache_dir() else {
                return;
            };
            let dir = cache.join("motion");
            let _ = std::fs::create_dir_all(&dir);
            let name = format!("{:x}.mp4", fxhash(&m.path, m.modified));
            let out = dir.join(name);
            if std::fs::metadata(&out).map(|x| x.len()).ok() != Some(end - start)
                && copy_part(std::path::Path::new(&m.path), &out, start, end).is_err()
            {
                return;
            }
            out.to_string_lossy().to_string()
        }
    };
    st.g.playing = String::new();
    let _ = phone.play(
        &path,
        &plenty_shell::media::Play {
            title: m.name.clone(),
            speed: 1.0,
            looping: false,
            mute: quiet,
            start_ms: 0,
        },
    );
}

fn fxhash(s: &str, n: i64) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.bytes().chain(n.to_le_bytes()) {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

fn copy_part(
    src: &std::path::Path,
    out: &std::path::Path,
    start: u64,
    end: u64,
) -> std::io::Result<()> {
    use std::io::{Read, Seek, SeekFrom, Write};
    let mut f = std::fs::File::open(src)?;
    f.seek(SeekFrom::Start(start))?;
    let mut part = f.take(end.saturating_sub(start));
    let tmp = out.with_extension("part");
    let mut o = std::fs::File::create(&tmp)?;
    std::io::copy(&mut part, &mut o)?;
    o.flush()?;
    std::fs::rename(tmp, out)
}

/// Back from a video (or Android's photo permission): where it stopped is kept; a video that couldn't play says so.
pub(crate) fn came_back(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if st.g.playing.is_empty() {
        return;
    }
    let path = std::mem::take(&mut st.g.playing);
    let at = phone.last_position();
    if at < 0 {
        say(win, Some(w("gn_cant_play")));
        return;
    }
    let mut t = st.t();
    if t.flag(gk::REMEMBER_LAST_VIDEO_POSITION) {
        let _ = t.set(
            &format!("last_video_position_{path}"),
            serde_json::json!(at),
        );
    }
}

fn current(st: &Ui) -> Option<Medium> {
    st.g.viewer.get(st.g.at).cloned()
}

fn picked_paths(st: &Ui) -> Vec<String> {
    st.g.picked.iter().cloned().collect()
}

fn end_picking(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone) {
    st.g.picked.clear();
    st.g.picking_albums = false;
    refresh_grid(win, st, phone);
}

/// Deletes photos: to the bin with Undo (no question, family answer 36); with the bin off, asks once in red.
fn delete(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone, paths: Vec<String>) {
    if paths.is_empty() {
        return;
    }
    let use_bin = st.t().flag(gk::USE_RECYCLE_BIN);
    if !use_bin {
        st.g.share = paths.clone();
        confirm(
            win,
            st,
            "delete_for_good",
            &count("pg_delete_q", paths.len() as i64),
            &w("gn_cant_bring_back"),
            &w("pg_delete"),
            &w("cancel"),
            true,
        );
        return;
    }
    let r = {
        let mut t = st.t();
        gallery_logic::act::delete(&mut t, phone, &paths)
    };
    match r {
        Ok(d) => {
            let text = if d.explain {
                format!("{}. {}", d.message, w("gn_bin_explain_once"))
            } else {
                d.message.clone()
            };
            if d.binned.is_empty() {
                say(win, Some(text));
            } else {
                say_undo(win, st, &text, d.binned);
            }
        }
        Err(p) => say(win, Some(p.0)),
    }
    after_change(win, st, phone);
}

fn after_change(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone) {
    st.g.picked.clear();
    st.g.dirty = true;
    if win.get_screen() == 10 {
        // the viewer: the next one, or back when there's none
        let gone: Vec<String> =
            st.g.viewer
                .iter()
                .filter(|m| !std::path::Path::new(&m.path).exists())
                .map(|m| m.path.clone())
                .collect();
        st.g.viewer.retain(|m| !gone.contains(&m.path));
        if st.g.viewer.is_empty() {
            go_back(win, st, phone);
            return;
        }
        st.g.at = st.g.at.min(st.g.viewer.len() - 1);
        show_viewer(win, st, phone);
    } else {
        refresh_grid(win, st, phone);
    }
}

fn open_share(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone, paths: Vec<String>) {
    if paths.is_empty() {
        return;
    }
    let total: u64 = paths
        .iter()
        .filter_map(|p| std::fs::metadata(p).ok())
        .map(|m| m.len())
        .sum();
    let videos = paths
        .iter()
        .filter(|p| plenty_photo::kinds::is_video(p))
        .count();
    win.set_s_title(
        if paths.len() == 1 && videos == 1 {
            w("gn_share_a_video")
        } else {
            count("pg_share_n", paths.len() as i64)
        }
        .into(),
    );
    win.set_s_size(
        format!(
            "{} {}",
            fill(
                "pg_share_size",
                &[&gallery_logic::connect::size_words(total)]
            ),
            w("gn_nothing_shrunk")
        )
        .into(),
    );
    win.set_s_strip_on(st.t().flag(gk::STRIP_LOCATION));
    win.set_s_progress(SharedString::new());
    st.g.share = paths;
    st.g.to.clear();
    st.g.people.clear();
    push(st, Place::Share);
    win.set_screen(12);
    show_people(win, st);
    let joined = crate::Ui::joined(phone);
    win.set_s_joined(joined);
    if !joined {
        win.set_s_family_info(w("pg_share_not_joined").into());
        return;
    }
    win.set_s_family_info(w("pg_parcel_family_info").into());
    let (Some(c), k) = (phone.client(), st.k.clone()) else {
        return;
    };
    let weak = win.as_weak();
    let ph = phone.worker();
    std::thread::spawn(move || {
        let r = {
            let mut t = crate::kept::lock(&k);
            gallery_logic::connect::people(&mut t, ph.as_ref(), &c)
        };
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(win) = weak.upgrade() {
                PEOPLE_IN.with(|p| *p.borrow_mut() = Some(r));
                win.invoke_people_ready();
            }
        });
    });
}

thread_local! {
    static PEOPLE_IN: RefCell<Option<Result<Vec<plenty_sync::parcels::Person>, String>>> = const { RefCell::new(None) };
    static PARCELS_IN: RefCell<Option<Result<Vec<gallery_logic::connect::Parcel>, String>>> = const { RefCell::new(None) };
}

fn show_people(win: &GalleryWindow, st: &Ui) {
    let everyone = st.g.to.is_empty();
    let mut list = vec![SPerson {
        name: w("gn_everyone").into(),
        initials: "∗".into(),
        picked: everyone,
    }];
    for (i, p) in st.g.people.iter().enumerate() {
        list.push(SPerson {
            name: p.name.clone().into(),
            initials: initials(&p.name).into(),
            picked: st.g.to.contains(&i),
        });
    }
    win.set_s_people(ModelRc::new(VecModel::from(list)));
    let names: Vec<&str> =
        st.g.to
            .iter()
            .filter_map(|i| st.g.people.get(*i))
            .map(|p| p.name.as_str())
            .collect();
    win.set_s_send(
        if everyone {
            w("gn_send_everyone")
        } else {
            fill("gn_send_to", &[&names.join(", ")])
        }
        .into(),
    );
    win.set_s_can_send(!st.g.people.is_empty());
    let plain: Vec<&str> =
        st.g.people
            .iter()
            .filter(|p| p.keys.is_empty())
            .map(|p| p.name.as_str())
            .collect();
    win.set_s_family_note(
        if plain.is_empty() {
            String::new()
        } else {
            fill("pg_parcel_family_plain", &[&plain.join(", ")])
        }
        .into(),
    );
}

fn send_family(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(c) = phone.client() else { return };
    let to: Vec<plenty_sync::parcels::Person> = if st.g.to.is_empty() {
        st.g.people.clone()
    } else {
        st.g.to
            .iter()
            .filter_map(|i| st.g.people.get(*i).cloned())
            .collect()
    };
    // people whose Gallery has no inbox key yet get the older share (0.20.4's PhotoShares)
    let plain: Vec<String> = to
        .iter()
        .filter(|p| p.keys.is_empty())
        .map(|p| p.id.clone())
        .collect();
    let sealed: Vec<_> = to.into_iter().filter(|p| !p.keys.is_empty()).collect();
    if sealed.is_empty() && plain.is_empty() {
        say(win, Some(w("pg_share_nobody")));
        return;
    }
    let paths = st.g.share.clone();
    let strip = win.get_s_strip_on();
    let weak = win.as_weak();
    let ph = phone.worker();
    win.set_s_progress(fill("pg_parcel_sealing", &["0"]).into());
    std::thread::spawn(move || {
        let w2 = weak.clone();
        let progress = move |line: String| {
            let w3 = w2.clone();
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(win) = w3.upgrade() {
                    win.set_s_progress(line.into());
                }
            });
        };
        let mut problems: Vec<String> = Vec::new();
        if !sealed.is_empty() {
            let results =
                gallery_logic::connect::send(ph.as_ref(), &c, &paths, &sealed, strip, &progress);
            problems.extend(results.into_iter().filter_map(|(_, r)| r.err()));
        }
        if !plain.is_empty() {
            let line = |i: usize, n: usize| {
                progress(fill(
                    "pg_sending_n",
                    &[&(i + 1).min(n).to_string(), &n.to_string()],
                ));
            };
            if let Err(e) =
                gallery_logic::older::send(ph.as_ref(), &c, &paths, &plain, false, strip, &line)
            {
                problems.push(e);
            }
        }
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(win) = weak.upgrade() {
                if problems.is_empty() {
                    win.set_s_progress(w("gn_sent").into());
                } else {
                    win.set_s_progress(problems.join("\n").into());
                }
            }
        });
    });
}

fn send_nearby(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some((host, _)) = phone.nearby() else {
        say(win, Some(w("plenty_move_no_wifi")));
        return;
    };
    let strip = win.get_s_strip_on();
    let zip = match gallery_logic::connect::make_zip(phone, &st.g.share, strip) {
        Ok((zip, _)) => zip,
        Err(e) => {
            say(win, Some(e));
            return;
        }
    };
    let bytes = std::fs::read(&zip).unwrap_or_default();
    let _ = std::fs::remove_file(&zip);
    match plenty_backup::lan::send(&host, gallery_logic::APP, "Plenty Gallery", bytes) {
        Ok((offer, sender)) => {
            if let Some((wd, ht, px)) = plenty_ui::qr::rgba(&offer.link(), 6) {
                let buf =
                    slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(&px, wd, ht);
                win.set_qr(slint::Image::from_rgba8(buf));
            }
            win.set_qr_title(w("pg_share_qr").into());
            win.set_qr_label(w("pg_share_qr").into());
            win.set_qr_hint(w("gn_qr_hint").into());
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
                            win.set_message(w("gn_sent").into());
                        }
                    }
                });
            });
        }
        Err(_) => say(win, Some(w("plenty_move_no_wifi"))),
    }
}

/// Receive photos: scan the other phone's code, then they're fetched over the Wi-Fi into Pictures › Plenty Gallery ›
/// Received.
fn receive_nearby(win: &GalleryWindow, phone: &dyn AppPhone) {
    let w3 = win.as_weak();
    phone.scan_code(
        &w("gn_receive_prompt"),
        Box::new(move |code| {
            let Some(code) = code else { return };
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(win) = w3.upgrade() {
                    win.invoke_file_in(format!("receive:{code}").into());
                }
            });
        }),
    );
}

/// Waiting for you: opens and fetches the parcels.
pub(crate) fn open_waiting(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone) {
    push(st, Place::Waiting);
    show_waiting(win, st, phone);
    fetch_parcels(win, st, phone);
}

fn fetch_parcels(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(c) = phone.client().filter(|c| c.is_joined()) else {
        return;
    };
    let k = st.k.clone();
    let weak = win.as_weak();
    let ph = phone.worker();
    std::thread::spawn(move || {
        let r = {
            let mut t = crate::kept::lock(&k);
            gallery_logic::connect::waiting(&mut t, ph.as_ref(), &c)
        };
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(win) = weak.upgrade() {
                PARCELS_IN.with(|p| *p.borrow_mut() = Some(r));
                win.invoke_parcels_ready();
            }
        });
    });
}

pub(crate) fn show_waiting(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone) {
    win.set_wc_title(w("pg_parcel_waiting_title").into());
    let tz = gallery_logic::phone::tz(phone);
    let today = gallery_logic::phone::today(phone);
    let cards: Vec<WCard> =
        st.g.parcels
            .iter()
            .map(|p| {
                let day = gallery::days::day_of(p.waiting.sent, &tz);
                WCard {
                    from: fill("pg_parcel_from", &[&p.waiting.from_name]).into(),
                    initials: initials(&p.waiting.from_name).into(),
                    line: format!(
                        "{} · {} · {}",
                        gallery_logic::connect::counts_words(p.counts),
                        gallery_logic::connect::size_words(p.waiting.size),
                        gallery::days::day_heading(day, today)
                    )
                    .into(),
                }
            })
            .collect();
    win.set_w_cards(ModelRc::new(VecModel::from(cards)));
    win.set_screen(13);
}

fn save_parcel(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone, i: usize) {
    let (Some(p), Some(c)) = (st.g.parcels.get(i).cloned(), phone.client()) else {
        return;
    };
    let k = st.k.clone();
    let weak = win.as_weak();
    let ph = phone.worker();
    win.set_w_progress(w("pg_parcel_receiving").into());
    std::thread::spawn(move || {
        let w2 = weak.clone();
        let progress = move |pct: u32| {
            let w3 = w2.clone();
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(win) = w3.upgrade() {
                    win.set_w_progress(
                        fill("pg_parcel_receiving_pct", &[&pct.to_string()])
                            .replace("%%", "%")
                            .into(),
                    );
                }
            });
        };
        let r = {
            let mut t = crate::kept::lock(&k);
            gallery_logic::connect::receive(&mut t, ph.as_ref(), &c, &p, &progress)
        };
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(win) = weak.upgrade() {
                win.set_w_progress(
                    match r {
                        Ok(n) => fill("gn_saved_in_shared", &[&n.to_string()]),
                        Err(e) => e,
                    }
                    .into(),
                );
                win.invoke_tick();
            }
        });
    });
    st.g.parcels.remove(i);
    show_waiting(win, st, phone);
    st.g.relist = true;
}

/// The menus.
pub(crate) fn menu_picked(
    win: &GalleryWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    v: &str,
) {
    match (what, v) {
        ("main", "pick") => {
            say(win, Some(w("pg_hold_to_pick")));
        }
        ("main", "across") => {
            let now = st.t().number(gk::COLUMNS);
            choose(
                win,
                st,
                "across",
                &w("pg_columns"),
                (2..=6)
                    .map(|n| (n.to_string(), fill("gn_n_across", &[&n.to_string()])))
                    .collect(),
                &now.to_string(),
            );
        }
        ("main", "receive") => receive_nearby(win, phone),
        ("main", "waiting") => open_waiting(win, st, phone),
        ("main", "bin") => {
            push(st, Place::Bin);
            show_bin(win, st, phone);
            win.set_screen(5);
        }
        ("main", "again") => {
            st.g.relist = true;
            phone.scan(&[phone.storage_root()]);
            refresh_grid(win, st, phone);
        }
        ("main", "hidden_now") => {
            if !st.g.for_now.hidden && crate::extras::locked(win, st, 1, "hidden_now") {
                return;
            }
            st.g.for_now.hidden = !st.g.for_now.hidden;
            refresh_grid(win, st, phone);
        }
        ("main", "excluded_now") => {
            if !st.g.for_now.excluded && crate::extras::locked(win, st, 2, "excluded_now") {
                return;
            }
            st.g.for_now.excluded = !st.g.for_now.excluded;
            refresh_grid(win, st, phone);
        }
        ("main", "new_folder") => crate::ask_text(
            win,
            st,
            "new_folder",
            &w("gn_new_folder"),
            "",
            &w("gn_folder_name"),
            "",
            &w("gn_make"),
        ),
        ("album", "pick_all") | ("pick", "pick_all") => {
            if st.g.picking_albums {
                st.g.picked = st.g.albums.iter().map(|a| a.path.clone()).collect();
            } else {
                st.g.picked = st.g.items.iter().map(|m| m.path.clone()).collect();
            }
            refresh_grid(win, st, phone);
        }
        ("album", "names") => {
            let on = !st.t().flag(gk::DISPLAY_FILE_NAMES);
            let _ = st.t().set(gk::DISPLAY_FILE_NAMES, serde_json::json!(on));
            refresh_grid(win, st, phone);
        }
        ("album", "first") => {
            let folder = st.g.album.clone();
            let now = st
                .t()
                .setting(gk::DEFAULT_FOLDER)
                .and_then(|v| v.as_str().map(str::to_string));
            let v = if now.as_deref() == Some(folder.as_str()) {
                serde_json::json!("")
            } else {
                serde_json::json!(folder)
            };
            let _ = st.t().set(gk::DEFAULT_FOLDER, v);
        }
        ("album", "hidden_now") => {
            if !st.g.for_now.hidden && crate::extras::locked(win, st, 1, "hidden_now") {
                return;
            }
            st.g.for_now.hidden = !st.g.for_now.hidden;
            refresh_grid(win, st, phone);
        }
        ("album", "slideshow") => crate::extras::ask_slideshow(win, st, false),
        ("album", "shortcut") => {
            let folder = st.g.album.clone();
            crate::extras::shortcut(win, phone, &folder, true);
        }
        ("pick", other) | ("viewer", other) => {
            let paths = if what == "viewer" {
                current(st).map(|m| vec![m.path]).unwrap_or_default()
            } else {
                picked_paths(st)
            };
            photo_action(win, st, phone, other, paths);
        }
        _ => {}
    }
}

/// What a photo action does, from picking's ⋮, the viewer's ⋮ or its buttons.
fn photo_action(
    win: &GalleryWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    paths: Vec<String>,
) {
    match what {
        "copy" | "move" => {
            st.g.share = paths;
            let folders: Vec<(String, String)> = st.g.albums_or_folders(st, phone);
            choose(
                win,
                st,
                what,
                &w(if what == "copy" {
                    "gn_act_copy"
                } else {
                    "gn_act_move"
                }),
                folders,
                "",
            );
        }
        "rename" => {
            if let Some(p) = paths.first() {
                st.g.share = vec![p.clone()];
                let name = p.rsplit('/').next().unwrap_or(p).to_string();
                crate::ask_text(
                    win,
                    st,
                    "rename",
                    &w("gn_act_rename"),
                    "",
                    &w("gn_new_name"),
                    &name,
                    &w("gn_act_rename"),
                );
            }
        }
        "hide" => {
            for f in paths
                .iter()
                .filter_map(|p| p.rsplit_once('/').map(|(d, _)| d.to_string()))
                .collect::<BTreeSet<_>>()
            {
                let _ = gallery_logic::act::hide_folder(phone, &f, true);
            }
            say(win, Some(w("gn_hidden_done")));
            after_change(win, st, phone);
        }
        "set_as" => {
            if let Some(p) = paths.first() {
                st.g.share = vec![p.clone()];
                choose(
                    win,
                    st,
                    "wallpaper",
                    &w("gn_act_set_as"),
                    vec![
                        ("1".into(), w("gn_home_screen")),
                        ("2".into(), w("gn_lock_screen")),
                        ("3".into(), w("gn_both")),
                    ],
                    "3",
                );
            }
        }
        "share" => open_share(win, st, phone, paths),
        "favourite" => {
            let r = {
                let mut t = st.t();
                gallery_logic::act::toggle_favourites(&mut t, phone, &paths)
            };
            say(win, r.ok());
            after_change(win, st, phone);
        }
        "delete" => delete(win, st, phone, paths),
        "details" => show_details(win, st, phone),
        "date" => {
            st.g.share = paths;
            st.date_for = "date".into();
            win.set_dp_title(w("gn_fix_date").into());
            let s = st.pdate.shown();
            win.set_dp_day(s.day.into());
            win.set_dp_month(s.month.into());
            win.set_dp_year(s.year.into());
            win.set_dp_words(s.words.into());
            win.set_dialog(21);
        }
        "open_with" => {
            if let Err(e) = phone.share_paths(&paths) {
                say(win, Some(e));
            }
        }
        "map" => {
            if let Some(p) = paths.first() {
                let place = std::fs::read(p)
                    .ok()
                    .and_then(|b| plenty_photo::exif::read(&b))
                    .and_then(|e| e.place);
                match place {
                    Some((la, lo)) => phone.open_link(&format!("geo:{la},{lo}?q={la},{lo}")),
                    None => say(win, Some(w("gn_no_place"))),
                }
            }
        }
        "slideshow" => crate::extras::ask_slideshow(win, st, true),
        "edit" => {
            if let Some(p) = paths.first() {
                if plenty_photo::kinds::is_video(p) {
                    crate::editor::open_video(win, st, phone, p);
                } else {
                    crate::editor::open(win, st, phone, p);
                }
            }
        }
        "resize" => {
            if let Some(p) = paths.first().filter(|p| !plenty_photo::kinds::is_video(p)) {
                crate::extras::ask_resize(win, st, p);
            }
        }
        "print" => {
            if let Some(p) = paths.first().filter(|p| !plenty_photo::kinds::is_video(p)) {
                crate::extras::print(win, phone, p);
            }
        }
        "turn" => {
            if let Some(p) = paths.first().filter(|p| !plenty_photo::kinds::is_video(p)) {
                crate::extras::ask_turn(win, st, p);
            }
        }
        "shortcut" => {
            if let Some(p) = paths.first() {
                crate::extras::shortcut(win, phone, p, false);
            }
        }
        // Turning the screen needs the shell to hold the screen's turn (held, STATUS)
        _ => {}
    }
}

impl Shown {
    /// The folders a photo can be copied or moved to: every album's folder, and Pictures.
    fn albums_or_folders(&self, st: &Ui, phone: &dyn AppPhone) -> Vec<(String, String)> {
        let mut list: Vec<(String, String)> = library::albums(&st.t(), phone, self.for_now, "")
            .into_iter()
            .map(|a| (a.path.clone(), a.name))
            .collect();
        let pics = format!("{}/Pictures", phone.storage_root());
        if !list.iter().any(|(p, _)| *p == pics) {
            list.push((pics, "Pictures".into()));
        }
        list
    }
}

/// A choice made.
pub(crate) fn chose(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone, what: &str, v: &str) {
    if crate::extras::chose(win, st, phone, what, v)
        || crate::othersync::chose(win, st, phone, what, v)
    {
        return;
    }
    match what {
        "across" => {
            if let Ok(n) = v.parse::<i64>() {
                let _ = st.t().set(gk::COLUMNS, serde_json::json!(n));
                refresh_grid(win, st, phone);
            }
        }
        "copy" | "move" => {
            let paths = std::mem::take(&mut st.g.share);
            let r = {
                let mut t = st.t();
                gallery_logic::act::copy_to(&mut t, phone, &paths, v, what == "move")
            };
            match r {
                Ok(n) => say(
                    win,
                    Some(count(
                        if what == "move" {
                            "gn_moved_n"
                        } else {
                            "gn_copied_n"
                        },
                        n as i64,
                    )),
                ),
                Err(p) => say(win, Some(p.0)),
            }
            st.g.relist = true;
            after_change(win, st, phone);
        }
        "wallpaper" => {
            if let (Some(p), Ok(which)) = (st.g.share.first().cloned(), v.parse::<i32>()) {
                say(
                    win,
                    Some(w(if phone.wallpaper(&p, which) {
                        "gn_wallpaper_set"
                    } else {
                        "gn_wallpaper_failed"
                    })),
                );
            }
        }
        "sort_albums" => {
            if let Ok(n) = v.parse::<i64>() {
                let _ = st.t().set(gk::DIRECTORY_SORT_ORDER, serde_json::json!(n));
                refresh_grid(win, st, phone);
            }
        }
        "sort_album" => {
            if let Ok(n) = v.parse::<i64>() {
                let key = format!("{}{}", gk::SORT_FOLDER_PREFIX, st.g.album);
                let _ = st.t().set(&key, serde_json::json!(n));
                refresh_grid(win, st, phone);
            }
        }
        "hide_folder" => {
            let _ = gallery_logic::act::hide_folder(phone, v, true);
            st.g.relist = true;
            show_settings(win, st, phone);
        }
        "leave_out" => {
            let _ = gallery_logic::act::leave_out(&mut st.t(), v, true);
            show_settings(win, st, phone);
        }
        _ => {}
    }
}

fn sort_options() -> Vec<(String, String)> {
    use gk::sort;
    vec![
        (
            (sort::DATE_MODIFIED | sort::DESCENDING).to_string(),
            w("gn_sort_newest"),
        ),
        (sort::DATE_MODIFIED.to_string(), w("gn_sort_oldest")),
        (
            (sort::DATE_TAKEN | sort::DESCENDING).to_string(),
            w("gn_sort_taken_newest"),
        ),
        (sort::DATE_TAKEN.to_string(), w("gn_sort_taken_oldest")),
        (
            (sort::NAME | sort::NUMERIC).to_string(),
            w("gn_sort_name_az"),
        ),
        (
            (sort::NAME | sort::NUMERIC | sort::DESCENDING).to_string(),
            w("gn_sort_name_za"),
        ),
        (
            (sort::SIZE | sort::DESCENDING).to_string(),
            w("gn_sort_biggest"),
        ),
        (sort::SIZE.to_string(), w("gn_sort_smallest")),
    ]
}

/// Words given in a dialog.
pub(crate) fn text_done(
    win: &GalleryWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    text: &str,
) {
    if crate::extras::text_done(win, st, phone, what, text) {
        return;
    }
    match what {
        "rename" => {
            let Some(p) = st.g.share.first().cloned() else {
                return;
            };
            let r = {
                let mut t = st.t();
                gallery_logic::act::rename(&mut t, phone, &p, text)
            };
            match r {
                Ok(to) => {
                    if let Some(m) = st.g.viewer.get_mut(st.g.at) {
                        if m.path == p {
                            m.name = to.rsplit('/').next().unwrap_or(&to).to_string();
                            m.path = to;
                        }
                    }
                    after_change(win, st, phone);
                }
                Err(e) => say(win, Some(e.0)),
            }
        }
        "new_folder" => {
            let name = gallery::pack::safe(text.trim(), "");
            if name.is_empty() {
                return;
            }
            let dir = format!("{}/Pictures/{name}", phone.storage_root());
            let _ = std::fs::create_dir_all(&dir);
            say(win, Some(w("gn_folder_made")));
        }
        "extra_folder" => {
            let p = text.trim();
            if p.starts_with('/') {
                let _ = gallery_logic::act::extra_folder(&mut st.t(), p, true);
                st.g.relist = true;
            }
            show_settings(win, st, phone);
        }
        _ => {}
    }
}

/// A date picked (Fix the date taken).
pub(crate) fn date_picked(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone, what: &str) {
    if what != "date" {
        return;
    }
    let tz = gallery_logic::phone::tz(phone);
    let ms = jiff::civil::date(
        st.pdate.year as i16,
        st.pdate.month as i8,
        st.pdate.day as i8,
    )
    .at(12, 0, 0, 0)
    .to_zoned(tz)
    .map(|z| z.timestamp().as_millisecond())
    .unwrap_or_else(|_| phone.now());
    let paths = std::mem::take(&mut st.g.share);
    {
        let mut t = st.t();
        for p in &paths {
            let _ = t.set_date(p, ms, phone.now());
        }
    }
    st.g.relist = true;
    after_change(win, st, phone);
}

/// Confirmed: Gallery's own. Whether it was.
pub(crate) fn confirmed(
    win: &GalleryWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
) -> bool {
    match what {
        "delete_for_good" => {
            let paths = std::mem::take(&mut st.g.share);
            let r = {
                let mut t = st.t();
                gallery_logic::act::delete(&mut t, phone, &paths)
            };
            say(win, r.ok().map(|d| d.message));
            after_change(win, st, phone);
            true
        }
        "bin_delete_one" => {
            if let Some(m) = current(st) {
                let from = m.path.clone();
                let mut t = st.t();
                let _ = gallery_logic::act::delete_for_good(&mut t, phone, &[from]);
            }
            go_back(win, st, phone);
            true
        }
        _ => false,
    }
}

/// Gallery's own Settings actions. Whether it was one.
pub(crate) fn settings_action(
    win: &GalleryWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    id: &str,
) -> bool {
    match id {
        "export_file" => {
            let (name, bytes) = gallery_logic::data::export_file(&st.t(), phone);
            crate::save_then_say(
                win,
                phone,
                &name,
                "application/json",
                bytes,
                &w("plenty_settings_saved"),
            );
        }
        "import_file" => {
            let w3 = win.as_weak();
            phone.pick_file(
                "*/*",
                Box::new(move |got| {
                    if let Some(got) = got {
                        hand_in(&w3, "import:", vec![got]);
                    }
                }),
            );
        }
        "where_shared" => say(win, Some(w("gn_in_shared_with_me"))),
        "add_left_out" | "add_hidden" => {
            let folders = st.g.albums_or_folders(st, phone);
            let what = if id == "add_left_out" {
                "leave_out"
            } else {
                "hide_folder"
            };
            choose(win, st, what, &w("gn_pick_folder"), folders, "");
        }
        "add_extra" => crate::ask_text(
            win,
            st,
            "extra_folder",
            &w("gn_add_extra"),
            &w("gn_add_extra_line"),
            &w("gn_folder_path"),
            &phone.storage_root(),
            &w("gn_add"),
        ),
        _ => {
            if let Some(n) = id
                .strip_prefix("folder_")
                .and_then(|n| n.parse::<usize>().ok())
            {
                let page = st.nav.stack.last().cloned().unwrap_or_default();
                let mut t = st.t();
                match page.as_str() {
                    gallery_logic::pages::LEFT_OUT => {
                        if let Some(f) = t.paths(gk::EXCLUDED_FOLDERS).get(n).cloned() {
                            let _ = gallery_logic::act::leave_out(&mut t, &f, false);
                        }
                    }
                    gallery_logic::pages::EXTRA => {
                        if let Some(f) = t.paths(gk::INCLUDED_FOLDERS).get(n).cloned() {
                            let _ = gallery_logic::act::extra_folder(&mut t, &f, false);
                        }
                    }
                    gallery_logic::pages::HIDDEN => {
                        let paths: Vec<String> = t.media.iter().map(|m| m.path.clone()).collect();
                        let hidden = library::hidden_folders(&paths, &phone.storage_root());
                        if let Some(f) = hidden.get(n) {
                            let _ = gallery_logic::act::hide_folder(phone, f, false);
                        }
                    }
                    _ => {}
                }
                drop(t);
                st.g.relist = true;
                return true;
            }
            return false;
        }
    }
    true
}

/// A file or code handed back.
pub(crate) fn file_in(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone, tag: &str) {
    // Transfer between devices' From a file and Scan another device's code
    if tag == "move:" {
        if let Some(f) = crate::taken_in().into_iter().next() {
            crate::transfer::taken(win, st, phone, f.bytes);
        }
        return;
    }
    if tag == "import:" || tag == "first:" {
        let got = crate::taken_in();
        let Some(f) = got.into_iter().next() else {
            return;
        };
        let r = {
            let mut t = st.t();
            gallery_logic::data::import(&mut t, phone, &f.bytes)
        };
        say(win, Some(r.unwrap_or_else(|e| e.0)));
        if tag == "first:" {
            {
                let mut t = st.t();
                t.state.welcomed = true;
                let _ = t.save_state();
            }
            crate::to_tabs(win, st, phone, 0);
        }
        st.g.relist = true;
        return;
    }
    if let Some(code) = tag.strip_prefix("receive:") {
        let Some(offer) = plenty_backup::lan::Offer::parse(code) else {
            say(win, Some(w("gn_not_a_send")));
            return;
        };
        let Some(cache) = phone.cache_dir() else {
            return;
        };
        let _ = std::fs::create_dir_all(&cache);
        let tmp = cache.join("received.zip");
        let got = std::fs::File::create(&tmp)
            .map_err(|_| ())
            .and_then(|mut f| plenty_backup::lan::receive(&offer, &mut f).map_err(|_| ()));
        let r = match got {
            Ok(()) => gallery_logic::connect::save_zip(
                phone,
                &tmp,
                gallery_logic::connect::RECEIVED,
                gallery::pack::MAX_ZIP_FILES,
            ),
            Err(()) => Err(w("plenty_move_no_wifi")),
        };
        let _ = std::fs::remove_file(&tmp);
        say(
            win,
            Some(match r {
                Ok(0) => w("pg_import_nothing"),
                Ok(n) => count("pg_received_n", n as i64),
                Err(e) => e,
            }),
        );
        st.g.relist = true;
        refresh_grid(win, st, phone);
    }
}

fn grid_item(st: &Ui, r: i32, c: i32) -> Option<Medium> {
    let row = st.g.rows.get(usize::try_from(r).ok()?)?;
    let i = *row.get(usize::try_from(c).ok()?)?;
    st.g.items.get(i).cloned()
}

fn grid_index(st: &Ui, r: i32, c: i32) -> Option<usize> {
    let row = st.g.rows.get(usize::try_from(r).ok()?)?;
    row.get(usize::try_from(c).ok()?).copied()
}

fn album_at(r: i32, c: i32) -> Option<usize> {
    let i = usize::try_from(r).ok()? * 2 + usize::try_from(c).ok()?;
    Some(i)
}

pub(crate) fn wire(win: &GalleryWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    on!(win, st, phone, on_tab_chosen, |_i| {
        let mut s = take!(st);
        s.g.query.clear();
        s.g.picked.clear();
        s.g.picking_albums = false;
        win.set_main_search(SharedString::new());
        win.set_g_scroll(0.0);
        refresh_grid(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_main_searched, |q| {
        let mut s = take!(st);
        s.g.query = q.to_string();
        refresh_grid(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_chip_chosen, |i| {
        let mut s = take!(st);
        s.g.chip = i64::from(i);
        let _ = s.t().set(gk::CHIP, serde_json::json!(i));
        refresh_grid(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_g_scrolled, |y, h, wd| {
        let mut s = take!(st);
        s.g.width = wd;
        want_thumbs(&win, &mut s, phone.as_ref(), y, h);
    });
    on!(win, st, phone, on_thumbs_ready, || {
        let mut s = take!(st);
        thumbs_came(&win, &mut s);
    });
    on!(win, st, phone, on_picture_ready, || {
        let mut s = take!(st);
        picture_came(&win, &mut s);
    });
    on!(win, st, phone, on_g_tapped, |r, c| {
        let mut s = take!(st);
        let Some(m) = grid_item(&s, r, c) else { return };
        if !s.g.picked.is_empty() || s.g.for_app {
            if !s.g.picked.remove(&m.path) {
                s.g.picked.insert(m.path.clone());
            }
            refresh_grid(&win, &mut s, phone.as_ref());
            return;
        }
        let at = grid_index(&s, r, c).unwrap_or(0);
        let list = s.g.items.clone();
        open_viewer(&win, &mut s, phone.as_ref(), list, at, false);
    });
    on!(win, st, phone, on_g_held, |r, c| {
        let mut s = take!(st);
        let Some(m) = grid_item(&s, r, c) else { return };
        s.g.picking_albums = false;
        s.g.picked.insert(m.path);
        refresh_grid(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_g_memory, |i| {
        let mut s = take!(st);
        let Some(mem) =
            s.g.memories
                .get(usize::try_from(i).unwrap_or(usize::MAX))
                .cloned()
        else {
            return;
        };
        open_viewer(&win, &mut s, phone.as_ref(), mem.items, 0, false);
    });
    on!(win, st, phone, on_g_empty_pressed, || {
        // Allow access: Android's own question the first time (all photos, or limited access to some); when it's
        // been refused and Android won't ask again, Android's page for Gallery, where it can be allowed
        static ASKED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        if ASKED.swap(true, std::sync::atomic::Ordering::Relaxed) && !phone.allowed().media {
            phone.open_system("app");
        } else {
            phone.ask("media");
        }
    });
    on!(win, st, phone, on_wc_tapped, || {
        let mut s = take!(st);
        open_waiting(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_a_tapped, |r, c| {
        let mut s = take!(st);
        let Some(i) = album_at(r, c) else { return };
        if let Some(a) = s.g.albums.get(i).cloned() {
            if s.g.picking_albums && !s.g.picked.is_empty() {
                if !s.g.picked.remove(&a.path) {
                    s.g.picked.insert(a.path);
                }
                refresh_grid(&win, &mut s, phone.as_ref());
                return;
            }
            open_album(&win, &mut s, phone.as_ref(), &a.path);
        } else {
            push(&mut s, Place::Bin);
            show_bin(&win, &s, phone.as_ref());
            win.set_screen(5);
        }
    });
    on!(win, st, phone, on_a_held, |r, c| {
        let mut s = take!(st);
        let Some(i) = album_at(r, c) else { return };
        if let Some(a) = s.g.albums.get(i).cloned() {
            s.g.picking_albums = true;
            s.g.picked.insert(a.path);
            refresh_grid(&win, &mut s, phone.as_ref());
        }
    });
    on!(win, st, phone, on_pick_ended, || {
        let mut s = take!(st);
        end_picking(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_pick_share, || {
        let mut s = take!(st);
        let paths = picked_paths(&s);
        open_share(&win, &mut s, phone.as_ref(), paths);
    });
    on!(win, st, phone, on_pick_favourite, || {
        let mut s = take!(st);
        let paths = picked_paths(&s);
        photo_action(&win, &mut s, phone.as_ref(), "favourite", paths);
    });
    on!(win, st, phone, on_pick_delete, || {
        let mut s = take!(st);
        let paths: Vec<String> = if s.g.picking_albums {
            let folders = s.g.picked.clone();
            s.t()
                .media
                .iter()
                .filter(|m| folders.contains(m.folder()))
                .map(|m| m.path.clone())
                .collect()
        } else {
            picked_paths(&s)
        };
        delete(&win, &mut s, phone.as_ref(), paths);
    });
    on!(win, st, phone, on_pick_more, || {
        let mut s = take!(st);
        let one = s.g.picked.len() == 1;
        let mut items = vec![
            (w("gn_act_copy"), "copy".to_string(), false),
            (w("gn_act_move"), "move".into(), false),
        ];
        if one {
            items.push((w("gn_act_rename"), "rename".into(), false));
            items.push((w("gn_act_set_as"), "set_as".into(), false));
            items.push((w("gn_open_with"), "open_with".into(), false));
        }
        items.push((w("gn_act_hide"), "hide".into(), false));
        items.push((w("gn_fix_date"), "date".into(), false));
        items.push((w("gn_pick_all"), "pick_all".into(), false));
        menu(&win, &mut s, "pick", items);
    });
    on!(win, st, phone, on_for_app_pressed, || {
        let mut s = take!(st);
        let paths = picked_paths(&s);
        crate::doors::picked(&win, &mut s, phone.as_ref(), &paths);
    });
    on!(win, st, phone, on_more_tapped, || {
        let mut s = take!(st);
        if win.get_screen() == 11 {
            let names = s.t().flag(gk::DISPLAY_FILE_NAMES);
            let items = vec![
                (w("gn_act_slideshow"), "slideshow".to_string(), false),
                (
                    format!("{}{}", w("gn_show_names"), if names { " ✓" } else { "" }),
                    "names".into(),
                    false,
                ),
                (w("gn_open_first"), "first".into(), false),
                (w("gn_hidden_for_now"), "hidden_now".into(), false),
                (w("gn_act_shortcut"), "shortcut".into(), false),
                (w("gn_pick_all"), "pick_all".into(), false),
            ];
            menu(&win, &mut s, "album", items);
            return;
        }
        let mut items = Vec::new();
        if win.get_tab() == 1 {
            items.push((w("gn_new_folder"), "new_folder".to_string(), false));
            items.push((w("gn_hidden_for_now"), "hidden_now".into(), false));
            items.push((w("gn_excluded_for_now"), "excluded_now".into(), false));
        } else {
            items.push((w("gn_pick_several"), "pick".to_string(), false));
            let n = s.t().number(gk::COLUMNS);
            items.push((
                fill("gn_photos_across_n", &[&n.to_string()]),
                "across".into(),
                false,
            ));
            items.push((w("gn_receive_photos"), "receive".into(), false));
            if crate::Ui::joined(phone.as_ref()) {
                items.push((w("pg_parcel_waiting"), "waiting".into(), false));
            }
            if s.t().flag(gk::USE_RECYCLE_BIN) {
                items.push((w("pg_recycle_bin"), "bin".into(), false));
            }
        }
        items.push((w("gn_look_again"), "again".into(), false));
        menu(&win, &mut s, "main", items);
    });
    on!(win, st, phone, on_sort_tapped, || {
        let mut s = take!(st);
        if win.get_screen() == 11 {
            let (now, _) = library::album_order(&s.t(), &s.g.album.clone());
            choose(
                &win,
                &mut s,
                "sort_album",
                &w("gn_sort_by"),
                sort_options(),
                &now.to_string(),
            );
        } else {
            let now = s.t().number(gk::DIRECTORY_SORT_ORDER);
            choose(
                &win,
                &mut s,
                "sort_albums",
                &w("gn_sort_by"),
                sort_options(),
                &now.to_string(),
            );
        }
    });
    on!(win, st, phone, on_al_back, || {
        let mut s = take!(st);
        go_back(&win, &mut s, phone.as_ref());
    });
    // the viewer
    on!(win, st, phone, on_v_back, || {
        let mut s = take!(st);
        go_back(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_v_step, |by| {
        let mut s = take!(st);
        let n = s.g.viewer.len();
        let at = s.g.at as i64 + i64::from(by);
        if at >= 0 && (at as usize) < n {
            s.g.at = at as usize;
            show_viewer(&win, &mut s, phone.as_ref());
        }
    });
    on!(win, st, phone, on_v_button, |i| {
        let mut s = take!(st);
        let Some(b) =
            s.g.buttons
                .get(usize::try_from(i).unwrap_or(usize::MAX))
                .copied()
        else {
            return;
        };
        let Some(m) = current(&s) else { return };
        match b {
            -1 => {
                let r = {
                    let mut t = s.t();
                    gallery_logic::act::bring_back(&mut t, phone.as_ref(), &m.path)
                };
                say(
                    &win,
                    Some(if matches!(r, Ok(true)) {
                        count("pg_bin_restored", 1)
                    } else {
                        w("plenty_bin_restore_failed")
                    }),
                );
                go_back(&win, &mut s, phone.as_ref());
            }
            -2 => confirm(
                &win,
                &mut s,
                "bin_delete_one",
                &count("pg_bin_delete_q", 1),
                &w("gn_cant_bring_back"),
                &w("pg_bin_delete"),
                &w("cancel"),
                true,
            ),
            _ => {
                let what = match b {
                    action::FAVOURITE => "favourite",
                    action::EDIT => "edit",
                    action::SHARE => "share",
                    action::DELETE => "delete",
                    action::ROTATE => "turn",
                    action::DETAILS => "details",
                    action::ORIENTATION => "orientation",
                    action::SLIDESHOW => "slideshow",
                    action::MAP => "map",
                    action::HIDE => "hide",
                    action::RENAME => "rename",
                    action::SET_AS => "set_as",
                    action::COPY => "copy",
                    action::MOVE => "move",
                    action::RESIZE => "resize",
                    _ => "",
                };
                photo_action(&win, &mut s, phone.as_ref(), what, vec![m.path]);
            }
        }
    });
    on!(win, st, phone, on_v_more, || {
        let mut s = take!(st);
        let items = vec![
            (w("gn_act_slideshow"), "slideshow".to_string(), false),
            (w("gn_act_copy"), "copy".into(), false),
            (w("gn_act_move"), "move".into(), false),
            (w("gn_act_rename"), "rename".into(), false),
            (w("gn_act_hide"), "hide".into(), false),
            (w("gn_act_set_as"), "set_as".into(), false),
            (w("gn_open_with"), "open_with".into(), false),
            (w("gn_act_shortcut"), "shortcut".into(), false),
            (w("gn_act_print"), "print".into(), false),
            (w("gn_act_resize"), "resize".into(), false),
            (w("gn_act_map"), "map".into(), false),
            (w("gn_fix_date"), "date".into(), false),
        ];
        menu(&win, &mut s, "viewer", items);
    });
    on!(win, st, phone, on_v_turn, || {
        let mut s = take!(st);
        if let Some(m) = current(&s).filter(|m| !m.video) {
            crate::extras::ask_turn(&win, &mut s, &m.path);
        }
    });
    on!(win, st, phone, on_v_details, || {
        let mut s = take!(st);
        show_details(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_v_play, || {
        let mut s = take!(st);
        if let Some(m) = current(&s) {
            play_video(&win, &mut s, phone.as_ref(), &m);
        }
    });
    on!(win, st, phone, on_v_live_pressed, || {
        let mut s = take!(st);
        if let Some(m) = current(&s) {
            play_live(&mut s, phone.as_ref(), &m, false);
        }
    });
    // share
    on!(win, st, phone, on_s_back, || {
        let mut s = take!(st);
        go_back(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_s_person, |i| {
        let mut s = take!(st);
        if i == 0 {
            s.g.to.clear();
        } else if let Ok(p) = usize::try_from(i - 1) {
            if !s.g.to.remove(&p) {
                s.g.to.insert(p);
            }
        }
        show_people(&win, &s);
    });
    on!(win, st, phone, on_s_send_pressed, || {
        let mut s = take!(st);
        send_family(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_s_qr_pressed, || {
        let mut s = take!(st);
        send_nearby(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_s_apps_pressed, || {
        let s = take!(st);
        let strip = win.get_s_strip_on();
        let paths: Vec<String> = if strip {
            s.g.share
                .iter()
                .map(|p| stripped_copy(phone.as_ref(), p))
                .collect()
        } else {
            s.g.share.clone()
        };
        if let Err(e) = phone.share_paths(&paths) {
            say(&win, Some(e));
        }
    });
    on!(win, st, phone, on_s_strip_toggled, |on| {
        let s = take!(st);
        let _ = s.t().set(gk::STRIP_LOCATION, serde_json::json!(on));
    });
    on!(win, st, phone, on_people_ready, || {
        let mut s = take!(st);
        match PEOPLE_IN.with(|p| p.borrow_mut().take()) {
            Some(Ok(list)) => {
                s.g.people = list;
                if s.g.people.is_empty() {
                    win.set_s_family_info(w("pg_share_nobody").into());
                }
                show_people(&win, &s);
            }
            Some(Err(e)) => win.set_s_family_info(e.into()),
            None => {}
        }
    });
    // waiting for you
    on!(win, st, phone, on_wt_back, || {
        let mut s = take!(st);
        go_back(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_parcels_ready, || {
        let mut s = take!(st);
        match PARCELS_IN.with(|p| p.borrow_mut().take()) {
            Some(Ok(list)) => {
                s.g.parcels = list;
                if win.get_screen() == 13 {
                    show_waiting(&win, &mut s, phone.as_ref());
                } else {
                    waiting_card(&win, &s);
                }
            }
            Some(Err(e)) => win.set_w_progress(e.into()),
            None => {}
        }
    });
    on!(win, st, phone, on_w_save_pressed, |i| {
        let mut s = take!(st);
        save_parcel(
            &win,
            &mut s,
            phone.as_ref(),
            usize::try_from(i).unwrap_or(usize::MAX),
        );
    });
    on!(win, st, phone, on_w_turn_down_pressed, |i| {
        let mut s = take!(st);
        let Some(p) =
            s.g.parcels
                .get(usize::try_from(i).unwrap_or(usize::MAX))
                .cloned()
        else {
            return;
        };
        if let Some(c) = phone.client() {
            let r = {
                let mut t = s.t();
                gallery_logic::connect::turn_down(&mut t, &c, &p.waiting.id)
            };
            if let Err(e) = r {
                say(&win, Some(e));
                return;
            }
        }
        s.g.parcels.retain(|x| x.waiting.id != p.waiting.id);
        show_waiting(&win, &mut s, phone.as_ref());
    });
    // the chip remembered
    if let Ok(mut s) = st.try_borrow_mut() {
        let chip = s.t().number(gk::CHIP);
        s.g.chip = chip;
        // the parcels for the Waiting for you card
        if crate::Ui::joined(phone.as_ref()) {
            fetch_parcels(win, &mut s, phone.as_ref());
        }
    }
}

/// A copy of a photo without where it was taken, for Another app (the photo itself is never changed).
fn stripped_copy(phone: &dyn AppPhone, path: &str) -> String {
    if plenty_photo::kinds::mime_of(path) != "image/jpeg" {
        return path.to_string();
    }
    let Some(cache) = phone.cache_dir() else {
        return path.to_string();
    };
    let Ok(mut bytes) = std::fs::read(path) else {
        return path.to_string();
    };
    if !plenty_photo::exif::strip_location(&mut bytes) {
        return path.to_string();
    }
    let dir = cache.join("send");
    let _ = std::fs::create_dir_all(&dir);
    let out = dir.join(path.rsplit('/').next().unwrap_or("photo.jpg"));
    if std::fs::write(&out, bytes).is_err() {
        return path.to_string();
    }
    out.to_string_lossy().to_string()
}
