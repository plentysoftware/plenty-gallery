//! The grid by day (handover §5.1: "Today", "Yesterday", then "Saturday 12 December"), by month, memories (this day
//! or the day either side, in earlier years, newest year first, up to 6) and Photos' search (names, folder names,
//! days and months: "Saturday", "December").

use jiff::civil::Date;
use jiff::tz::TimeZone;
use jiff::Timestamp;

use crate::words::{count, w};

const DAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];
const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// The day a moment falls on, in `tz`.
pub fn day_of(ms: i64, tz: &TimeZone) -> Date {
    Timestamp::from_millisecond(ms)
        .map(|t| t.to_zoned(tz.clone()).date())
        .unwrap_or_default()
}

/// The day in a photo's EXIF "taken" (year, month, day, hour, minute, second), as the camera's clock showed it; for
/// Details when Android's index has no date taken.
pub fn exif_day(taken: (i32, u32, u32, u32, u32, u32)) -> Option<Date> {
    let (y, m, d, ..) = taken;
    Date::new(
        i16::try_from(y).ok()?,
        i8::try_from(m).ok()?,
        i8::try_from(d).ok()?,
    )
    .ok()
}

fn weekday_name(d: Date) -> &'static str {
    let i = usize::try_from(d.weekday().to_monday_zero_offset()).unwrap_or(0);
    DAYS.get(i).copied().unwrap_or("")
}

fn month_name(month: i8) -> &'static str {
    usize::try_from(month - 1)
        .ok()
        .and_then(|i| MONTHS.get(i))
        .copied()
        .unwrap_or("")
}

/// A day's heading: "Today", "Yesterday", "Saturday 12 December", with the year when it isn't this year
/// ("Saturday 12 December 2025").
pub fn day_heading(day: Date, today: Date) -> String {
    if day == today {
        return w("gn_today");
    }
    if today.yesterday().ok() == Some(day) {
        return w("gn_yesterday");
    }
    let base = format!(
        "{} {} {}",
        weekday_name(day),
        day.day(),
        month_name(day.month())
    );
    if day.year() == today.year() {
        base
    } else {
        format!("{base} {}", day.year())
    }
}

/// A month's heading: "December", or "December 2025" in another year.
pub fn month_heading(day: Date, today: Date) -> String {
    if day.year() == today.year() {
        month_name(day.month()).to_string()
    } else {
        format!("{} {}", month_name(day.month()), day.year())
    }
}

/// A group of the grid: its heading and the places (in the list given) of what's in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    /// "Today", "Saturday 12 December", "December".
    pub heading: String,
    /// Places in the list given, in order.
    pub items: Vec<usize>,
}

/// Groups moments (already in the order they show) by day, or by month when `monthly`, keeping their order.
pub fn group(moments: &[i64], tz: &TimeZone, today: Date, monthly: bool) -> Vec<Group> {
    let mut out: Vec<Group> = Vec::new();
    let mut last: Option<Date> = None;
    for (i, ms) in moments.iter().enumerate() {
        let d = day_of(*ms, tz);
        let key = if monthly { d.first_of_month() } else { d };
        match (last, out.last_mut()) {
            (Some(l), Some(g)) if l == key => g.items.push(i),
            _ => {
                out.push(Group {
                    heading: if monthly {
                        month_heading(d, today)
                    } else {
                        day_heading(d, today)
                    },
                    items: vec![i],
                });
                last = Some(key);
            }
        }
    }
    out
}

/// One memory: how many years ago, its words ("1 year ago"), and the places of its photos (newest first as given).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Memory {
    /// Years ago.
    pub years: i16,
    /// "1 year ago".
    pub title: String,
    /// Places in the list given.
    pub items: Vec<usize>,
}

/// Memories (0.20.4's `Memories.find`): photos from this day, or the day either side, in earlier years; newest year
/// first, up to 6.
pub fn memories(moments: &[i64], tz: &TimeZone, today: Date) -> Vec<Memory> {
    let mut by_year: Vec<(i16, Vec<usize>)> = Vec::new();
    for (i, ms) in moments.iter().enumerate() {
        let d = day_of(*ms, tz);
        if d.year() >= today.year() {
            continue;
        }
        // the same day this year (29 February counts as 28 February in other years)
        let here = Date::new(today.year(), d.month(), d.day())
            .or_else(|_| Date::new(today.year(), d.month(), 28));
        let Ok(here) = here else { continue };
        let apart = (here - today).get_days().abs();
        if apart <= 1 {
            match by_year.iter_mut().find(|(y, _)| *y == d.year()) {
                Some((_, v)) => v.push(i),
                None => by_year.push((d.year(), vec![i])),
            }
        }
    }
    by_year.sort_by_key(|y| std::cmp::Reverse(y.0));
    by_year
        .into_iter()
        .take(6)
        .map(|(y, items)| {
            let years = today.year() - y;
            Memory {
                years,
                title: count("pg_years_ago", i64::from(years)),
                items,
            }
        })
        .collect()
}

