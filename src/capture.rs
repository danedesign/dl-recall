//! Screenshot capture, idle detection, duplicate skipping and saving.

use crate::config::{self, Config};
use anyhow::{Context, Result};
use chrono::{DateTime, Datelike, Local};
use image::{imageops::FilterType, GrayImage, RgbaImage};
use std::{fs, path::{Path, PathBuf}};
use windows::Win32::System::SystemInformation::GetTickCount64;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
use xcap::Monitor;

pub enum Outcome {
    Saved(PathBuf),
    /// Screen matches the last saved frame.
    Duplicate,
    /// No keyboard/mouse input for longer than the idle threshold.
    Idle,
}

/// Seconds since the last keyboard or mouse input.
pub fn idle_secs() -> u64 {
    let mut info = LASTINPUTINFO {
        cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    if !unsafe { GetLastInputInfo(&mut info) }.as_bool() {
        return 0;
    }
    let now = unsafe { GetTickCount64() } as u32;
    now.wrapping_sub(info.dwTime) as u64 / 1000
}

/// Tiny grayscale thumbnail used to compare frames cheaply.
const THUMB_W: u32 = 32;
const THUMB_H: u32 = 18;

fn fingerprint(img: &RgbaImage) -> GrayImage {
    let small = image::imageops::resize(img, THUMB_W, THUMB_H, FilterType::Triangle);
    image::imageops::grayscale(&small)
}

/// Mean absolute per-pixel difference between two thumbnails (0-255).
fn mean_diff(a: &GrayImage, b: &GrayImage) -> f32 {
    let total: u64 = a
        .as_raw()
        .iter()
        .zip(b.as_raw())
        .map(|(x, y)| (*x as i32 - *y as i32).unsigned_abs() as u64)
        .sum();
    total as f32 / a.as_raw().len() as f32
}

fn primary_screenshot() -> Result<RgbaImage> {
    let monitors = Monitor::all().context("listing monitors")?;
    let monitor = monitors
        .iter()
        .find(|m| m.is_primary().unwrap_or(false))
        .or(monitors.first())
        .context("no monitor found")?;
    Ok(monitor.capture_image().context("capturing screen")?)
}

/// <root>\YYYY\MM\DD\HH-MM-SS_YYYY-MM-DD.png
/// Colons are not allowed in Windows file names, so the time uses dashes.
pub fn target_path(root: &Path, now: DateTime<Local>) -> PathBuf {
    root.join(format!("{:04}", now.year()))
        .join(format!("{:02}", now.month()))
        .join(format!("{:02}", now.day()))
        .join(format!("{}.png", now.format("%H-%M-%S_%Y-%m-%d")))
}

fn unique_path(mut path: PathBuf) -> PathBuf {
    let stem = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    let mut n = 2;
    while path.exists() {
        path.set_file_name(format!("{stem}_{n}.png"));
        n += 1;
    }
    path
}

#[derive(Default)]
pub struct Recorder {
    /// Thumbnail of the last saved frame.
    last: Option<GrayImage>,
}

impl Recorder {
    /// Timed capture: skipped while idle or when the screen has not changed.
    pub fn timed(&mut self, cfg: &Config) -> Result<Outcome> {
        if idle_secs() >= cfg.idle_threshold_secs {
            return Ok(Outcome::Idle);
        }
        self.grab(cfg, false)
    }

    /// Manual capture: always saved, even when idle or unchanged.
    pub fn manual(&mut self, cfg: &Config) -> Result<Outcome> {
        self.grab(cfg, true)
    }

    fn grab(&mut self, cfg: &Config, force: bool) -> Result<Outcome> {
        let img = primary_screenshot()?;
        let thumb = fingerprint(&img);
        if !force {
            if let Some(prev) = &self.last {
                if mean_diff(prev, &thumb) < cfg.duplicate_threshold {
                    return Ok(Outcome::Duplicate);
                }
            }
        }
        let root = config::output_root(cfg);
        let path = unique_path(target_path(&root, Local::now()));
        fs::create_dir_all(path.parent().context("invalid output path")?)?;
        img.save(&path)
            .with_context(|| format!("saving {}", path.display()))?;
        self.last = Some(thumb);
        Ok(Outcome::Saved(path))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn path_is_year_month_day_with_dashed_time() {
        let t = Local.with_ymd_and_hms(2026, 12, 8, 9, 5, 3).unwrap();
        let p = target_path(Path::new("R"), t);
        let expected = Path::new("R")
            .join("2026")
            .join("12")
            .join("08")
            .join("09-05-03_2026-12-08.png");
        assert_eq!(p, expected);
    }

    #[test]
    fn identical_frames_have_zero_difference() {
        let img = GrayImage::from_pixel(THUMB_W, THUMB_H, image::Luma([120]));
        assert_eq!(mean_diff(&img, &img), 0.0);
        let other = GrayImage::from_pixel(THUMB_W, THUMB_H, image::Luma([130]));
        assert_eq!(mean_diff(&img, &other), 10.0);
    }
}
