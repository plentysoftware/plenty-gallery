//! The photo editor (handover §5.10: Crop, Adjust, Filters, Draw; Undo, Redo, hold to compare, Save) and the video
//! editor (§5.11: Trim, Turn, Sound, Frame). The edit is a recipe (`gallery::edit`) and marks (`gallery::marks`),
//! drawn on a preview-sized copy while editing and again on the full-size photo on Save, away from the screen.
//! Text on photos and videos is held (STATUS).

use std::rc::Rc;

use gallery::edit::{self, Crop, Light, Pixels, Recipe, VideoEdit, FILTERS, SHAPES, SLIDERS};
use gallery::marks::{self, Mark, Tool, COLOURS, TOOLS};
use gallery_logic::{fill, w};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::{
    confirm, go_back, image_of, later, push, say, strings, AppPhone, EFilter, GalleryWindow, Place,
    Ui,
};

/// The preview's longest side.
const PREVIEW: u32 = 1400;
/// The quick preview's longest side, while a slider moves.
const QUICK: u32 = 520;
/// The filter strip's pictures.
const STRIP: u32 = 120;
/// Sliders that only go one way.
const ONE_WAY: &[&str] = &["sharpen", "clarity", "fade", "vignette", "grain"];

/// The photo editor's state.
#[derive(Default)]
pub(crate) struct Editing {
    pub path: String,
    source: Option<Pixels>,
    quick: Option<Pixels>,
    pub recipe: Recipe,
    pub marks: Vec<Mark>,
    undo: Vec<(Recipe, Vec<Mark>)>,
    redo: Vec<(Recipe, Vec<Mark>)>,
    tab: i32,
    group: usize,
    slider: usize,
    tool: usize,
    colour: usize,
    size: f32,
    shape: usize,
    drawing: Option<Mark>,
    erased: bool,
    crop_touch: Option<(u8, Crop, (f32, f32))>,
    /// Only the Crop tab (another app's Crop door).
    pub crop_only: bool,
    /// Where another app asked for the result (its Edit or Crop door), instead of saving beside the photo.
    pub reply: bool,
    saving: bool,
    told_marks: bool,
    // the video editor
    v_path: String,
    v_len: i64,
    v_edit: VideoEdit,
    v_undo: Vec<VideoEdit>,
    v_sound: bool,
    v_at: f32,
    v_touch: Option<u8>,
}

fn to_pixels(d: crate::Decoded) -> Pixels {
    Pixels {
        width: d.0,
        height: d.1,
        rgba: d.2,
    }
}

fn shown(p: &Pixels) -> slint::Image {
    image_of(&(p.width, p.height, p.rgba.clone()))
}

fn fitted(p: &Pixels, side: u32) -> Pixels {
    let argb = gallery_logic::edits::argb(p);
    match plenty_ui::picture::Picture::from_argb(p.width, p.height, argb) {
        Some(pic) => {
            let f = pic.fitted(side);
            Pixels {
                width: f.width,
                height: f.height,
                rgba: f.to_rgba(),
            }
        }
        None => p.clone(),
    }
}

/// Opens the photo editor on a photo.
pub(crate) fn open(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone, path: &str) {
    st.ed = Editing {
        path: path.to_string(),
        tab: 1,
        group: 1,
        size: 20.0,
        ..Editing::default()
    };
    push(st, Place::Editor);
    words(win);
    win.set_e_has_photo(false);
    win.set_e_tab(1);
    win.set_e_comparing(false);
    win.set_screen(14);
    show(win, st);
    let p = path.to_string();
    phone.picture(
        path,
        PREVIEW,
        Box::new(move |d| {
            later(move |win, st, _phone| {
                if st.ed.path != p {
                    return;
                }
                match d {
                    Some(d) => {
                        let src = to_pixels(d);
                        st.ed.quick = Some(fitted(&src, QUICK));
                        win.set_e_original(shown(&src));
                        st.ed.source = Some(src);
                        draw(win, st, false);
                    }
                    None => say(win, Some(w("pg_edit_failed"))),
                }
            });
        }),
    );
}

/// Opens the editor on its Crop tab alone (another app's Crop door).
pub(crate) fn open_crop(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone, path: &str) {
    open(win, st, phone, path);
    st.ed.crop_only = true;
    st.ed.reply = true;
    st.ed.tab = 0;
    win.set_e_tab(0);
    win.set_e_tabs(strings(vec![w("pg_tab_crop")]));
}

