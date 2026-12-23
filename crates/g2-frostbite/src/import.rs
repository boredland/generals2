//! Decodes an alpha install into a local cache the client reads:
//!
//! ```text
//! <out>/<asset path>[ <variation>].wav          every sound wave (asset paths start sound/), English
//! <out>/movies/<asset path>.vp6, .alpha.vp6, .wav   video, alpha matte, decoded audio
//! <out>/movies/<asset path>.frames/NNNN.png, fps.txt  the video as frames (needs ffmpeg)
//! <out>/models/<asset path>.glb                 every mesh, pointing at its textures below
//! <out>/models/bounds.txt                       each model's bounding box (name, min xyz, max xyz)
//! <out>/animations/<skeleton>.glb, .txt          every clip of each animated skeleton (see `animations`)
//! <out>/animations/index.txt                     which skeleton each animated model uses
//! <out>/textures/<asset path>.png               every flat texture
//! <out>/ui/                                     the HUD's images, layouts, fonts, as installed
//! <out>/manifest.txt                            counts and every failure, one per line
//! ```
//!
//! Asset paths are the alpha's own (lowercase, `/`-separated). Nothing written here may be
//! redistributed: it is EA's content, decoded from the player's own copy.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::disk::{self, write};
use crate::ebx::Value;
use crate::skeleton::Skeleton;
use crate::{Alpha, Error, material, media, mesh, movie, res_type, texture};

/// Per-kind counts and failures.
#[derive(Default)]
pub struct Report {
    pub written: BTreeMap<&'static str, usize>,
    pub failed: Vec<(String, String)>,
}

impl Report {
    fn ok(&mut self, kind: &'static str) {
        *self.written.entry(kind).or_default() += 1;
    }

    /// Records a failure once: two parts can read the same broken asset (the material scan
    /// reads every ebx), and a model can use one texture in several slots.
    fn fail(&mut self, what: &str, e: impl std::fmt::Display) {
        self.failed_once((what.to_owned(), e.to_string()));
    }

    fn failed_once(&mut self, entry: (String, String)) {
        if !self.failed.contains(&entry) {
            self.failed.push(entry);
        }
    }

    fn merge(&mut self, other: Report) {
        for (k, n) in other.written {
            *self.written.entry(k).or_default() += n;
        }
        for entry in other.failed {
            self.failed_once(entry);
        }
    }

    /// An ebx asset, or `None` with the failure recorded: one unreadable asset is a line in
    /// the manifest, not the end of the import.
    fn asset(&mut self, alpha: &Alpha, name: &str) -> Option<crate::ebx::Partition> {
        alpha.asset(name).map_err(|e| self.fail(name, e)).ok()
    }

    pub fn summary(&self) -> String {
        let mut s = String::new();
        for (k, n) in &self.written {
            let _ = writeln!(s, "{k}: {n}");
        }
        let _ = writeln!(s, "failed: {}", self.failed.len());
        for (what, why) in &self.failed {
            let _ = writeln!(s, "  {what}: {why}");
        }
        s
    }
}

/// Runs `f` on every item across all cores, each with a report of its own, and merges those
/// into `report` in item order, so the manifest reads as if they ran one after another. The
/// first error in item order ends the part, as it would have one at a time.
fn each<T: Sync, R: Send>(
    report: &mut Report,
    items: &[T],
    f: impl Fn(&T, &mut Report) -> Result<R, Error> + Sync,
) -> Result<Vec<R>, Error> {
    let next = AtomicUsize::new(0);
    // A browser runs everything on the one thread it has.
    if cfg!(target_arch = "wasm32") {
        let mut out = Vec::with_capacity(items.len());
        for item in items {
            let mut r = Report::default();
            let v = f(item, &mut r);
            report.merge(r);
            out.push(v?);
        }
        return Ok(out);
    }
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get()).min(items.len());
    let mut done: Vec<Option<(Report, Result<R, Error>)>> = std::iter::repeat_with(|| None).take(items.len()).collect();
    std::thread::scope(|s| {
        let workers: Vec<_> = (0..threads)
            .map(|_| {
                s.spawn(|| {
                    let mut mine = Vec::new();
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        let Some(item) = items.get(i) else { break };
                        let mut r = Report::default();
                        let v = f(item, &mut r);
                        mine.push((i, r, v));
                    }
                    mine
                })
            })
            .collect();
        for w in workers {
            for (i, r, v) in w.join().unwrap_or_else(|p| std::panic::resume_unwind(p)) {
                done[i] = Some((r, v));
            }
        }
    });
    let mut out = Vec::with_capacity(items.len());
    for (r, v) in done.into_iter().flatten() {
        report.merge(r);
        out.push(v?);
    }
    Ok(out)
}

