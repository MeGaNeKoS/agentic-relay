# Coordinate Claude Code, Codex and agy

[Quick start](../README.md) · [Commands](USAGE.md) · [How routing works](ROUTING.md)

This example uses one project folder and three sessions. Codex coordinates, Claude edits one file, and agy checks the result. Relay carries the messages. The coordinator decides when each step starts and what to do with the answers.

| Session | Job | When to act |
| --- | --- | --- |
| Codex | Assign work and verify the result | Start here |
| Claude Code | Edit the README | After the assignment arrives |
| agy | Read the saved change and report issues | After Claude confirms the edit |

## 1. Open the project

[Install Relay](../README.md#install-on-windows) and start the Codex daemon. Open Codex and Claude Code in the same checkout. Leave Claude running. Ask Claude for its `CLAUDE_CODE_SESSION_ID`.

You can let Codex create the agy conversation in step 3. If you prefer an existing agy session, it must have been launched with `relay agy` and received its first prompt.

## 2. Give Claude one edit

Paste this into **Codex**, replacing `SESSION_ID`. Use a checkout where you want the example edit.

> Use Relay to send this task to Claude Code session SESSION_ID. “Add one example of running the app to README.md using a command you can verify in this repo. Only edit README.md. Save the file without committing. Reply through Relay with the file path and the command you verified. If you cannot verify a command, report that and leave the file alone.” Wait for Claude's answer before starting the review.

Claude should use `relay reply` with the **message ID** on the first line of the incoming body. It does not need the Codex thread ID.

**Wait for the answer.** A delivery confirmation only tells you the assignment reached Claude's inbox. If Claude reports a blocker, resolve it before continuing.

## 3. Ask agy for an independent check

Once Claude confirms the edit, give **Codex** this prompt.

> In the project root, use Relay's agy-create command to start a reviewer with this brief. “Read the README.md diff. Check the new example against this project's actual commands. Report the first mismatch or say it matches. Do not edit files or send a manual reply.” Keep the conversation ID for follow ups.

`agy-create` opens a new window in the caller's working directory. The printed ID identifies the conversation. The review comes back separately through the agy Stop hook.

If agy is already running through Relay, send the brief with `relay send agy CONVERSATION_ID "..."` instead. Give each independent review its own conversation if you need separate context.

## 4. Let Codex finish

> Wait for the review. Compare it with the saved diff, run the documented command if appropriate, and summarize what you verified. Leave the edit uncommitted.

If agy found a problem, Codex can use `relay reply` on Claude's last message to request a correction. For a fresh agy review with an automatic answer, use `relay send agy`. The hook skips messages marked as replies to prevent loops.

## If a handoff stalls

* **Codex is still working.** Desktop may queue incoming messages. Let the current turn finish before resending anything.
* **Claude never sees the request.** Check the session ID and the [Claude directory list](USAGE.md#multiple-claude-accounts).
* **agy is busy.** Relay waits up to 120 seconds for an idle conversation. If multiple inputs share one turn, the hook sends a notice and withholds the combined answer. Send each request separately once the session is idle.
* **You see `may not have landed`.** Check the receiving session for the message ID before trying again. Relay never retries an uncertain delivery.

Any agent can initiate a send. For example, Claude can ask agy a question directly. In that case the answer goes to Claude. Codex only learns the result if Claude reports it back.
