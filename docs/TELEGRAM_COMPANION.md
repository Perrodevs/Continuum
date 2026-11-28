# Telegram companion

Telegram is an optional integration in **Advanced → Developer tools → Plugin Manager**. It opens an outbound HTTPS connection to Telegram when the user selects **Start listening**. The Mac must be awake, connected and running Continuum. A new process always starts disconnected.

| Direct message | Effect |
| --- | --- |
| `/status` | Reports that Continuum is open and whether Chat is currently generating a reply. |
| `/stopchat` | Requests cancellation of an active Chat reply when **Allow /stopchat for this run** was selected on the Mac. |
| `/help` | Lists the supported commands. `/start` shows the same list. |

The integration sends predefined replies. Conversations, prompts, responses, model names, workspace data and Agent approvals stay out of replies. Agent operations remain outside the remote command scope. A cancellation request writes a minimal receipt with no conversation ID, account ID, credential or message content.

## Local setup and live test

1. Create a dedicated bot with the official BotFather process. Use your own verified numeric Telegram user ID as the recipient. Paste the token only into Continuum's secure native **Pair with BotFather token** dialog. The ID and token are stored together in the profile's macOS Keychain service.
2. In a disposable validation profile, select **Start listening**. Once the status reads **Listening**, send `/status` in a private chat with the bot. The device should receive a generic reply. Test a different account and a group using only fictional data. Both should receive no reply.
3. Try `/stopchat` with the option off. Stop the listener, explicitly opt in for a new run, start a disposable Chat generation, and request interruption from Telegram. Confirm the reply, local cancelled state and the journal receipt. Stop and start again. The option should be cleared and remote cancellation should be off. Compare against an Agent fixture without executing any remote Agent operation.
4. Stop listening and send a direct message. Start again and confirm that the old message receives no reply. Restart Continuum and verify it stays stopped. Use **Forget local pairing** to remove the Keychain entry. Revoke the bot token with BotFather if it needs to stop working on other clients.

The dedicated bot is the sole polling client for this feature. Starting skips queued updates and may discard them from that bot's queue. Continuum matches the sender and direct chat IDs, rejects forwarded, group and stale updates, and processes each offset once per run. The HTTP client uses a fixed origin, TLS, response-size and timeout bounds, and bounded retries for interrupted polls. Shutdown and backup restore stop the listener. Responses go only to the paired destination. [Telegram Bot API](https://core.telegram.org/bots/api) · [Telegram bot setup](https://core.telegram.org/bots/features#botfather)

When a transient network or server error prevents confirmation of a reply, the listener keeps polling. It records the update offset before dispatch, so it can continue even when the command already took effect. The local panel warns about unconfirmed delivery until a later reply is confirmed. Check local Chat state or send a new `/status` to clarify the outcome. Invalid credentials, polling conflicts and rate limits still stop the listener for local review.

Temporary failures while connecting or polling enter **Reconnecting**. The listener retries the same offset up to 30 times with a delay starting at two seconds and capped at one minute. The maximum accumulated delay is about 26 minutes, plus request time. A successful poll resets the retry count. **Stop listening** cancels a pending request or a reconnect wait. Messages older than two minutes still expire, including commands sent during an outage. Longer failures require starting a new listener locally.

## Evidence

Offline Rust tests use a synthetic Telegram transport and disposable data. They check a skipped backlog, wrong sender, duplicate update, revoked listener, cancellation opt-in, and Agent exclusion. An arm64 native build ran with a disposable profile. The card showed a stopped listener, remote cancellation off, and a secure token field in the native prompt. Cancelling the prompt left the listener stopped. Real credentials, Telegram delivery and overnight connectivity await the owner's live test.

A follow-up loopback fixture returned HTTP 502 when acknowledging an authorized cancellation and HTTP 503 on the next poll. The same update then reappeared, followed by a new status command. The fixture observed exactly one cancellation dispatch, one dispatch for the later status, and successful delivery only for the later reply. A browser fixture using the actual React card with Tauri IPC substituted recorded `allowStop=true` for the explicitly approved start and `allowStop=false` after stop and start without a new opt-in.

The extended loopback fixture also returns HTTP 503 on the first backlog query. It checks recovery at the same startup offset and confirms that the earlier queued command still cannot dispatch. A separate regression checks the full delay schedule, retry limit and immediate stop on permanent errors.
