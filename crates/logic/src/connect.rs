//! Sealed parcels through Plenty Connect (handover §6.5, §10), unchanged on the wire: this phone's inbox key (made
//! once, its private half sealed by the Keystore exactly where 0.20.4 kept it), Waiting for you, Shared with me (each
//! waiting parcel picked up, opened and saved into Pictures › Shared with me, then taken off the server), Turn down,
//! and sending (one zip, nothing squeezed, sealed once, one parcel per person, 2 GB at most).
//!
//! The calls are Plenty Core's `plenty_sync::parcels`; the sealing is `plenty_crypto::parcel`.

use std::collections::{BTreeMap, HashSet};
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};

use gallery::pack::{self, Counts};
use gallery::settings as k;
use plenty_crypto::encoding::{b64u, unb64u};
use plenty_crypto::{keys, parcel};
use plenty_sync::parcels::{Person, Waiting};
use plenty_sync::Client;

use crate::keep::Kept;
use crate::phone::{channels, Notice, Phone};
use crate::{count, fill, w, APP, INBOX_KEY};

/// The one folder photos sent to you go into (handover §6.5), under Pictures.
pub const SHARED_WITH_ME: &str = "Pictures/Shared with me";
/// Where phone-to-phone photos go (Pictures › Plenty Gallery › Received).
pub const RECEIVED: &str = "Pictures/Plenty Gallery/Received";
/// Notification ids.
pub const NOTICE_WAITING: i32 = 31;
/// The saved notice's id.
pub const NOTICE_SAVED: i32 = 32;
/// The pick-up's progress notice.
pub const NOTICE_PROGRESS: i32 = 33;

/// "12 photos and 2 videos".
pub fn counts_words(c: Counts) -> String {
    let p = count("pg_n_photos", i64::from(c.photos));
    let v = count("pg_n_videos", i64::from(c.videos));
    match (c.photos, c.videos) {
        (_, 0) => p,
        (0, _) => v,
        _ => fill("pg_parcel_counts", &[&p, &v]),
    }
}

/// A size in words ("1.2 GB", "24.6 MB").
pub fn size_words(bytes: u64) -> String {
    let b = bytes as f64;
    if b >= 1e9 {
        format!("{:.1} GB", b / 1e9)
    } else if b >= 1e6 {
        format!("{:.1} MB", b / 1e6)
    } else {
        format!("{} KB", (b / 1e3).ceil() as u64)
    }
}

/// This phone's inbox key: (private, public SPKI). Made the first time (the private half sealed by the Keystore).
pub fn inbox(kept: &mut Kept, phone: &dyn Phone) -> Result<(p256::SecretKey, Vec<u8>), String> {
    let private = phone.secret(INBOX_KEY);
    let public = unb64u(&kept.state.own.inbox_public)
        .ok()
        .filter(|p| !p.is_empty());
    if let (Some(private), Some(public)) = (private, public) {
        if let Ok(pk) = unb64u(&private)
            .map_err(|_| ())
            .and_then(|b| keys::secret_from_pkcs8(&b).map_err(|_| ()))
        {
            return Ok((pk, public));
        }
    }
    let fresh = keys::new_secret();
    let spki = keys::spki(&fresh.public_key());
    let pkcs8 = keys::pkcs8(&fresh).map_err(|_| w("pg_share_failed"))?;
    if !phone.keep_secret(INBOX_KEY, &b64u(&pkcs8)) {
        return Err(w("pg_share_failed"));
    }
    kept.state.own.inbox_public = b64u(&spki);
    kept.state.own.published_to.clear();
    let _ = kept.save_state();
    Ok((fresh, spki))
}

/// Tells the server this phone's inbox key (once per server and join, as 0.20.4).
pub fn publish(kept: &mut Kept, phone: &dyn Phone, client: &Client) -> Result<(), String> {
    let (_, public) = inbox(kept, phone)?;
    let place = format!(
        "{}/{}",
        client.server_id().unwrap_or_default(),
        client.device_id().unwrap_or_default()
    );
    if kept.state.own.published_to == place {
        return Ok(());
    }
    client
        .publish_inbox_key(&b64u(&public), APP)
        .map_err(|e| e.message)?;
    kept.state.own.published_to = place;
    let _ = kept.save_state();
    Ok(())
}

