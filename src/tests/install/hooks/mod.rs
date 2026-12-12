mod install_rejects_malformed;
mod install_rejects_non_object;
mod install_skips_missing_config_dir;
mod install_writes_stop_entry;
mod uninstall_absent_is_ok;
mod uninstall_removes_only_relay;

use super::*;
use std::path::PathBuf;
use tempfile::TempDir;

fn hooks_in(dir: &TempDir) -> PathBuf {
    dir.path().join("hooks.json")
}
