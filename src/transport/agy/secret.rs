use anyhow::{Context, Result, bail};
use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use uuid::Uuid;

fn state_dir() -> Result<PathBuf> {
    let dir = dirs::data_dir()
        .context("could not resolve the platform's data directory for relay secret")?;
    Ok(dir.join("relay"))
}

pub fn secret_path() -> Result<PathBuf> {
    Ok(state_dir()?.join("agy-csrf.token"))
}

pub fn get_or_create_secret() -> Result<String> {
    get_or_create_secret_at(&secret_path()?)
}

pub fn get_or_create_secret_at(path: &Path) -> Result<String> {
    if path.is_file() {
        return read_secret_from(path);
    }
    let parent = path
        .parent()
        .context("resolving secret file parent directory")?;
    fs::create_dir_all(parent)
        .with_context(|| format!("creating directory {}", parent.display()))?;

    let secret = Uuid::new_v4().to_string();
    let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("secret");
    let temp_path = parent.join(format!("{file_name}.tmp.{}", Uuid::new_v4()));
    write_new_file(&temp_path, &secret)?;

    let placed = fs::hard_link(&temp_path, path);
    let _ = fs::remove_file(&temp_path);
    match placed {
        Ok(()) => Ok(secret),
        Err(e) if e.kind() == ErrorKind::AlreadyExists => read_secret_from(path),
        Err(e) => Err(e).with_context(|| format!("placing secret at {}", path.display())),
    }
}

fn write_new_file(path: &Path, content: &str) -> Result<()> {
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .with_context(|| format!("creating {}", path.display()))?;
    file.write_all(content.as_bytes())
        .with_context(|| format!("writing {}", path.display()))?;
    file.sync_all()
        .with_context(|| format!("flushing {}", path.display()))
}

pub fn read_secret() -> Result<String> {
    read_secret_from(&secret_path()?)
}

pub fn read_secret_from(path: &Path) -> Result<String> {
    let content = fs::read_to_string(path)
        .with_context(|| format!("reading secret from {}", path.display()))?;
    let trimmed = content.trim();
    if trimmed.is_empty() {
        bail!("secret file at {} is empty", path.display());
    }
    Ok(trimmed.to_string())
}
