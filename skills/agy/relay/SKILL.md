---
name: relay
description: "Use to send a message to a Claude Code session, a Codex thread, or an agy session with relay, or to answer a message that arrived as a `<cross-session-message ... from=\"...\">` block."
---

# relay

relay hands a text message to a Claude Code session, a Codex thread, or an agy session. relay finds a Claude Code session in the config dir named by the message you answer, or in a dir listed in `claude-config-dirs.txt` in the `relay` folder of the platform config directory (`%APPDATA%\relay\` on Windows); to reach sessions under another config dir, append its absolute path as a line to that file.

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

relay gives the sender no reply. The target answers by sending its own message.

## Reply

A received message looks like:

```
<cross-session-message id="<id>" from="claude <session id>">
<text>
</cross-session-message>
```

Do not send a manual reply with `@RELAY@ send`. Your final response for the turn is automatically framed and sent back to the sender as the reply. Use `@RELAY@ send` only when you need to initiate a new conversation.
