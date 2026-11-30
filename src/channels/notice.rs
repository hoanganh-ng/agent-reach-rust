use std::env;
use std::fs::File;
use std::io::Read;
use std::path::{Component, Path, PathBuf};

use serde::Serialize;
use serde_json::Value;

const MAX_BYTES: u64 = 64 * 1024;
const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Serialize)]
pub struct Update {
    current: &'static str,
    latest: String,
    notes: String,
}

pub fn cached_update() -> Option<Update> {
    let home = env::var_os("HOME")
        .filter(|home| !home.is_empty())
        .map(PathBuf::from)
        .or_else(env::home_dir)?;
    cached_update_in(&home)
}

fn cached_update_in(home: &Path) -> Option<Update> {
    let path = normalized_absolute(&home.join(".agent-reach/update-check.json"))?;
    let file = open_private_file(&path)?;
    let metadata = file.metadata().ok()?;
    if !metadata.is_file() || metadata.len() > MAX_BYTES {
        return None;
    }
    let mut bytes = Vec::new();
    file.take(MAX_BYTES + 1).read_to_end(&mut bytes).ok()?;
    if bytes.len() as u64 > MAX_BYTES {
        return None;
    }
    let cache: Value = serde_json::from_slice(&bytes).ok()?;
    let latest = cache.get("latest")?.as_str()?;
    if version_parts(latest)? <= version_parts(VERSION)? {
        return None;
    }
    Some(Update {
        current: VERSION,
        latest: latest.to_owned(),
        notes: cache
            .get("notes")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
    })
}

fn version_parts(version: &str) -> Option<Vec<i64>> {
    version
        .trim()
        .trim_start_matches('v')
        .split('.')
        .map(|part| part.trim().parse().ok())
        .collect()
}

fn normalized_absolute(path: &Path) -> Option<PathBuf> {
    let mut result = PathBuf::new();
    for component in std::path::absolute(path).ok()?.components() {
        match component {
            Component::ParentDir => {
                result.pop();
            }
            Component::CurDir => {}
            _ => result.push(component),
        }
    }
    Some(result)
}

#[cfg(unix)]
fn open_private_file(path: &Path) -> Option<File> {
    use rustix::fs::{Mode, OFlags, open, openat};

    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::CLOEXEC | OFlags::NONBLOCK;
    let parent = path.parent()?;
    let mut dir = open("/", flags | OFlags::DIRECTORY, Mode::empty()).ok()?;
    for part in parent.components() {
        if let Component::Normal(name) = part {
            dir = openat(&dir, name, flags | OFlags::DIRECTORY, Mode::empty()).ok()?;
        }
    }
    let fd = openat(&dir, path.file_name()?, flags, Mode::empty()).ok()?;
    Some(File::from(fd))
}

#[cfg(not(unix))]
fn open_private_file(path: &Path) -> Option<File> {
    for component in path.ancestors() {
        if std::fs::symlink_metadata(component).ok()?.is_symlink() {
            return None;
        }
    }
    if !std::fs::symlink_metadata(path).ok()?.is_file() {
        return None;
    }
    File::open(path).ok()
}
