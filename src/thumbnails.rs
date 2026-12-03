use crate::config::thumbnail_cache_dir;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::UNIX_EPOCH;

fn fnv1a_hash(input: &str) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in input.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

pub fn thumbnail_path_for(video_path: &Path) -> PathBuf {
    let mtime = fs::metadata(video_path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let key = format!("{}::{}", video_path.to_string_lossy(), mtime);
    let hash = fnv1a_hash(&key);
    thumbnail_cache_dir().join(format!("{hash:016x}.jpg"))
}

pub fn ensure_thumbnail(video_path: &Path) -> Option<PathBuf> {
    let out = thumbnail_path_for(video_path);
    if out.is_file() {
        return Some(out);
    }

    if let Some(parent) = out.parent() {
        let _ = fs::create_dir_all(parent);
    }

    for seek in ["00:00:04", "00:00:00"] {
        let mut cmd = Command::new("ffmpeg");
        cmd.args(["-y", "-loglevel", "error", "-ss", seek, "-i"])
            .arg(video_path)
            .args([
                "-vframes",
                "1",
                "-vf",
                "scale=480:270:force_original_aspect_ratio=increase,crop=480:270",
                "-q:v",
                "4",
            ])
            .arg(&out)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());

        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
        }

        if let Ok(st) = cmd.status() {
            if st.success() && out.is_file() {
                return Some(out);
            }
        }
    }

    None
}

pub fn clear_cache() -> std::io::Result<usize> {
    let dir = thumbnail_cache_dir();
    if !dir.exists() {
        return Ok(0);
    }
    let mut removed = 0;
    for entry in fs::read_dir(&dir)?.flatten() {
        if entry.path().is_file() && fs::remove_file(entry.path()).is_ok() {
            removed += 1;
        }
    }
    Ok(removed)
}
