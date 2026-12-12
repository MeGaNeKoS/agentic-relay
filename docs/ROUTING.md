# How Relay routes messages

[Quick start](../README.md) · [Command reference](USAGE.md) · [Three agent walkthrough](WORKFLOW.md)

## From command to inbox

1. The agent runs `relay send`. The client opens the local Windows pipe `relay-<user name>.sock` and sends the requested destination, message ID, text and possible caller identities.
2. The running `relay bridge` reads the client's PID from the connection. It checks the process tree and selects the nearest verified caller.
3. The bridge resolves a destination, records the route and hands the message to the receiving application. Sending to yourself is refused.
4. The client prints the result. The receiver can answer later with `relay reply`. A reply has its own message ID and references the ID it answers.

Relay serializes sends to the same target. Simultaneous callers should not rely on a particular order. Each receiving application decides when to process accepted work.

## Reply routes

A route pairs a message ID with the sender and recipient. Each endpoint contains an agent kind and session identifier. For Claude it also includes the configuration directory, PID and process start time.

| Question | New message | Reply |
| --- | --- | --- |
| Who chooses the destination? | The sender supplies an address. | Relay looks up the original sender by message ID. |
| How does Claude discovery work? | First live match in the [directory search order](USAGE.md#multiple-claude-accounts). | Only the recorded session file is used for delivery. |
| What if a Claude account changes? | The current directory list applies. | A stale process or missing session file fails the reply. |
| Who can answer? | The resolved recipient. | The recipient of the latest message can answer its new ID. |

For example, if two config directories share a Windows junction to the same `sessions` folder, an incoming message can reach Claude through one path and Claude can reply through the other. Relay compares the resolved folders and requires the same session ID, PID and start time. A matching ID alone is insufficient.

The bridge removes the route when a handoff definitely fails. An uncertain handoff keeps its route because the message may have arrived. SQLite preserves these records across bridge restarts. Relay does not store pending message bodies for later delivery.

## Caller checks and trust limits

The bridge follows parent processes only while each parent predates its child. This prevents a reused PID from extending the chain to an unrelated younger process.

| Caller | What Relay checks |
| --- | --- |
| Claude Code | `CLAUDE_PID` must be an ancestor. The session file must match `CLAUDE_CODE_SESSION_ID` and the process start time. |
| Codex | The daemon PID and start time must match an ancestor, or the packaged app server and ChatGPT Desktop parent must match the installed Windows package and live processes. Relay also checks that `CODEX_THREAD_ID` exists with `thread/read`. |
| agy | The language server for `ANTIGRAVITY_CONVERSATION_ID` must be a live ancestor identified by the agy process logs. |

**Trust limit for Codex.** The process check establishes the Codex host. It cannot prove which thread launched a particular command. A process under an accepted host can claim another existing thread ID. Treat all connected sessions as part of the same local trust boundary.

The pipe grants full control to the current user, SYSTEM and Administrators. The Codex sandbox accounts `CodexSandboxOffline` and `CodexSandboxOnline` receive read and write access when present. A verified caller can initiate a send to any reachable target. There are no per target permissions.

## Codex delivery and queues

The bridge connects to the local app server daemon on demand. It runs `codex app-server daemon version` to discover the socket. Windows uses the managed Codex executable when present and otherwise tries `codex` on the bridge's `PATH`.

| Thread state | What Relay does |
| --- | --- |
| Idle or system error | Starts a turn. |
| Active and steerable | Adds the message to the active turn. |
| Active and unable to accept steering | Queues the message behind the turn. |
| Another instance owns the thread | Queues the message for that instance, including Desktop. |

Codex receipts report `started`, `steered` or `queued` for successful handoffs. Desktop’s Steer preference applies to its own input. When the daemon cannot access the active turn, Relay cannot steer it.

By default, Relay starts an idle thread, steers an active thread, and queues when that active turn cannot accept steering. If `thread/resume` reports the exact active writer error, Relay asks `thread/turns/list` for the newest turn and tries `turn/steer` with its ID. It queues only when no active turn is visible, the turn returns the structured nonsteerable refusal, or the turns list returns the exact thread not found error. That fallback receipt says `queued (another Codex instance owns the thread and no steerable turn was available)`. A turn moved during steering is checked once more. Other failures and uncertain steering results do not queue a duplicate.

`--steer` requires an active Codex turn and never starts or queues. `--queue` adds directly to the Codex queue and never steers. Both flags work with `send`, `ask` and `reply`, in either position around the Codex target. They require a Codex destination. Explicit modes look up named threads but do not create a missing thread. The default mode keeps its existing named thread creation behavior. An `ask` still registers its direct reply route before delivery.

For `ask`, the bridge registers a temporary return path before sending. It checks the reply against the recorded recipient before passing the first answer to the waiting command. A timeout or bridge restart removes the temporary path. The stored route still works for late replies.

If the active turn changes during steering, Relay checks the thread again. It queues behind the same running turn or tries the new state once. A further change can return `target busy, retry`.

For a new named thread, Relay starts the turn before assigning the name. This makes the thread discoverable. A temporary in memory map covers the delay before the daemon lists it. A naming failure leaves the thread accessible by ID.

When a new send starts or steers a turn, Relay watches for a failure while the subscription stays connected. A failure can arrive as a reply such as `turn ended: usage limit exceeded`. Relay includes a local reset time when available. Queued messages have no turn ID to watch. Replies, interruptions and lost subscriptions produce no further failure report. Relay never answers approval requests for the user.

## Claude Code delivery

The selected directory contains `sessions/<pid>.json` and a peer key named `<pid>.<hash>.key`. The hash comes from the lowercase inbox pipe path. Relay checks the key's start time and PID domain against the session file, authenticates to that pipe and writes the message. Claude sends no receipt to the bridge.

Claude accepts a strict header. Relay puts the message ID on the first body line and the original ID on the second line for replies. The sender address uses `kind:id` and percent encoding for unsupported characters. The other agents receive `kind id` and IDs in the header. See the [example exchange](USAGE.md#reply).

The optional `from-name` label comes from the Claude session file, Codex thread name or agent nickname, or agy conversation title. Relay strips unsafe characters and limits long display names. Names do not determine reply destinations.

Claude can hold a message when the sender's approval mode differs from the receiver's. Relay derives `from-mode` from Claude transcript permissions or agy's logged tool permissions. It omits unknown modes, Claude plan mode and Codex modes. A Claude mode change may appear only after the next transcript entry.

## agy delivery and automatic replies

`relay agy` starts agy with a shared local CSRF token. A plain agy process uses its own token and rejects incoming Relay requests.

`relay agy-create` verifies the caller and opens a separate console in its current directory. The new process excludes the caller's Claude, Codex and agy identity variables. The brief is the first prompt. Relay watches the conversation directory and the new process log until it finds a live process, conversation stream and selected model. If the command times out, check whether its window is still open.

For subsequent sends, Relay finds the conversation's local server and selected model in the agy logs. It resolves that model through `GetCascadeModelConfigData` and opens `StreamAgentStateUpdates`. After agy reports `fullyIdle`, Relay posts `SendUserCascadeMessage`. The stream must report a user input step containing the message ID for delivery to be confirmed.

The Stop hook reads the conversation's executor metadata to find the current turn in the transcript.

* One new Relay request gets the final model response. If the turn failed or produced no response, the hook reports that outcome.
* Multiple inputs in a turn get a notice instead of a shared answer. This prevents forwarding one sender's answer to another.
* An incoming reply triggers no automatic answer. When replying to agy, Relay also checks whether the conversation already contains an answer to that ID.

## Time limits

| Operation | Limit |
| --- | --- |
| Codex connection including initialization | 150 seconds |
| One Codex call | 120 seconds |
| New Codex thread announcement before naming | 30 seconds |
| Open or write a Claude inbox pipe | 10 seconds |
| agy conversation creation | 60 seconds |
| agy state snapshot | 10 seconds |
| Wait for agy to become idle before posting | 120 seconds |
| agy HTTP request | 30 seconds |
| Confirm posted input in the agy stream | 600 seconds |
| CLI wait for the bridge response | 1,020 seconds |

The idle timeout happens before sending. A timeout after a handoff can mean the message arrived. [Check the exit code](USAGE.md#results-and-exit-codes) before trying again.

## Local files

| Windows path | Purpose |
| --- | --- |
| `%LOCALAPPDATA%\relay\routes.sqlite3` | Message IDs and endpoint metadata. No message bodies or peer tokens. |
| `%APPDATA%\relay\relay.log` | Bridge and hook diagnostics. Rotates at 10 MB with three prior files retained. |
| `%APPDATA%\relay\claude-config-dirs.txt` | Optional list of additional Claude config directories. |
| `%APPDATA%\relay\agy-csrf.token` | Private token used by the agy launcher and bridge. |
| `~/.gemini/config/hooks.json` | The `relay` entry runs `relay agy-stop`. Uninstall removes that entry. |
| `~/.gemini/antigravity-cli/` | agy owns the process logs, conversation summaries, transcripts and conversation databases. |
| `~/.codex/app-server-daemon/daemon.pid` | Codex daemon process identity. |

Routes have no automatic expiry. To clear them permanently, stop the bridge before removing the database. This breaks replies to existing messages. Removing routes does not delete chat history held by the agents.