/// Whether the server takes parcels (its hello's features).
pub fn server_takes_parcels(client: &Client) -> bool {
    client.has_feature(plenty_sync::parcels::FEATURE)
}

/// A parcel waiting, its name opened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parcel {
    /// The server's parcel.
    pub waiting: Waiting,
    /// What's in it (from its name).
    pub counts: Counts,
}

impl Parcel {
    /// "Emily sent you 12 photos and 2 videos".
    pub fn title(&self) -> String {
        fill(
            "pg_parcel_notice_title",
            &[&self.waiting.from_name, &counts_words(self.counts)],
        )
    }
}

/// The parcels waiting for this phone (Gallery's only: anything else is left alone).
pub fn waiting(kept: &mut Kept, phone: &dyn Phone, client: &Client) -> Result<Vec<Parcel>, String> {
    publish(kept, phone, client)?;
    let (private, public) = inbox(kept, phone)?;
    let list = client.waiting_parcels().map_err(|e| e.message)?;
    Ok(list
        .into_iter()
        .filter_map(|wt| {
            let key = parcel::unwrap(&wt.key, &private, &public).ok()?;
            let name = parcel::open_name(&key, &wt.name).ok()?;
            let counts = pack::parse(&name)?;
            Some(Parcel {
                waiting: wt,
                counts,
            })
        })
        .collect())
}

/// Picks a parcel up: downloads it (never held in memory), opens it, saves every photo and video into Pictures ›
/// Shared with me (a name already there gets " (2)"), then takes it off the server. How many were saved.
pub fn receive(
    kept: &mut Kept,
    phone: &dyn Phone,
    client: &Client,
    p: &Parcel,
    progress: &dyn Fn(u32),
) -> Result<usize, String> {
    let need = p.waiting.size.saturating_mul(2) + 32 * 1024 * 1024;
    if phone.free_space().is_some_and(|free| free < need) {
        return Err(fill("pg_parcel_no_room", &[&size_words(need)]));
    }
    let (private, public) = inbox(kept, phone)?;
    let key =
        parcel::unwrap(&p.waiting.key, &private, &public).map_err(|_| w("pg_parcel_damaged"))?;
    let cache = phone
        .cache_dir()
        .ok_or_else(|| w("pg_parcel_receive_failed"))?;
    let _ = std::fs::create_dir_all(&cache);
    let sealed = cache.join(format!("parcel-in-{}", p.waiting.id));
    let plain = cache.join(format!("parcel-in-{}.zip", p.waiting.id));
    let cleanup = || {
        let _ = std::fs::remove_file(&sealed);
        let _ = std::fs::remove_file(&plain);
    };
    progress(5);
    let got = File::create(&sealed)
        .map_err(|_| w("pg_parcel_receive_failed"))
        .and_then(|f| {
            let mut out = BufWriter::new(f);
            client
                .parcel_body(&p.waiting.id, &mut out)
                .map_err(|e| e.message)
                .and_then(|_| out.flush().map_err(|_| w("pg_parcel_receive_failed")))
        });
    if let Err(e) = got {
        cleanup();
        return Err(e);
    }
    progress(60);
    let opened = File::open(&sealed)
        .and_then(|i| File::create(&plain).map(|o| (i, o)))
        .map_err(|_| w("pg_parcel_receive_failed"))
        .and_then(|(i, o)| {
            let mut out = BufWriter::new(o);
            parcel::open_body(&key, &mut BufReader::new(i), &mut out)
                .map_err(|_| w("pg_parcel_damaged"))?;
            out.flush().map_err(|_| w("pg_parcel_receive_failed"))
        });
    if let Err(e) = opened {
        cleanup();
        return Err(e);
    }
    progress(80);
    let saved = save_zip(phone, &plain, SHARED_WITH_ME, pack::MAX_FILES);
    cleanup();
    let saved = saved?;
    client.finish_parcel(&p.waiting.id).map_err(|e| e.message)?;
    kept.state.own.noticed.remove(&p.waiting.id);
    let _ = kept.save_state();
    progress(100);
    Ok(saved)
}

