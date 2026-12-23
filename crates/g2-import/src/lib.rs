//! Imports the player's copy of the 2013 alpha in their browser, in a worker (`web/import.js`)
//! so the page stays alive: `g2_frostbite` reads and decodes as it does natively, with the
//! picked files and the pack being written in place of the disk. Nothing leaves the device.
//!
//! The worker hands over a host object: `read(name, offset, size)` (no size: to the end) and
//! `write(name, bytes)`, `isFile(name)`, `files(folder)` (a line each) and `progress(part)`.
//! Names are relative to the alpha's folder, with slashes.

use std::cell::RefCell;
use std::io::{Error, ErrorKind};
use std::path::{Path, PathBuf};

use g2_frostbite::{Alpha, disk, import};
use js_sys::{Array, Function, Reflect, Uint8Array};
use wasm_bindgen::prelude::*;

thread_local!(static HOST: RefCell<JsValue> = const { RefCell::new(JsValue::NULL) });

fn call(f: &str, args: &[JsValue]) -> std::io::Result<JsValue> {
    let host = HOST.with_borrow(JsValue::clone);
    let failed = |e: JsValue| {
        let text = e.dyn_ref::<js_sys::Error>().map(|e| String::from(e.message()));
        Error::other(text.or_else(|| e.as_string()).unwrap_or_else(|| "failed".to_owned()))
    };
    let f: Function = Reflect::get(&host, &f.into()).and_then(JsCast::dyn_into).map_err(failed)?;
    f.apply(&host, &args.iter().cloned().collect::<Array>()).map_err(failed)
}

fn name(path: &Path) -> JsValue {
    path.to_string_lossy().replace('\\', "/").trim_start_matches("./").into()
}

/// Decodes what the game uses of the alpha (`import::Wanted`) through `host`. Returns the
/// counts, a line each, or throws what stopped it.
#[wasm_bindgen]
pub fn run(host: JsValue) -> Result<String, JsValue> {
    HOST.set(host);
    disk::set(disk::Disk {
        read: |path, offset, size| {
            let size = size.map_or(JsValue::UNDEFINED, |s| (s as f64).into());
            let bytes = call("read", &[name(path), (offset as f64).into(), size])?;
            Ok(bytes.dyn_into::<Uint8Array>().map_err(|_| ErrorKind::NotFound)?.to_vec())
        },
        is_file: |path| call("isFile", &[name(path)]).is_ok_and(|v| v.is_truthy()),
        files: |dir| {
            let list = call("files", &[name(dir)])?.as_string().unwrap_or_default();
            Ok(list.lines().map(PathBuf::from).collect())
        },
        write: |path, bytes| call("write", &[name(path), Uint8Array::from(bytes).into()]).map(drop),
    });
    let mut progress = |part: &str| drop(call("progress", &[part.into()]));
    progress("reading");
    let alpha = Alpha::open(Path::new("")).map_err(|e| e.to_string())?;
    let report = import::import_wanted(&alpha, Path::new(""), &import::Wanted::game(), &mut progress);
    Ok(report.map_err(|e| e.to_string())?.summary())
}
