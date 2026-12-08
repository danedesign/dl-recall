//! "Start at boot" via the per-user Run key (no admin rights needed).

use anyhow::Result;
use winreg::{enums::*, RegKey};

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const VALUE_NAME: &str = "DL Recall";

pub fn set_enabled(enabled: bool) -> Result<()> {
    let run = RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(RUN_KEY, KEY_WRITE)?;
    if enabled {
        let exe = std::env::current_exe()?;
        run.set_value(VALUE_NAME, &format!("\"{}\"", exe.display()))?;
    } else {
        let _ = run.delete_value(VALUE_NAME);
    }
    Ok(())
}
