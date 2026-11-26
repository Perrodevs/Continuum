# Terminal Engine

A command proposal consists of an executable, argument array, workspace-relative working directory and reason. The UI can display the proposal and its blocked state. This milestone does not start command processes.

An execution backend must verify restricted filesystem and network access, process and credential isolation, cancellation of the entire process tree, duration and output bounds, and independent approval of the exact command.
