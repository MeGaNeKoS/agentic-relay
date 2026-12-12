use anyhow::{Context, Result, bail};
use serde_json::{Map, Value, json};
use std::fs;
use std::path::{Path, PathBuf};

use super::skills::command_path;

const RELAY_KEY: &str = "relay";
const STOP_TIMEOUT_SECS: u64 = 30;

fn hooks_file_path() -> Result<PathBuf> {
    let home = dirs::home_dir().context("could not resolve home directory")?;
    Ok(home.join(".gemini").join("config").join("hooks.json"))
}

fn read_root(hooks_path: &Path) -> Result<Option<Map<String, Value>>> {
    if !hooks_path.is_file() {
        return Ok(None);
    }
    let content = fs::read_to_string(hooks_path)
        .with_context(|| format!("reading {}", hooks_path.display()))?;
    match serde_json::from_str(&content).with_context(|| format!("parsing {}", hooks_path.display()))? {
        Value::Object(root) => Ok(Some(root)),
        _ => bail!("{} is not a JSON object", hooks_path.display()),
    }
}

fn write_root(hooks_path: &Path, root: Map<String, Value>) -> Result<()> {
    let pretty = serde_json::to_string_pretty(&Value::Object(root))?;
    fs::write(hooks_path, format!("{pretty}\n"))
        .with_context(|| format!("writing hooks file {}", hooks_path.display()))
}

fn install_at(hooks_path: &Path, relay_exe: &Path) -> Result<()> {
    let config_dir = hooks_path
        .parent()
        .context("hooks file path has no parent directory")?;
    if !config_dir.is_dir() {
        println!("skipped the agy Stop hook: {} does not exist", config_dir.display());
        return Ok(());
    }
    let mut root = read_root(hooks_path)?.unwrap_or_default();
    let command = format!("{} agy-stop", command_path(relay_exe));
    root.insert(
        RELAY_KEY.to_string(),
        json!({
            "Stop": [
                {
                    "type": "command",
                    "command": command,
                    "timeout": STOP_TIMEOUT_SECS
                }
            ]
        }),
    );
    write_root(hooks_path, root)?;
    println!("installed the agy Stop hook at {}", hooks_path.display());
    Ok(())
}

fn uninstall_at(hooks_path: &Path) -> Result<()> {
    let Some(mut root) = read_root(hooks_path)? else {
        println!("no agy Stop hook at {}", hooks_path.display());
        return Ok(());
    };
    if root.remove(RELAY_KEY).is_none() {
        println!("no agy Stop hook at {}", hooks_path.display());
        return Ok(());
    }
    write_root(hooks_path, root)?;
    println!("removed the agy Stop hook at {}", hooks_path.display());
    Ok(())
}

pub fn install() -> Result<()> {
    let exe = std::env::current_exe().context("current_exe")?;
    install_at(&hooks_file_path()?, &exe)
}

pub fn uninstall() -> Result<()> {
    uninstall_at(&hooks_file_path()?)
}

#[cfg(test)]
#[path = "../tests/install/hooks/mod.rs"]
mod tests;