/// Saves every photo and video in a zip into `folder` (under the storage: "Pictures/Shared with me") (at most `max`). How many; an error when none.
pub fn save_zip(
    phone: &dyn Phone,
    zip_path: &Path,
    folder: &str,
    max: usize,
) -> Result<usize, String> {
    let f = File::open(zip_path).map_err(|_| w("pg_parcel_receive_failed"))?;
    let mut z = zip::ZipArchive::new(BufReader::new(f)).map_err(|_| w("pg_parcel_damaged"))?;
    let cache = phone
        .cache_dir()
        .ok_or_else(|| w("pg_parcel_receive_failed"))?;
    let mut saved = 0;
    for i in 0..z.len().min(max) {
        let Ok(mut e) = z.by_index(i) else { continue };
        if e.is_dir() {
            continue;
        }
        let raw = e.name().map(|n| n.to_string()).unwrap_or_default();
        let last = raw.rsplit(['/', '\\']).next().unwrap_or("").to_string();
        if last.is_empty() || last.starts_with('.') || !plenty_photo::kinds::is_saveable(&last) {
            continue;
        }
        let name = pack::safe(&last, "photo.jpg");
        let tmp = cache.join(format!("unpack-{i}"));
        let wrote = File::create(&tmp).and_then(|o| {
            let mut out = BufWriter::new(o);
            std::io::copy(&mut e, &mut out)?;
            out.flush()
        });
        if wrote.is_ok() {
            let video = plenty_photo::kinds::is_video(&name);
            if phone.save_media(&tmp, &name, folder, video).is_ok() {
                saved += 1;
            }
        }
        let _ = std::fs::remove_file(&tmp);
    }
    Ok(saved)
}

/// Turns a parcel down: taken off the server without downloading.
pub fn turn_down(kept: &mut Kept, client: &Client, id: &str) -> Result<(), String> {
    client.finish_parcel(id).map_err(|e| e.message)?;
    kept.state.own.noticed.remove(id);
    let _ = kept.save_state();
    Ok(())
}

/// What a background round did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Round {
    /// Photos saved straight away.
    pub saved: usize,
    /// Parcels still waiting.
    pub waiting: usize,
    /// A problem, in words.
    pub problem: Option<String>,
}

/// One background round (every 15 minutes, every 5 while the app is open): with Save them straight away on, each
/// waiting parcel is picked up (on Wi-Fi unless On mobile data too is on); otherwise each new one is noticed once.
pub fn round(kept: &mut Kept, phone: &dyn Phone) -> Round {
    let mut r = Round::default();
    let Some(client) = phone.client().filter(|c| c.is_joined()) else {
        return r;
    };
    if !server_takes_parcels(&client) {
        kept.state.own.server_has_parcels = false;
        let _ = kept.save_state();
        return r;
    }
    kept.state.own.server_has_parcels = true;
    let list = match waiting(kept, phone, &client) {
        Ok(l) => l,
        Err(e) => {
            r.problem = Some(e);
            kept.state.own.last_problem = r.problem.clone();
            let _ = kept.save_state();
            return r;
        }
    };
    let straight =
        kept.flag(k::SAVE_SHARED) && (phone.unmetered() || kept.flag(k::SHARED_MOBILE_DATA));
    for p in &list {
        if straight {
            let shown = |pct: u32| {
                phone.show(&Notice {
                    id: NOTICE_PROGRESS,
                    channel: channels::RECEIVED.into(),
                    title: w("pg_parcel_receiving"),
                    text: p.title(),
                    open: String::new(),
                    progress: Some((pct, 100)),
                })
            };
            match receive(kept, phone, &client, p, &shown) {
                Ok(saved) => {
                    r.saved += saved;
                    phone.hide(NOTICE_PROGRESS);
                    if kept.flag(k::NOTIFY_PARCELS) {
                        phone.show(&Notice {
                            id: NOTICE_SAVED,
                            channel: channels::RECEIVED.into(),
                            title: p.title(),
                            text: w("gn_in_shared_with_me"),
                            open: "shared_with_me".into(),
                            progress: None,
                        });
                    }
                    continue;
                }
                Err(e) => {
                    phone.hide(NOTICE_PROGRESS);
                    r.problem = Some(e);
                }
            }
        }
        r.waiting += 1;
        if kept.state.own.noticed.insert(p.waiting.id.clone()) && kept.flag(k::NOTIFY_PARCELS) {
            phone.show(&Notice {
                id: NOTICE_WAITING,
                channel: channels::PARCELS.into(),
                title: p.title(),
                text: if straight || !kept.flag(k::SAVE_SHARED) {
                    fill("pg_parcel_notice_text", &[&size_words(p.waiting.size)])
                } else {
                    w("gn_waits_for_wifi")
                },
                open: "waiting".into(),
                progress: None,
            });
        }
    }
    kept.state.own.last_sync = phone.now();
    kept.state.own.last_problem = r.problem.clone();
    let _ = kept.save_state();
    r
}