/// The names of everything the game shows or plays, for an import of nothing else (a browser
/// keeps 200 MB, not 4 GB): a line each of `model`, `clip`, `sound` or `image` and its name.
/// The client's tests write the list from its own tables and check that it is up to date.
#[derive(Clone, Debug, Default)]
pub struct Wanted {
    pub models: BTreeSet<String>,
    pub clips: BTreeSet<String>,
    pub sounds: BTreeSet<String>,
    pub images: BTreeSet<String>,
}

impl Wanted {
    pub fn read(text: &str) -> Wanted {
        let mut w = Wanted::default();
        for (kind, name) in text.lines().filter_map(|l| l.split_once(' ')) {
            let set = match kind {
                "model" => &mut w.models,
                "clip" => &mut w.clips,
                "sound" => &mut w.sounds,
                "image" => &mut w.images,
                _ => continue,
            };
            set.insert(name.to_owned());
        }
        w
    }

    /// What this game wants.
    pub fn game() -> Wanted {
        Wanted::read(include_str!("wanted.txt"))
    }
}

/// The layout of the HUD, and its font, which the game uses with the images it names.
const LAYOUT: &str = "layouts/bottomBarUI.layout";
const FONT: &str = "fonts/EurostileLTStdBold.otf";
/// A browser's textures: a building is seen big, everything else small.
const TEXTURE_SIDE: (u32, u32) = (1024, 512);
/// Its sounds: speech and effects lose nothing worth their size at this rate.
const SOUND_RATE: u32 = 24_000;
/// How many variations of a line or an effect it gets.
const VARIATIONS: usize = 2;

/// The side a texture is brought down to for `wanted`: the alpha names its structures `es_`,
/// `as_`, `gs_` and civilian ones `cb_`.
fn texture_side(name: &str) -> u32 {
    let building = ["/es_", "/as_", "/gs_", "_cb_"].iter().any(|s| name.contains(s));
    if building { TEXTURE_SIDE.0 } else { TEXTURE_SIDE.1 }
}

/// Imports only `wanted`, made small, in the same layout as `import`. No movies: they need
/// ffmpeg.
pub fn import_wanted(
    alpha: &Alpha,
    out: &Path,
    wanted: &Wanted,
    progress: &mut dyn FnMut(&str),
) -> Result<Report, Error> {
    let mut report = Report::default();
    progress("sounds");
    sounds(alpha, out, Some(wanted), &mut report)?;
    progress("pictures");
    ui(alpha, out, Some(wanted), &mut report)?;
    progress("models");
    models(alpha, out, Some(wanted), &mut report, progress)?;
    write(&out.join("manifest.txt"), report.summary().as_bytes())?;
    Ok(report)
}

/// FNV-1 (multiply then xor), 32-bit, of a lowercased file stem: how the alpha's layouts name
/// their images.
pub fn fnv1(s: &str) -> u32 {
    s.bytes().fold(0x811c_9dc5, |h, b| h.wrapping_mul(0x0100_0193) ^ u32::from(b))
}

/// The keys of every image a layout names (`key="...:0x1234abcd"`-like attributes).
fn image_keys(layout: &str) -> BTreeSet<u32> {
    let keys = layout.split("key=\"").skip(1).filter_map(|s| s.split('"').next());
    keys.filter_map(|k| u64::from_str_radix(k.rsplit(':').next()?.trim_start_matches("0x"), 16).ok())
        .map(|k| k as u32)
        .collect()
}

/// Which parts to import; all by default.
#[derive(Clone, Copy)]
pub struct Parts {
    pub sounds: bool,
    pub movies: bool,
    pub textures: bool,
    pub models: bool,
    pub ui: bool,
}

impl Default for Parts {
    fn default() -> Self {
        Parts { sounds: true, movies: true, textures: true, models: true, ui: true }
    }
}

