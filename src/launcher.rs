use anyhow::{Context, Result, bail};
use std::path::Path;
use std::process::{Command, ExitCode};

pub(crate) fn check_csrf_flag_supported(agy_path: &Path) -> Result<()> {
    let output = Command::new(agy_path)
        .arg("--csrf_token=probe")
        .arg("-h")
        .output()
        .context("probing agy help output")?;
    judge_probe(output.status.code(), &String::from_utf8_lossy(&output.stderr))
}

/// agy exits 2 on an undefined flag and 0 on `-h` once every flag before it parses.
fn judge_probe(code: Option<i32>, stderr: &str) -> Result<()> {
    match code {
        Some(0) => Ok(()),
        Some(code) => bail!("agy does not accept --csrf_token (exit {code}): {}", stderr.trim()),
        None => bail!("agy was terminated by a signal while probing --csrf_token"),
    }
}

pub fn run_agy(args: &[String]) -> Result<ExitCode> {
    let agy_path = which::which("agy.exe").context("agy.exe not found on PATH")?;

    check_csrf_flag_supported(&agy_path)?;

    let secret =
        crate::transport::agy::get_or_create_secret().context("resolving relay secret for agy")?;

    let mut cmd = Command::new(&agy_path);
    cmd.arg(format!("--csrf_token={secret}"));
    cmd.args(args);

    let status = cmd.status().context("executing agy")?;
    let code = status.code().context("agy ended without an exit code")?;
    let code = u8::try_from(code).with_context(|| format!("agy exit code {code} is out of range"))?;
    Ok(ExitCode::from(code))
}

#[cfg(test)]
#[path = "tests/launcher/mod.rs"]
mod tests;
