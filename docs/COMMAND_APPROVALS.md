# Command approvals

The Terminal shows the command and exact arguments, working directory, purpose, snapshot UUID and fingerprint, backend, network policy, CPU, memory, timeout and output limits. An explicit approval grants one start for two minutes. The model can propose a command but cannot issue approvals.

Rust binds the operation to the command proposal digest, workspace and Agent run, selected snapshot and policy, pinned artifacts, guest supervisor and embedded helper. Before irreversible admission, it checks current Act state, root identity, read grant, dependencies and a new capture of the selected files. It rechecks scope while the guest is active. One transaction consumes the approval and opens the journal entry. Restart revokes unused approvals. Rejected, expired, cancelled, mismatched or already consumed approvals require a new reviewed snapshot before executing again.

Supported profiles execute from the guest root of the imported workspace. All selected Python tests should be reviewed as executable project code. A successful exit verifies the runtime observation. Completing a command-linked task requires a separate user verification action and the current workspace files must still match the recorded snapshot.

## Runtime Expansion

The binding includes profile, exact artifact identity and minimum required test counts. Changed expectations require a fresh review. Disabling the profile revokes its unused approvals.
