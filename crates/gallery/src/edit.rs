//! The photo editor's recipe (handover §5.10): turn, flip, straighten, crop, the sliders and a filter with its
//! strength. Every number is relative (0 to 1, or −1 to 1), so the same recipe draws the quick preview and, on Save,
//! the full-size photo. Our own pixel maths, worked out to look right (handover §6.3: nothing copied from the old
//! filter pack), on RGBA bytes.
//!
//! Also the video editor's times (0.20.4's `VideoEdit`).

/// A slider's name, its range and its words' key.
pub struct Slider {
    /// The key in the recipe.
    pub key: &'static str,
    /// Below zero allowed (−1 to 1); else 0 to 1.
    pub both_ways: bool,
}

/// The sliders, by group (Light, Colour, Detail, Effects).
pub const SLIDERS: &[(&str, &[&str])] = &[
    (
        "light",
        &[
            "brightness",
            "exposure",
            "contrast",
            "highlights",
            "shadows",
        ],
    ),
    ("colour", &["saturation", "vibrance", "warmth", "tint"]),
    ("detail", &["sharpen", "clarity"]),
    ("effects", &["fade", "vignette", "grain"]),
];

/// Sliders that only go one way (0 to 1).
const ONE_WAY: &[&str] = &["sharpen", "clarity", "fade", "vignette", "grain"];

/// The sliders' values.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Light {
    /// −1 to 1.
    pub brightness: f32,
    /// −1 to 1.
    pub exposure: f32,
    /// −1 to 1.
    pub contrast: f32,
    /// −1 to 1.
    pub highlights: f32,
    /// −1 to 1.
    pub shadows: f32,
    /// −1 to 1.
    pub saturation: f32,
    /// −1 to 1.
    pub vibrance: f32,
    /// −1 to 1.
    pub warmth: f32,
    /// −1 to 1.
    pub tint: f32,
    /// 0 to 1.
    pub sharpen: f32,
    /// 0 to 1.
    pub clarity: f32,
    /// 0 to 1.
    pub fade: f32,
    /// 0 to 1.
    pub vignette: f32,
    /// 0 to 1.
    pub grain: f32,
}

impl Light {
    fn slot(&mut self, key: &str) -> Option<&mut f32> {
        Some(match key {
            "brightness" => &mut self.brightness,
            "exposure" => &mut self.exposure,
            "contrast" => &mut self.contrast,
            "highlights" => &mut self.highlights,
            "shadows" => &mut self.shadows,
            "saturation" => &mut self.saturation,
            "vibrance" => &mut self.vibrance,
            "warmth" => &mut self.warmth,
            "tint" => &mut self.tint,
            "sharpen" => &mut self.sharpen,
            "clarity" => &mut self.clarity,
            "fade" => &mut self.fade,
            "vignette" => &mut self.vignette,
            "grain" => &mut self.grain,
            _ => return None,
        })
    }

    /// A slider's value (0 for one it doesn't know).
    pub fn get(&self, key: &str) -> f32 {
        let mut c = *self;
        c.slot(key).map(|v| *v).unwrap_or(0.0)
    }

    /// With one slider set, kept in its range (an unknown one changes nothing).
    pub fn with(mut self, key: &str, v: f32) -> Light {
        let lo = if ONE_WAY.contains(&key) { 0.0 } else { -1.0 };
        if let Some(s) = self.slot(key) {
            *s = if v.is_finite() { v.clamp(lo, 1.0) } else { 0.0 };
        }
        self
    }

    /// Every slider at 0.
    pub fn is_neutral(&self) -> bool {
        *self == Light::default()
    }

    /// Whether drawing needs the pixels around each one (sharpen, clarity).
    pub fn needs_detail(&self) -> bool {
        self.sharpen > 0.0 || self.clarity > 0.0
    }
}

