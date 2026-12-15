//! The photo editor's Draw tab (handover §5.10): pen, marker, arrow, line, box, circle and blur, drawn over the edited
//! photo, and the eraser that takes away whatever it rubs over. Every mark is kept relative (points 0 to 1 across and
//! down the cropped photo, its size a part of the photo's shorter side), so the preview and the full-size Save draw
//! the same. Marks are made after the crop: changing the crop clears them ("Markup is cleared when the crop changes").

use crate::edit::Pixels;

/// The tools, in order, as their words' keys.
pub const TOOLS: &[&str] = &[
    "pg_m_pen",
    "pg_m_highlighter",
    "pg_m_arrow",
    "pg_m_line",
    "pg_m_box",
    "pg_m_circle",
    "pg_m_blur",
    "pg_m_eraser",
];

/// The ten colours (0.20.4's), as (words key, 0xRRGGBB).
pub const COLOURS: &[(&str, u32)] = &[
    ("pg_c_red", 0xE53935),
    ("pg_c_orange", 0xFB8C00),
    ("pg_c_yellow", 0xFDD835),
    ("pg_c_green", 0x43A047),
    ("pg_c_teal", 0x00897B),
    ("pg_c_blue", 0x1E88E5),
    ("pg_c_purple", 0x8E24AA),
    ("pg_c_pink", 0xD81B60),
    ("pg_c_white", 0xFFFFFF),
    ("pg_c_black", 0x000000),
];

/// The sizes the Size slider runs between (a part of the photo's shorter side).
pub const SIZE_RANGE: (f32, f32) = (0.004, 0.06);
/// A new mark's size.
pub const DEFAULT_SIZE: f32 = 0.012;

/// What a mark is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    /// A line where the finger went.
    Pen,
    /// A wide see-through line.
    Marker,
    /// A straight line with a head at its end.
    Arrow,
    /// A straight line.
    Line,
    /// A box from corner to corner.
    Box,
    /// A circle (an oval) inside the box from corner to corner.
    Circle,
    /// Hides what's under the finger (number plates, faces) in big squares.
    Blur,
}

impl Tool {
    /// From its place in [`TOOLS`]; None for the eraser.
    pub fn from_index(i: usize) -> Option<Tool> {
        Some(match i {
            0 => Tool::Pen,
            1 => Tool::Marker,
            2 => Tool::Arrow,
            3 => Tool::Line,
            4 => Tool::Box,
            5 => Tool::Circle,
            6 => Tool::Blur,
            _ => return None,
        })
    }

    /// Only the first and last points count (a line, an arrow, a box, a circle).
    pub fn is_shape(self) -> bool {
        matches!(self, Tool::Arrow | Tool::Line | Tool::Box | Tool::Circle)
    }
}

/// One mark.
#[derive(Debug, Clone, PartialEq)]
pub struct Mark {
    /// What it is.
    pub tool: Tool,
    /// Its colour (0xRRGGBB).
    pub colour: u32,
    /// Its width, a part of the photo's shorter side.
    pub size: f32,
    /// Where the finger went, each 0 to 1 across and down.
    pub points: Vec<(f32, f32)>,
}

impl Mark {
    /// The lines the mark is made of, in relative points (a shape's outline from its two corners).
    pub fn segments(&self, aspect: f32) -> Vec<((f32, f32), (f32, f32))> {
        let pts: Vec<(f32, f32)> = self
            .points
            .iter()
            .map(|(x, y)| (clamp01(*x), clamp01(*y)))
            .collect();
        let (Some(&a), Some(&b)) = (pts.first(), pts.last()) else {
            return Vec::new();
        };
        match self.tool {
            Tool::Pen | Tool::Marker | Tool::Blur => {
                if pts.len() == 1 {
                    return vec![(a, a)];
                }
                pts.windows(2)
                    .filter_map(|w| match w {
                        [p, q] => Some((*p, *q)),
                        _ => None,
                    })
                    .collect()
            }
            Tool::Line => vec![(a, b)],
            Tool::Arrow => {
                // the head: two short lines back from the end, 28° either side, in true (not stretched) angles
                let asp = aspect.max(0.01);
                let (dx, dy) = ((b.0 - a.0) * asp, b.1 - a.1);
                let len = (dx * dx + dy * dy).sqrt();
                let mut out = vec![(a, b)];
                if len > 1e-4 {
                    let head = (len * 0.25).clamp(0.02, 0.08);
                    let ang = dy.atan2(dx);
                    for side in [-1.0f32, 1.0] {
                        let t = ang + std::f32::consts::PI - side * 28f32.to_radians();
                        let p = (b.0 + t.cos() * head / asp, b.1 + t.sin() * head);
                        out.push((b, (clamp01(p.0), clamp01(p.1))));
                    }
                }
                out
            }
            Tool::Box => {
                let (c, d) = ((b.0, a.1), (a.0, b.1));
                vec![(a, c), (c, b), (b, d), (d, a)]
            }
            Tool::Circle => {
                let (cx, cy) = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
                let (rx, ry) = ((b.0 - a.0).abs() / 2.0, (b.1 - a.1).abs() / 2.0);
                let n = 64;
                let at = |i: usize| {
                    let t = i as f32 / n as f32 * std::f32::consts::TAU;
                    (cx + rx * t.cos(), cy + ry * t.sin())
                };
                (0..n).map(|i| (at(i), at(i + 1))).collect()
            }
        }
    }