pub fn import(alpha: &Alpha, out: &Path, parts: Parts, progress: &mut dyn FnMut(&str)) -> Result<Report, Error> {
    let mut report = Report::default();
    if parts.sounds {
        progress("sounds");
        sounds(alpha, out, None, &mut report)?;
    }
    if parts.movies {
        progress("movies");
        movies(alpha, out, &mut report)?;
    }
    if parts.textures {
        progress("textures");
        let textures: Vec<_> = alpha.res_of(res_type::TEXTURE).collect();
        each(&mut report, &textures, |&(name, e), report| {
            match texture::decode(alpha, e)
                .and_then(|img| write(&out.join("textures").join(format!("{name}.png")), &png(&img)))
            {
                Ok(()) => report.ok("textures"),
                Err(err) => report.fail(name, err),
            }
            Ok(())
        })?;
    }
    if parts.models {
        progress("models");
        models(alpha, out, None, &mut report, progress)?;
    }
    if parts.ui {
        progress("ui");
        ui(alpha, out, None, &mut report)?;
    }
    write(&out.join("manifest.txt"), report.summary().as_bytes())?;
    Ok(report)
}

fn sounds(alpha: &Alpha, out: &Path, wanted: Option<&Wanted>, report: &mut Report) -> Result<(), Error> {
    let languages = media::languages(alpha)?;
    let waves: Vec<&String> = (alpha.ebx.keys())
        .filter(|n| n.starts_with("sound/") && n.contains("/waves/"))
        .filter(|n| wanted.is_none_or(|w| w.sounds.contains(*n)))
        .collect();
    each(report, &waves, |&name, report| {
        let Some(p) = report.asset(alpha, name) else { return Ok(()) };
        if p.primary().and_then(Value::ty) != Some("SoundWaveAsset") {
            return Ok(());
        }
        let wave = match media::SoundWave::read(&p, &languages) {
            Ok(w) => w,
            Err(e) => {
                report.fail(name, e);
                return Ok(());
            }
        };
        let many = wave.variations.len() > 1;
        let most = if wanted.is_some() { VARIATIONS } else { usize::MAX };
        for (i, v) in wave.variations.iter().enumerate().take(most) {
            let file = if many { format!("{name} {i}.wav") } else { format!("{name}.wav") };
            match media::decode_variation(alpha, v).and_then(|(pcm, looped)| {
                if wanted.is_none() {
                    return write(&out.join(file), &pcm.to_wav(looped));
                }
                let small = pcm.reduced(SOUND_RATE, if looped.is_some() { 2 } else { 1 });
                let at = |f| pcm.at_rate(f, small.sample_rate);
                write(&out.join(file), &small.to_wav(looped.map(|l| at(l.start)..at(l.end))))
            }) {
                Ok(()) => report.ok("sounds"),
                Err(e) => report.fail(&format!("{name} {i}"), e),
            }
        }
        Ok(())
    })?;
    Ok(())
}

/// The HUD's art and layouts: `UTFWinAssets/` (images, layouts, fonts, text styles) is
/// loose next to `Data/`, and is copied as it is to `<out>/ui/`.
fn ui(alpha: &Alpha, out: &Path, wanted: Option<&Wanted>, report: &mut Report) -> Result<(), Error> {
    let src = alpha.root().join("UTFWinAssets");
    let Ok(files) = disk::files(&src) else {
        report.fail("UTFWinAssets", "not found next to Data/");
        return Ok(());
    };
    let keys = match wanted {
        Some(_) => image_keys(&String::from_utf8_lossy(&disk::read(&src.join(LAYOUT))?)),
        None => BTreeSet::new(),
    };
    let dst = out.join("ui");
    for path in files {
        let rel = path.strip_prefix(&src).unwrap();
        let (name, stem) = (rel.to_string_lossy().replace('\\', "/"), path.file_stem().unwrap_or_default());
        let ext = path.extension().and_then(|x| x.to_str()).map(str::to_ascii_lowercase);
        let kept = match wanted {
            _ if !matches!(ext.as_deref(), Some("png" | "layout" | "ttf" | "otf" | "css")) => false,
            None => true,
            Some(w) => {
                let image = name.strip_prefix("images/").and_then(|n| n.strip_suffix(".png"));
                name == LAYOUT
                    || name == FONT
                    || image.is_some_and(|n| {
                        w.images.contains(n) || keys.contains(&fnv1(&stem.to_string_lossy().to_ascii_lowercase()))
                    })
            }
        };
        if !kept {
            continue;
        }
        match disk::read(&path).and_then(|b| write(&dst.join(rel), &b)) {
            Ok(()) => report.ok("ui files"),
            Err(err) => report.fail(&name, err),
        }
    }
    Ok(())
}