/// The filters, in order (handover §6.3), as their words' keys.
pub const FILTERS: &[&str] = &[
    "gn_filter_none",
    "gn_filter_warm",
    "gn_filter_cool",
    "gn_filter_vivid",
    "gn_filter_faded",
    "gn_filter_bw",
    "gn_filter_film",
    "gn_filter_sunset",
    "gn_filter_soft",
    "gn_filter_ocean",
    "gn_filter_silver",
    "gn_filter_sepia",
];

/// A filter's strength unless the person changes it.
pub const DEFAULT_STRENGTH: f32 = 0.8;

/// The crop's shapes: (words key, width over height; 0 free, -1 the photo's own).
pub const SHAPES: &[(&str, f32)] = &[
    ("gn_shape_free", 0.0),
    ("gn_shape_original", -1.0),
    ("gn_shape_square", 1.0),
    ("gn_shape_4_3", 4.0 / 3.0),
    ("gn_shape_3_4", 3.0 / 4.0),
    ("gn_shape_16_9", 16.0 / 9.0),
    ("gn_shape_9_16", 9.0 / 16.0),
];

/// A crop, relative to the turned, flipped and straightened photo: left, top, width, height, each 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Crop {
    /// Left.
    pub x: f32,
    /// Top.
    pub y: f32,
    /// Width.
    pub w: f32,
    /// Height.
    pub h: f32,
}

impl Default for Crop {
    fn default() -> Crop {
        Crop {
            x: 0.0,
            y: 0.0,
            w: 1.0,
            h: 1.0,
        }
    }
}

impl Crop {
    /// Kept inside the photo, at least 2% each way.
    pub fn clamped(self) -> Crop {
        let f = |v: f32, d: f32| if v.is_finite() { v } else { d };
        let w = f(self.w, 1.0).clamp(0.02, 1.0);
        let h = f(self.h, 1.0).clamp(0.02, 1.0);
        Crop {
            x: f(self.x, 0.0).clamp(0.0, 1.0 - w),
            y: f(self.y, 0.0).clamp(0.0, 1.0 - h),
            w,
            h,
        }
    }

    /// The whole photo.
    pub fn is_whole(&self) -> bool {
        *self == Crop::default()
    }
}

/// A photo edit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Recipe {
    /// Quarter turns to the right (0 to 3).
    pub turns: u8,
    /// Mirrored left to right.
    pub mirror: bool,
    /// Flipped upside down.
    pub flip: bool,
    /// Straightened, in degrees (−45 to 45).
    pub angle: f32,
    /// The crop.
    pub crop: Crop,
    /// The filter (a place in [`FILTERS`]).
    pub filter: usize,
    /// Its strength (0 to 1).
    pub strength: f32,
    /// The sliders.
    pub light: Light,
}

impl Default for Recipe {
    fn default() -> Recipe {
        Recipe {
            turns: 0,
            mirror: false,
            flip: false,
            angle: 0.0,
            crop: Crop::default(),
            filter: 0,
            strength: DEFAULT_STRENGTH,
            light: Light::default(),
        }
    }
}

impl Recipe {
    /// Nothing changed.
    pub fn is_empty(&self) -> bool {
        self.turns.is_multiple_of(4)
            && !self.mirror
            && !self.flip
            && self.angle.abs() < 0.05
            && self.crop.is_whole()
            && (self.filter == 0 || self.strength <= 0.0)
            && self.light.is_neutral()
    }

    /// Turned a quarter left (-1) or right (1).
    pub fn turned(mut self, by: i8) -> Recipe {
        self.turns = ((i16::from(self.turns) + i16::from(by)).rem_euclid(4)) as u8;
        self.crop = Crop::default();
        self
    }
}

/// How far a straightened photo zooms in so no corner shows empty (0.20.4's `Render.straightenScale`).
pub fn straighten_scale(w: f32, h: f32, degrees: f32) -> f32 {
    if w <= 0.0 || h <= 0.0 {
        return 1.0;
    }
    let r = degrees.abs().to_radians();
    let (c, s) = (r.cos(), r.sin());
    let need_w = w * c + h * s;
    let need_h = w * s + h * c;
    (w / need_w).min(h / need_h).min(1.0)
}

