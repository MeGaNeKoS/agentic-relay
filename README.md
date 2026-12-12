# relay

relay lets a Claude Code session, a Codex thread, or a Google Antigravity (agy) session send a text message to any other session or thread of the same user on this machine. There is one operation, `send`. relay delivers the message, reports whether it was delivered, and afterward only reports a Codex turn that ends in an error (see Delivery into Codex): it stores no messages, follows no replies, and never resends. The receiver answers by sending a message back to the `from` address printed at the top of every message it receives. When the sender has a display name, the message also carries it as `from-name`; the name is only a label and never the reply address.

A message to a Claude Code session uses Claude Code's strict envelope, `<cross-session-message from="<kind>:<id>" from-name="<name>" from-mode="<mode>">`, with `from-name` and `from-mode` each omitted when absent and no other attribute; messages to Codex and agy keep the `id="..." from="<kind> <id>"` form. `from-mode` is `bypass` or `prompting`, the sender's permission mode read by relay and mapped by allowlist. A Claude Code sender's mode is the later of the last `permission-mode` record and the last user entry's `permissionMode` in its transcript, found by scanning backwards from the end of the file (`bypassPermissions` is `bypass`; `default`, `acceptEdits`, `auto` and `dontAsk` are `prompting`; `plan`, any other value and a missing record are not stamped). An agy sender's mode is `toolPermission` on the `CLI settings initialized` line of the log of the agy process that owns its conversation (`always-proceed` is `bypass`; `request-review` and `strict` are `prompting`; anything else or no line is not stamped). A Codex sender is not stamped. A failure to read the mode omits the stamp and never fails or refuses the send. A mode change in the middle of a turn shows only after Claude Code writes its next transcript record, so a stamp can lag the sender's real mode until then. A reply to a Claude Code session carries the id it answers on the first line of the body as `in-reply-to: <id>`, since the strict envelope has no attribute for it. Claude Code holds a message whose `from-mode` differs from the receiver's own mode as a mode mismatch, so a bypass sender to a prompting Claude Code receiver is held.

For installing, starting, stopping and the command reference, see [docs/USAGE.md](docs/USAGE.md).

## Terms

- **Claude Code session**: one running Claude Code, identified by a session id.
- **Codex thread**: one conversation in Codex, identified by a thread id and optionally a name.
- **Codex app-server daemon** (the daemon): the local process that hosts Codex threads. relay talks to it; it never starts it. The Codex CLI starts it with `codex app-server daemon start`.
- **Google Antigravity (agy) session**: one running conversation in Google Antigravity CLI (`agy`), identified by a conversation id or title.
- **Turn**: one round of work a Codex thread does in response to a user message.
- **Address**: how a message names its target or its sender, in the same words `relay send` takes: `claude <session id>`, `codex <thread id>`, `codex <name> <cwd>`, or `agy <conversation id or title>`.
- **Server**: the long-running `relay bridge` process. **Client**: the short-lived `relay send` command. Both are the same `relay` binary.

## Requirements