fn movies(alpha: &Alpha, out: &Path, report: &mut Report) -> Result<(), Error> {
    let names: Vec<&String> = alpha.ebx.keys().collect();
    each(report, &names, |&name, report| {
        let Some(p) = report.asset(alpha, name) else { return Ok(()) };
        if p.primary().and_then(Value::ty) != Some("MovieTextureAsset") {
            return Ok(());
        }
        let base = out.join("movies").join(name);
        let result = media::movie(alpha, &p).and_then(|bytes| movie::split(&bytes)).and_then(|m| {
            write(&base.with_extension("vp6"), &m.video)?;
            if let Some(a) = &m.alpha {
                write(&base.with_extension("alpha.vp6"), a)?;
            }
            match m.audio {
                Some(Ok(pcm)) => write(&base.with_extension("wav"), &pcm.to_wav(None))?,
                Some(Err(e)) => report.fail(&format!("{name} audio"), e),
                None => {}
            }
            Ok(())
        });
        match result {
            Ok(()) => {
                report.ok("movies");
                match movie_frames(&base.with_extension("vp6"), &base.with_extension("frames")) {
                    Ok(()) => report.ok("movie frame sets"),
                    Err(e) => report.fail(&format!("{name} frames"), e),
                }
            }
            Err(e) => report.fail(name, e),
        }
        Ok(())
    })?;
    Ok(())
}

/// Decodes a VP6 stream to `dir/NNNN.png` (from 0001) and `dir/fps.txt` with ffmpeg, which
/// reads EA VP6; the game shows the frames in turn. Without ffmpeg on the `PATH` this fails
/// and the movie stays undecoded.
fn movie_frames(vp6: &Path, dir: &Path) -> Result<(), Error> {
    let io = |e| Error::Io(dir.to_path_buf(), e);
    if dir.is_dir() {
        std::fs::remove_dir_all(dir).map_err(io)?;
    }
    std::fs::create_dir_all(dir).map_err(io)?;
    let run = |args: &[&std::ffi::OsStr], program: &str| -> Result<String, Error> {
        let out = std::process::Command::new(program)
            .args(args)
            .output()
            .map_err(|e| Error::Unsupported(format!("{program} not found on PATH ({e}); movie frames skipped")))?;
        if !out.status.success() {
            return Err(Error::Unsupported(format!(
                "{program} failed: {}",
                String::from_utf8_lossy(&out.stderr).lines().last().unwrap_or("")
            )));
        }
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    };
    let rate = run(
        &["-v", "error", "-select_streams", "v:0", "-show_entries", "stream=r_frame_rate", "-of", "csv=p=0"]
            .map(std::ffi::OsStr::new)
            .iter()
            .copied()
            .chain([vp6.as_os_str()])
            .collect::<Vec<_>>(),
        "ffprobe",
    )?;
    let fps = rate
        .trim()
        .split_once('/')
        .and_then(|(n, d)| Some(n.parse::<f64>().ok()? / d.parse::<f64>().ok()?))
        .filter(|f| f.is_finite() && *f > 0.0)
        .ok_or(Error::Bad("movie frame rate unreadable"))?;
    let pattern = dir.join("%04d.png");
    run(
        &[std::ffi::OsStr::new("-v"), "error".as_ref(), "-i".as_ref(), vp6.as_os_str(), pattern.as_os_str()],
        "ffmpeg",
    )?;
    write(&dir.join("fps.txt"), format!("{fps}\n").as_bytes())
}