/// RGBA pixels with their size.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pixels {
    /// Wide.
    pub width: u32,
    /// High.
    pub height: u32,
    /// `width × height × 4` bytes.
    pub rgba: Vec<u8>,
}

impl Pixels {
    fn at(&self, x: u32, y: u32) -> [u8; 4] {
        let i = ((y as usize) * (self.width as usize) + x as usize) * 4;
        match self.rgba.get(i..i + 4) {
            Some([r, g, b, a]) => [*r, *g, *b, *a],
            _ => [0, 0, 0, 0],
        }
    }

    fn blank(width: u32, height: u32) -> Pixels {
        Pixels {
            width,
            height,
            rgba: vec![0; (width as usize) * (height as usize) * 4],
        }
    }

    fn put(&mut self, x: u32, y: u32, p: [u8; 4]) {
        let i = ((y as usize) * (self.width as usize) + x as usize) * 4;
        if let Some(s) = self.rgba.get_mut(i..i + 4) {
            s.copy_from_slice(&p);
        }
    }

    fn ok(&self) -> bool {
        self.rgba.len() == (self.width as usize) * (self.height as usize) * 4
    }
}

/// Turns, mirrors, flips, straightens and crops (the photo's shape); the colours come after ([`colours`]).
pub fn shape(p: &Pixels, r: &Recipe) -> Pixels {
    if !p.ok() || p.width == 0 || p.height == 0 {
        return p.clone();
    }
    let mut cur = p.clone();
    for _ in 0..(r.turns % 4) {
        let mut out = Pixels::blank(cur.height, cur.width);
        for y in 0..cur.height {
            for x in 0..cur.width {
                out.put(cur.height - 1 - y, x, cur.at(x, y));
            }
        }
        cur = out;
    }
    if r.mirror || r.flip {
        let mut out = Pixels::blank(cur.width, cur.height);
        for y in 0..cur.height {
            for x in 0..cur.width {
                let sx = if r.mirror { cur.width - 1 - x } else { x };
                let sy = if r.flip { cur.height - 1 - y } else { y };
                out.put(x, y, cur.at(sx, sy));
            }
        }
        cur = out;
    }
    if r.angle.abs() >= 0.05 {
        let (w, h) = (cur.width as f32, cur.height as f32);
        let k = straighten_scale(w, h, r.angle);
        let a = r.angle.to_radians();
        let (c, s) = (a.cos(), a.sin());
        let mut out = Pixels::blank(cur.width, cur.height);
        for y in 0..cur.height {
            for x in 0..cur.width {
                let dx = (x as f32 + 0.5 - w / 2.0) * k;
                let dy = (y as f32 + 0.5 - h / 2.0) * k;
                let sx = dx * c + dy * s + w / 2.0;
                let sy = -dx * s + dy * c + h / 2.0;
                let (ix, iy) = (
                    sx.floor().clamp(0.0, w - 1.0) as u32,
                    sy.floor().clamp(0.0, h - 1.0) as u32,
                );
                out.put(x, y, cur.at(ix, iy));
            }
        }
        cur = out;
    }
    let c = r.crop.clamped();
    if !c.is_whole() {
        let x0 = (c.x * cur.width as f32).round() as u32;
        let y0 = (c.y * cur.height as f32).round() as u32;
        let w =
            ((c.w * cur.width as f32).round() as u32).clamp(1, cur.width - x0.min(cur.width - 1));
        let h = ((c.h * cur.height as f32).round() as u32)
            .clamp(1, cur.height - y0.min(cur.height - 1));
        let mut out = Pixels::blank(w, h);
        for y in 0..h {
            for x in 0..w {
                out.put(
                    x,
                    y,
                    cur.at((x0 + x).min(cur.width - 1), (y0 + y).min(cur.height - 1)),
                );
            }
        }
        cur = out;
    }
    cur
}

