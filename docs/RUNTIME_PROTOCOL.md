# Runtime protocol

The embedded Swift adapter accepts a versioned runtime profile with an operation UUID, two staged boot file paths and hashes, CPU and memory assignments, deadline and output budget. Its stdin is a host-only lifetime pipe. Closing the pipe asks the helper to stop the guest, including when the coordinator exits unexpectedly.

The guest supervisor owns the serial device. It runs the command under another UID/GID and emits hex records for the stdout and stderr pipes. Each decoded chunk is at most 512 bytes. The helper adds the operation UUID and forwards newline-delimited JSON records. The coordinator validates the UUID, allowed transition, field types, exit-code range, payload and aggregate byte limits. The accepted startup sequence is initializing, started, isolated and running. A normal command result requires an exit event, a stopped event and the helper's successful process exit. Shutdown, cancellation, timeout and startup or isolation failure travel on the control path. Guest stdout and stderr cannot provide permission decisions.

The coordinator stores capped text and strips control characters. It redacts likely credentials and overlong logical lines. Line buffering allows detection across chunks. The WebView polls recent durable records while Agent Mode is open. Output can arrive before completion. Unterminated lines appear on final flush if available. Completed evidence requires verified shutdown and scratch removal.

On parent death, the helper can report a verified stop through a narrowly scoped receipt in the private scratch directory. Recovery only checks receipts for a known interrupted operation. Missing evidence leaves the result uncertain. Unknown host processes are never signalled. Commands are never replayed on reopen.
