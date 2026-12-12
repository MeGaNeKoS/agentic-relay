mod help_exits_zero;
mod unknown_target_exits_one;
mod usage_error_exits_one;

use crate::{Cli, parse_failure_code};
use clap::Parser;
use std::process::ExitCode;

pub(super) fn failure_code(parts: &[&str]) -> ExitCode {
    let error = Cli::try_parse_from(std::iter::once("relay").chain(parts.iter().copied())).err().unwrap();
    parse_failure_code(&error)
}