fn words(win: &GalleryWindow) {
    win.set_e_title(w("pg_editor").into());
    win.set_e_tabs(strings(vec![
        w("pg_tab_crop"),
        w("pg_tab_adjust"),
        w("pg_tab_filters"),
        w("pg_tab_draw"),
    ]));
    win.set_w_undo(w("pg_undo").into());
    win.set_w_redo(w("pg_redo").into());
    win.set_w_compare(w("pg_compare").into());
    win.set_w_turn_left(w("pg_turn_left").into());
    win.set_w_turn_right(w("pg_turn_right").into());
    win.set_w_mirror(w("pg_flip").into());
    win.set_w_flip(w("pg_flip_v").into());
    win.set_w_start_again(w("pg_reset").into());
    win.set_w_straighten(w("pg_straighten").into());
    win.set_w_reset_light(w("pg_l_reset").into());
    win.set_w_strength(w("pg_strength").into());
    win.set_w_filters_hint(w("pg_filters_hint").into());
    win.set_w_size(w("pg_size").into());
    win.set_w_draw_hint(w("pg_draw_hint").into());
    win.set_w_eraser_hint(w("pg_eraser_hint").into());
    win.set_e_shapes(strings(SHAPES.iter().map(|(k, _)| w(k)).collect()));
    let mut groups = vec![w("pg_auto")];
    groups.extend(
        ["pg_g_light", "pg_g_colour", "pg_g_detail", "pg_g_effects"]
            .iter()
            .map(|k| w(k)),
    );
    win.set_e_groups(strings(groups));
    win.set_e_tools(strings(TOOLS.iter().map(|k| w(k)).collect()));
    let colours: Vec<slint::Color> = COLOURS
        .iter()
        .map(|(_, c)| slint::Color::from_rgb_u8((c >> 16) as u8, (c >> 8) as u8, *c as u8))
        .collect();
    win.set_e_colours(ModelRc::new(VecModel::from(colours)));
    win.set_e_colour_names(strings(COLOURS.iter().map(|(k, _)| w(k)).collect()));
}

/// The panel's values from the state.
fn show(win: &GalleryWindow, st: &Ui) {
    let e = &st.ed;
    let r = &e.recipe;
    win.set_e_can_undo(!e.undo.is_empty());
    win.set_e_can_redo(!e.redo.is_empty());
    win.set_e_angle(r.angle);
    win.set_e_angle_text(format!("{:.1}°", r.angle).into());
    win.set_e_shape(e.shape as i32);
    let c = r.crop.clamped();
    win.set_e_cx(c.x);
    win.set_e_cy(c.y);
    win.set_e_cw(c.w);
    win.set_e_ch(c.h);
    // Adjust: the group's sliders (Auto counts as Light)
    let g = e.group.clamp(1, SLIDERS.len());
    win.set_e_group(g as i32);
    let keys: Vec<&str> = SLIDERS
        .get(g - 1)
        .map(|(_, k)| k.to_vec())
        .unwrap_or_default();
    win.set_e_sliders(strings(
        keys.iter().map(|k| w(&format!("pg_l_{k}"))).collect(),
    ));
    let key = keys.get(e.slider).copied().unwrap_or("brightness");
    win.set_e_slider(e.slider as i32);
    win.set_e_slider_label(w(&format!("pg_l_{key}")).into());
    let both = !ONE_WAY.contains(&key);
    win.set_e_both_ways(both);
    let v = (r.light.get(key) * 100.0).round();
    win.set_e_value(v);
    win.set_e_value_text(
        if both && v > 0.0 {
            format!("+{v}")
        } else {
            format!("{v}")
        }
        .into(),
    );
    win.set_e_filter(r.filter as i32);
    win.set_e_strength((r.strength * 100.0).round());
    win.set_e_tool(e.tool as i32);
    win.set_e_colour(e.colour as i32);
    win.set_e_size(e.size);
}

/// What the preview shows: in Crop, the whole turned photo (the frame over it); else the edit.
fn draw(win: &GalleryWindow, st: &mut Ui, quick: bool) {
    let src = if quick {
        st.ed.quick.as_ref().or(st.ed.source.as_ref())
    } else {
        st.ed.source.as_ref()
    };
    let Some(src) = src else { return };
    let out = if st.ed.tab == 0 {
        let r = Recipe {
            crop: Crop::default(),
            ..st.ed.recipe
        };
        edit::draw(src, &r)
    } else {
        gallery_logic::edits::render(src, &st.ed.recipe, &st.ed.marks)
    };
    win.set_e_ratio(out.width as f32 / out.height.max(1) as f32);
    win.set_e_photo(shown(&out));
    win.set_e_has_photo(true);
    show(win, st);
}

fn filters_strip(win: &GalleryWindow, st: &Ui) {
    let Some(src) = st.ed.quick.as_ref() else {
        return;
    };
    let small = edit::shape(&fitted(src, STRIP), &st.ed.recipe);
    let list: Vec<EFilter> = FILTERS
        .iter()
        .enumerate()
        .map(|(i, k)| {
            let r = Recipe {
                filter: i,
                strength: if i == 0 {
                    0.0
                } else {
                    st.ed.recipe.strength.max(0.5)
                },
                light: Light::default(),
                ..Recipe::default()
            };
            EFilter {
                name: w(k).into(),
                thumb: shown(&edit::colours(&small, &r)),
                has_thumb: true,
            }
        })
        .collect();
    win.set_e_filters(ModelRc::new(VecModel::from(list)));
}

fn remember(st: &mut Ui) {
    let snap = (st.ed.recipe, st.ed.marks.clone());
    st.ed.undo.push(snap);
    if st.ed.undo.len() > 100 {
        st.ed.undo.remove(0);
    }
    st.ed.redo.clear();
}