fn models(
    alpha: &Alpha,
    out: &Path,
    wanted: Option<&Wanted>,
    report: &mut Report,
    progress: &mut dyn FnMut(&str),
) -> Result<(), Error> {
    // Both scan every ebx asset, and neither needs the other.
    let maps = |report: &mut Report| material::diffuse_maps(alpha, &mut |name, e| report.fail(name, e));
    let (maps, links) = if cfg!(target_arch = "wasm32") {
        (maps(report), Skeleton::links(alpha))
    } else {
        std::thread::scope(|s| {
            let links = s.spawn(|| Skeleton::links(alpha));
            (maps(report), links.join().unwrap_or_else(|p| std::panic::resume_unwind(p)))
        })
    };
    // Mesh assets name their MeshSet res `<asset path>`. A texture is written once, to
    // `textures/<name>.png` (the flat texture export writes the same file), and every model
    // that uses it points there. One that can't be written leaves its materials untextured
    // and is a manifest line naming the model, so nothing goes missing silently.
    let meshes: Vec<_> = (alpha.res_of(res_type::MESH_SET))
        .filter(|(name, _)| wanted.is_none_or(|w| w.models.contains(*name)))
        .collect();
    progress("textures");
    let used: Vec<&String> = meshes
        .iter()
        .filter_map(|(name, _)| maps.get(*name))
        .flatten()
        .flatten()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let states = each(report, &used, |&t, _| {
        let path = out.join("textures").join(format!("{t}.png"));
        if wanted.is_none() && disk::is_file(&path) {
            return Ok(Ok(()));
        }
        let Some(e) = alpha.res.get(t) else { return Ok(Err("no such texture res".to_owned())) };
        let image = texture::decode(alpha, e).map(|img| match wanted {
            Some(_) => img.within(texture_side(t)),
            None => img,
        });
        Ok(image.and_then(|img| write(&path, &png(&img))).map_err(|e| e.to_string()))
    })?;
    let written: BTreeMap<&String, Result<(), String>> = used.into_iter().zip(states).collect();
    progress("models");
    // Per model: its `name min.x min.y min.z max.x max.y max.z` line, so the client sizes a
    // model to its footprint without parsing it, and its skeleton if it is skinned.
    let done = each(report, &meshes, |&(name, e), report| {
        let mut line = None;
        let mut skl = None;
        let result = mesh::read(alpha, e).map(|m| {
            let textures: Vec<Option<String>> = maps
                .get(name)
                .map(Vec::as_slice)
                .unwrap_or_default()
                .iter()
                .map(|t| {
                    let t = t.as_ref()?;
                    match &written[t] {
                        Ok(()) => Some(texture_uri(name, t)),
                        Err(why) => {
                            report.fail(&format!("{name} texture {t}"), why);
                            None
                        }
                    }
                })
                .collect();
            // In the glTF's space: X negated, as `to_glb` writes it.
            let (lo, hi) = m.bounds;
            line = Some(format!("{name} {} {} {} {} {} {}\n", -hi[0], lo[1], lo[2], -lo[0], hi[1], hi[2]));
            let skeleton =
                m.subsets.iter().any(|s| s.skin.is_some()).then(|| skeleton_for(alpha, &links, name, &m)).flatten();
            match skeleton {
                Some(Ok((s, sk))) => {
                    report.ok("skinned models");
                    skl = Some(s);
                    mesh::to_glb(&m, &textures, Some(&sk))
                }
                Some(Err(why)) => {
                    report.fail(&format!("{name} skeleton"), why);
                    mesh::to_glb(&m, &textures, None)
                }
                None => mesh::to_glb(&m, &textures, None),
            }
        });
        match result.and_then(|glb| write(&out.join("models").join(format!("{name}.glb")), &glb)) {
            Ok(()) => report.ok("models"),
            Err(err) => report.fail(name, err),
        }
        Ok((line, skl.map(|s| (name.clone(), s))))
    })?;
    let bounds: String = done.iter().filter_map(|(line, _)| line.as_deref()).collect();
    // Skinned model -> its skeleton, for the animations written after the models.
    let skinned: BTreeMap<String, String> = done.into_iter().filter_map(|(_, s)| s).collect();
    write(&out.join("models/bounds.txt"), bounds.as_bytes())?;
    progress("animations");
    animations(alpha, out, &skinned, wanted, report)
}

/// The skeleton a skinned mesh's bone palettes index (see [`Skeleton::for_mesh`]), and only
/// if every bone the mesh weights exists in it. `None` when there is none (a static model
/// is written then, as before skinning).
fn skeleton_for(
    alpha: &Alpha,
    links: &BTreeMap<String, String>,
    mesh_name: &str,
    m: &mesh::MeshSet,
) -> Option<Result<(String, Skeleton), String>> {
    let name = Skeleton::for_mesh(alpha, links, mesh_name)?;
    Some(Skeleton::read(alpha, name).map_err(|e| e.to_string()).and_then(|sk| {
        let used = m.subsets.iter().filter_map(|s| s.skin.as_ref()).flatten();
        match used.flat_map(|(b, w)| (0..4).filter(|&j| w[j] > 0.0).map(move |j| b[j])).max() {
            Some(b) if usize::from(b) >= sk.names.len() => {
                Err(format!("bone {b} past the {} bones of {name}", sk.names.len()))
            }
            _ => Ok((name.clone(), sk)),
        }
    }))
}

