# Terminal Engine

A command proposal consists of an executable, argument array, workspace-relative working directory and reason. The UI can display the proposal and its blocked state. This milestone does not start command processes.

An execution backend must verify restricted filesystem and network access, process and credential isolation, cancellation of the entire process tree, duration and output bounds, and independent approval of the exact command.

## 0.3.1 status

The collapsible panel lists persisted command proposals for the current run and shows exact executable, arguments, working directory and blocked status. Diagnostics reports local candidate indicators. A command cannot be approved or run until a verified backend exists. Live stdout and stderr, exit codes, cancellation, timeouts and actual execution history require that backend.

Command input review is read-only. The inspector shows the fingerprint of the selected files and the exact proposal. It creates no staged copy and cannot run the command.

The Terminal panel now prepares a disposable in-memory copy of reviewed inputs. Diagnostics shows its status, supports discarding it, and stores sandbox limits. It displays no fabricated guest output, exit code or active operation.

The standalone developer fixture captures bounded stdout and stderr separately and verifies guest exit. It has native VZ stop on interrupt and deadline. It does not expose these actions through the production Terminal panel, which continues to show blocked command proposals.