/// A change to the photo's shape clears the marks (they were made on the old shape).
fn shape_changed(win: &GalleryWindow, st: &mut Ui) {
    if !st.ed.marks.is_empty() {
        st.ed.marks.clear();
        if !st.ed.told_marks {
            st.ed.told_marks = true;
            win.set_e_note(w("pg_crop_cleared_marks").into());
        }
    }
}

fn changed(st: &Ui) -> bool {
    !st.ed.recipe.is_empty() || !st.ed.marks.is_empty()
}

/// The shaped (uncropped) photo's width over height, for the crop's shapes.
fn shaped_ratio(st: &Ui) -> f32 {
    let Some(src) = st.ed.quick.as_ref() else {
        return 1.0;
    };
    let (w0, h0) = (src.width as f32, src.height as f32);
    if st.ed.recipe.turns % 2 == 1 {
        h0 / w0.max(1.0)
    } else {
        w0 / h0.max(1.0)
    }
}

/// The biggest centred crop of a shape (its width over height in pixels; 0 free).
fn crop_for_shape(shape: f32, ratio: f32) -> Crop {
    if shape <= 0.0 {
        return Crop::default();
    }
    // relative width over relative height
    let rel = shape / ratio.max(0.01);
    let (w0, h0) = if rel >= 1.0 {
        (1.0, 1.0 / rel)
    } else {
        (rel, 1.0)
    };
    Crop {
        x: (1.0 - w0) / 2.0,
        y: (1.0 - h0) / 2.0,
        w: w0,
        h: h0,
    }
}

fn shape_value(st: &Ui) -> f32 {
    match SHAPES.get(st.ed.shape).map(|(_, v)| *v) {
        Some(v) if v < 0.0 => shaped_ratio(st),
        Some(v) => v,
        None => 0.0,
    }
}

/// A finger on the photo: the crop's corners (Crop) or drawing (Draw).
fn touch(win: &GalleryWindow, st: &mut Ui, kind: i32, x: f32, y: f32) {
    if st.ed.tab == 0 {
        crop_touch(win, st, kind, x, y);
    } else if st.ed.tab == 3 {
        draw_touch(win, st, kind, x, y);
    }
}

fn crop_touch(win: &GalleryWindow, st: &mut Ui, kind: i32, x: f32, y: f32) {
    let c = st.ed.recipe.crop.clamped();
    match kind {
        0 => {
            let corners = [
                (c.x, c.y),
                (c.x + c.w, c.y),
                (c.x + c.w, c.y + c.h),
                (c.x, c.y + c.h),
            ];
            let near = corners
                .iter()
                .enumerate()
                .map(|(i, (cx, cy))| (i, ((cx - x).powi(2) + (cy - y).powi(2)).sqrt()))
                .min_by(|a, b| a.1.total_cmp(&b.1));
            let which = match near {
                Some((i, d)) if d < 0.09 => Some(i as u8),
                _ if x > c.x && x < c.x + c.w && y > c.y && y < c.y + c.h => Some(4),
                _ => None,
            };
            if let Some(k) = which {
                remember(st);
                st.ed.crop_touch = Some((k, c, (x, y)));
            }
        }
        1 => {
            let Some((k, start, (sx, sy))) = st.ed.crop_touch else {
                return;
            };
            let (dx, dy) = (x - sx, y - sy);
            let shape = shape_value(st);
            let rel = if shape > 0.0 {
                shape / shaped_ratio(st).max(0.01)
            } else {
                0.0
            };
            let mut n = start;
            if k == 4 {
                n.x = (start.x + dx).clamp(0.0, 1.0 - start.w);
                n.y = (start.y + dy).clamp(0.0, 1.0 - start.h);
            } else {
                // the opposite corner stays put
                let (ax, ay) = match k {
                    0 => (start.x + start.w, start.y + start.h),
                    1 => (start.x, start.y + start.h),
                    2 => (start.x, start.y),
                    _ => (start.x + start.w, start.y),
                };
                let (mx, my) = match k {
                    0 => (start.x + dx, start.y + dy),
                    1 => (start.x + start.w + dx, start.y + dy),
                    2 => (start.x + start.w + dx, start.y + start.h + dy),
                    _ => (start.x + dx, start.y + start.h + dy),
                };
                let (mx, my) = (mx.clamp(0.0, 1.0), my.clamp(0.0, 1.0));
                let mut wd = (mx - ax).abs().max(0.05);
                let mut ht = (my - ay).abs().max(0.05);
                if rel > 0.0 {
                    // the shape kept: the height follows the width
                    ht = wd / rel;
                    let room_h = if my < ay { ay } else { 1.0 - ay };
                    if ht > room_h {
                        ht = room_h;
                        wd = ht * rel;
                    }
                }
                n.w = wd;
                n.h = ht;
                n.x = if mx < ax { ax - wd } else { ax };
                n.y = if my < ay { ay - ht } else { ay };
            }
            st.ed.recipe.crop = n.clamped();
            let c = st.ed.recipe.crop;
            win.set_e_cx(c.x);
            win.set_e_cy(c.y);
            win.set_e_cw(c.w);
            win.set_e_ch(c.h);
        }
        _ => {
            if st.ed.crop_touch.take().is_some() {
                if st
                    .ed
                    .undo
                    .last()
                    .is_some_and(|(r, _)| r.crop == st.ed.recipe.crop)
                {
                    st.ed.undo.pop();
                } else {
                    shape_changed(win, st);
                }
                show(win, st);
            }
        }
    }
}

