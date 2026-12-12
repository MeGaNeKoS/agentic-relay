mod agy_create;
mod bridge;
mod client;
mod frame;
mod identity;
mod install;
mod launcher;
mod local_endpoint;
mod lock;
mod logging;
mod outcome;
mod process;
mod protocol;
mod routes;
mod transport;

use std::process::ExitCode;

use anyhow::Result;
use clap::{Parser, Subcommand};
use protocol::DeliveryMode;

#[derive(Parser)]
#[command(name = "relay")]
struct Cli {
    #[arg(
        long,
        global = true,
        conflicts_with = "queue",
        help = "Steer an active Codex turn without starting or queueing"
    )]
    steer: bool,
    #[arg(
        long,
        global = true,
        conflicts_with = "steer",
        help = "Queue for Codex without steering"
    )]
    queue: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Runs agy with relay's CSRF token secret.
    Agy {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Opens a new terminal window running an agy session whose first prompt is the
    /// brief, sent as a message from the caller, and prints its conversation id.
    AgyCreate {
        /// The first brief for the new session.
        brief: String,
    },
    /// Runs the always-on relay server. Installed to start at logon by
    /// `install`; can also be run directly.
    Bridge,
    /// Registers per-user startup at logon and starts the server now.
    Install,
    /// Removes what `install` registered.
    Uninstall,
    /// Sends a text message to a Claude Code session, Codex thread, or agy session.
    #[command(override_usage = client::SEND_FORMS)]
    Send {
        #[command(subcommand)]
        target: client::SendTarget,
    },
    /// Runs the Stop lifecycle hook for agy.
    AgyStop,
    #[command(about = "Send and wait for the first verified reply")]
    Ask {
        #[arg(long, default_value_t = 30, value_parser = clap::value_parser!(u16).range(1..), help = "Seconds to wait after delivery")]
        wait: u16,
        #[command(subcommand)]
        target: client::SendTarget,
    },
    #[command(about = "Reply to a message using its locally recorded route")]
    Reply {
        message_id: String,
        #[arg(allow_hyphen_values = true)]
        text: String,
    },
}

#[tokio::main]
async fn main() -> Result<ExitCode> {
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(e) => {
            let code = parse_failure_code(&e);
            e.print()?;
            return Ok(code);
        }
    };
    let mode = match (cli.steer, cli.queue) {
        (true, false) => DeliveryMode::Steer,
        (false, true) => DeliveryMode::Queue,
        _ => DeliveryMode::Default,
    };
    if mode != DeliveryMode::Default
        && !matches!(
            &cli.command,
            Command::Send { .. } | Command::Ask { .. } | Command::Reply { .. }
        )
    {
        anyhow::bail!("--steer and --queue can only be used with send, ask or reply");
    }
    match cli.command {
        Command::Agy { args } => launcher::run_agy(&args),
        Command::AgyCreate { brief } => agy_create::run(&brief).await,
        Command::AgyStop => transport::agy::run_stop().await.map(|()| ExitCode::SUCCESS),
        Command::Bridge => {
            detach_console();
            logging::init()?;
            if let Err(e) = bridge::Bridge::run().await {
                tracing::error!("relay server exited: {e:#}");
                return Err(e);
            }
            Ok(ExitCode::SUCCESS)
        }
        Command::Install => install::install().map(|()| ExitCode::SUCCESS),
        Command::Uninstall => install::uninstall().map(|()| ExitCode::SUCCESS),
        Command::Reply { message_id, text } => client::run_reply(message_id, text, mode).await,
        Command::Ask { target, wait } => client::run_ask(target, wait, mode).await,
        Command::Send { target } => client::run_send(target, mode).await,
    }
}

// Exit 2 is reserved for "may not have landed", so every usage error exits 1.
fn parse_failure_code(error: &clap::Error) -> ExitCode {
    if error.use_stderr() {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

/// The binary is a console program so `relay send` is waited on and prints like
/// any command; the server detaches from the console the logon task gave it.
fn detach_console() {
    #[cfg(windows)]
    unsafe {
        windows_sys::Win32::System::Console::FreeConsole();
    }
}

#[cfg(test)]
#[path = "tests/exit_code/mod.rs"]
mod tests;
