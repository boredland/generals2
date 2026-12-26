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

/// The packs of sounds that come with the game.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pack {
    /// What units and announcers say (`voice/lines.pack`).
    Voices,
    /// Guns, blasts, engines and the rest (`sound/effects.pack`).
    Effects,
}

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

    /// Only a page asks (`touch.rs`, screens without a keyboard).
    pub fn ask(_question: &str, _now: &str) -> Option<String> {
        None
    }

    pub fn invite(_code: &str) {}

    pub fn sounds_panel() {}

    /// Only a page keeps a player's own sounds (`web/sounds.js`).
    pub fn own_sound(_key: &str, _turn: usize) -> Option<Vec<u8>> {
        None
    }

    pub fn own_sounds(_key: &str) -> usize {
        0
    }

    pub fn page_music(_side: &str, _volume: f32) -> bool {
        false
    }

    pub fn invitation() -> Option<String> {
        None
    }

    /// Hands over a pack of sounds (`voice.rs`).
    pub fn pack(which: Pack, got: impl FnOnce(Vec<u8>) + Send + 'static) {
        got(match which {
            Pack::Voices => include_bytes!("../voice/lines.pack").to_vec(),
            Pack::Effects => include_bytes!("../sound/effects.pack").to_vec(),
        });
    }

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
    use wasm_bindgen::JsCast;

    /// Every key of ours in `localStorage`, which the page's whole origin shares.
    const PREFIX: &str = "half-past-zero:";

    /// Has `g2_maps` read its files from the server, beside the page.
    pub fn install() {
        g2_maps::files::read_with(fetch);
    }

    /// Asks for a line of text with the browser's own dialog, which brings up a phone's
    /// keyboard; `None` if the player cancels.
    pub fn ask(question: &str, now: &str) -> Option<String> {
        web_sys::window()?.prompt_with_message_and_default(question, now).ok()?
    }

    /// Hands the link of the hosted game `code` to the page (`web/index.html`), which shares it
    /// the way the device does.
    pub fn invite(code: &str) {
        page("invite", code);
    }

    /// The page's panel for the player's own sounds: only it can ask for files.
    pub fn sounds_panel() {
        page("soundsPanel", "");
    }

    /// The `turn`th of the player's own WAVs for `key`, if they brought any (`web/sounds.js`).
    pub fn own_sound(key: &str, turn: usize) -> Option<Vec<u8>> {
        let w = web_sys::window()?;
        let f = js_sys::Reflect::get(&w, &"ownSound".into()).ok()?.dyn_into::<js_sys::Function>().ok()?;
        let bytes = f.call2(&w, &key.into(), &(turn as f64).into()).ok()?;
        Some(bytes.dyn_into::<js_sys::Uint8Array>().ok()?.to_vec())
    }

    /// How many of them there are.
    pub fn own_sounds(key: &str) -> usize {
        let count = || {
            let w = web_sys::window()?;
            let f = js_sys::Reflect::get(&w, &"ownSounds".into()).ok()?.dyn_into::<js_sys::Function>().ok()?;
            f.call1(&w, &key.into()).ok()?.as_f64()
        };
        count().map_or(0, |n| n as usize)
    }

    /// Has the page play the soundtrack from YouTube at `volume` (0: silence), the pieces of
    /// `side` (`voice::side_key`; "" in the menus); false when the player hasn't turned it on or it isn't
    /// there yet, and ours plays.
    pub fn page_music(side: &str, volume: f32) -> bool {
        let play = || {
            let w = web_sys::window()?;
            let f = js_sys::Reflect::get(&w, &"pageMusic".into()).ok()?.dyn_into::<js_sys::Function>().ok()?;
            f.call2(&w, &side.into(), &f64::from(volume).into()).ok()?.as_bool()
        };
        play().unwrap_or(false)
    }

    /// `window[f](arg)`.
    fn page(f: &str, arg: &str) {
        let Some(w) = web_sys::window() else { return };
        if let Ok(f) = js_sys::Reflect::get(&w, &f.into()).and_then(|f| f.dyn_into::<js_sys::Function>()) {
            let _ = f.call1(&w, &arg.into());
        }
    }

    /// The code in the page's address, if a host's link opened it. Only once: the address
    /// loses it, so a reload doesn't join again.
    pub fn invitation() -> Option<String> {
        let w = web_sys::window()?;
        let query = web_sys::UrlSearchParams::new_with_str(&w.location().search().ok()?).ok()?;
        let code = query.get("join")?;
        query.delete("join");
        let rest = String::from(query.to_string());
        let path = w.location().pathname().ok()?;
        let url = if rest.is_empty() { path } else { format!("{path}?{rest}") };
        let _ = w.history().ok()?.replace_state_with_url(&js_sys::Object::new(), "", Some(&url));
        Some(code)
    }

    /// Fetches a pack of sounds (`voice.rs`), beside the page; if the voices don't come, nobody
    /// speaks, and without the effects what is synthesized stays.
    pub fn pack(which: Pack, got: impl FnOnce(Vec<u8>) + Send + 'static) {
        let ask = || -> Result<(), wasm_bindgen::JsValue> {
            let request = web_sys::XmlHttpRequest::new()?;
            let name = match which {
                Pack::Voices => "lines.pack",
                Pack::Effects => "effects.pack",
            };
            request.open_with_async("GET", name, true)?;
            request.set_response_type(web_sys::XmlHttpRequestResponseType::Arraybuffer);
            let r = request.clone();
            // Fires once, for an answer and a failure alike, and frees itself.
            let done = wasm_bindgen::closure::Closure::once_into_js(move || {
                if let (Ok(200), Ok(bytes)) = (r.status(), r.response()) {
                    got(js_sys::Uint8Array::new(&bytes).to_vec());
                }
            });
            request.set_onloadend(Some(done.unchecked_ref()));
            request.send()
        };
        let _ = ask();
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
