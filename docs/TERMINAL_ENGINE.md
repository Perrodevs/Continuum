# Terminal Engine

A command proposal consists of an executable, argument array, workspace-relative working directory and reason. A proposal starts without execution permission. The user selects the inputs and can approve the exact offline guest command.

An execution backend must verify restricted filesystem and network access, process and credential isolation, cancellation of the entire process tree, duration and output bounds, and independent approval of the exact command.

## 0.3.1 status

The collapsible panel lists proposals and persistent command results for the session. It shows executable, arguments, working directory and current operation state. Diagnostics reports the bundled backend and detected alternatives.

Command input review is read-only. The inspector shows the fingerprint of the selected files and the exact proposal. It creates no staged copy and cannot run the command.

The Terminal panel now prepares a disposable in-memory copy of reviewed inputs. Diagnostics shows its status, supports discarding it, and stores sandbox limits. It displays no fabricated guest output, exit code or active operation.

The standalone developer fixture captures bounded stdout and stderr separately and verifies guest exit. It has native VZ stop on interrupt and deadline. The integrated Terminal uses the signed runtime profile and persists the live streams in SQLite.

## Live terminal

Terminal reads bounded stdout and stderr from durable runtime records and displays approval, duration, exit status, timeout and cleanup. It can ask the active helper to cancel. Output is plain text. The real streaming test observed both streams while the guest was still running. [Protocol](RUNTIME_PROTOCOL.md)
