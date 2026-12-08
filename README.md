# DL Recall

A small Windows tray app that takes a screenshot of your primary screen every 2 minutes and saves it, so you can look back over your day.

- Captures every 2 minutes (configurable). Idle time (no keyboard/mouse input for 5 minutes) is skipped.
- Frames that match the previous capture are not saved.
- Saves to `Pictures\DL Recall\YYYY\MM\DD\HH-MM-SS_YYYY-MM-DD.png`.
- Tray menu: start/pause, capture now, start at boot, open folders and settings.
- Global shortcuts: Ctrl+Alt+R (start/pause), Ctrl+Alt+S (capture now).

## Settings

Settings are in `%APPDATA%\DL Recall\config.json` (open it from the tray menu). Restart the app after editing.

| Key | Default | Meaning |
|---|---|---|
| `output_dir` | `""` | Save folder. Empty = `Pictures\DL Recall` |
| `interval_secs` | `120` | Seconds between captures |
| `idle_threshold_secs` | `300` | No input for this long = idle, nothing captured |
| `duplicate_threshold` | `2.0` | Lower = stricter duplicate check |
| `start_capturing_on_launch` | `true` | Start capturing when the app opens |
| `start_at_boot` | `false` | Launch at Windows sign-in |
| `toggle_hotkey` | `ctrl+alt+KeyR` | Start/pause shortcut |
| `capture_hotkey` | `ctrl+alt+KeyS` | Capture-now shortcut |

Errors are written to `%APPDATA%\DL Recall\dl-recall.log`.

## Build

Requires Rust (stable, Windows MSVC toolchain).

```bash
cargo build --release
cargo test
```

The binary is `target\release\dl-recall.exe`.

## Notes

- Only the primary monitor is captured.
- Screenshots are PNG and can be large on high-resolution screens.