/// The clips of every skeleton a skinned model uses, from the ANT package:
///
/// ```text
/// <out>/animations/<skeleton>.glb   the skeleton's joints and every clip of its rig
/// <out>/animations/<skeleton>.txt   per clip: index, seconds, root-motion travel, name
/// <out>/animations/index.txt        per animated model: model, skeleton
/// ```
///
/// A skeleton's rig is the ANT rig whose joints match it best by name (most shared over
/// all), if they share at least 60% and every shared joint has the same parent.
fn animations(
    alpha: &Alpha,
    out: &Path,
    skinned: &BTreeMap<String, String>,
    wanted: Option<&Wanted>,
    report: &mut Report,
) -> Result<(), Error> {
    let package = match crate::ant::Package::read(alpha) {
        Ok(p) => p,
        Err(e) => {
            report.fail(crate::ant::PACKAGE, e);
            return Ok(());
        }
    };
    let rigs = package.rigs();
    let mut animated = BTreeMap::new();
    for skl in skinned.values().collect::<std::collections::BTreeSet<_>>() {
        let Ok(sk) = Skeleton::read(alpha, skl) else { continue };
        let Some(rig) = best_rig(&sk, &rigs) else { continue };
        let mut clips = Vec::new();
        for &c in &rig.clips {
            if wanted.is_some_and(|w| !w.clips.contains(&package.objects[&c].name)) {
                continue;
            }
            match package.clip(c) {
                Ok(clip) => clips.push(clip),
                Err(e) => report.fail(&format!("{skl} clip {}", package.objects[&c].name), e),
            }
        }
        if clips.is_empty() {
            continue;
        }
        *report.written.entry("clips").or_default() += clips.len();
        // Last, a clip of no tracks: every joint at its bind pose, for actions the alpha has
        // no clip for.
        clips.push(crate::ant::Clip {
            name: "BindPose".into(),
            fps: 30.0,
            frames: 0,
            times: vec![0],
            tracks: Vec::new(),
            travel: 0.0,
            unit_error: Vec::new(),
        });
        let mut list = String::new();
        for (i, c) in clips.iter().enumerate() {
            let _ = writeln!(list, "{i} {} {} {}", f32::from(c.frames) / c.fps, c.travel, c.name);
        }
        write(&out.join("animations").join(format!("{skl}.glb")), &mesh::clips_to_glb(&sk, &clips))?;
        write(&out.join("animations").join(format!("{skl}.txt")), list.as_bytes())?;
        report.ok("animated skeletons");
        animated.insert(skl, ());
    }
    let mut index = String::new();
    for (model, skl) in skinned.iter().filter(|(_, s)| animated.contains_key(s)) {
        let _ = writeln!(index, "{model} {skl}");
    }
    write(&out.join("animations/index.txt"), index.as_bytes())
}

fn best_rig<'a>(sk: &Skeleton, rigs: &'a [crate::ant::Rig]) -> Option<&'a crate::ant::Rig> {
    let parent = |i: usize| sk.parents[i].map(|p| sk.names[p].as_str());
    rigs.iter()
        .filter(|r| !r.clips.is_empty())
        .filter_map(|r| {
            let mut shared = 0;
            for (j, p) in &r.joints {
                if let Some(i) = sk.names.iter().position(|n| n == j) {
                    if parent(i) != p.as_deref() {
                        return None;
                    }
                    shared += 1;
                }
            }
            let score = shared as f32 / (r.joints.len() + sk.names.len() - shared) as f32;
            (score >= 0.6).then_some((score, r))
        })
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, r)| r)
}

/// The URI from `models/<model>.glb` to `textures/<texture>.png`: up out of the model's
/// folders, then down; each path segment percent-encoded, as glTF URIs are.
fn texture_uri(model: &str, texture: &str) -> String {
    let up = "../".repeat(model.matches('/').count() + 1);
    let encode = |segment: &str| {
        segment
            .bytes()
            .map(|b| match b {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
                _ => format!("%{b:02X}"),
            })
            .collect::<String>()
    };
    let down: Vec<String> = texture.split('/').map(encode).collect();
    format!("{up}textures/{}.png", down.join("/"))
}

