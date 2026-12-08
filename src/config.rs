//! Settings stored in %APPDATA%\DL Recall\config.json, plus a small log file.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::{fs, io::Write, path::PathBuf};

/// How screenshots are encoded (all modes are WebP at native resolution).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Quality {
    /// Lossy WebP, quality 70. Smallest files.
    Lossy,
    /// Lossy WebP, quality 85. Good balance of size and sharpness.
    Balanced,
    /// Lossless WebP. Pixel-exact, largest of the three.
    Highest,
}

impl Quality {
    /// WebP lossy quality (0-100), or None for lossless.
    pub fn lossy_factor(self) -> Option<f32> {
        match self {
            Quality::Lossy => Some(70.0),
            Quality::Balanced => Some(85.0),
            Quality::Highest => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Screenshot encoding: "lossy", "balanced" or "highest".
    pub quality: Quality,
    /// Where captures are saved. Empty = <Pictures>\DL Recall.
    pub output_dir: String,
    /// Seconds between timed captures.
    pub interval_secs: u64,
    /// No input for this many seconds = idle; timed captures are skipped.
    pub idle_threshold_secs: u64,
    /// Mean per-pixel difference (0-255) below which a frame counts as a duplicate.
    pub duplicate_threshold: f32,
    /// Start capturing as soon as the app launches.
    pub start_capturing_on_launch: bool,
    /// Launch DL Recall when Windows signs in.
    pub start_at_boot: bool,
    /// Global shortcut that starts/pauses capturing. Format: "ctrl+alt+KeyR".
    pub toggle_hotkey: String,
    /// Global shortcut that takes a capture immediately. Format: "ctrl+alt+KeyS".
    pub capture_hotkey: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            quality: Quality::Balanced,
            output_dir: String::new(),
            interval_secs: 120,
            idle_threshold_secs: 300,
            duplicate_threshold: 2.0,
            start_capturing_on_launch: true,
            start_at_boot: false,
            toggle_hotkey: "ctrl+alt+KeyR".into(),
            capture_hotkey: "ctrl+alt+KeyS".into(),
        }
    }
}

pub fn config_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("DL Recall")
}

pub fn config_path() -> PathBuf {
    config_dir().join("config.json")
}

/// Loads config.json, creating it with defaults on first run.
pub fn load_or_create() -> Result<Config> {
    let path = config_path();
    if path.exists() {
        let text = fs::read_to_string(&path).context("reading config.json")?;
        serde_json::from_str(&text).context("config.json is not valid JSON")
    } else {
        let cfg = Config::default();
        save(&cfg)?;
        Ok(cfg)
    }
}

pub fn save(cfg: &Config) -> Result<()> {
    fs::create_dir_all(config_dir())?;
    fs::write(config_path(), serde_json::to_string_pretty(cfg)?)?;
    Ok(())
}

/// Folder that holds the year/month/day tree.
pub fn output_root(cfg: &Config) -> PathBuf {
    if cfg.output_dir.trim().is_empty() {
        let pictures = dirs::picture_dir()
            .or_else(|| dirs::home_dir().map(|h| h.join("Pictures")))
            .unwrap_or_else(|| PathBuf::from("."));
        pictures.join("DL Recall")
    } else {
        PathBuf::from(cfg.output_dir.trim())
    }
}

/// Appends a timestamped line to %APPDATA%\DL Recall\dl-recall.log.
pub fn log(msg: &str) {
    let _ = fs::create_dir_all(config_dir());
    if let Ok(mut f) = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(config_dir().join("dl-recall.log"))
    {
        let _ = writeln!(f, "[{}] {msg}", chrono::Local::now().format("%Y-%m-%d %H:%M:%S"));
    }
}
