//! Where the reader finds the player's files and the importer puts what it decodes: the
//! machine's disk, unless `set` puts something else in its place. In a browser that is the
//! folder the player picked and the pack file the import is kept in (`g2-import`).

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::Error;

type Io<T> = std::io::Result<T>;

/// What stands in for the disk.
pub struct Disk {
    /// `size` bytes from `offset`; everything from there on without a size.
    pub read: fn(&Path, u64, Option<u64>) -> Io<Vec<u8>>,
    pub is_file: fn(&Path) -> bool,
    /// Every file under a folder, however deep.
    pub files: fn(&Path) -> Io<Vec<PathBuf>>,
    pub write: fn(&Path, &[u8]) -> Io<()>,
}

static DISK: OnceLock<Disk> = OnceLock::new();

/// Everything read and written from now on goes to `disk`. Only the first call counts.
pub fn set(disk: Disk) {
    let _ = DISK.set(disk);
}

fn disk() -> &'static Disk {
    DISK.get_or_init(|| Disk { read: real_read, is_file: Path::is_file, files: real_files, write: real_write })
}

fn at<T>(path: &Path, r: Io<T>) -> Result<T, Error> {
    r.map_err(|e| Error::Io(path.to_path_buf(), e))
}

pub fn read(path: &Path) -> Result<Vec<u8>, Error> {
    at(path, (disk().read)(path, 0, None))
}

pub fn read_at(path: &Path, offset: u64, size: u64) -> Result<Vec<u8>, Error> {
    let bytes = at(path, (disk().read)(path, offset, Some(size)))?;
    if bytes.len() as u64 == size { Ok(bytes) } else { Err(Error::Truncated) }
}

pub fn is_file(path: &Path) -> bool {
    (disk().is_file)(path)
}

/// Sorted, so an import reads the same way everywhere.
pub fn files(dir: &Path) -> Result<Vec<PathBuf>, Error> {
    let mut all = at(dir, (disk().files)(dir))?;
    all.sort();
    Ok(all)
}

pub fn write(path: &Path, bytes: &[u8]) -> Result<(), Error> {
    at(path, (disk().write)(path, bytes))
}

fn real_read(path: &Path, offset: u64, size: Option<u64>) -> Io<Vec<u8>> {
    use std::io::{Read, Seek, SeekFrom};
    let Some(size) = size else { return std::fs::read(path) };
    let mut f = std::fs::File::open(path)?;
    f.seek(SeekFrom::Start(offset))?;
    let mut buf = Vec::with_capacity(size as usize);
    f.take(size).read_to_end(&mut buf)?;
    Ok(buf)
}

fn real_files(dir: &Path) -> Io<Vec<PathBuf>> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d)? {
            let path = e?.path();
            if path.is_dir() { stack.push(path) } else { out.push(path) }
        }
    }
    Ok(out)
}

fn real_write(path: &Path, bytes: &[u8]) -> Io<()> {
    std::fs::create_dir_all(path.parent().unwrap_or(Path::new(".")))?;
    std::fs::write(path, bytes)
}
