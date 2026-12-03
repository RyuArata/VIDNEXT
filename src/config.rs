use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WatchProgress {
    pub position: f64,
    pub duration: f64,
    pub completed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub library_folders: Vec<PathBuf>,
    #[serde(default = "default_volume")]
    pub volume: f64,
    #[serde(default = "default_seek_step")]
    pub seek_step_seconds: u32,
    #[serde(default = "default_volume_step")]
    pub volume_step: u32,
    #[serde(default = "default_enable_animations")]
    pub enable_animations: bool,
    #[serde(default = "default_auto_play_next")]
    pub auto_play_next: bool,
    #[serde(default)]
    pub watch_progress: HashMap<String, WatchProgress>,
    #[serde(default)]
    pub folder_thumbnails: HashMap<String, PathBuf>,
}

fn default_volume() -> f64 {
    0.85
}

fn default_seek_step() -> u32 {
    5
}

fn default_volume_step() -> u32 {
    5
}

fn default_enable_animations() -> bool {
    true
}

fn default_auto_play_next() -> bool {
    true
}

impl Default for AppConfig {
    fn default() -> Self {
        let mut folders = Vec::new();
        if let Some(home) = home_dir() {
            for candidate in ["Videos", "Video", "Movies"] {
                let path = home.join(candidate);
                if path.is_dir() {
                    folders.push(path);
                }
            }
        }
        Self {
            library_folders: folders,
            volume: default_volume(),
            seek_step_seconds: default_seek_step(),
            volume_step: default_volume_step(),
            enable_animations: default_enable_animations(),
            auto_play_next: default_auto_play_next(),
            watch_progress: HashMap::new(),
            folder_thumbnails: HashMap::new(),
        }
    }
}

pub fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
}

pub fn config_path() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .or_else(|| std::env::var_os("APPDATA"))
        .map(PathBuf::from)
        .or_else(|| home_dir().map(|h| h.join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("crimson-player").join("config.json")
}

pub fn thumbnail_cache_dir() -> PathBuf {
    let base = std::env::var_os("XDG_CACHE_HOME")
        .or_else(|| std::env::var_os("LOCALAPPDATA"))
        .map(PathBuf::from)
        .or_else(|| home_dir().map(|h| h.join(".cache")))
        .unwrap_or_else(|| std::env::temp_dir());
    base.join("crimson-player").join("thumbs")
}

impl AppConfig {
    pub fn load() -> Self {
        let path = config_path();
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(cfg) = serde_json::from_str::<AppConfig>(&raw) {
                return cfg;
            }
        }
        let cfg = Self::default();
        let _ = cfg.save();
        cfg
    }

    pub fn save(&self) -> std::io::Result<()> {
        let path = config_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
        fs::write(path, json)
    }

    pub fn add_folder(&mut self, folder: PathBuf) -> bool {
        if !self.library_folders.contains(&folder) {
            self.library_folders.push(folder);
            let _ = self.save();
            true
        } else {
            false
        }
    }

    pub fn remove_folder(&mut self, folder: &PathBuf) {
        self.library_folders.retain(|f| f != folder);
        let _ = self.save();
    }

    pub fn get_progress(&self, video_path: &Path) -> Option<&WatchProgress> {
        let key = video_path.to_string_lossy();
        self.watch_progress.get(key.as_ref())
    }

    pub fn update_progress(&mut self, video_path: &Path, position: f64, duration: f64) {
        if duration <= 0.0 {
            return;
        }
        let key = video_path.to_string_lossy().into_owned();
        let completed = position >= (duration - 10.0).max(duration * 0.92);
        self.watch_progress.insert(
            key,
            WatchProgress {
                position: if completed { duration } else { position.max(0.0) },
                duration,
                completed,
            },
        );
    }

    pub fn get_folder_thumbnail(&self, folder_path: &Path) -> Option<&PathBuf> {
        let key = folder_path.to_string_lossy();
        self.folder_thumbnails
            .get(key.as_ref())
            .filter(|p| p.is_file())
    }

    pub fn set_folder_thumbnail(&mut self, folder_path: &Path, image_path: PathBuf) {
        let key = folder_path.to_string_lossy().into_owned();
        self.folder_thumbnails.insert(key, image_path);
        let _ = self.save();
    }

    pub fn clear_folder_thumbnail(&mut self, folder_path: &Path) {
        let key = folder_path.to_string_lossy();
        self.folder_thumbnails.remove(key.as_ref());
        let _ = self.save();
    }

    pub fn mark_completed(&mut self, video_path: &Path) {
        let key = video_path.to_string_lossy().into_owned();
        let dur = self
            .watch_progress
            .get(&key)
            .map(|w| w.duration)
            .unwrap_or(1.0)
            .max(1.0);
        self.watch_progress.insert(
            key,
            WatchProgress {
                position: dur,
                duration: dur,
                completed: true,
            },
        );
        let _ = self.save();
    }

    pub fn reset_progress(&mut self, video_path: &Path) {
        let key = video_path.to_string_lossy();
        self.watch_progress.remove(key.as_ref());
        let _ = self.save();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_completed_near_end() {
        let mut cfg = AppConfig::default();
        let p = Path::new("/tmp/ep01.mp4");
        cfg.update_progress(p, 120.0, 600.0);
        let wp = cfg.get_progress(p).unwrap();
        assert!(!wp.completed);
        assert_eq!(wp.position, 120.0);

        cfg.update_progress(p, 592.0, 600.0);
        let wp_done = cfg.get_progress(p).unwrap();
        assert!(wp_done.completed);
    }
}