    /// Whether the mark passes within `r` (relative to the shorter side) of (x, y).
    pub fn touches(&self, x: f32, y: f32, r: f32, aspect: f32) -> bool {
        let asp = aspect.max(0.01);
        // in units of the shorter side
        let scale = |p: (f32, f32)| {
            if asp >= 1.0 {
                (p.0 * asp, p.1)
            } else {
                (p.0, p.1 / asp)
            }
        };
        let q = scale((x, y));
        let reach = r + self.size / 2.0;
        self.segments(aspect)
            .into_iter()
            .any(|(a, b)| distance(q, scale(a), scale(b)) <= reach)
    }
}

fn clamp01(v: f32) -> f32 {
    if v.is_finite() {
        v.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// How far point `p` is from the line from `a` to `b`.
fn distance(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (vx, vy) = (b.0 - a.0, b.1 - a.1);
    let len = vx * vx + vy * vy;
    let t = if len <= 1e-12 {
        0.0
    } else {
        (((p.0 - a.0) * vx + (p.1 - a.1) * vy) / len).clamp(0.0, 1.0)
    };
    let (cx, cy) = (a.0 + vx * t, a.1 + vy * t);
    ((p.0 - cx).powi(2) + (p.1 - cy).powi(2)).sqrt()
}

/// Takes away every mark the eraser at (x, y) touches; whether any went.
pub fn erase(marks: &mut Vec<Mark>, x: f32, y: f32, r: f32, aspect: f32) -> bool {
    let before = marks.len();
    marks.retain(|m| !m.touches(x, y, r, aspect));
    marks.len() != before
}

/// Draws the marks over the pixels, in order.
pub fn draw(p: &mut Pixels, marks: &[Mark]) {
    let (w, h) = (p.width, p.height);
    if w == 0 || h == 0 || p.rgba.len() != (w as usize) * (h as usize) * 4 {
        return;
    }
    let short = w.min(h) as f32;
    let aspect = w as f32 / h as f32;
    let mut mask = vec![false; (w as usize) * (h as usize)];
    for m in marks {
        let radius = (m.size.clamp(SIZE_RANGE.0, SIZE_RANGE.1) * short / 2.0).max(0.75);
        let radius = if m.tool == Tool::Marker {
            radius * 2.0
        } else if m.tool == Tool::Blur {
            radius * 2.5
        } else {
            radius
        };
        let segs = m.segments(aspect);
        if segs.is_empty() {
            continue;
        }
        // the mark's own box, so only that part is cleared and painted
        let (mut x0, mut y0, mut x1, mut y1) = (w as f32, h as f32, 0f32, 0f32);
        for (a, b) in &segs {
            for (x, y) in [a, b] {
                let (px, py) = (x * w as f32, y * h as f32);
                x0 = x0.min(px - radius);
                y0 = y0.min(py - radius);
                x1 = x1.max(px + radius);
                y1 = y1.max(py + radius);
            }
        }
        let bx0 = x0.floor().clamp(0.0, (w - 1) as f32) as u32;
        let by0 = y0.floor().clamp(0.0, (h - 1) as f32) as u32;
        let bx1 = x1.ceil().clamp(0.0, (w - 1) as f32) as u32;
        let by1 = y1.ceil().clamp(0.0, (h - 1) as f32) as u32;
        for y in by0..=by1 {
            let row = (y as usize) * (w as usize);
            if let Some(s) = mask.get_mut(row + bx0 as usize..=row + bx1 as usize) {
                s.fill(false);
            }
        }
        for (a, b) in &segs {
            stamp(
                &mut mask,
                w,
                h,
                (a.0 * w as f32, a.1 * h as f32),
                (b.0 * w as f32, b.1 * h as f32),
                radius,
            );
        }
        match m.tool {
            Tool::Blur => blocks(
                p,
                &mask,
                (bx0, by0, bx1, by1),
                (radius * 0.9).max(6.0) as u32,
            ),
            _ => {
                let alpha = if m.tool == Tool::Marker { 0.4 } else { 1.0 };
                paint(p, &mask, (bx0, by0, bx1, by1), m.colour, alpha);
            }
        }
    }
}

/// Fills discs of `radius` along the line from `a` to `b` (pixels) into the mask.
fn stamp(mask: &mut [bool], w: u32, h: u32, a: (f32, f32), b: (f32, f32), radius: f32) {
    let len = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
    let step = (radius * 0.5).max(0.5);
    let n = ((len / step).ceil() as usize).clamp(1, 100_000);
    let r2 = radius * radius;
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let (cx, cy) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
        let ys = (cy - radius).floor().max(0.0) as u32;
        let ye = ((cy + radius).ceil().max(0.0) as u32).min(h.saturating_sub(1));
        let xs = (cx - radius).floor().max(0.0) as u32;
        let xe = ((cx + radius).ceil().max(0.0) as u32).min(w.saturating_sub(1));
        for y in ys..=ye {
            let dy = y as f32 + 0.5 - cy;
            for x in xs..=xe {
                let dx = x as f32 + 0.5 - cx;
                if dx * dx + dy * dy <= r2 {
                    if let Some(m) = mask.get_mut((y as usize) * (w as usize) + x as usize) {
                        *m = true;
                    }
                }
            }
        }
    }
}

fn paint(p: &mut Pixels, mask: &[bool], area: (u32, u32, u32, u32), colour: u32, alpha: f32) {
    let (bx0, by0, bx1, by1) = area;
    let c = [(colour >> 16) as u8, (colour >> 8) as u8, colour as u8];
    let w = p.width as usize;
    for y in by0..=by1 {
        for x in bx0..=bx1 {
            let i = (y as usize) * w + x as usize;
            if !mask.get(i).copied().unwrap_or(false) {
                continue;
            }
            if let Some(px) = p.rgba.get_mut(i * 4..i * 4 + 3) {
                for (v, n) in px.iter_mut().zip(c) {
                    *v = (f32::from(*v) * (1.0 - alpha) + f32::from(n) * alpha).round() as u8;
                }
            }
        }
    }
}

/// Big squares of one colour each (the square's average) wherever the mask is.
fn blocks(p: &mut Pixels, mask: &[bool], area: (u32, u32, u32, u32), size: u32) {
    let (bx0, by0, bx1, by1) = area;
    let size = size.max(2);
    let w = p.width as usize;
    let mut y = by0 - by0 % size;
    while y <= by1 {
        let mut x = bx0 - bx0 % size;
        while x <= bx1 {
            let (xe, ye) = ((x + size).min(p.width), (y + size).min(p.height));
            let mut sum = [0u64; 3];
            let mut n = 0u64;
            for yy in y..ye {
                for xx in x..xe {
                    let i = ((yy as usize) * w + xx as usize) * 4;
                    if let Some(px) = p.rgba.get(i..i + 3) {
                        for (s, v) in sum.iter_mut().zip(px) {
                            *s += u64::from(*v);
                        }
                        n += 1;
                    }
                }
            }
            if n > 0 {
                let avg = sum.map(|s| (s / n) as u8);
                for yy in y..ye {
                    for xx in x..xe {
                        let i = (yy as usize) * w + xx as usize;
                        if mask.get(i).copied().unwrap_or(false) {
                            if let Some(px) = p.rgba.get_mut(i * 4..i * 4 + 3) {
                                px.copy_from_slice(&avg);
                            }
                        }
                    }
                }
            }
            x += size;
        }
        y += size;
    }
}

/// A mark's path for the screen while it's being drawn (SVG commands in a 0 to 1000 box).
pub fn path_of(m: &Mark, aspect: f32) -> String {
    let mut s = String::new();
    for (i, (a, b)) in m.segments(aspect).iter().enumerate() {
        let fresh = i == 0 || m.tool.is_shape();
        if fresh {
            s.push_str(&format!("M {:.1} {:.1} ", a.0 * 1000.0, a.1 * 1000.0));
        }
        s.push_str(&format!("L {:.1} {:.1} ", b.0 * 1000.0, b.1 * 1000.0));
    }
    s.trim_end().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grey(w: u32, h: u32) -> Pixels {
        Pixels {
            width: w,
            height: h,
            rgba: [128u8, 128, 128, 255].repeat((w * h) as usize),
        }
    }

    fn at(p: &Pixels, x: u32, y: u32) -> [u8; 4] {
        let i = ((y * p.width + x) * 4) as usize;
        [p.rgba[i], p.rgba[i + 1], p.rgba[i + 2], p.rgba[i + 3]]
    }

    #[test]
    fn a_pen_line_paints_where_it_went_and_nowhere_else() {
        let mut p = grey(100, 50);
        let m = Mark {
            tool: Tool::Pen,
            colour: 0xFF0000,
            size: 0.04,
            points: vec![(0.1, 0.5), (0.9, 0.5)],
        };
        draw(&mut p, &[m]);
        assert_eq!(at(&p, 50, 25), [255, 0, 0, 255]);
        assert_eq!(at(&p, 50, 5), [128, 128, 128, 255]);
        assert_eq!(at(&p, 2, 25), [128, 128, 128, 255]);
    }

    #[test]
    fn the_marker_lets_the_photo_show_through() {
        let mut p = grey(60, 60);
        let m = Mark {
            tool: Tool::Marker,
            colour: 0x000000,
            size: 0.05,
            points: vec![(0.2, 0.5), (0.8, 0.5), (0.2, 0.5)],
        };
        draw(&mut p, &[m]);
        // once, not twice where it went back over itself
        assert_eq!(at(&p, 30, 30)[0], 77);
    }

    #[test]
    fn a_box_is_an_outline_and_blur_hides_detail() {
        let mut p = grey(100, 100);
        let b = Mark {
            tool: Tool::Box,
            colour: 0x0000FF,
            size: 0.02,
            points: vec![(0.2, 0.2), (0.5, 0.4), (0.8, 0.8)],
        };
        draw(&mut p, std::slice::from_ref(&b));
        assert_eq!(at(&p, 50, 20), [0, 0, 255, 255]);
        assert_eq!(at(&p, 50, 50), [128, 128, 128, 255]);
        // a checker board blurred in the middle comes out one colour per square
        let mut c = grey(64, 64);
        for y in 0..64u32 {
            for x in 0..64u32 {
                let v = if (x + y) % 2 == 0 { 0 } else { 255 };
                let i = ((y * 64 + x) * 4) as usize;
                c.rgba[i..i + 3].copy_from_slice(&[v, v, v]);
            }
        }
        let blur = Mark {
            tool: Tool::Blur,
            colour: 0,
            size: 0.06,
            points: vec![(0.5, 0.5)],
        };
        draw(&mut c, &[blur]);
        let (a, b2) = (at(&c, 32, 32), at(&c, 33, 32));
        assert!(a[0] > 60 && a[0] < 200 && (i32::from(a[0]) - i32::from(b2[0])).abs() < 40);
        assert_eq!(at(&c, 0, 0)[0], 0);
    }

    #[test]
    fn the_eraser_takes_away_what_it_rubs() {
        let line = Mark {
            tool: Tool::Line,
            colour: 0,
            size: 0.01,
            points: vec![(0.1, 0.1), (0.9, 0.1)],
        };
        let circle = Mark {
            tool: Tool::Circle,
            colour: 0,
            size: 0.01,
            points: vec![(0.4, 0.4), (0.6, 0.6)],
        };
        let mut marks = vec![line, circle];
        assert!(!erase(&mut marks, 0.5, 0.5, 0.02, 1.0));
        assert!(erase(&mut marks, 0.5, 0.11, 0.02, 1.0));
        assert_eq!(marks.len(), 1);
        assert!(erase(&mut marks, 0.6, 0.5, 0.02, 1.0));
        assert!(marks.is_empty());
    }

    #[test]
    fn an_arrow_has_a_head_and_paths_read() {
        let a = Mark {
            tool: Tool::Arrow,
            colour: 0,
            size: 0.01,
            points: vec![(0.1, 0.5), (0.3, 0.2), (0.9, 0.5)],
        };
        assert_eq!(a.segments(1.0).len(), 3);
        let p = path_of(&a, 1.0);
        assert!(p.starts_with("M 100.0 500.0 L 900.0 500.0 M 900.0 500.0"));
        assert_eq!(Tool::from_index(7), None);
        assert_eq!(Tool::from_index(0), Some(Tool::Pen));
        assert_eq!(TOOLS.len(), 8);
        assert_eq!(COLOURS.len(), 10);
        // broken numbers never escape the photo
        let odd = Mark {
            tool: Tool::Pen,
            colour: 0,
            size: f32::NAN,
            points: vec![(f32::NAN, 2.0), (-1.0, 0.5)],
        };
        let mut p = grey(10, 10);
        draw(&mut p, &[odd]);
    }
}