fn mark_size(st: &Ui) -> f32 {
    let (lo, hi) = marks::SIZE_RANGE;
    lo + (st.ed.size.clamp(0.0, 100.0) / 100.0) * (hi - lo)
}

fn draw_touch(win: &GalleryWindow, st: &mut Ui, kind: i32, x: f32, y: f32) {
    let (x, y) = (x.clamp(0.0, 1.0), y.clamp(0.0, 1.0));
    let aspect = st
        .ed
        .source
        .as_ref()
        .map(|s| {
            let p = gallery_logic::edits::render(&fitted(s, 64), &st.ed.recipe, &[]);
            p.width as f32 / p.height.max(1) as f32
        })
        .unwrap_or(1.0);
    let Some(tool) = Tool::from_index(st.ed.tool) else {
        // the eraser
        match kind {
            0 => {
                remember(st);
                st.ed.erased = false;
                if marks::erase(&mut st.ed.marks, x, y, 0.03, aspect) {
                    st.ed.erased = true;
                    draw(win, st, true);
                }
            }
            1 => {
                if marks::erase(&mut st.ed.marks, x, y, 0.03, aspect) {
                    st.ed.erased = true;
                    draw(win, st, true);
                }
            }
            _ => {
                if !st.ed.erased {
                    st.ed.undo.pop();
                }
                draw(win, st, false);
            }
        }
        return;
    };
    match kind {
        0 => {
            let (_, c) = COLOURS.get(st.ed.colour).copied().unwrap_or(("", 0xE53935));
            st.ed.drawing = Some(Mark {
                tool,
                colour: c,
                size: mark_size(st),
                points: vec![(x, y)],
            });
            let mult = match tool {
                Tool::Marker => 2.0,
                Tool::Blur => 2.5,
                _ => 1.0,
            };
            win.set_e_live_width(mark_size(st) * mult);
            let col = if tool == Tool::Blur {
                slint::Color::from_argb_u8(140, 128, 128, 128)
            } else {
                let a = if tool == Tool::Marker { 102 } else { 255 };
                slint::Color::from_argb_u8(a, (c >> 16) as u8, (c >> 8) as u8, c as u8)
            };
            win.set_e_live_colour(col);
        }
        1 => {
            let Some(m) = st.ed.drawing.as_mut() else {
                return;
            };
            if m.tool.is_shape() && m.points.len() >= 2 {
                if let Some(last) = m.points.last_mut() {
                    *last = (x, y);
                }
            } else if m.points.len() < 4000 {
                m.points.push((x, y));
            }
            let path = marks::path_of(m, aspect);
            win.set_e_live_path(path.into());
        }
        _ => {
            win.set_e_live_path(SharedString::new());
            if let Some(m) = st.ed.drawing.take() {
                remember(st);
                st.ed.marks.push(m);
                draw(win, st, false);
            }
        }
    }
}

/// Undo or redo one step.
fn step(win: &GalleryWindow, st: &mut Ui, back: bool) {
    let now = (st.ed.recipe, st.ed.marks.clone());
    let got = if back {
        st.ed.undo.pop()
    } else {
        st.ed.redo.pop()
    };
    if let Some((r, m)) = got {
        if back {
            st.ed.redo.push(now);
        } else {
            st.ed.undo.push(now);
        }
        st.ed.recipe = r;
        st.ed.marks = m;
        draw(win, st, false);
    }
}

/// Back from the editor: asks first when there are changes.
fn leave(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if st.ed.saving {
        return;
    }
    if changed(st) {
        confirm(
            win,
            st,
            "edit_leave",
            &w("pg_unsaved"),
            "",
            &w("pg_save"),
            &w("pg_discard"),
            false,
        );
        return;
    }
    done(win, st, phone);
}

/// Leaves the editor without saving.
pub(crate) fn done(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let reply = st.ed.reply;
    st.ed = Editing::default();
    if reply {
        crate::doors::cancelled(phone);
        return;
    }
    go_back(win, st, phone);
}

/// Saves the edit: the full-size photo drawn away from the screen, then a copy beside it (or the original).
pub(crate) fn save(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if st.ed.saving {
        return;
    }
    if !changed(st) {
        done(win, st, phone);
        return;
    }
    st.ed.saving = true;
    win.set_busy(true);
    win.set_busy_line(w("pg_preparing").into());
    let path = st.ed.path.clone();
    let recipe = st.ed.recipe;
    let drawn = st.ed.marks.clone();
    phone.picture(
        &st.ed.path,
        plenty_shell::media::MAX_SIDE,
        Box::new(move |d| {
            let made = d.and_then(|d| {
                let full = gallery_logic::edits::render(&to_pixels(d), &recipe, &drawn);
                let original = std::fs::read(&path).ok();
                gallery_logic::edits::jpeg(&full, original.as_deref())
            });
            later(move |win, st, phone| {
                win.set_busy(false);
                st.ed.saving = false;
                let Some(bytes) = made else {
                    say(win, Some(w("pg_edit_failed")));
                    return;
                };
                if st.ed.reply {
                    crate::doors::reply_with(phone, &bytes);
                    st.ed = Editing::default();
                    return;
                }
                let r = {
                    let t = st.t();
                    gallery_logic::edits::save_photo(&t, phone, &st.ed.path, &bytes)
                };
                match r {
                    Ok(s) => {
                        st.g.relist = true;
                        st.ed = Editing::default();
                        go_back(win, st, phone);
                        say(
                            win,
                            Some(if s.copy {
                                w("pg_saved_copy")
                            } else {
                                w("gn_edit_saved")
                            }),
                        );
                    }
                    Err(e) => say(win, Some(e)),
                }
            });
        }),
    );
}