/// Grain's noise for a pixel: the same every time, −0.5 to 0.5 (0.20.4's `Render.noise`).
pub fn noise(x: u32, y: u32) -> f32 {
    let mut h = x.wrapping_mul(374_761_393) ^ y.wrapping_mul(668_265_263);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^= h >> 16;
    (h & 0xFFFF) as f32 / 65_535.0 - 0.5
}

fn luma(r: f32, g: f32, b: f32) -> f32 {
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// A filter's colour change on one pixel (0 to 1 each).
fn filter_px(f: usize, [r, g, b]: [f32; 3]) -> [f32; 3] {
    let l = luma(r, g, b);
    let sat = |k: f32, [r, g, b]: [f32; 3]| {
        let l = luma(r, g, b);
        [l + (r - l) * k, l + (g - l) * k, l + (b - l) * k]
    };
    let contrast = |k: f32, [r, g, b]: [f32; 3]| {
        [
            (r - 0.5) * k + 0.5,
            (g - 0.5) * k + 0.5,
            (b - 0.5) * k + 0.5,
        ]
    };
    let lift = |lo: f32, [r, g, b]: [f32; 3]| {
        [
            lo + r * (1.0 - lo),
            lo + g * (1.0 - lo),
            lo + b * (1.0 - lo),
        ]
    };
    match f {
        1 => [r * 1.08 + 0.02, g * 1.02, b * 0.88],
        2 => [r * 0.9, g * 1.0, b * 1.1 + 0.02],
        3 => contrast(1.12, sat(1.4, [r, g, b])),
        4 => lift(0.1, contrast(0.85, sat(0.7, [r, g, b]))),
        5 => contrast(1.1, [l, l, l]),
        6 => lift(0.05, contrast(1.15, sat(0.85, [r * 1.04, g, b * 0.94]))),
        7 => sat(1.15, [r * 1.12 + 0.03, g * 0.98, b * 0.85 + 0.03]),
        8 => lift(0.06, contrast(0.88, [r * 1.02 + 0.03, g + 0.03, b + 0.03])),
        9 => sat(1.1, [r * 0.85, g * 1.02 + 0.02, b * 1.12 + 0.04]),
        10 => lift(0.08, contrast(1.05, [l * 0.98, l, l * 1.04])),
        11 => [
            l * 1.07 + 0.08 * (1.0 - l),
            l * 0.95 + 0.05 * (1.0 - l),
            l * 0.78 + 0.02 * (1.0 - l),
        ],
        _ => [r, g, b],
    }
}

/// The sliders' change on one pixel, before the position-based ones.
fn light_px(l: &Light, [mut r, mut g, mut b]: [f32; 3]) -> [f32; 3] {
    if l.exposure != 0.0 {
        let k = 2f32.powf(l.exposure * 1.5);
        r *= k;
        g *= k;
        b *= k;
    }
    if l.brightness != 0.0 {
        let k = l.brightness * 0.3;
        r += k;
        g += k;
        b += k;
    }
    let y = luma(r, g, b).clamp(0.0, 1.0);
    if l.shadows != 0.0 {
        let w = (1.0 - y / 0.5).clamp(0.0, 1.0);
        let k = l.shadows * 0.35 * w;
        r += k;
        g += k;
        b += k;
    }
    if l.highlights != 0.0 {
        let w = ((y - 0.5) / 0.5).clamp(0.0, 1.0);
        let k = l.highlights * 0.35 * w;
        r += k;
        g += k;
        b += k;
    }
    if l.contrast != 0.0 {
        let k = 1.0 + l.contrast * 0.6;
        r = (r - 0.5) * k + 0.5;
        g = (g - 0.5) * k + 0.5;
        b = (b - 0.5) * k + 0.5;
    }
    if l.warmth != 0.0 {
        r += l.warmth * 0.08;
        b -= l.warmth * 0.08;
    }
    if l.tint != 0.0 {
        g -= l.tint * 0.06;
        r += l.tint * 0.03;
        b += l.tint * 0.03;
    }
    if l.saturation != 0.0 || l.vibrance != 0.0 {
        let y = luma(r, g, b);
        let mx = r.max(g).max(b);
        let mn = r.min(g).min(b);
        let now = (mx - mn).clamp(0.0, 1.0);
        let k = 1.0 + l.saturation + l.vibrance * (1.0 - now);
        r = y + (r - y) * k;
        g = y + (g - y) * k;
        b = y + (b - y) * k;
    }
    if l.fade > 0.0 {
        let lo = l.fade * 0.18;
        r = lo + r * (1.0 - lo * 1.5);
        g = lo + g * (1.0 - lo * 1.5);
        b = lo + b * (1.0 - lo * 1.5);
    }
    [r, g, b]
}

/// The colours: sliders, then the filter at its strength, then sharpen and clarity, vignette and grain. With every
/// slider at 0 and no filter (or none of its strength) the pixels come back unchanged.
pub fn colours(p: &Pixels, r: &Recipe) -> Pixels {
    let filtered = r.filter != 0 && r.strength > 0.0;
    if !p.ok() || (!filtered && r.light.is_neutral()) {
        return p.clone();
    }
    let l = &r.light;
    let mut out = p.clone();
    let k = r.strength.clamp(0.0, 1.0);
    let (w, h) = (p.width as f32, p.height as f32);
    let detail = if l.needs_detail() {
        Some(blur3(p))
    } else {
        None
    };
    for y in 0..p.height {
        for x in 0..p.width {
            let [r0, g0, b0, a] = p.at(x, y);
            let mut c = [
                f32::from(r0) / 255.0,
                f32::from(g0) / 255.0,
                f32::from(b0) / 255.0,
            ];
            if let Some(bl) = &detail {
                let [br, bg, bb, _] = bl.at(x, y);
                let amt = l.sharpen * 1.2 + l.clarity * 0.6;
                let [cr, cg, cb] = c;
                c = [
                    cr + (cr - f32::from(br) / 255.0) * amt,
                    cg + (cg - f32::from(bg) / 255.0) * amt,
                    cb + (cb - f32::from(bb) / 255.0) * amt,
                ];
            }
            c = light_px(l, c);
            if filtered {
                let [fr, fg, fb] = filter_px(r.filter, c);
                let [cr, cg, cb] = c;
                c = [cr + (fr - cr) * k, cg + (fg - cg) * k, cb + (fb - cb) * k];
            }
            if l.vignette > 0.0 {
                let dx = (x as f32 + 0.5) / w - 0.5;
                let dy = (y as f32 + 0.5) / h - 0.5;
                let d =
                    ((dx * dx + dy * dy).sqrt() / std::f32::consts::FRAC_1_SQRT_2).clamp(0.0, 1.0);
                let m = 1.0 - l.vignette * 0.7 * d * d;
                c = c.map(|v| v * m);
            }
            if l.grain > 0.0 {
                let n = noise(x, y) * l.grain * 0.25;
                c = c.map(|v| v + n);
            }
            let [cr, cg, cb] = c.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8);
            out.put(x, y, [cr, cg, cb, a]);
        }
    }
    out
}

