//! What the game asks of the machine it runs on, where a browser differs from a desktop: the
//! files it keeps (saves, replays, settings, the profile), the time of day, and work off the
//! main thread. On a desktop these are the standard library's. In a browser (`wasm32`) files
//! live in the page's `localStorage` under their path, map files come from the server
//! (`install`), and there are no threads: background work runs at once.

use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Whether this build runs in a browser.
pub const WEB: bool = cfg!(target_arch = "wasm32");

/// Runs `work` on a thread of its own; in a browser right here, before this returns.
pub fn background(work: impl FnOnce() + Send + 'static) {
    if WEB {
        work();
    } else {
        std::thread::spawn(work);
    }
}

/// Seconds since 1970.
pub fn unix_seconds() -> u64 {
    now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

#[cfg(not(target_arch = "wasm32"))]
mod imp {
    use super::*;

    pub fn install() {}

    pub fn now() -> SystemTime {
        SystemTime::now()
    }

    pub fn read(path: &Path) -> io::Result<Vec<u8>> {
        std::fs::read(path)
    }

    /// Writes beside the target and renames over it, so a crash or a full disk mid-write never
    /// leaves a broken file where a good one was.
    pub fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let part = path.with_extension("part");
        std::fs::write(&part, bytes)?;
        std::fs::rename(&part, path)
    }

    pub fn remove(path: &Path) -> io::Result<()> {
        std::fs::remove_file(path)
    }

    pub fn exists(path: &Path) -> bool {
        path.exists()
    }

    pub fn modified(path: &Path) -> io::Result<SystemTime> {
        std::fs::metadata(path)?.modified()
    }

    /// The files in `folder`; none if it doesn't exist.
    pub fn list(folder: &Path) -> Vec<PathBuf> {
        std::fs::read_dir(folder).map_or_else(|_| Vec::new(), |d| d.flatten().map(|e| e.path()).collect())
    }
}

#[cfg(target_arch = "wasm32")]
mod imp {
    use super::*;
    use std::time::Duration;

    /// Every key of ours in `localStorage`, which the page's whole origin shares.
    const PREFIX: &str = "open-rts:";

    /// Has `g2_maps` read its files from the server, beside the page.
    pub fn install() {
        g2_maps::files::read_with(fetch);
    }

    pub fn now() -> SystemTime {
        UNIX_EPOCH + Duration::from_millis(js_sys::Date::now() as u64)
    }

    /// A file from the server, waiting for it: maps are loaded where a match is set up, which
    /// can't wait for a later frame. They are a few hundred kilobytes and the browser caches
    /// them. The charset passes every byte through as one character (its low byte).
    fn fetch(path: &Path) -> io::Result<Vec<u8>> {
        let failed = |_| io::Error::other("the server can't be reached");
        let url: Vec<String> =
            path.iter().map(|part| js_sys::encode_uri_component(&part.to_string_lossy()).into()).collect();
        let request = web_sys::XmlHttpRequest::new().map_err(failed)?;
        request.open_with_async("GET", &url.join("/"), false).map_err(failed)?;
        request.override_mime_type("text/plain; charset=x-user-defined").map_err(failed)?;
        request.send().map_err(failed)?;
        if request.status().map_err(failed)? != 200 {
            return Err(io::ErrorKind::NotFound.into());
        }
        let text = request.response_text().map_err(failed)?.unwrap_or_default();
        Ok(text.chars().map(|c| c as u32 as u8).collect())
    }

    fn storage() -> io::Result<web_sys::Storage> {
        web_sys::window()
            .and_then(|w| w.local_storage().ok().flatten())
            .ok_or_else(|| io::Error::other("this browser keeps no data for this page"))
    }

    fn key(path: &Path) -> String {
        format!("{PREFIX}{}", path.display())
    }

    /// The file's milliseconds since 1970 and contents: `<ms>:` and a character per byte.
    fn entry(path: &Path) -> io::Result<(u64, Vec<u8>)> {
        let text = storage()?.get_item(&key(path)).ok().flatten().ok_or(io::ErrorKind::NotFound)?;
        let (ms, bytes) = text.split_once(':').ok_or(io::ErrorKind::InvalidData)?;
        let ms = ms.parse().map_err(|_| io::ErrorKind::InvalidData)?;
        Ok((ms, bytes.chars().map(|c| c as u32 as u8).collect()))
    }

    pub fn read(path: &Path) -> io::Result<Vec<u8>> {
        entry(path).map(|(_, bytes)| bytes)
    }

    pub fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
        let text: String = bytes.iter().map(|&b| char::from(b)).collect();
        storage()?
            .set_item(&key(path), &format!("{}:{text}", js_sys::Date::now() as u64))
            .map_err(|_| io::Error::other("the browser's storage for this page is full"))
    }

    pub fn remove(path: &Path) -> io::Result<()> {
        storage()?.remove_item(&key(path)).map_err(|_| io::Error::other("the browser refused"))
    }

    pub fn exists(path: &Path) -> bool {
        entry(path).is_ok()
    }

    pub fn modified(path: &Path) -> io::Result<SystemTime> {
        entry(path).map(|(ms, _)| UNIX_EPOCH + Duration::from_millis(ms))
    }

    pub fn list(folder: &Path) -> Vec<PathBuf> {
        let Ok(s) = storage() else { return Vec::new() };
        (0..s.length().unwrap_or(0))
            .filter_map(|i| s.key(i).ok().flatten())
            .filter_map(|k| k.strip_prefix(PREFIX).map(PathBuf::from))
            .filter(|p| p.parent() == Some(folder))
            .collect()
    }
}

pub use imp::*;

pub fn read_to_string(path: &Path) -> io::Result<String> {
    String::from_utf8(read(path)?).map_err(|_| io::ErrorKind::InvalidData.into())
}