/// Who a send can go to: everyone else on the server, and which of them need the older share.
pub fn people(kept: &mut Kept, phone: &dyn Phone, client: &Client) -> Result<Vec<Person>, String> {
    publish(kept, phone, client)?;
    client.parcel_people(APP).map_err(|e| e.message)
}

/// Makes the send's zip in the cache: every file stored, nothing squeezed, photos without where they were taken
/// when `strip` (videos and files that can't hold a location go as they are). Its path and counts.
pub fn make_zip(
    phone: &dyn Phone,
    paths: &[String],
    strip: bool,
) -> Result<(PathBuf, Counts), String> {
    let total: u64 = paths
        .iter()
        .filter_map(|p| std::fs::metadata(p).ok())
        .map(|m| m.len())
        .sum();
    if !pack::fits(total, paths.len() as u64) {
        return Err(w("pg_parcel_too_big"));
    }
    let cache = phone.cache_dir().ok_or_else(|| w("pg_share_failed"))?;
    let _ = std::fs::create_dir_all(&cache);
    let need = pack::zip_size_for(total, paths.len() as u64) * 2;
    if phone.free_space().is_some_and(|f| f < need) {
        return Err(fill("pg_parcel_no_room_send", &[&size_words(need)]));
    }
    let out = cache.join(format!("parcel-out-{}.zip", phone.now()));
    let f = File::create(&out).map_err(|_| w("pg_share_failed"))?;
    let mut z = zip::ZipWriter::new(BufWriter::new(f));
    let opts = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Stored)
        .large_file(true);
    let mut used = HashSet::new();
    let mut counts = Counts {
        photos: 0,
        videos: 0,
    };
    for p in paths {
        let name = pack::entry_name(p, &mut used);
        let video = plenty_photo::kinds::is_video(p);
        let ok = (|| -> std::io::Result<()> {
            z.start_file(name.as_str(), opts)
                .map_err(std::io::Error::other)?;
            let jpeg = matches!(plenty_photo::kinds::mime_of(p), "image/jpeg");
            let size = std::fs::metadata(p)?.len();
            if strip && jpeg && size <= 64 * 1024 * 1024 {
                let mut bytes = std::fs::read(p)?;
                plenty_photo::exif::strip_location(&mut bytes);
                z.write_all(&bytes)?;
            } else {
                let mut i = BufReader::new(File::open(p)?);
                std::io::copy(&mut i, &mut z)?;
            }
            Ok(())
        })();
        if ok.is_ok() {
            if video {
                counts.videos += 1;
            } else {
                counts.photos += 1;
            }
        }
    }
    z.finish().map_err(|_| w("pg_share_failed"))?;
    Ok((out, counts))
}

