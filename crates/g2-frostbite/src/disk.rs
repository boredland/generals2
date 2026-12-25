//! The machine's disk, with errors that name the file: the reader's input and what the importer
//! decodes both go through here.

use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use crate::Error;

fn at<T>(path: &Path, r: std::io::Result<T>) -> Result<T, Error> {
    r.map_err(|e| Error::Io(path.to_path_buf(), e))
}

pub fn read(path: &Path) -> Result<Vec<u8>, Error> {
    at(path, std::fs::read(path))
}

pub fn read_at(path: &Path, offset: u64, size: u64) -> Result<Vec<u8>, Error> {
    let part = || {
        let mut f = std::fs::File::open(path)?;
        f.seek(SeekFrom::Start(offset))?;
        let mut buf = Vec::with_capacity(size as usize);
        f.take(size).read_to_end(&mut buf)?;
        Ok(buf)
    };
    let bytes = at(path, part())?;
    if bytes.len() as u64 == size { Ok(bytes) } else { Err(Error::Truncated) }
}

pub fn is_file(path: &Path) -> bool {
    path.is_file()
}

/// Every file under a folder, however deep. Sorted, so an import reads the same way everywhere.
pub fn files(dir: &Path) -> Result<Vec<PathBuf>, Error> {
    let mut all = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in at(&d, std::fs::read_dir(&d))? {
            let path = at(&d, e)?.path();
            if path.is_dir() { stack.push(path) } else { all.push(path) }
        }
    }
    all.sort();
    Ok(all)
}

pub fn write(path: &Path, bytes: &[u8]) -> Result<(), Error> {
    at(path, std::fs::create_dir_all(path.parent().unwrap_or(Path::new("."))))?;
    at(path, std::fs::write(path, bytes))
}