fn blur3(p: &Pixels) -> Pixels {
    let mut out = p.clone();
    for y in 0..p.height {
        for x in 0..p.width {
            let mut s = [0u32; 4];
            let mut n = 0u32;
            for dy in -1i64..=1 {
                for dx in -1i64..=1 {
                    let (nx, ny) = (i64::from(x) + dx, i64::from(y) + dy);
                    if nx >= 0 && ny >= 0 && nx < i64::from(p.width) && ny < i64::from(p.height) {
                        let q = p.at(nx as u32, ny as u32);
                        for (a, b) in s.iter_mut().zip(q) {
                            *a += u32::from(b);
                        }
                        n += 1;
                    }
                }
            }
            let n = n.max(1);
            let [a, b, c, d] = s;
            out.put(
                x,
                y,
                [(a / n) as u8, (b / n) as u8, (c / n) as u8, (d / n) as u8],
            );
        }
    }
    out
}

/// The whole recipe: the shape, then the colours.
pub fn draw(p: &Pixels, r: &Recipe) -> Pixels {
    colours(&shape(p, r), r)
}

/// Auto from a brightness histogram (256 counts) of `total` pixels: lifts a dark photo, calms a bright one, leaves a
/// good one alone (0.20.4's `Render.autoFrom`).
pub fn auto(hist: &[u32; 256], total: u32) -> Light {
    if total == 0 {
        return Light::default();
    }
    let mut seen = 0u64;
    let (mut lo, mut hi, mut mid) = (None, None, None);
    for (i, c) in hist.iter().enumerate() {
        seen += u64::from(*c);
        let part = seen as f64 / f64::from(total);
        if lo.is_none() && part >= 0.02 {
            lo = Some(i);
        }
        if mid.is_none() && part >= 0.5 {
            mid = Some(i);
        }
        if hi.is_none() && part >= 0.98 {
            hi = Some(i);
        }
    }
    let (lo, mid, hi) = (
        lo.unwrap_or(0) as f32,
        mid.unwrap_or(128) as f32,
        hi.unwrap_or(255) as f32,
    );
    let exposure = ((118.0 - mid) / 118.0 * 0.9).clamp(-0.6, 0.8);
    let exposure = if exposure.abs() < 0.08 { 0.0 } else { exposure };
    let spread = hi - lo;
    let contrast = if spread < 150.0 {
        ((150.0 - spread) / 150.0 * 0.5).clamp(0.0, 0.4)
    } else {
        0.0
    };
    let shadows = if mid < 90.0 {
        ((90.0 - mid) / 90.0 * 0.6).clamp(0.0, 0.5)
    } else {
        0.0
    };
    Light {
        exposure,
        contrast,
        shadows,
        ..Light::default()
    }
}

