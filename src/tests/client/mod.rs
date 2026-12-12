mod agy_address;
mod agy_candidate_collected;
mod agy_help_prints_its_form;
mod bare_send_refused;
mod claude_extra_argument_refused;
mod claude_form;
mod claude_help_prints_its_form;
mod codex_help_prints_both_forms;
mod codex_id_form;
mod codex_name_form;
mod config_dir_carried;
mod config_dir_distinct;
mod dash_in_id_position_refused;
mod dash_message_accepted;
mod help_after_positionals_prints_help;
mod missing_message_refused;
mod response_timeout;
mod send_claude_config_dir;
mod send_codex_config_dir_ignored;
mod send_help_lists_forms;
mod unknown_target_refused;
mod unquoted_message_not_triggered;
mod unquoted_message_refused;

use super::*;
use crate::{Cli, Command};
use clap::Parser;

pub(super) const CONFIG_DIR: &str = "C:/cfg";

pub(super) fn parse(parts: &[&str]) -> Result<Cli, clap::Error> {
    Cli::try_parse_from(std::iter::once("relay").chain(parts.iter().copied()))
}

pub(super) fn resolve_in(parts: &[&str], config_dir: &str) -> Result<(Target, String)> {
    match parse(parts)?.command {
        Command::Send { target } => resolve_target(target, config_dir),
        _ => unreachable!("the test passes a send command"),
    }
}

pub(super) fn resolve(parts: &[&str]) -> Result<(Target, String)> {
    resolve_in(parts, CONFIG_DIR)
}

#[test]
fn every_named_candidate_is_collected() {
    let candidates = collect_candidates(Some("12".into()), Some("sid".into()), CONFIG_DIR, Some("tid".into()), None).unwrap();
    assert_eq!(
        candidates,
        vec![Candidate::Claude { pid: 12, session_id: "sid".into(), config_dir: CONFIG_DIR.into() }, Candidate::Codex { thread_id: "tid".into() }]
    );
}

#[test]
fn no_environment_identity_is_an_error() {
    assert!(collect_candidates(None, None, CONFIG_DIR, None, None).is_err());
}

#[test]
fn a_half_set_claude_environment_is_an_error() {
    assert!(collect_candidates(Some("12".into()), None, CONFIG_DIR, None, None).is_err());
    assert!(collect_candidates(None, Some("sid".into()), CONFIG_DIR, Some("tid".into()), None).is_err());
}

#[test]
fn a_non_numeric_claude_pid_is_an_error() {
    assert!(collect_candidates(Some("abc".into()), Some("sid".into()), CONFIG_DIR, None, None).is_err());
}

#[test]
fn only_delivered_exits_zero() {
    let delivered = Response::Delivered { message_id: "m".into(), note: None };
    let failed = Response::Failed { message_id: "m".into(), reason: "r".into() };
    let unknown = Response::MayNotHaveLanded { message_id: "m".into(), reason: "r".into() };
    assert_eq!(render(&delivered).1, ExitCode::SUCCESS);
    assert_eq!(render(&failed).1, ExitCode::from(1));
    assert_eq!(render(&unknown).1, ExitCode::from(2));
    assert!(render(&unknown).0.contains("message id m"));
}