/// An uncompressed-deflate RGBA PNG: stored zlib blocks keep this dependency-free and
/// fast; the cache trades disk for import time.
fn png(img: &texture::Image) -> Vec<u8> {
    let mut raw = Vec::with_capacity((img.width as usize * 4 + 1) * img.height as usize);
    for row in img.rgba.chunks_exact(img.width as usize * 4) {
        raw.push(0);
        raw.extend_from_slice(row);
    }
    let idat = miniz_oxide::deflate::compress_to_vec_zlib(&raw, 1);
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut ihdr = img.width.to_be_bytes().to_vec();
    ihdr.extend(img.height.to_be_bytes());
    ihdr.extend([8, 6, 0, 0, 0]);
    for (kind, data) in [(b"IHDR", ihdr.as_slice()), (b"IDAT", &idat), (b"IEND", &[])] {
        out.extend((data.len() as u32).to_be_bytes());
        let mut body = kind.to_vec();
        body.extend_from_slice(data);
        out.extend(&body);
        out.extend(crc32(&body).to_be_bytes());
    }
    out
}

fn crc32(bytes: &[u8]) -> u32 {
    let mut c = !0u32;
    for &b in bytes {
        c ^= u32::from(b);
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 };
        }
    }
    !c
}

/// Where the client looks for the cache: `$G2_ALPHA_CACHE`, else `alpha` in [`data_dir`].
pub fn default_cache() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("G2_ALPHA_CACHE") {
        return Some(PathBuf::from(p));
    }
    Some(data_dir()?.join("alpha"))
}

/// This game's folder for what it keeps on the player's machine (the alpha cache, the
/// profile), where each OS keeps such data: `%APPDATA%\generals2` on Windows,
/// `~/Library/Application Support/generals2` on macOS, else `$XDG_DATA_HOME/generals2` or
/// `~/.local/share/generals2`.
pub fn data_dir() -> Option<PathBuf> {
    let home = || std::env::var_os("HOME").map(PathBuf::from);
    // A browser build keeps its files under these names in the page's storage.
    if cfg!(target_arch = "wasm32") {
        return Some(PathBuf::from("generals2"));
    }
    let base = if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else if cfg!(target_os = "macos") {
        home().map(|h| h.join("Library/Application Support"))
    } else {
        std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).or_else(|| home().map(|h| h.join(".local/share")))
    };
    Some(base?.join("generals2"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc_matches_the_png_reference_value() {
        // CRC-32 of "IEND" as every PNG's last chunk carries it.
        assert_eq!(crc32(b"IEND"), 0xae42_6082);
    }

    #[test]
    fn png_has_signature_header_and_round_trips_through_zlib() {
        let img = texture::Image { width: 2, height: 1, rgba: vec![1, 2, 3, 4, 5, 6, 7, 8] };
        let p = png(&img);
        assert!(p.starts_with(b"\x89PNG\r\n\x1a\n"));
        assert_eq!(&p[12..16], b"IHDR");
        assert_eq!(u32::from_be_bytes(p[16..20].try_into().unwrap()), 2);
        let idat_len = u32::from_be_bytes(p[33..37].try_into().unwrap()) as usize;
        assert_eq!(&p[37..41], b"IDAT");
        let raw = miniz_oxide::inflate::decompress_to_vec_zlib(&p[41..41 + idat_len]).unwrap();
        assert_eq!(raw, [0, 1, 2, 3, 4, 5, 6, 7, 8]);
    }

    /// A model's texture URI climbs out of every folder of the model's path to the cache
    /// root and descends into `textures/`, so it resolves from the `.glb`'s own folder;
    /// characters a URI can't hold are percent-encoded per segment, `/` kept.
    #[test]
    fn texture_uris_resolve_from_the_model_folder() {
        assert_eq!(
            texture_uri("_rts/art/eu/tank", "_rts/art/eu/tank_di"),
            "../../../../textures/_rts/art/eu/tank_di.png"
        );
        assert_eq!(texture_uri("tank", "a b/c%d"), "../textures/a%20b/c%25d.png");
        let model = Path::new("models/_rts/art/eu/tank.glb");
        let resolved = model.parent().unwrap().join(texture_uri("_rts/art/eu/tank", "x/y"));
        let mut parts = Vec::new();
        for c in resolved.components() {
            match c {
                std::path::Component::ParentDir => {
                    parts.pop();
                }
                c => parts.push(c),
            }
        }
        assert_eq!(parts.iter().collect::<PathBuf>(), Path::new("textures/x/y.png"));
    }
}
