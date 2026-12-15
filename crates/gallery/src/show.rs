//! Slideshow (handover §5.12, 0.20.4's choices and keys), Resize (0.20.4's "a number between 10 and 90") and pinching
//! the grid (§6.2): the rules, with no phone.

use crate::media::Medium;

/// How one photo gives way to the next (`slideshow_animation`: 0 none, 1 slide, 2 fade).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Animation {
    /// Straight to the next.
    None,
    /// The next slides in.
    Slide,
    /// The next fades in.
    Fade,
}

impl Animation {
    /// From the kept number.
    pub fn from_number(n: i64) -> Animation {
        match n {
            0 => Animation::None,
            2 => Animation::Fade,
            _ => Animation::Slide,
        }
    }
}

/// The slideshow's choices, as 0.20.4 kept them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Slideshow {
    /// Seconds each photo shows (1 to 300).
    pub seconds: i64,
    /// Videos come too.
    pub videos: bool,
    /// GIFs come too.
    pub gifs: bool,
    /// In a random order.
    pub random: bool,
    /// Backwards.
    pub backwards: bool,
    /// Starts again at the end.
    pub again: bool,
    /// How photos give way.
    pub animation: Animation,
}

impl Default for Slideshow {
    fn default() -> Slideshow {
        Slideshow {
            seconds: 5,
            videos: false,
            gifs: false,
            random: false,
            backwards: false,
            again: false,
            animation: Animation::Slide,
        }
    }
}

/// The slideshow's order through `list` (places in it), starting at `from`: photos only unless videos or GIFs are
/// asked for; forwards from `from` to the end then from the start up to it; backwards the other way; random from
/// `seed` (the one at `from` first, if it can show).
pub fn order(list: &[Medium], from: usize, s: &Slideshow, seed: u64) -> Vec<usize> {
    let shows = |m: &Medium| {
        if m.video {
            s.videos
        } else if m.is_gif() {
            s.gifs
        } else {
            true
        }
    };
    let n = list.len();
    if n == 0 {
        return Vec::new();
    }
    let from = from.min(n - 1);
    let mut out: Vec<usize> = if s.backwards {
        (0..n).map(|i| (from + n - i) % n).collect()
    } else {
        (0..n).map(|i| (from + i) % n).collect()
    };
    out.retain(|i| list.get(*i).is_some_and(shows));
    if s.random && out.len() > 2 {
        // the first stays first; the rest shuffled (Fisher–Yates on a small fixed generator)
        let mut x = seed | 1;
        let mut next = || {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x
        };
        for i in (2..out.len()).rev() {
            let j = 1 + (next() % (i as u64)) as usize;
            out.swap(i, j);
        }
    }
    out
}

/// The smallest and largest Resize percentages (0.20.4's "a number between 10 and 90").
pub const RESIZE_RANGE: (u32, u32) = (10, 90);

/// A Resize percentage typed, or None when it isn't a whole number from 10 to 90.
pub fn resize_percent(text: &str) -> Option<u32> {
    let n: u32 = text.trim().trim_end_matches('%').trim().parse().ok()?;
    (RESIZE_RANGE.0..=RESIZE_RANGE.1).contains(&n).then_some(n)
}

/// A photo's size after Resize at `percent`: each side, at least 1 pixel.
pub fn resized(width: u32, height: u32, percent: u32) -> (u32, u32) {
    let k = f64::from(percent.clamp(1, 100)) / 100.0;
    let side = |v: u32| ((f64::from(v) * k).round() as u32).max(1);
    (side(width), side(height))
}

/// Photos across after a pinch of `scale` (above 1 spreads the fingers: bigger photos, fewer across), snapped to
/// whole columns, 2 to 6. A small pinch changes nothing.
pub fn columns_after_pinch(now: i64, scale: f32) -> i64 {
    if !scale.is_finite() || scale <= 0.0 {
        return now.clamp(2, 6);
    }
    let steps = (scale.ln() / 1.3f32.ln()).round() as i64;
    (now - steps).clamp(2, 6)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(name: &str, video: bool) -> Medium {
        Medium {
            path: format!("/p/{name}"),
            name: name.into(),
            video,
            ..Default::default()
        }
    }

    #[test]
    fn the_order_starts_where_you_are() {
        let list = vec![
            m("a.jpg", false),
            m("b.mp4", true),
            m("c.gif", false),
            m("d.jpg", false),
            m("e.jpg", false),
        ];
        let s = Slideshow::default();
        assert_eq!(order(&list, 3, &s, 1), vec![3, 4, 0]);
        let all = Slideshow {
            videos: true,
            gifs: true,
            ..s
        };
        assert_eq!(order(&list, 1, &all, 1), vec![1, 2, 3, 4, 0]);
        let back = Slideshow {
            backwards: true,
            ..s
        };
        assert_eq!(order(&list, 3, &back, 1), vec![3, 0, 4]);
        let random = Slideshow {
            random: true,
            videos: true,
            gifs: true,
            ..s
        };
        let r = order(&list, 2, &random, 99);
        assert_eq!(r[0], 2);
        let mut sorted = r.clone();
        sorted.sort_unstable();
        assert_eq!(sorted, vec![0, 1, 2, 3, 4]);
        assert_eq!(order(&list, 2, &random, 99), r);
        assert!(order(&[], 0, &s, 1).is_empty());
        assert_eq!(Animation::from_number(2), Animation::Fade);
        assert_eq!(Animation::from_number(7), Animation::Slide);
    }

    #[test]
    fn resize_and_pinch() {
        assert_eq!(resize_percent(" 50 "), Some(50));
        assert_eq!(resize_percent("75%"), Some(75));
        assert_eq!(resize_percent("5"), None);
        assert_eq!(resize_percent("91"), None);
        assert_eq!(resize_percent("half"), None);
        assert_eq!(resized(4000, 3000, 50), (2000, 1500));
        assert_eq!(resized(3, 1, 10), (1, 1));
        assert_eq!(columns_after_pinch(4, 1.05), 4);
        assert_eq!(columns_after_pinch(4, 1.4), 3);
        assert_eq!(columns_after_pinch(4, 0.7), 5);
        assert_eq!(columns_after_pinch(3, 5.0), 2);
        assert_eq!(columns_after_pinch(5, 0.1), 6);
        assert_eq!(columns_after_pinch(4, f32::NAN), 4);
    }
}
