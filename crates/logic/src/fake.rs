//! A phone for tests: a fixed time and zone, a folder of its own, photos to list, and a record of what was asked.

use std::cell::RefCell;
use std::path::PathBuf;

use gallery::media::Medium;

use crate::phone::{Notice, Phone};

/// A pretend phone.
pub struct Fake {
    /// Now (ms).
    pub now: RefCell<i64>,
    /// The app's folder.
    pub dir: PathBuf,
    /// The phone's storage.
    pub root: PathBuf,
    /// What the media index lists.
    pub listed: RefCell<Vec<Medium>>,
    /// Jobs asked for.
    pub jobs: RefCell<Vec<String>>,
    /// Notifications shown.
    pub shown: RefCell<Vec<Notice>>,
    /// Files scanned.
    pub scanned: RefCell<Vec<String>>,
}

impl Fake {
    /// A phone with its app folder and storage under `dir`, on 16 December 2026 at noon in Brisbane.
    pub fn new(dir: PathBuf) -> Fake {
        let root = dir.join("storage");
        let _ = std::fs::create_dir_all(&root);
        Fake {
            now: RefCell::new(1_797_386_400_000),
            dir: dir.join("app"),
            root,
            listed: RefCell::new(Vec::new()),
            jobs: RefCell::new(Vec::new()),
            shown: RefCell::new(Vec::new()),
            scanned: RefCell::new(Vec::new()),
        }
    }

    /// Puts a photo in the pretend storage and the index: `rel` under the storage ("DCIM/Camera/a.jpg").
    pub fn add_photo(&self, rel: &str, when: i64, bytes: &[u8]) -> String {
        let p = self.root.join(rel);
        if let Some(d) = p.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::write(&p, bytes);
        let path = p.to_string_lossy().to_string();
        let id = self.listed.borrow().len() as i64 + 1;
        self.listed.borrow_mut().push(Medium {
            id,
            name: rel.rsplit('/').next().unwrap_or(rel).to_string(),
            modified: when,
            size: bytes.len() as u64,
            video: plenty_photo::kinds::is_video(rel),
            path: path.clone(),
            ..Default::default()
        });
        path
    }
}

impl Phone for Fake {
    fn now(&self) -> i64 {
        *self.now.borrow()
    }
    fn zone(&self) -> String {
        "Australia/Brisbane".into()
    }
    fn seed(&self) -> Vec<u8> {
        vec![7; 32]
    }
    fn app_dir(&self) -> Option<PathBuf> {
        Some(self.dir.clone())
    }
    fn storage_root(&self) -> String {
        self.root.to_string_lossy().to_string()
    }
    fn media(&self) -> Vec<Medium> {
        // only what's still there, as the index would after a scan
        self.listed
            .borrow()
            .iter()
            .filter(|m| std::path::Path::new(&m.path).exists())
            .cloned()
            .collect()
    }
    fn save_media(
        &self,
        source: &std::path::Path,
        name: &str,
        folder: &str,
        video: bool,
    ) -> Result<String, String> {
        let _ = video;
        let dir = self.root.join(folder);
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let name = gallery::pack::unused_name(name, &|n| dir.join(n).exists());
        let out = dir.join(&name);
        std::fs::copy(source, &out).map_err(|e| e.to_string())?;
        let path = out.to_string_lossy().to_string();
        let id = 1000 + self.listed.borrow().len() as i64;
        self.listed.borrow_mut().push(Medium {
            id,
            name,
            modified: self.now(),
            video,
            path: path.clone(),
            ..Default::default()
        });
        Ok(path)
    }
    fn scan(&self, paths: &[String]) {
        self.scanned.borrow_mut().extend(paths.iter().cloned());
    }
    fn show(&self, notice: &Notice) {
        self.shown.borrow_mut().push(notice.clone());
    }
    fn run_job(&self, job: &str, _network: bool) {
        self.jobs.borrow_mut().push(job.into());
    }
}