- Windows. Sending works on Windows only: process inspection is implemented for Windows only, so on any other platform the server refuses every send with `could not inspect the calling process`. `relay install` has registration code for Linux (systemd) and macOS (launchd); any other platform has no `install` support.
- The Codex CLI on `PATH` (relay runs `codex app-server daemon version` to find the daemon's socket) and the daemon running. Without the daemon, a send from or to Codex fails with the reason; a send from one Claude Code session to another needs no daemon.
- A Rust toolchain to build.

## Build

```
cargo build --release
```

The binary is `target/release/relay` (`relay.exe` on Windows).

## How a send works

`relay send` connects to the server over a local endpoint named `relay-<user name>.sock` (a named pipe on Windows; the user name comes from the `USERNAME` or `USER` environment variable), sends one request, prints the answer, and exits. It never starts the server; when none is running it fails with "relay is not running". Only one server can run at a time: a second `relay bridge` exits with an error.

The server keeps no persisted state. It holds one connection to the daemon (a WebSocket over the daemon's Unix domain socket), one lock per target, and an in-memory record of the threads it created by name, which bridges the short lag before the daemon's thread list shows a new thread.

### Who is calling

The client reports every identity its environment carries: `CLAUDE_PID` together with `CLAUDE_CODE_SESSION_ID` for a Claude Code session, `CODEX_THREAD_ID` for a Codex thread, and `ANTIGRAVITY_CONVERSATION_ID` for an agy session. A command run outside all of them has no identity and is refused.

The server never believes the request about who is calling. It reads the client's process id from the connection itself, then walks up that process's parents. A reported identity is kept only if it is backed by an ancestor of the client:

- Claude Code: the `CLAUDE_PID` process must be an ancestor, and `<config dir>/sessions/<pid>.json` must name the same session id and the process start time it recorded. The client reports the config dir whose `sessions` directory holds the file for `CLAUDE_PID`, searching its own `CLAUDE_CONFIG_DIR` (or `~/.claude`) and the dirs in the config dir list (see the Claude Code transport section); it must be an absolute path.
- Codex: relay checks the daemon PID and start time against the caller's ancestors. On Windows it also accepts the packaged Codex app server launched by ChatGPT Desktop. Relay verifies both executable paths against the installed package and checks both process start times. Both modes use the local daemon to verify threads and deliver messages. Run `codex app-server daemon start` if the daemon is offline.
- Google Antigravity (agy): the owning language server process discovered through `~/.gemini/antigravity-cli/log/cli-*.log` must be an ancestor and still be running with its recorded start time.

Each step up the chain counts only if the parent started before its child, so a reused process id is never followed. When several identities are kept, the nearest ancestor is the chosen caller. If the chosen caller is a Codex thread, the server then asks the daemon to read that thread (`thread/read`), and a thread the daemon does not know refuses the send. When no identity is kept, the send fails with `caller refused`, and the log records the candidates and the process chain.

### Trust limits

- A Claude Code sender's identity is bound to its session file, so a command cannot claim another session's id.
- A Codex sender's thread id is claimed, not proven. relay checks that the command runs under the daemon and that the thread exists. Any command running under the daemon can set `CODEX_THREAD_ID` to the id of any existing thread, and the receiver then sees that thread as the sender. relay is a local tool and does not close this gap.
- An agy sender's identity is bound to an ancestor process verified against the agy process logs, with the display name resolved from `conversation_summaries.db`.
- The local endpoint grants full control to SYSTEM, Administrators and the user running the server, and read and write to the accounts `CodexSandboxOffline` and `CodexSandboxOnline` when they exist (the accounts commands run as inside a Codex sandbox). Other accounts cannot connect. Any process that can connect and passes the caller check can send to any target; there is no per-target permission.

### Targets

- `claude <session id>`: the live session with that id, looked up at every send. A session file counts only if its process is alive with the start time the file recorded. No live file fails as `not reachable`; two or more fail as `ambiguous`, naming the pids.
- `codex <thread id>`: that thread. A send to an id never creates a thread.
- `codex <name> <cwd>`: the thread with that exact name whose working directory matches `<cwd>`, created if none exists. `<cwd>` must be an absolute path. Matching ignores case, treats `\` and `/` alike and ignores a trailing separator. Two or more matches fail as `ambiguous`, naming the thread ids.
- `agy <conversation id or title>`: the live agy session with that conversation id or title. Title resolution is checked against `conversation_summaries.db`. If duplicate matching titles exist, the send is refused with candidates. Delivery requires the target session to be started through the `relay agy` launcher so relay knows the CSRF token.

Sending to your own address is refused. Sends to the same target are delivered one at a time; the order of two near-simultaneous sends is not guaranteed.

### Delivery into Codex

relay resumes the thread (the daemon loads it if it was unloaded) and acts on its status:

- idle: a new turn starts with the message.
- active: the message is steered into the running turn (Codex's `turn/steer`).
- active but the turn cannot be steered: the message is queued behind the turn.
- another instance owns the thread, including ChatGPT Desktop: relay queues the message for that instance. The owner decides when to start the turn.
- systemError: the message starts a turn, as for an idle thread.

If the steer fails because the turn ended or was replaced, relay resumes again. If the same turn is still running it queues the message; otherwise it acts on the new status once more, and a second steer failure fails the send as `target busy, retry`.

A message that starts or steers a turn keeps its thread subscribed until that turn's `turn/completed` notification arrives, then relay unsubscribes (a thread with more than one watched turn stays subscribed until its last one completes). If the turn ends with status `failed`, relay sends the sender a reply from the thread's address (`from="codex:<thread id>"`, with `in-reply-to` set to the id of the message) whose text names the Codex error kind in words: `turn ended: usage limit exceeded`, `turn ended: server overloaded`. For a usage or rate limit the text adds the local reset time of the exhausted rate-limit window from `account/rateLimits/read`, as `, resets 23:28`, and omits it when the daemon gives no reset time. A failure with no kind gives `turn ended: failed`, with `: <message>` when the daemon sent a message. A turn that completes or is interrupted is not reported. If the connection to the daemon closes, or the daemon goes away, before the turn completes, relay unsubscribes and reports nothing: that case is not reported. Queued messages are not watched, since `thread/queue/add` gives no turn id, so a queued message's failure is not reported.

When relay creates a thread it starts it in `<cwd>`, with the model, sandbox and approval policy taken from the user's Codex configuration, delivers the message as the first turn, waits for the daemon to announce that the turn started, and then sets the thread's name. The name comes last because a named thread with no turn would stay on disk unlisted, where a later by-name send could not find it. If naming fails, or the announcement does not come within 30 seconds, the send is `delivered` with a note naming the unnamed thread's id.

After every delivery relay unsubscribes from the thread so the daemon can unload it. While subscribed, the daemon may send relay requests meant for the thread's user; relay never answers one, because its answer would be taken as the user's.

### Delivery into Claude Code

Claude Code keeps two files per running session in `<config dir>/sessions/`. `relay send claude <session id> <message>` searches the sender's config dir and the dirs in the config dir list, so one relay reaches sessions under any of them. The list is the file `claude-config-dirs.txt` in the `relay` folder of the platform config directory (`%APPDATA%\relay\` on Windows, `~/.config/relay/` on Linux, `~/Library/Application Support/relay/` on macOS): one absolute config dir per line, blank lines and lines starting with `#` ignored. Add a dir by appending its line; relay rereads the file on every use, so no restart is needed. relay searches no other dirs, a missing file means an empty list, and a relative entry makes every use that reads the list fail. A reply looks in the config dir named by the `from-config-dir` attribute of the frame it answers, so the process delivering the reply (the server, or agy's Stop hook) needs no `CLAUDE_CONFIG_DIR` of its own. A frame sent by a Claude Code session carries `from-config-dir="<config dir>"` after `from` and `from-name`; a Claude Code frame without it has no reply target. The session file `<pid>.json` records the session id, the process start time, and `messagingSocketPath`, the named pipe the session listens on for messages (its inbox pipe). The key file `<pid>.<hash>.key` (the hash is the SHA-256 of the lowercased inbox pipe path) holds a `peerToken`, which relay presents as the first line it writes to the inbox pipe. relay opens the inbox pipe, writes the token, then writes the message. The send fails, naming the pid or the file, when the key file is missing or unreadable, or when its start time or pid domain disagrees with the session file. relay reads nothing back from the pipe, so `delivered` means the message was written.

### Delivery into Google Antigravity (agy)

Google Antigravity CLI runs a language server listening on a random local HTTP port. To deliver a message, relay locates the live process owning the conversation from `~/.gemini/antigravity-cli/log/cli-*.log`. The model is the label in that process's last `Propagating selected model override to backend: label="..."` log line, mapped to its model enum through the `clientModelConfigs` entry with that label in the language server's `GetCascadeModelConfigData` response. A process whose log has no such line, or whose response does not list the label, fails the send. relay then posts `SendUserCascadeMessage` with that model to the language server with the CSRF token in the `x-codeium-csrf-token` header. Delivery is confirmed by a `StreamAgentStateUpdates` subscription, opened before the post, that reports a USER_INPUT step containing the message id. Sessions started without `relay agy` reject the request with 401 Unauthorized because their CSRF token is unknown to relay.

### Replies from agy turns

When an agy turn ends, the `relay agy-stop` Stop hook replies to each cross-session message received in that turn. The turn is the steps after the previous turn's last step, read from the conversation's executor metadata rows; the hook's `executionNum` is 0 on every fire, so it is not used. Each message gets one reply, sent with `in-reply-to` set to its id. A turn that ends with `model_stop` or `NO_TOOL_CALL` replies with the turn's last model response. Any other reason replies `turn ended: <reason>`, with `: <error>` added when the stop input carries an error. A normal end with no model response replies `turn ended: model_stop, but no model response was recorded`. A reply whose id already appears in the conversation is reported as delivered with a note and is not sent again.

### Results

- `delivered`: the target accepted the handoff (the daemon accepted the turn, steer or queue call; the message was written to the Claude Code inbox pipe; or the agy state stream reported the message's user step). What the target does with the message afterward is not relay's concern.
- `failed`: nothing landed.
- `may not have landed`: the handoff was sent but its answer never came (timeout, dropped connection). The message may or may not have arrived. relay never resends.

Timeouts: 120 seconds for each call to the daemon (150 seconds to connect to it, which includes the first call), 30 seconds for the daemon to announce a started turn when relay creates a thread, 10 seconds to open or write a Claude Code inbox pipe, 30 seconds for agy HTTP requests, 600 seconds for the agy state stream to report a sent message (a bound: the wait ends as soon as the message appears), and 1020 seconds for the client to wait for the server.

## Launcher: `relay agy`

`relay agy [args...]` launches `agy.exe` with `--csrf_token=<secret>`, passing any additional arguments directly to agy. The secret is generated once and stored in `%APPDATA%\relay\agy-csrf.token`. Launching agy through relay allows other agents to deliver messages to the session.

## Creating an agy session: `relay agy-create`

`relay agy-create <brief>` opens a new console window running `relay agy` and prints the conversation id of the agy session in it. The window runs in the caller's working directory with the caller's environment, minus `CLAUDE_PID`, `CLAUDE_CODE_SESSION_ID`, `CODEX_THREAD_ID` and `ANTIGRAVITY_CONVERSATION_ID`, so the new session carries no identity of its caller. agy opens its conversation on the first prompt rather than at start, so the brief is that prompt. relay first verifies the caller as a send does, then passes the brief to agy as a cross-session message from the caller (`from`, `from-name` and, for Claude Code, `from-config-dir`), so agy's Stop hook sends the reply to the first brief back to the caller like any other reply. A caller that cannot be verified, or an empty brief, fails before a window opens.

The window logs to `~/.gemini/antigravity-cli/log/cli-relay-<uuid>.log` (agy's `--log-file`), which keeps the log inside the directory delivery scans and tells relay which log is the window's. The command waits on change notifications for `~/.gemini/antigravity-cli/conversations`, whose database files agy commits to as the conversation starts, and checks that log after each one. It prints the id once the log shows the conversation stream, a selected model, and a live agy process owning the conversation, which is what `relay send agy <id>` needs. It fails with an error if the window's process exits first or 60 seconds pass; it does not close the window. Windows only.

## Agent skills

The repository ships skills for Claude Code, Codex, and Google Antigravity in `skills/`: short instructions that tell the agent how to invoke `relay send` and how to answer a received message. The Claude Code skill covers all three targets: it sends to a Claude Code session with SendMessage where SendMessage reaches it, and with `relay send claude` where it does not. The Codex skill covers sending to Claude Code sessions, other Codex threads, and agy sessions. The agy skill covers sending to Claude Code sessions, Codex threads, and other agy sessions. The skill texts are built into the binary as templates; `relay install` writes them into each agent's skill folder with the full path of the running `relay` binary in every command line (the binary need not be on `PATH`), and `relay uninstall` removes them (see [docs/USAGE.md](docs/USAGE.md)). A running Codex daemon loads skills only when it starts; `relay install` does not restart it, so run `codex app-server daemon restart` afterwards to make it pick up the new Codex skill.

## Logs

The server logs to `relay/relay.log` under the platform data directory (`%APPDATA%\relay\relay.log` on Windows). The log rotates at 10 MB and keeps 3 rotated files. Every send is logged with its message id, caller, target and outcome.
