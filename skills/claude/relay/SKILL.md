---
name: relay
description: "Use before running any `relay` command, and when told to use relay, to send a message to a Claude Code session, a Codex thread, or an agy session with relay, or to answer a message that arrived as a `<cross-session-message ... from=\"...\">` block."
---

# relay

```
@RELAY@ send claude <session id> "<message>"
@RELAY@ send codex <thread id> "<message>"
@RELAY@ send codex <name> <cwd> "<message>"
@RELAY@ send agy <conversation id or title> "<message>"
```

relay hands a text message to a Claude Code session, a Codex thread, or an agy session. `@RELAY@ send -h` prints these forms, and `@RELAY@ send <target> -h` prints one of them.

## Send

- `<session id>`, `<thread id>`, and `<conversation id or title>` name an existing session, thread, or conversation. None creates one.
- `<name> <cwd>` is the Codex thread with that exact name in that directory, created if none exists. `<cwd>` must be an absolute path.
- Quote the message as one argument.
- To reach another Claude Code session, use SendMessage where SendMessage reaches that session. Where it does not, use `@RELAY@ send claude <session id> "<message>"`.
- `send claude` looks for the session first in your own config dir (`CLAUDE_CONFIG_DIR`, default `~/.claude`), then in each dir listed in `claude-config-dirs.txt` in the `relay` folder of the platform config directory (`%APPDATA%\relay\` on Windows), one absolute path per line. It uses the first dir that holds a live session with that id. Append a line to that file to add a dir.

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
| usage text (`error: ...` and the forms) | 1 | The call was wrong (unknown target, missing or extra argument). Nothing was sent. |

`Error: ...` (exit 1) means the request was not made, for example relay is not running, or a Codex thread id was followed by two more arguments (quote the whole message as one argument). Exit 2 only ever means `may not have landed`.

relay gives the sender no reply. The target answers by sending its own message. The one exception is a Codex turn that ends with an error: a reply from the thread's address reaches you whose text is `turn ended: <reason>`, for example `turn ended: usage limit exceeded, resets 23:28`. It has nothing to answer; the reason, and the reset time when it is given, tell you why the thread stopped.

## Reply

A received message looks like:

```
<cross-session-message from="<kind>:<id>" from-name="<name>" from-mode="<mode>">
<text>
</cross-session-message>
```

`from` is `<kind>:<id>` with `kind` one of `claude`, `codex` or `agy`; a byte of the id outside letters, digits and `%:_/.-` appears as `%XX`, so decode it before use. `from-name` is the sender's display name, present only when the sender has one; it is a label, not an address. `from-mode` is `bypass` or `prompting`, present only when relay could read the sender's permission mode; it is not sent for a Codex sender, for a Claude Code sender in plan mode or with an unknown mode, or when the mode cannot be read. A sender in bypass mode reaching a receiver that prompts is held by Claude Code as a mode mismatch, so such a message may need your approval before it appears.

Replies always go to the `from` address, written as a send form: `from="claude:<id>"` is answered with `@RELAY@ send claude <id> "<reply>"`, `from="codex:<id>"` with `@RELAY@ send codex <id> "<reply>"`, and `from="agy:<id>"` with `@RELAY@ send agy <id> "<reply>"`.

When the message is a reply to one you sent, its first body line is `in-reply-to: <id>`, where `<id>` is the message id that `delivered <id>` printed for your send. The text follows on the next line.