/// The video editor's kept part and changes (0.20.4's `VideoEdit`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct VideoEdit {
    /// From (ms).
    pub start: i64,
    /// To (ms; 0 means the end).
    pub end: i64,
    /// Without its sound.
    pub mute: bool,
    /// Quarter turns.
    pub turns: u8,
}

impl VideoEdit {
    /// Nothing changed for a video `length` ms long.
    pub fn is_empty(&self, length: i64) -> bool {
        let end = if self.end <= 0 { length } else { self.end };
        self.start <= 0 && end >= length && !self.mute && self.turns.is_multiple_of(4)
    }

    /// Only the ends cut.
    pub fn only_cut(&self) -> bool {
        !self.mute && self.turns.is_multiple_of(4)
    }
}

/// The kept part in order and inside the video, at least half a second (0.20.4's `VideoEdit.clampRange`).
pub fn clamp_range(start: i64, end: i64, length: i64) -> (i64, i64) {
    let length = length.max(0);
    let gap = 500.min(length);
    let s = start.clamp(0, (length - gap).max(0));
    let e = end.clamp(s + gap, length.max(s + gap));
    (s, e.min(length.max(gap)))
}

/// A time in the video editor ("0:04.5" under a minute with tenths, "1:23", "1:02:03").
pub fn time(ms: i64) -> String {
    let ms = ms.max(0);
    let s = ms / 1000;
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    } else if ms >= 10_000 {
        format!("{}:{:02}", s / 60, s % 60)
    } else {
        format!("0:{:02}.{}", s, ms % 1000 / 100)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn photo(w: u32, h: u32) -> Pixels {
        let mut rgba = Vec::new();
        for y in 0..h {
            for x in 0..w {
                rgba.extend_from_slice(&[
                    (x * 37 % 256) as u8,
                    (y * 53 % 256) as u8,
                    ((x + y) * 11 % 256) as u8,
                    255,
                ]);
            }
        }
        Pixels {
            width: w,
            height: h,
            rgba,
        }
    }

    // 0.20.4's EditsTest and Edits020Test
    #[test]
    fn sliders_stay_in_range() {
        let l = Light::default()
            .with("exposure", 3.0)
            .with("contrast", -4.0)
            .with("fade", -0.5);
        assert_eq!(l.exposure, 1.0);
        assert_eq!(l.contrast, -1.0);
        assert_eq!(l.fade, 0.0);
        assert_eq!(l.get("exposure"), 1.0);
        assert_eq!(l.get("nonsense"), 0.0);
        assert_eq!(l, l.with("nonsense", 1.0));
        let l = Light::default()
            .with("sharpen", -1.0)
            .with("grain", 2.0)
            .with("vibrance", -3.0)
            .with("clarity", 0.4);
        assert_eq!(l.sharpen, 0.0);
        assert_eq!(l.grain, 1.0);
        assert_eq!(l.vibrance, -1.0);
        assert!(l.needs_detail());
        assert!(!Light::default().with("brightness", 0.2).needs_detail());
    }

    #[test]
    fn an_untouched_recipe_is_empty() {
        assert!(Recipe::default().is_empty());
        assert!(Light::default().is_neutral());
        assert!(!Recipe {
            turns: 1,
            ..Recipe::default()
        }
        .is_empty());
        assert!(!Recipe {
            light: Light {
                warmth: 0.2,
                ..Light::default()
            },
            ..Recipe::default()
        }
        .is_empty());
        assert!(!Recipe {
            angle: 2.5,
            ..Recipe::default()
        }
        .is_empty());
        assert!(!Recipe {
            filter: 1,
            strength: 0.5,
            ..Recipe::default()
        }
        .is_empty());
        assert_eq!(Recipe::default().turned(-1).turns, 3);
    }

    #[test]
    fn straightening_zooms_in_just_enough() {
        assert!((straighten_scale(4000.0, 3000.0, 0.0) - 1.0).abs() < 1e-4);
        let s = straighten_scale(4000.0, 3000.0, 10.0);
        assert!(s < 1.0 && s > 0.7);
        assert!((s - straighten_scale(4000.0, 3000.0, -10.0)).abs() < 1e-4);
        let r = 10f32.to_radians();
        assert!(s * (4000.0 * r.cos() + 3000.0 * r.sin()) <= 4000.5);
        assert!(s * (4000.0 * r.sin() + 3000.0 * r.cos()) <= 3000.5);
    }

    #[test]
    fn grain_is_the_same_each_time() {
        assert_eq!(noise(10, 20), noise(10, 20));
        assert!((0..100)
            .map(|i| noise(i, 7))
            .all(|n| (-0.5..=0.5).contains(&n)));
    }

    #[test]
    fn each_filter_and_slider_at_zero_leaves_pixels_alone() {
        let p = photo(9, 7);
        assert_eq!(colours(&p, &Recipe::default()), p);
        for f in 0..FILTERS.len() {
            assert_eq!(
                colours(
                    &p,
                    &Recipe {
                        filter: f,
                        strength: 0.0,
                        ..Recipe::default()
                    }
                ),
                p,
                "{f}"
            );
        }
        for (_, keys) in SLIDERS {
            for k in *keys {
                let r = Recipe {
                    light: Light::default().with(k, 0.0),
                    ..Recipe::default()
                };
                assert_eq!(colours(&p, &r), p, "{k}");
                let r = Recipe {
                    light: Light::default().with(k, 0.6),
                    ..Recipe::default()
                };
                assert_ne!(colours(&p, &r), p, "{k} does something");
            }
        }
        for f in 1..FILTERS.len() {
            assert_ne!(
                colours(
                    &p,
                    &Recipe {
                        filter: f,
                        ..Recipe::default()
                    }
                ),
                p,
                "filter {f} does something"
            );
        }
    }

    #[test]
    fn the_shape_follows_the_recipe() {
        let p = photo(4, 2);
        let t = shape(
            &p,
            &Recipe {
                turns: 1,
                ..Recipe::default()
            },
        );
        assert_eq!((t.width, t.height), (2, 4));
        // turned right: the old bottom-left corner is now the top-left
        assert_eq!(t.at(0, 0), p.at(0, 1));
        let four = shape(
            &p,
            &Recipe {
                turns: 4,
                ..Recipe::default()
            },
        );
        assert_eq!(four, p);
        let m = shape(
            &p,
            &Recipe {
                mirror: true,
                ..Recipe::default()
            },
        );
        assert_eq!(m.at(0, 0), p.at(3, 0));
        let c = shape(
            &p,
            &Recipe {
                crop: Crop {
                    x: 0.5,
                    y: 0.0,
                    w: 0.5,
                    h: 1.0,
                },
                ..Recipe::default()
            },
        );
        assert_eq!((c.width, c.height), (2, 2));
        assert_eq!(c.at(0, 0), p.at(2, 0));
    }

    #[test]
    fn preview_and_full_size_match() {
        // the same relative crop on a small and a big copy keeps the same part and shape
        let r = Recipe {
            turns: 1,
            crop: Crop {
                x: 0.25,
                y: 0.25,
                w: 0.5,
                h: 0.5,
            },
            ..Recipe::default()
        };
        let small = shape(&photo(40, 30), &r);
        let big = shape(&photo(400, 300), &r);
        assert_eq!(
            (small.width * 10, small.height * 10),
            (big.width, big.height)
        );
    }

    #[test]
    fn auto_brightens_a_dark_photo_and_leaves_a_good_one_alone() {
        let mut dark = [0u32; 256];
        for c in dark.iter_mut().take(60) {
            *c = 100;
        }
        let a = auto(&dark, 6000);
        assert!(a.exposure > 0.2);
        assert!(a.shadows > 0.0);
        let mut good = [0u32; 256];
        for c in good.iter_mut().take(250).skip(10) {
            *c = 10;
        }
        let b = auto(&good, 2400);
        assert!(b.exposure.abs() < 0.1);
        assert_eq!(b.contrast, 0.0);
        assert_eq!(auto(&[0; 256], 0), Light::default());
    }

    // 0.20.4's VideoEditTest
    #[test]
    fn video_times_and_parts() {
        assert_eq!(time(4500), "0:04.5");
        assert_eq!(time(12_400), "0:12");
        assert_eq!(time(83_000), "1:23");
        assert_eq!(time(3_723_000), "1:02:03");
        assert_eq!(time(-5), "0:00.0");
        assert_eq!(clamp_range(1000, 5000, 10_000), (1000, 5000));
        assert_eq!(clamp_range(4000, 3000, 10_000), (4000, 4500));
        assert_eq!(clamp_range(12_000, 20_000, 10_000), (9500, 10_000));
        assert_eq!(clamp_range(0, 0, 400), (0, 400));
        assert!(VideoEdit {
            start: 0,
            end: 10_000,
            ..Default::default()
        }
        .is_empty(10_000));
        assert!(VideoEdit::default().is_empty(10_000));
        assert!(!VideoEdit {
            start: 0,
            end: 8000,
            ..Default::default()
        }
        .is_empty(10_000));
        assert!(!VideoEdit {
            end: 10_000,
            mute: true,
            ..Default::default()
        }
        .is_empty(10_000));
        assert!(!VideoEdit {
            end: 10_000,
            turns: 1,
            ..Default::default()
        }
        .is_empty(10_000));
        assert!(VideoEdit {
            end: 10_000,
            ..Default::default()
        }
        .only_cut());
    }
}
