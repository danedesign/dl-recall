//! DL Recall: captures the primary screen on an interval, skips idle time and
//! unchanged frames, and runs from the system tray with global shortcuts.

#![windows_subsystem = "windows"]

mod autostart;
mod capture;
mod config;

use anyhow::Result;
use capture::{Outcome, Recorder};
use config::{Config, Quality};
use global_hotkey::{hotkey::HotKey, GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use std::{
    process::Command,
    str::FromStr,
    time::{Duration, Instant},
};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tray_icon::{
    menu::{CheckMenuItem, Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem, Submenu},
    Icon, TrayIcon, TrayIconBuilder,
};

/// Parses a shortcut from config, falling back to a built-in one if it is invalid.
fn parse_hotkey(text: &str, fallback: &str) -> HotKey {
    HotKey::from_str(text).unwrap_or_else(|e| {
        config::log(&format!("bad hotkey '{text}' ({e}); using {fallback}"));
        HotKey::from_str(fallback).expect("built-in hotkey is valid")
    })
}

/// A red dot with a white ring, drawn in code so no icon file is needed.
fn make_icon() -> Result<Icon> {
    const S: u32 = 32;
    let mut rgba = Vec::with_capacity((S * S * 4) as usize);
    for y in 0..S {
        for x in 0..S {
            let dx = x as f32 - 15.5;
            let dy = y as f32 - 15.5;
            let d = (dx * dx + dy * dy).sqrt();
            let px: [u8; 4] = if d <= 10.0 {
                [220, 38, 38, 255]
            } else if d <= 13.0 {
                [255, 255, 255, 255]
            } else {
                [0, 0, 0, 0]
            };
            rgba.extend_from_slice(&px);
        }
    }
    Ok(Icon::from_rgba(rgba, S, S)?)
}

struct Ui {
    tray: TrayIcon,
    status: MenuItem,
    toggle: MenuItem,
    boot: CheckMenuItem,
}

struct QualityItem {
    mode: Quality,
    id: MenuId,
    item: CheckMenuItem,
}

struct Ids {
    toggle: MenuId,
    capture: MenuId,
    boot: MenuId,
    open_folder: MenuId,
    open_settings: MenuId,
    quit: MenuId,
    hk_toggle: u32,
    hk_capture: u32,
}

struct App {
    cfg: Config,
    recorder: Recorder,
    capturing: bool,
    next_due: Instant,
    ui: Ui,
    ids: Ids,
    quality_items: Vec<QualityItem>,
}

impl App {
    fn set_quality(&mut self, mode: Quality) {
        self.cfg.quality = mode;
        for q in &self.quality_items {
            q.item.set_checked(q.mode == mode);
        }
        if let Err(e) = config::save(&self.cfg) {
            config::log(&format!("saving config failed: {e:#}"));
        }
    }

    fn set_status(&self, text: &str) {
        self.ui.status.set_text(text);
        let _ = self.ui.tray.set_tooltip(Some(format!("DL Recall - {text}")));
    }

    fn toggle_capturing(&mut self) {
        self.capturing = !self.capturing;
        if self.capturing {
            self.next_due = Instant::now(); // first capture right away
        }
        self.ui.toggle.set_text(if self.capturing {
            "Pause capturing"
        } else {
            "Start capturing"
        });
        self.set_status(if self.capturing { "Capturing" } else { "Paused" });
    }

    fn report(&self, result: Result<Outcome>) {
        let text = match result {
            Ok(Outcome::Saved(path)) => format!(
                "Saved {}",
                path.file_name().unwrap_or_default().to_string_lossy()
            ),
            Ok(Outcome::Duplicate) => "Skipped: screen unchanged".into(),
            Ok(Outcome::Idle) => "Idle: nothing captured".into(),
            Err(e) => {
                config::log(&format!("capture failed: {e:#}"));
                format!("Error: {e}")
            }
        };
        self.set_status(&text);
    }

    fn timed_tick(&mut self) {
        if self.capturing && Instant::now() >= self.next_due {
            let result = self.recorder.timed(&self.cfg);
            self.next_due = Instant::now() + Duration::from_secs(self.cfg.interval_secs.max(5));
            self.report(result);
        }
    }

    fn manual_capture(&mut self) {
        let result = self.recorder.manual(&self.cfg);
        self.report(result);
    }

    fn toggle_boot(&mut self) {
        let on = self.ui.boot.is_checked();
        match autostart::set_enabled(on) {
            Ok(()) => {
                self.cfg.start_at_boot = on;
                if let Err(e) = config::save(&self.cfg) {
                    config::log(&format!("saving config failed: {e:#}"));
                }
            }
            Err(e) => {
                config::log(&format!("start at boot failed: {e:#}"));
                self.ui.boot.set_checked(!on);
            }
        }
    }
}

fn main() -> Result<()> {
    let cfg = config::load_or_create().unwrap_or_else(|e| {
        config::log(&format!("config error, using defaults: {e:#}"));
        Config::default()
    });
    if cfg.start_at_boot {
        // Refresh the stored path in case the app was moved.
        if let Err(e) = autostart::set_enabled(true) {
            config::log(&format!("start at boot failed: {e:#}"));
        }
    }

    let status = MenuItem::new("Starting...", false, None);
    let toggle = MenuItem::new(
        if cfg.start_capturing_on_launch { "Pause capturing" } else { "Start capturing" },
        true,
        None,
    );
    let capture_now = MenuItem::new("Capture now", true, None);
    let boot = CheckMenuItem::new("Start at boot", true, cfg.start_at_boot, None);
    let open_folder = MenuItem::new("Open captures folder", true, None);
    let open_settings = MenuItem::new("Open settings file", true, None);
    let quit = MenuItem::new("Quit DL Recall", true, None);

    let quality_menu = Submenu::new("Quality", true);
    let mut quality_items = Vec::new();
    for (mode, label) in [
        (Quality::Lossy, "Lossy (smallest)"),
        (Quality::Balanced, "Balanced"),
        (Quality::Highest, "Highest quality"),
    ] {
        let item = CheckMenuItem::new(label, true, cfg.quality == mode, None);
        quality_menu.append(&item)?;
        quality_items.push(QualityItem { mode, id: item.id().clone(), item });
    }

    let menu = Menu::new();
    menu.append(&status)?;
    menu.append(&PredefinedMenuItem::separator())?;
    menu.append(&toggle)?;
    menu.append(&capture_now)?;
    menu.append(&PredefinedMenuItem::separator())?;
    menu.append(&boot)?;
    menu.append(&quality_menu)?;
    menu.append(&open_folder)?;
    menu.append(&open_settings)?;
    menu.append(&PredefinedMenuItem::separator())?;
    menu.append(&quit)?;

    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("DL Recall")
        .with_icon(make_icon()?)
        .build()?;

    let toggle_hk = parse_hotkey(&cfg.toggle_hotkey, "ctrl+alt+KeyR");
    let capture_hk = parse_hotkey(&cfg.capture_hotkey, "ctrl+alt+KeyS");
    let ids = Ids {
        toggle: toggle.id().clone(),
        capture: capture_now.id().clone(),
        boot: boot.id().clone(),
        open_folder: open_folder.id().clone(),
        open_settings: open_settings.id().clone(),
        quit: quit.id().clone(),
        hk_toggle: toggle_hk.id(),
        hk_capture: capture_hk.id(),
    };
    let hotkeys = GlobalHotKeyManager::new()?;
    for hk in [toggle_hk, capture_hk] {
        if let Err(e) = hotkeys.register(hk) {
            config::log(&format!("could not register shortcut (already in use?): {e}"));
        }
    }

    let mut app = App {
        capturing: cfg.start_capturing_on_launch,
        recorder: Recorder::default(),
        next_due: Instant::now(),
        ui: Ui { tray, status, toggle, boot },
        ids,
        quality_items,
        cfg,
    };
    app.set_status(if app.capturing { "Capturing" } else { "Paused" });

    let event_loop = EventLoopBuilder::new().build();
    event_loop.run(move |_event, _target, control_flow| {
        // Wake every 250 ms to service the tray, shortcuts and the capture timer.
        *control_flow = ControlFlow::WaitUntil(Instant::now() + Duration::from_millis(250));
        let _keep_hotkeys_alive = &hotkeys; // dropping this would unregister the shortcuts

        while let Ok(ev) = MenuEvent::receiver().try_recv() {
            let id = ev.id;
            if id == app.ids.quit {
                *control_flow = ControlFlow::Exit;
                return;
            } else if id == app.ids.toggle {
                app.toggle_capturing();
            } else if id == app.ids.capture {
                app.manual_capture();
            } else if id == app.ids.boot {
                app.toggle_boot();
            } else if let Some(mode) = app.quality_items.iter().find(|q| q.id == id).map(|q| q.mode) {
                app.set_quality(mode);
            } else if id == app.ids.open_folder {
                let root = config::output_root(&app.cfg);
                let _ = std::fs::create_dir_all(&root);
                let _ = Command::new("explorer").arg(root).spawn();
            } else if id == app.ids.open_settings {
                let _ = config::save(&app.cfg);
                let _ = Command::new("notepad").arg(config::config_path()).spawn();
            }
        }

        while let Ok(ev) = GlobalHotKeyEvent::receiver().try_recv() {
            if ev.state == HotKeyState::Pressed {
                if ev.id == app.ids.hk_toggle {
                    app.toggle_capturing();
                } else if ev.id == app.ids.hk_capture {
                    app.manual_capture();
                }
            }
        }

        app.timed_tick();
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_shortcuts_parse() {
        assert!(HotKey::from_str("ctrl+alt+KeyR").is_ok());
        assert!(HotKey::from_str("ctrl+alt+KeyS").is_ok());
    }
}
