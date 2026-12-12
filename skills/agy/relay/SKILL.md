---
name: relay
description: "Use to send a message to a Claude Code session, a Codex thread, or an agy session with relay, or to answer a message that arrived as a `<cross-session-message ... from=\"...\">` block."
---

# relay

relay hands a text message to a Claude Code session, a Codex thread, or an agy session. relay finds a Claude Code session in your own config directory for new sends, or in a dir listed in `claude-config-dirs.txt` in the `relay` folder of the platform config directory (`%APPDATA%\relay\` on Windows); to reach sessions under another config dir, append its absolute path as a line to that file.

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

Delivery confirms handoff. A reply arrives separately.

## Reply

The Stop hook replies automatically to each new message by ID. Write the answer in your final response. Do not duplicate it with a manual send. The hook skips replies. To answer a reply explicitly, use `@RELAY@ reply <id> "<text>"` with the current message ID.
