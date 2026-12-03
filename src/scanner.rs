use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

const VIDEO_EXTENSIONS: &[&str] = &[
    "mp4", "mkv", "webm", "avi", "mov", "flv", "wmv", "m4v", "ts", "mpg", "mpeg", "3gp",
];

#[derive(Debug, Clone)]
pub struct VideoItem {
    pub title: String,
    pub path: PathBuf,
    pub size_bytes: u64,
}

#[derive(Debug, Clone)]
pub struct VideoFolder {
    pub name: String,
    pub path: PathBuf,
    pub videos: Vec<VideoItem>,
}

pub fn is_video_file(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|ext| VIDEO_EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

pub fn scan_library(roots: &[PathBuf]) -> Vec<VideoFolder> {
    let mut folders = Vec::new();
    let mut seen_dirs = HashSet::new();

    for root in roots {
        if root.is_dir() {
            scan_dir_recursive(root, 0, 4, &mut seen_dirs, &mut folders);
        }
    }

    folders.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    folders
}

fn scan_dir_recursive(
    dir: &Path,
    depth: usize,
    max_depth: usize,
    seen: &mut HashSet<PathBuf>,
    out: &mut Vec<VideoFolder>,
) {
    let canonical = fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
    if !seen.insert(canonical) {
        return;
    }

    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };

    let mut videos = Vec::new();
    let mut subdirs = Vec::new();

    for entry in entries.flatten() {
        let path = entry.path();
        let file_name = entry.file_name();
        let name_str = file_name.to_string_lossy();
        if name_str.starts_with('.') {
            continue;
        }

        if path.is_dir() {
            if depth < max_depth {
                subdirs.push(path);
            }
        } else if path.is_file() && is_video_file(&path) {
            let title = path
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| name_str.into_owned());
            let size_bytes = entry.metadata().map(|m| m.len()).unwrap_or(0);
            videos.push(VideoItem {
                title,
                path,
                size_bytes,
            });
        }
    }

    if !videos.is_empty() {
        videos.sort_by(|a, b| compare_video_titles(&a.title, &b.title));
        let folder_name = dir
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| dir.to_string_lossy().into_owned());
        out.push(VideoFolder {
            name: folder_name,
            path: dir.to_path_buf(),
            videos,
        });
    }

    for sub in subdirs {
        scan_dir_recursive(&sub, depth + 1, max_depth, seen, out);
    }
}

pub fn extract_season_episode(title: &str) -> (u32, Option<u32>) {
    let lower = title.to_ascii_lowercase();
    let bytes = lower.as_bytes();
    let mut i = 0;
    let mut season: Option<u32> = None;
    let mut candidates: Vec<u32> = Vec::new();

    while i < bytes.len() {
        if bytes[i].is_ascii_digit() {
            let start = i;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            let num_str = &lower[start..i];
            let prev = if start > 0 { Some(bytes[start - 1]) } else { None };
            let next = if i < bytes.len() { Some(bytes[i]) } else { None };

            // Ignore resolution/codec/fps/bit numbers like 720p, 1080p, x264, h265, 10bit, 60fps
            let is_resolution = next == Some(b'p')
                && matches!(num_str, "240" | "360" | "480" | "540" | "720" | "1080" | "1440" | "2160");
            let is_codec = matches!(prev, Some(b'x') | Some(b'h'))
                && matches!(num_str, "264" | "265");
            let is_bit_or_fps = lower[i..].starts_with("bit") || lower[i..].starts_with("fps");

            if is_resolution || is_codec || is_bit_or_fps {
                continue;
            }

            if let Ok(val) = num_str.parse::<u32>() {
                // Detect season marker like S2 or s02 (not followed by another letter)
                if prev == Some(b's')
                    && (start < 2 || !bytes[start - 2].is_ascii_alphanumeric())
                    && val <= 99
                    && season.is_none()
                {
                    season = Some(val);
                    continue;
                }
                if val <= 9999 {
                    candidates.push(val);
                }
            }
        } else {
            i += 1;
        }
    }

    (season.unwrap_or(0), candidates.last().copied())
}

pub fn compare_video_titles(a: &str, b: &str) -> std::cmp::Ordering {
    let (sa, ea) = extract_season_episode(a);
    let (sb, eb) = extract_season_episode(b);
    match (ea, eb) {
        (Some(na), Some(nb)) => na
            .cmp(&nb)
            .then_with(|| sa.cmp(&sb))
            .then_with(|| a.to_lowercase().cmp(&b.to_lowercase())),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => a.to_lowercase().cmp(&b.to_lowercase()),
    }
}

pub fn format_file_size(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.1} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else if b >= KB {
        format!("{:.0} KB", b / KB)
    } else {
        format!("{bytes} B")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_video_extensions() {
        assert!(is_video_file(Path::new("movie.mp4")));
        assert!(is_video_file(Path::new("clip.MKV")));
        assert!(is_video_file(Path::new("anime.webm")));
        assert!(!is_video_file(Path::new("notes.txt")));
        assert!(!is_video_file(Path::new("cover.jpg")));
    }

    #[test]
    fn scans_folders_with_videos() {
        let base = std::env::temp_dir().join("crimson_player_scan_test");
        let _ = fs::remove_dir_all(&base);
        let sub_a = base.join("Action");
        let sub_empty = base.join("Empty");
        fs::create_dir_all(&sub_a).unwrap();
        fs::create_dir_all(&sub_empty).unwrap();
        fs::write(sub_a.join("ep01.mp4"), b"dummy").unwrap();
        fs::write(sub_a.join("readme.txt"), b"ignore").unwrap();

        let folders = scan_library(&[base.clone()]);
        assert_eq!(folders.len(), 1);
        assert_eq!(folders[0].name, "Action");
        assert_eq!(folders[0].videos.len(), 1);
        assert_eq!(folders[0].videos[0].title, "ep01");

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn sorts_episodes_across_different_prefixes() {
        let mut titles = vec![
            "Kakekoi-06-720p-ANIMEKOMPI.LINK".to_string(),
            "Otakudesu.io_TNYK--05_720p".to_string(),
            "Otakudesu.io_TNYK--01_720p".to_string(),
            "Otakudesu.io_TNYK--07_720p".to_string(),
            "Otakudesu.io_TNYK--04_1080p".to_string(),
        ];
        titles.sort_by(|a, b| compare_video_titles(a, b));
        assert_eq!(
            titles,
            vec![
                "Otakudesu.io_TNYK--01_720p",
                "Otakudesu.io_TNYK--04_1080p",
                "Otakudesu.io_TNYK--05_720p",
                "Kakekoi-06-720p-ANIMEKOMPI.LINK",
                "Otakudesu.io_TNYK--07_720p",
            ]
        );
    }

    #[test]
    fn sorts_episodes_even_when_one_file_omits_season_tag() {
        let mut titles = vec![
            "Otakudesu_SeirGenski--11_720p".to_string(),
            "Otakudesu.net_SeirGenski.S2--01_720p".to_string(),
            "Otakudesu.net_SeirGenski.S2--10_720p".to_string(),
            "Otakudesu.net_SeirGenski.S2--12_720p".to_string(),
        ];
        titles.sort_by(|a, b| compare_video_titles(a, b));
        assert_eq!(
            titles,
            vec![
                "Otakudesu.net_SeirGenski.S2--01_720p",
                "Otakudesu.net_SeirGenski.S2--10_720p",
                "Otakudesu_SeirGenski--11_720p",
                "Otakudesu.net_SeirGenski.S2--12_720p",
            ]
        );
    }
}
