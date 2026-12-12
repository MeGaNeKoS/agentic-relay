# Relay

Send messages between **Claude Code**, **Codex** and **Google Antigravity CLI (agy)** on the same Windows computer. Each agent stays in its own session. Relay delivers messages and routes replies. You choose which agent coordinates the work.

[Download relay.exe](https://github.com/MeGaNeKoS/agentic-relay/releases/latest/download/relay.exe) · [Three agent walkthrough](docs/WORKFLOW.md) · [Command reference](docs/USAGE.md) · [Troubleshooting](docs/USAGE.md#troubleshooting)

## Install on Windows

Save `relay.exe` somewhere permanent. Open PowerShell in that folder and run these commands.

```powershell
.\relay.exe install
Get-ScheduledTask -TaskName Relay | Select-Object State
```

Look for `Running`. The installer starts the Relay bridge, schedules it at logon and installs [agent skills](skills/) for the configuration folders it finds. The skills use the full path to the executable.

Prepare only the agents you plan to use.

| Agent | What to do |
| --- | --- |
| Claude Code | Open a session and leave it running. [Using multiple accounts?](docs/USAGE.md#multiple-claude-accounts) |
| Codex | Run `codex app-server daemon start` in PowerShell, even if you use Desktop. If the daemon was already running, [reload the skill](docs/USAGE.md#install-and-update). |
| agy | Start it with `.\relay.exe agy` and give it a first prompt, or use `agy-create` from another agent. A plain `agy` launch cannot receive Relay messages. |

## Send your first message

Try this with Claude Code and Codex. **Type the prompts into the agents' chats.** Relay checks which session is sending, so running `send` or `reply` from an ordinary PowerShell window fails.

1. In Claude Code, ask for its session ID.

   > Print the value of CLAUDE_CODE_SESSION_ID.

2. In Codex, replace `SESSION_ID` with that value.

   > Use Relay to send “Reply with PONG” to Claude Code session SESSION_ID.

3. In Claude Code, check for the incoming message. If Claude hasn't answered, ask it to reply.

   > Use Relay to reply to that message with PONG.

4. Look for `PONG` in Codex. If Desktop is busy, it may process the reply after the current turn.

**What counts as success?** `delivered` means the receiving system accepted the message. Seeing `PONG` confirms the round trip.

## Which ID do I use?

| Goal | ID to use | Command inside the agent |
| --- | --- | --- |
| Start a conversation | Destination session or thread ID | `relay send claude SESSION_ID "Hello"` |
| Answer a message | ID of the message you received | `relay reply MESSAGE_ID "Hello back"` |
| Start a new agy conversation | No ID needed | `relay agy-create "Summarize the project README"` |

The examples use `relay` for brevity. If it isn't on `PATH`, use the executable path in the installed skill. [Find IDs and see message examples](docs/USAGE.md#find-the-right-id).

## Where to go next

* [Coordinate three agents](docs/WORKFLOW.md) with Codex directing a change, Claude implementing it and agy reviewing it.
* [Run and maintain Relay](docs/USAGE.md) including upgrades, logs, queue behavior and common errors.
* [Understand routing and trust limits](docs/ROUTING.md) before using Relay with multiple accounts. Sessions on the same machine can send each other messages. Relay has no per recipient access rules.

## Build from source

With Rust and Cargo installed, run `cargo build --release --locked`. The Windows binary is `target\release\relay.exe`. Run `cargo test --locked` for the test suite.
