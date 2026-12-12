# Relay command reference

[Quick start](../README.md) · [Three agent walkthrough](WORKFLOW.md) · [Routing and trust](ROUTING.md)

[Install](#install-and-update) · [Send](#send) · [Reply](#reply) · [Claude accounts](#multiple-claude-accounts) · [agy](#start-agy) · [Troubleshooting](#troubleshooting) · [Maintenance](#manage-the-bridge)

## Where to run commands

| Where | Commands |
| --- | --- |
| Ordinary PowerShell window | `install`, `uninstall`, `bridge`, `agy`, `--help` |
| Shell run by Claude Code, Codex or agy | `send`, `ask`, `reply`, `agy-create` |
| agy Stop hook | `agy-stop` runs automatically |

Examples use `relay` when the binary is on `PATH`. Otherwise use `.\relay.exe` from its folder or an absolute path such as `& "C:\Tools\Relay\relay.exe" --help`. Replace capitalized placeholders with real values. Quote the entire message as one argument.

## Install and update

**Windows is required for messaging.** Linux and macOS have service registration code, but the caller verification needed for messaging only works on Windows.

1. Save [relay.exe](https://github.com/MeGaNeKoS/agentic-relay/releases/latest/download/relay.exe) in a permanent folder. Open PowerShell there.
2. Run `.\relay.exe install`. If Task Scheduler reports access denied, run the same command in an administrator shell.
3. Check the installer output for skipped skills. Start each missing agent once to create its config folder, then run the installer again.
4. For Codex, run `codex app-server daemon start`. If the daemon was already running when you installed the skills, finish active work and run `codex app-server daemon restart` to reload them. Open a fresh agent session if it still shows old instructions.

Installation creates a hidden scheduled task named `Relay` and starts it immediately. It writes `skills/relay/SKILL.md` inside each existing config folder. The skill contains the absolute path of the executable used for installation.

| Agent | Default config folder | Override or extra setup |
| --- | --- | --- |
| Claude Code | `~/.claude` | `CLAUDE_CONFIG_DIR` |
| Codex | `~/.codex` | `CODEX_HOME` |
| agy | `~/.gemini/config` | The installer also registers the Stop hook here |

**To upgrade**, finish active deliveries and close sessions launched with `relay agy`. Stop the task with `schtasks /End /TN Relay`, replace the executable, then run `.\relay.exe install` from its permanent location. This refreshes the task, skills and hook. Use the same procedure if you move the executable.

## Find the right ID

Ask the destination agent to print the relevant variable in its own shell. These examples use PowerShell.

| Destination | PowerShell | Alternative |
| --- | --- | --- |
| Claude Code | `$env:CLAUDE_CODE_SESSION_ID` | Session ID in Claude Code's status display |
| Codex | `$env:CODEX_THREAD_ID` | Exact thread name and absolute project path |
| agy | `$env:ANTIGRAVITY_CONVERSATION_ID` | Conversation title or ID printed by `agy-create` |

A **session ID** identifies a destination. A **message ID** identifies a specific message to answer. They may look alike.

## Send

Run one of these commands from inside the sending agent.

```powershell
relay send claude SESSION_ID "Which files changed?"
relay send codex THREAD_ID "Check the latest diff."
relay send codex "Review" "C:\work\app" "Check the latest diff."
relay send agy CONVERSATION_ID "Summarize the findings."
relay send agy "Release review" "Summarize the findings."
```

* **Claude** must be running. It can receive a first message without registering or sending one beforehand.
* **Codex by ID** addresses an existing thread. **Codex by name and folder** creates a thread if none matches. Relay matches the name exactly. For the folder, it ignores case, slash direction and a trailing separator. A new thread uses your Codex configuration.
* **agy** needs a live conversation [started through Relay](#start-agy). A title must identify a single conversation.

If Codex accepted the first message but couldn't name the new thread, Relay prints its ID in a note. Use that ID next time. Repeating the name and folder could create another thread.

For help, run `relay send -h` or `relay send codex -h`. Empty messages, extra arguments and sending to yourself are refused.

By default, Codex sends start an idle thread, steer an active turn, and queue when steering is refused or another Codex instance owns the thread and no steerable turn is available. An external writer rejection first checks the newest turn and attempts native steering. A queued fallback prints the reason with its receipt.

Use `--steer` to require an active Codex turn without starting or queueing. Use `--queue` to add directly to the queue without steering. Both flags work before or after the Codex target in `send` and `ask`.

```powershell
relay send --steer codex THREAD_ID "Check the latest diff."
relay send codex --queue THREAD_ID "Review this after the current turn."
relay ask --queue codex THREAD_ID "Reply using relay reply and this message ID."
```

Explicit modes require a Codex destination. They can use a thread name and folder only when that thread already exists. They never create a missing thread.

## Wait for a reply in the current turn

Use `ask` with any `send` target when the next step depends on an answer.

```powershell
relay ask --wait 30 codex THREAD_ID "Reply with the build status using relay reply and this message ID."
```

Relay prints the receipt first. The wait starts after delivery and defaults to 30 seconds. The first verified reply or turn failure prints in the same command and skips the chat queue. A fresh send does not count as a reply. Later replies take the normal route. If the command times out, keep the message ID and avoid sending the request again.

## Reply

Suppose Claude receives this message from Codex.

```text
<cross-session-message from="codex:THREAD_ID">
message-id: 4a447da4-e398-41fe-bf01-16130bb7889c
Which files changed?
</cross-session-message>
```

Claude answers with the UUID on the first body line. Add `--steer` to require an active Codex turn or `--queue` to enqueue a Codex reply without steering. Either flag is refused when the recorded recipient is not Codex.

```powershell
relay reply 4a447da4-e398-41fe-bf01-16130bb7889c "Only README.md changed."
```

Codex sees a **new** message ID and a reference to its original question.

```text
<cross-session-message id="f0871867-e422-486c-ace0-cd3a964c6919" in-reply-to="4a447da4-e398-41fe-bf01-16130bb7889c" from="claude SESSION_ID">
Only README.md changed.
</cross-session-message>
```

To continue the conversation, Codex uses `relay reply f0871867-e422-486c-ace0-cd3a964c6919 "Thanks."`

| Receiver | Use this to answer | Refers to an earlier message |
| --- | --- | --- |
| Claude Code | `message-id` on the first body line | `in-reply-to` on the second line |
| Codex or agy | `id` in the opening tag | `in-reply-to` in the opening tag |

Only the original recipient can use that route. If the route is missing, check the ID and the session before sending anything else. [How routes survive a restart](ROUTING.md#reply-routes).

## Multiple Claude accounts

For a **new send**, Relay searches the caller's `CLAUDE_CONFIG_DIR`, or `~/.claude` by default, followed by each directory listed in `%APPDATA%\relay\claude-config-dirs.txt`.

Create that file if needed. Add one absolute path per line. Use the config folder itself, without the `sessions` suffix. For example, a user named Alex might add these two lines.

```text
C:\Users\Alex\.claude-work
D:\Claude\personal
```

Relay rereads the list on each lookup. Blank lines and lines starting with `#` are ignored. The list controls discovery only. To install the skill in a separate config folder, run the installer with that account's `CLAUDE_CONFIG_DIR` set.

**If two directories contain the same live session ID**, the first matching directory wins. Multiple live processes with that ID inside the selected directory produce an ambiguity error.

For a **reply**, Relay uses the original directory and verifies the session ID, PID and process start time. Two paths to the same sessions folder can identify the same live recipient. Moving session files to an independent folder or restarting Claude can invalidate an existing route. Relay will not redirect the answer to another account.

## Start agy

| Goal | Command | Result |
| --- | --- | --- |
| Open agy in a terminal | `relay agy` | Starts agy in that terminal. Enter a first prompt to open a conversation. |
| Ask an agent to start a reviewer | `relay agy-create "Review the README"` | Opens a new window in the caller's folder and prints a conversation ID. |
| Contact an existing Relay session | `relay send agy CONVERSATION_ID "Review the new diff"` | Sends a new request to the open conversation. |

A plain `agy` launch uses an authentication token Relay does not know. To receive messages, launch through Relay. Extra arguments after `relay agy` pass through to agy.

`agy-create` waits up to 60 seconds for a conversation ID. The ID means the conversation opened. The answer comes separately. Keep the window open until the work finishes.

The Stop hook automatically returns the final response to a new request. Messages marked as replies do not trigger another automatic answer. Use `send` for a new question that needs an automatic response.

## Results and exit codes

| Output | Exit | What to do |
| --- | --- | --- |
| `delivered ID` | 0 | Keep the ID. Wait for a separate reply if you need confirmation of work. |
| `failed: …`, `Error: …` or usage text | 1 | Fix the reported issue before trying again. |
| `no reply within …` | 3 | The wait expired after delivery. Watch for a late reply. |
| `may not have landed …` | 2 | Check the recipient for that message ID first. Resending can duplicate work. |

Successful sends print to stdout. Errors go to stderr. Relay does not retry an uncertain delivery.

**What does delivered mean?** For Codex it includes a queued message. For Claude it means Relay wrote to the inbox pipe. For agy it means the conversation reported a user input with the message ID. None of these confirms that the agent finished the task.

## Troubleshooting

| Symptom | First thing to check |
| --- | --- |
| `relay is not running` | Start the scheduled task with `schtasks /Run /TN Relay`. |
| `no caller identity` or `caller refused` | Run the command through the agent. Check its session and, for Codex, the daemon. |
| Desktop is open but Relay cannot reach Codex | Run `codex app-server daemon version`. If offline, run `codex app-server daemon start`. |
| Codex says delivered but nothing happens | Check the destination queue. Desktop may wait until the active turn ends. |
| Claude is unreachable | Confirm the session is live and its config directory is [listed](#multiple-claude-accounts). |
| `ambiguous` | Use a unique Codex ID or agy ID. For Claude, check for duplicate live processes in the selected directory. |
| `unknown reply ID` | Check the current message ID. Messages without a saved route cannot be answered by ID. |
| `only the original recipient can reply` | Run `reply` inside the session that received that message. |
| `original Claude session is no longer available` | Confirm where the conversation should continue. A new session requires a new send. |
| `the session was not started through relay agy` | Open agy with `relay agy` or `relay agy-create`. |
| agy stayed busy for 120 seconds | Wait for the conversation to become idle. The timed out request was not sent. |
| agy received the message but didn't answer | Check the `relay` Stop hook in `~/.gemini/config/hooks.json` and the bridge log. Replies skip automatic forwarding. |
| `multiple inputs shared this turn` | The combined answer was withheld. Ask each question in a separate turn. |
| `target busy, retry` | Codex changed turns during delivery. Retry once it settles. |

## Manage the bridge

Run these in a normal PowerShell window. Relay and the Codex daemon are separate processes.

```powershell
Get-ScheduledTask -TaskName Relay | Select-Object State
Get-Content "$env:APPDATA\relay\relay.log" -Tail 30
```

| Action | Command |
| --- | --- |
| Stop until the next manual start or logon | `schtasks /End /TN Relay` |
| Start the registered bridge | `schtasks /Run /TN Relay` |
| Run without installing a task | `relay bridge` |
| Stop, unregister and remove the skills and agy hook | `relay uninstall` |

Only one bridge can listen. On Windows a manually started bridge detaches from the console. Check the log for startup errors. If you need to stop it by hand, identify the `relay.exe bridge` process by command line first. Other Relay processes may be hosting agy sessions.

Uninstall leaves the executable, logs and local routing database on disk. [File locations and retention](ROUTING.md#local-files).
