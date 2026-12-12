---
name: relay
description: "Use to send a message to a Claude Code session, an agy session, or another Codex thread with relay, or to answer a message that arrived as a `<cross-session-message ... from=\"...\">` block."
---

# relay

relay hands a text message to a Claude Code session, an agy session, or a Codex thread. relay finds a Claude Code session in your own config directory for new sends, or in a dir listed in `claude-config-dirs.txt` in the `relay` folder of the platform config directory (`%APPDATA%\relay\` on Windows); to reach sessions under another config dir, append its absolute path as a line to that file.

## Send

```
@RELAY@ send claude <session id> "<message>"
@RELAY@ send codex <thread id> "<message>"
@RELAY@ send codex <name> <cwd> "<message>"
@RELAY@ send agy <conversation id or title> "<message>"
```

- `<session id>`, `<thread id>`, and `<conversation id or title>` name an existing session, thread, or conversation. None creates one.
- `<name> <cwd>` is the Codex thread with that exact name in that directory, created if none exists. `<cwd>` must be an absolute path.
- Quote the message as one argument.

By default, Relay starts an idle Codex thread, steers an active turn, and queues when steering is refused or another Codex instance owns the thread with no steerable turn available. An external writer rejection checks the newest turn and tries native steering first. The queued receipt explains why the message was queued.

Use `--steer` to require an active Codex turn without starting or queueing. Use `--queue` to add directly to the queue without steering. Both flags work before or after the Codex target in `send` and `ask`. They require Codex and do not create a missing named thread.

```
@RELAY@ send --steer codex <thread id> "Check the latest diff."
@RELAY@ send codex --queue <thread id> "Review this after the current turn."
@RELAY@ ask --queue codex <thread id> "Reply using relay reply and this message ID."
```

When you need a reply during this turn, use `@RELAY@ ask --wait 30` in place of `@RELAY@ send` with the same arguments. Ask the recipient to reply using the message ID. The first verified reply prints here. Exit 3 means delivery succeeded and the wait expired. Late replies arrive normally. Do not resend on timeout.

## Create an agy session

```
@RELAY@ agy-create "<brief>"
```

Opens a new terminal window running an agy session in the current directory and prints its conversation id, the only output. The brief is the session's first prompt, delivered as a message from you, so agy's reply to it arrives like a reply to `send`. Use the id with `@RELAY@ send agy <conversation id> "<message>"`. An empty brief fails before a window opens. The command fails with `Error: ...` (exit 1) if the session reports no conversation within 60 seconds.

## Result

| Output | Exit | Meaning |
|---|---|---|
| `delivered <id>` | 0 | Handed to the target. |
| `failed: <reason>` | 1 | Nothing landed. |
| `may not have landed ...` | 2 | The answer never came. relay never resends. |

`Error: ...` (exit 1) means the request was not made, for example relay is not running.

Delivery confirms handoff. A reply arrives separately. The one exception is a Codex turn that ends with an error: a reply from the thread's address reaches you whose text is `turn ended: <reason>`, for example `turn ended: usage limit exceeded, resets 23:28`. It has nothing to answer; the reason, and the reset time when it is given, tell you why the thread stopped.

## Reply

Use the UUID from the `id` attribute of the opening `<cross-session-message>` tag. The `in-reply-to` attribute identifies an earlier message.

Answer with `@RELAY@ reply <id> "<text>"`. Relay verifies the recipient and routes the answer to the original session. Add `--steer` to require an active Codex turn or `--queue` to enqueue a Codex reply without steering. The sender name is for display. Never substitute a fresh send or search other accounts if the ID is missing or the reply fails. Report the problem instead.
