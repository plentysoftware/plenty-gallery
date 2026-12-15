//! Gallery's own recycle bin (0.20.4's `Bin`): deleted photos wait 30 days in the app's files folder, in a copy of
//! their paths (`files/storage/emulated/0/DCIM/Camera/x.jpg`), listed in `gallery.db` as `recycle_bin/…` with the
//! moment they went in.

/// Days in the bin.
pub const DAYS: i64 = 30;
const DAY: i64 = 24 * 60 * 60 * 1000;
/// The prefix 0.20.4's media table gives a binned photo's path.
pub const PREFIX: &str = "recycle_bin";

/// Days left for something deleted at `deleted_at` (at least 1 while it's still there; 30 when the time isn't known).
pub fn days_left(deleted_at: i64, now: i64) -> i64 {
    if deleted_at <= 0 {
        return DAYS;
    }
    (DAYS - (now - deleted_at) / DAY).clamp(1, DAYS)
}

/// Whether it's been in the bin over 30 days.
pub fn is_old(deleted_at: i64, now: i64) -> bool {
    deleted_at > 0 && now - deleted_at > DAYS * DAY
}

/// Where a binned photo came from: `recycle_bin/storage/…` → `/storage/…`.
pub fn original_path(bin_path: &str) -> Option<String> {
    let rest = bin_path.strip_prefix(PREFIX)?;
    let rest = rest.trim_start_matches('/');
    if rest.is_empty() || rest.split('/').any(|p| p == ".." || p == ".") {
        return None;
    }
    Some(format!("/{rest}"))
}

/// The bin's copy of a photo, relative to the app's files folder: `/storage/…/x.jpg` → `storage/…/x.jpg`.
pub fn copy_path(original: &str) -> Option<String> {
    let rest = original.trim_start_matches('/');
    if rest.is_empty()
        || rest
            .split('/')
            .any(|p| p == ".." || p == "." || p.is_empty())
    {
        return None;
    }
    Some(rest.to_string())
}

/// The media table's path for a binned photo.
pub fn bin_path(original: &str) -> Option<String> {
    copy_path(original).map(|r| format!("{PREFIX}/{r}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    // 0.20.4's BinAndSyncTest.theBinCountsDown
    #[test]
    fn the_bin_counts_down() {
        let day = 24 * 60 * 60 * 1000;
        let now = 100 * day;
        assert_eq!(days_left(now, now), 30);
        assert_eq!(days_left(now - 10 * day, now), 20);
        assert_eq!(days_left(now - 40 * day, now), 1);
        assert_eq!(days_left(0, now), 30);
        assert!(is_old(now - 31 * day, now));
        assert!(!is_old(now - 29 * day, now));
    }

    #[test]
    fn paths_both_ways() {
        let p = "/storage/emulated/0/DCIM/Camera/x.jpg";
        assert_eq!(
            bin_path(p).as_deref(),
            Some("recycle_bin/storage/emulated/0/DCIM/Camera/x.jpg")
        );
        assert_eq!(original_path(&bin_path(p).unwrap()).as_deref(), Some(p));
        assert_eq!(original_path("recycle_bin/../etc"), None);
        assert_eq!(original_path("elsewhere/x"), None);
        assert_eq!(copy_path("/a/../b"), None);
    }
}