/// Wires the photo editor.
pub(crate) fn wire(win: &GalleryWindow, st: &Rc<std::cell::RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    use crate::{on, take};
    on!(win, st, phone, on_e_back, || {
        let mut s = take!(st);
        leave(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_e_undo, || {
        let mut s = take!(st);
        step(&win, &mut s, true);
    });
    on!(win, st, phone, on_e_redo, || {
        let mut s = take!(st);
        step(&win, &mut s, false);
    });
    on!(win, st, phone, on_e_compare, |on| {
        win.set_e_comparing(on);
    });
    on!(win, st, phone, on_e_save, || {
        let mut s = take!(st);
        save(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_e_tab_chosen, |i| {
        let mut s = take!(st);
        if s.ed.crop_only {
            return;
        }
        s.ed.tab = i;
        win.set_e_tab(i);
        win.set_e_note(SharedString::new());
        if i == 2 {
            filters_strip(&win, &s);
        }
        draw(&win, &mut s, false);
    });
    on!(win, st, phone, on_e_touch, |kind, x, y| {
        let mut s = take!(st);
        touch(&win, &mut s, kind, x, y);
    });
    on!(win, st, phone, on_e_turn, |by| {
        let mut s = take!(st);
        remember(&mut s);
        s.ed.recipe = s.ed.recipe.turned(if by < 0 { -1 } else { 1 });
        s.ed.shape = 0;
        shape_changed(&win, &mut s);
        draw(&win, &mut s, false);
    });
    on!(win, st, phone, on_e_mirror, || {
        let mut s = take!(st);
        remember(&mut s);
        s.ed.recipe.mirror = !s.ed.recipe.mirror;
        shape_changed(&win, &mut s);
        draw(&win, &mut s, false);
    });
    on!(win, st, phone, on_e_flip, || {
        let mut s = take!(st);
        remember(&mut s);
        s.ed.recipe.flip = !s.ed.recipe.flip;
        shape_changed(&win, &mut s);
        draw(&win, &mut s, false);
    });
    on!(win, st, phone, on_e_reset, || {
        let mut s = take!(st);
        remember(&mut s);
        let r = s.ed.recipe;
        s.ed.recipe = Recipe {
            filter: r.filter,
            strength: r.strength,
            light: r.light,
            ..Recipe::default()
        };
        s.ed.shape = 0;
        shape_changed(&win, &mut s);
        draw(&win, &mut s, false);
    });
    on!(win, st, phone, on_e_angle_moved, |v| {
        let mut s = take!(st);
        s.ed.recipe.angle = v.clamp(-45.0, 45.0);
        draw(&win, &mut s, true);
    });
    on!(win, st, phone, on_e_angle_done, |v| {
        let mut s = take!(st);
        remember(&mut s);
        s.ed.recipe.angle = v.clamp(-45.0, 45.0);
        shape_changed(&win, &mut s);
        draw(&win, &mut s, false);
    });
    on!(win, st, phone, on_e_shape_chosen, |i| {
        let mut s = take!(st);
        remember(&mut s);
        s.ed.shape = usize::try_from(i).unwrap_or(0);
        let v = shape_value(&s);
        s.ed.recipe.crop = crop_for_shape(v, shaped_ratio(&s));
        shape_changed(&win, &mut s);
        draw(&win, &mut s, false);
    });
    on!(win, st, phone, on_e_group_chosen, |i| {
        let mut s = take!(st);
        if i == 0 {
            // Auto, from the photo's brightness
            if let Some(src) = s.ed.quick.as_ref() {
                let mut hist = [0u32; 256];
                let mut n = 0u32;
                for [r, g, b, _] in src.rgba.as_chunks::<4>().0 {
                    {
                        let l = (u32::from(*r) * 299 + u32::from(*g) * 587 + u32::from(*b) * 114)
                            / 1000;
                        if let Some(c) = hist.get_mut(l.min(255) as usize) {
                            *c += 1;
                        }
                        n += 1;
                    }
                }
                remember(&mut s);
                s.ed.recipe.light = edit::auto(&hist, n);
            }
            s.ed.group = 1;
        } else {
            s.ed.group = usize::try_from(i).unwrap_or(1);
        }
        s.ed.slider = 0;
        draw(&win, &mut s, false);
    });
    on!(win, st, phone, on_e_slider_chosen, |i| {
        let mut s = take!(st);
        s.ed.slider = usize::try_from(i).unwrap_or(0);
        show(&win, &s);
    });
    fn slider_key(s: &Ui) -> &'static str {
        let g = s.ed.group.clamp(1, SLIDERS.len());
        SLIDERS
            .get(g - 1)
            .and_then(|(_, k)| k.get(s.ed.slider))
            .copied()
            .unwrap_or("brightness")
    }
    on!(win, st, phone, on_e_value_moved, |v| {
        let mut s = take!(st);
        let key = slider_key(&s);
        s.ed.recipe.light = s.ed.recipe.light.with(key, v / 100.0);
        draw(&win, &mut s, true);
    });
    on!(win, st, phone, on_e_value_done, |v| {
        let mut s = take!(st);
        remember(&mut s);
        let key = slider_key(&s);
        s.ed.recipe.light = s.ed.recipe.light.with(key, v / 100.0);
        draw(&win, &mut s, false);
    });
    on!(win, st, phone, on_e_reset_light, || {
        let mut s = take!(st);
        remember(&mut s);
        s.ed.recipe.light = Light::default();
        draw(&win, &mut s, false);
    });
    on!(win, st, phone, on_e_filter_chosen, |i| {
        let mut s = take!(st);
        remember(&mut s);
        s.ed.recipe.filter = usize::try_from(i).unwrap_or(0).min(FILTERS.len() - 1);
        if s.ed.recipe.strength <= 0.0 {
            s.ed.recipe.strength = edit::DEFAULT_STRENGTH;
        }
        draw(&win, &mut s, false);
    });
    on!(win, st, phone, on_e_strength_moved, |v| {
        let mut s = take!(st);
        s.ed.recipe.strength = (v / 100.0).clamp(0.0, 1.0);
        draw(&win, &mut s, true);
    });
    on!(win, st, phone, on_e_strength_done, |v| {
        let mut s = take!(st);
        remember(&mut s);
        s.ed.recipe.strength = (v / 100.0).clamp(0.0, 1.0);
        draw(&win, &mut s, false);
    });
    on!(win, st, phone, on_e_tool_chosen, |i| {
        let mut s = take!(st);
        s.ed.tool = usize::try_from(i).unwrap_or(0).min(TOOLS.len() - 1);
        show(&win, &s);
    });
    on!(win, st, phone, on_e_colour_chosen, |i| {
        let mut s = take!(st);
        s.ed.colour = usize::try_from(i).unwrap_or(0).min(COLOURS.len() - 1);
        show(&win, &s);
    });
    on!(win, st, phone, on_e_size_done, |v| {
        let mut s = take!(st);
        s.ed.size = v.clamp(0.0, 100.0);
    });
    wire_video(win, st, phone);
}

// ---------------------------------------------------------------- the video editor

/// Opens the video editor on a video.
pub(crate) fn open_video(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone, path: &str) {
    let info = phone.video_info(path).unwrap_or_default();
    if info.length_ms <= 0 {
        say(win, Some(w("gn_cant_play")));
        return;
    }
    st.ed = Editing {
        v_path: path.to_string(),
        v_len: info.length_ms,
        v_sound: info.has_sound,
        v_edit: VideoEdit {
            end: info.length_ms,
            ..VideoEdit::default()
        },
        ..Editing::default()
    };
    push(st, Place::VideoEditor);
    win.set_ve_title(w("pg_video_edit").into());
    win.set_ve_tabs(strings(vec![
        w("pg_v_trim"),
        w("pg_v_turn"),
        w("pg_v_sound"),
        w("pg_v_frame"),
    ]));
    win.set_ve_tab(0);
    win.set_w_trim_hint(w("pg_v_trim_hint").into());
    win.set_w_v_turn_hint(w("pg_v_turn_hint").into());
    win.set_w_keep_sound(w("pg_v_keep_sound").into());
    win.set_w_mute(w("pg_v_mute").into());
    win.set_w_mute_hint(w("pg_v_mute_hint").into());
    win.set_w_no_sound(w("pg_v_no_sound").into());
    win.set_w_which_moment(w("pg_v_frame_at").into());
    win.set_w_save_frame(w("pg_v_save_frame").into());
    win.set_w_frame_hint(w("pg_v_frame_hint").into());
    win.set_ve_has_sound(info.has_sound);
    win.set_ve_has_frame(false);
    win.set_ve_strip(ModelRc::default());
    win.set_screen(15);
    show_video(win, st);
    frame_at(st, phone, 0);
    // the film strip: eight moments
    let len = info.length_ms;
    for i in 0..8i64 {
        let p = path.to_string();
        let at = len * (2 * i + 1) / 16;
        phone.frame(
            path,
            at,
            160,
            Box::new(move |d| {
                later(move |win, st, _phone| {
                    if st.ed.v_path != p {
                        return;
                    }
                    if let Some(d) = d {
                        let mut list: Vec<slint::Image> =
                            slint::Model::iter(&win.get_ve_strip()).collect();
                        while list.len() < 8 {
                            list.push(slint::Image::default());
                        }
                        if let Some(slot) = list.get_mut(i as usize) {
                            *slot = image_of(&d);
                        }
                        win.set_ve_strip(ModelRc::new(VecModel::from(list)));
                    }
                });
            }),
        );
    }
}

fn show_video(win: &GalleryWindow, st: &Ui) {
    let e = &st.ed;
    let len = e.v_len.max(1) as f32;
    let (s, en) = edit::clamp_range(e.v_edit.start, e.v_edit.end, e.v_len);
    win.set_ve_start(s as f32 / len);
    win.set_ve_end(en as f32 / len);
    win.set_ve_start_text(edit::time(s).into());
    win.set_ve_end_text(edit::time(en).into());
    win.set_ve_times(
        fill(
            "pg_v_trim_times",
            &[
                &edit::time(s),
                &edit::time(en),
                &format!("{:.1} s", (en - s) as f64 / 1000.0),
            ],
        )
        .into(),
    );
    win.set_ve_turned(format!("{}°", u32::from(e.v_edit.turns % 4) * 90).into());
    win.set_ve_mute(e.v_edit.mute);
    win.set_ve_can_undo(!e.v_undo.is_empty());
    let at = (e.v_at * len) as i64;
    win.set_ve_at(e.v_at);
    win.set_ve_at_text(fill("pg_v_frame_time", &[&edit::time(at)]).into());
}

fn frame_at(st: &Ui, phone: &dyn AppPhone, ms: i64) {
    let p = st.ed.v_path.clone();
    phone.frame(
        &st.ed.v_path,
        ms,
        1280,
        Box::new(move |d| {
            later(move |win, st, _phone| {
                if st.ed.v_path != p {
                    return;
                }
                if let Some(d) = d {
                    win.set_ve_frame(image_of(&d));
                    win.set_ve_has_frame(true);
                }
            });
        }),
    );
}

fn v_remember(st: &mut Ui) {
    let e = st.ed.v_edit;
    st.ed.v_undo.push(e);
}

fn v_leave(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if st.ed.saving {
        return;
    }
    if !st.ed.v_edit.is_empty(st.ed.v_len) {
        confirm(
            win,
            st,
            "video_leave",
            &w("pg_unsaved"),
            "",
            &w("pg_save"),
            &w("pg_discard"),
            false,
        );
        return;
    }
    st.ed = Editing::default();
    go_back(win, st, phone);
}

/// Saves the edited video as a new one beside the original.
pub(crate) fn save_video(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if st.ed.saving {
        return;
    }
    if st.ed.v_edit.is_empty(st.ed.v_len) {
        st.ed = Editing::default();
        go_back(win, st, phone);
        return;
    }
    let Some(cache) = phone.cache_dir() else {
        return;
    };
    let dir = cache.join("edits");
    let _ = std::fs::create_dir_all(&dir);
    let out = dir.join(format!("video-{}.mp4", crate::now_ms()));
    let (s, e) = edit::clamp_range(st.ed.v_edit.start, st.ed.v_edit.end, st.ed.v_len);
    let how = plenty_shell::media::Trim {
        start_ms: s,
        end_ms: if e >= st.ed.v_len { 0 } else { e },
        mute: st.ed.v_edit.mute,
        degrees: i32::from(st.ed.v_edit.turns % 4) * 90,
    };
    st.ed.saving = true;
    win.set_busy(true);
    win.set_busy_line(w("pg_v_saving_title").into());
    let source = st.ed.v_path.clone();
    let out2 = out.clone();
    phone.trim(
        &st.ed.v_path,
        &out.to_string_lossy(),
        how,
        Box::new(move |r| {
            later(move |win, st, phone| {
                win.set_busy(false);
                st.ed.saving = false;
                match r {
                    Err(e) => {
                        let _ = std::fs::remove_file(&out2);
                        say(win, Some(fill("pg_v_save_failed", &[&e])));
                    }
                    Ok(()) => match gallery_logic::edits::save_video(phone, &source, &out2) {
                        Ok(_) => {
                            st.g.relist = true;
                            st.ed = Editing::default();
                            go_back(win, st, phone);
                            say(win, Some(w("pg_v_saved")));
                        }
                        Err(e) => say(win, Some(e)),
                    },
                }
            });
        }),
    );
}

fn save_frame(win: &GalleryWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let at = (st.ed.v_at * st.ed.v_len as f32) as i64;
    let video = st.ed.v_path.clone();
    win.set_busy(true);
    win.set_busy_line(w("pg_preparing").into());
    phone.frame(
        &st.ed.v_path,
        at,
        plenty_shell::media::MAX_SIDE,
        Box::new(move |d| {
            let jpeg = d.and_then(|d| gallery_logic::edits::jpeg(&to_pixels(d), None));
            later(move |win, st, phone| {
                win.set_busy(false);
                let r = jpeg
                    .ok_or_else(|| w("pg_edit_failed"))
                    .and_then(|b| gallery_logic::edits::save_frame(phone, &video, at, &b));
                match r {
                    Ok(_) => {
                        st.g.relist = true;
                        say(win, Some(w("pg_v_frame_saved")));
                    }
                    Err(e) => say(win, Some(e)),
                }
            });
        }),
    );
}

fn wire_video(win: &GalleryWindow, st: &Rc<std::cell::RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    use crate::{on, take};
    on!(win, st, phone, on_ve_back, || {
        let mut s = take!(st);
        v_leave(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_ve_undo, || {
        let mut s = take!(st);
        if let Some(e) = s.ed.v_undo.pop() {
            s.ed.v_edit = e;
            show_video(&win, &s);
        }
    });
    on!(win, st, phone, on_ve_save, || {
        let mut s = take!(st);
        save_video(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_ve_play, || {
        let s = take!(st);
        let (start, _) = edit::clamp_range(s.ed.v_edit.start, s.ed.v_edit.end, s.ed.v_len);
        let ok = phone.play(
            &s.ed.v_path,
            &plenty_shell::media::Play {
                title: s.ed.v_path.rsplit('/').next().unwrap_or("").to_string(),
                speed: 1.0,
                looping: false,
                mute: false,
                start_ms: start,
            },
        );
        if !ok {
            say(&win, Some(w("gn_cant_play")));
        }
    });
    on!(win, st, phone, on_ve_tab_chosen, |_i| {});
    on!(win, st, phone, on_ve_touch, |kind, x| {
        let mut s = take!(st);
        let len = s.ed.v_len.max(1);
        let ms = (x.clamp(0.0, 1.0) * len as f32) as i64;
        match kind {
            0 => {
                let (a, b) = edit::clamp_range(s.ed.v_edit.start, s.ed.v_edit.end, len);
                let near_start = (ms - a).abs() <= (ms - b).abs();
                v_remember(&mut s);
                s.ed.v_touch = Some(if near_start { 0 } else { 1 });
            }
            1 => {
                let Some(which) = s.ed.v_touch else { return };
                if which == 0 {
                    s.ed.v_edit.start = ms;
                } else {
                    s.ed.v_edit.end = ms;
                }
                let (a, b) = edit::clamp_range(s.ed.v_edit.start, s.ed.v_edit.end, len);
                s.ed.v_edit.start = a;
                s.ed.v_edit.end = b;
                show_video(&win, &s);
            }
            _ => {
                if let Some(which) = s.ed.v_touch.take() {
                    let at = if which == 0 {
                        s.ed.v_edit.start
                    } else {
                        s.ed.v_edit.end
                    };
                    frame_at(&s, phone.as_ref(), at);
                }
            }
        }
    });
    on!(win, st, phone, on_ve_end_set, |which, v| {
        let mut s = take!(st);
        v_remember(&mut s);
        let len = s.ed.v_len.max(1);
        let ms = (v.clamp(0.0, 1.0) * len as f32) as i64;
        if which == 0 {
            s.ed.v_edit.start = ms;
        } else {
            s.ed.v_edit.end = ms;
        }
        let (a, b) = edit::clamp_range(s.ed.v_edit.start, s.ed.v_edit.end, len);
        s.ed.v_edit.start = a;
        s.ed.v_edit.end = b;
        show_video(&win, &s);
        frame_at(&s, phone.as_ref(), if which == 0 { a } else { b });
    });
    on!(win, st, phone, on_ve_turn, |by| {
        let mut s = take!(st);
        v_remember(&mut s);
        s.ed.v_edit.turns = ((i32::from(s.ed.v_edit.turns) + by).rem_euclid(4)) as u8;
        show_video(&win, &s);
    });
    on!(win, st, phone, on_ve_mute_chosen, |m| {
        let mut s = take!(st);
        if s.ed.v_edit.mute != m {
            v_remember(&mut s);
            s.ed.v_edit.mute = m;
            show_video(&win, &s);
        }
    });
    on!(win, st, phone, on_ve_at_set, |v| {
        let mut s = take!(st);
        s.ed.v_at = v.clamp(0.0, 1.0);
        show_video(&win, &s);
        let at = (s.ed.v_at * s.ed.v_len as f32) as i64;
        frame_at(&s, phone.as_ref(), at);
    });
    on!(win, st, phone, on_ve_save_frame, || {
        let mut s = take!(st);
        save_frame(&win, &mut s, phone.as_ref());
    });
}

/// A confirm's main button for the editors. Whether it was one.
pub(crate) fn confirmed(
    win: &GalleryWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
) -> bool {
    match what {
        "edit_leave" => save(win, st, phone),
        "video_leave" => save_video(win, st, phone),
        _ => return false,
    }
    true
}

/// A confirm's other button for the editors ("Don't save"). Whether it was one.
pub(crate) fn cancelled(
    win: &GalleryWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
) -> bool {
    match what {
        "edit_leave" => done(win, st, phone),
        "video_leave" => {
            st.ed = Editing::default();
            go_back(win, st, phone);
        }
        _ => return false,
    }
    true
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod tests {
    use super::*;

    #[test]
    fn shapes_fit_the_photo() {
        let c = crop_for_shape(1.0, 4.0 / 3.0);
        assert!((c.w - 0.75).abs() < 1e-4 && (c.h - 1.0).abs() < 1e-4);
        assert!((c.x - 0.125).abs() < 1e-4);
        let c = crop_for_shape(16.0 / 9.0, 4.0 / 3.0);
        assert!((c.w - 1.0).abs() < 1e-4 && c.h < 1.0);
        assert_eq!(crop_for_shape(0.0, 1.5), Crop::default());
    }
}