/// Sends photos to some people (each with an inbox key): sealed once, one parcel each. For each person, their name
/// and what happened.
pub fn send(
    phone: &dyn Phone,
    client: &Client,
    paths: &[String],
    to: &[Person],
    strip: bool,
    progress: &dyn Fn(String),
) -> Vec<(String, Result<(), String>)> {
    let fail_all = |e: String| {
        to.iter()
            .map(|p| (p.name.clone(), Err(e.clone())))
            .collect()
    };
    progress(fill("pg_parcel_sealing", &["10"]));
    let (zip_path, counts) = match make_zip(phone, paths, strip) {
        Ok(z) => z,
        Err(e) => return fail_all(e),
    };
    let sealed_path = zip_path.with_extension("sealed");
    let file_key = parcel::new_file_key();
    let sealed = File::open(&zip_path)
        .and_then(|i| File::create(&sealed_path).map(|o| (i, o)))
        .map_err(|_| w("pg_share_failed"))
        .and_then(|(i, o)| {
            let mut out = BufWriter::new(o);
            let sha = parcel::seal_body(&file_key, &mut BufReader::new(i), &mut out)
                .map_err(|_| w("pg_share_failed"))?;
            out.flush().map_err(|_| w("pg_share_failed"))?;
            Ok(sha)
        });
    let _ = std::fs::remove_file(&zip_path);
    let sha = match sealed {
        Ok(s) => s,
        Err(e) => {
            let _ = std::fs::remove_file(&sealed_path);
            return fail_all(e);
        }
    };
    let size = std::fs::metadata(&sealed_path)
        .map(|m| m.len())
        .unwrap_or(0);
    let name = pack::name(counts.photos, counts.videos);
    let mut out = Vec::new();
    for person in to {
        progress(fill("pg_parcel_sending_to", &[&person.name, "50"]));
        let r = (|| -> Result<(), String> {
            let mut keys_for: BTreeMap<String, String> = BTreeMap::new();
            for (device, spki) in &person.keys {
                let spki = unb64u(spki).map_err(|_| w("pg_share_failed"))?;
                keys_for.insert(
                    device.clone(),
                    parcel::wrap(&file_key, &spki).map_err(|_| w("pg_share_failed"))?,
                );
            }
            let sealed_name =
                parcel::seal_name(&file_key, &name).map_err(|_| w("pg_share_failed"))?;
            let mut body =
                BufReader::new(File::open(&sealed_path).map_err(|_| w("pg_share_failed"))?);
            client
                .send_parcel(&person.id, &keys_for, &sealed_name, &mut body, size, &sha)
                .map(|_| ())
                .map_err(|e| e.message)
        })();
        let r = r.map_err(|e| fill("pg_parcel_failed_for", &[&person.name, &e]));
        if r.is_ok() {
            progress(fill("pg_parcel_sent", &[&person.name]));
        }
        out.push((person.name.clone(), r));
    }
    let _ = std::fs::remove_file(&sealed_path);
    out
}

/// Reads all of a file (for tests and small files).
pub fn read_all(p: &Path) -> std::io::Result<Vec<u8>> {
    let mut v = Vec::new();
    File::open(p)?.read_to_end(&mut v)?;
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;

    #[test]
    fn words() {
        assert_eq!(
            counts_words(Counts {
                photos: 12,
                videos: 2
            }),
            "12 photos and 2 videos"
        );
        assert_eq!(
            counts_words(Counts {
                photos: 1,
                videos: 0
            }),
            "1 photo"
        );
        assert_eq!(
            counts_words(Counts {
                photos: 0,
                videos: 3
            }),
            "3 videos"
        );
        assert_eq!(size_words(1_200_000_000), "1.2 GB");
        assert_eq!(size_words(24_600_000), "24.6 MB");
    }

    #[test]
    fn a_send_seals_and_opens_into_shared_with_me() {
        let t = tempfile::tempdir().unwrap();
        let f = Fake::new(t.path().to_path_buf());
        // a JPEG whose bytes include nothing to strip, and a video
        let a = f.add_photo("DCIM/a.jpg", 1, &[0xFF, 0xD8, 0xFF, 0xD9]);
        let b = f.add_photo("DCIM/b.mp4", 1, &[1u8; 70_000]);
        let (zip_path, counts) = make_zip(&f, &[a.clone(), b.clone(), a.clone()], true).unwrap();
        assert_eq!(
            counts,
            Counts {
                photos: 2,
                videos: 1
            }
        );
        // sealed and opened again, as the other phone would
        let key = parcel::new_file_key();
        let mut sealed = Vec::new();
        parcel::seal_body(&key, &mut File::open(&zip_path).unwrap(), &mut sealed).unwrap();
        let mut opened = Vec::new();
        parcel::open_body(&key, &mut sealed.as_slice(), &mut opened).unwrap();
        assert_eq!(opened, read_all(&zip_path).unwrap());
        let n = save_zip(&f, &zip_path, SHARED_WITH_ME, pack::MAX_FILES).unwrap();
        assert_eq!(n, 3);
        let shared = f.root.join("Pictures/Shared with me");
        assert!(shared.join("a.jpg").exists() && shared.join("a (2).jpg").exists());
        assert!(shared.join("b.mp4").exists());
    }

    #[test]
    fn too_much_for_one_send() {
        let t = tempfile::tempdir().unwrap();
        let f = Fake::new(t.path().to_path_buf());
        assert!(pack::fits(1, 1));
        assert!(make_zip(&f, &[], false).is_ok());
    }
}