/// Whether Photos' search finds this: its name or folder's name has the words, or they name its day or month
/// ("sat", "Saturday", "dec", "December 2025") or year.
pub fn matches(query: &str, name: &str, folder: &str, ms: i64, tz: &TimeZone) -> bool {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return true;
    }
    let folder_name = folder.rsplit('/').next().unwrap_or(folder);
    if name.to_lowercase().contains(&q) || folder_name.to_lowercase().contains(&q) {
        return true;
    }
    let d = day_of(ms, tz);
    let words: Vec<&str> = q.split_whitespace().collect();
    words.iter().all(|word| {
        let named = |full: &str| word.len() >= 3 && full.to_lowercase().starts_with(word);
        named(weekday_name(d))
            || named(month_name(d.month()))
            || *word == d.year().to_string()
            || *word == d.day().to_string()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    fn tz() -> TimeZone {
        TimeZone::fixed(jiff::tz::offset(10))
    }

    fn ms(d: Date, h: i8) -> i64 {
        d.at(h, 0, 0, 0)
            .to_zoned(tz())
            .unwrap()
            .timestamp()
            .as_millisecond()
    }

    #[test]
    fn an_exif_date_gives_its_day() {
        assert_eq!(exif_day((2024, 7, 3, 9, 30, 0)), Some(date(2024, 7, 3)));
        assert_eq!(exif_day((2024, 13, 3, 0, 0, 0)), None);
        assert_eq!(exif_day((0, 0, 0, 0, 0, 0)), None);
    }

    #[test]
    fn headings() {
        let today = date(2026, 12, 16);
        assert_eq!(day_heading(today, today), "Today");
        assert_eq!(day_heading(date(2026, 12, 15), today), "Yesterday");
        assert_eq!(
            day_heading(date(2026, 12, 12), today),
            "Saturday 12 December"
        );
        assert_eq!(
            day_heading(date(2025, 12, 13), today),
            "Saturday 13 December 2025"
        );
        assert_eq!(month_heading(date(2025, 3, 2), today), "March 2025");
    }

    #[test]
    fn grouped_by_day_in_order() {
        let today = date(2026, 12, 16);
        let m = [
            ms(today, 9),
            ms(today, 7),
            ms(date(2026, 12, 15), 23),
            ms(date(2026, 12, 12), 1),
        ];
        let g = group(&m, &tz(), today, false);
        assert_eq!(g.len(), 3);
        assert_eq!(g[0].items, vec![0, 1]);
        assert_eq!(g[1].heading, "Yesterday");
        let g = group(&m, &tz(), today, true);
        assert_eq!(g.len(), 1);
        assert_eq!(g[0].heading, "December");
    }

    #[test]
    fn memories_are_this_day_or_either_side() {
        let today = date(2026, 12, 16);
        let m = [
            ms(date(2025, 12, 17), 9),
            ms(date(2025, 12, 14), 9),
            ms(date(2023, 12, 15), 9),
            ms(date(2026, 12, 16), 9),
            ms(date(2025, 12, 16), 9),
        ];
        let got = memories(&m, &tz(), today);
        assert_eq!(got.len(), 2);
        assert_eq!(got[0].years, 1);
        assert_eq!(got[0].title, "1 year ago");
        assert_eq!(got[0].items, vec![0, 4]);
        assert_eq!(got[1].title, "3 years ago");
        // 29 February, in a year without one
        let leap = [ms(date(2024, 2, 29), 9)];
        assert_eq!(memories(&leap, &tz(), date(2027, 2, 28)).len(), 1);
        // up to six years
        let many: Vec<i64> = (2010..2026).map(|y| ms(date(y, 12, 16), 9)).collect();
        assert_eq!(memories(&many, &tz(), today).len(), 6);
    }

    #[test]
    fn search_finds_names_folders_and_days() {
        let sat = ms(date(2026, 12, 12), 9);
        let z = tz();
        assert!(matches("beach", "Beach day.jpg", "/DCIM/Camera", sat, &z));
        assert!(matches(
            "camera",
            "PXL_1.jpg",
            "/storage/emulated/0/DCIM/Camera",
            sat,
            &z
        ));
        assert!(matches("Saturday", "PXL_1.jpg", "/x", sat, &z));
        assert!(matches("dec", "PXL_1.jpg", "/x", sat, &z));
        assert!(matches("december 2026", "PXL_1.jpg", "/x", sat, &z));
        assert!(!matches("sunday", "PXL_1.jpg", "/x", sat, &z));
        assert!(!matches(
            "emulated",
            "PXL_1.jpg",
            "/storage/emulated/0/DCIM",
            sat,
            &z
        ));
        assert!(matches("  ", "a", "/x", sat, &z));
    }
}
