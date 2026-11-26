# Execution Engine

Planning produces validated file and command proposals. Plan uses scoped reads. Act requires the current workspace permission and exact approval to apply files. Coordinated files have durable per-member progress, verification and recovery. Task evidence gates dependent changes. A manual revision links to a prior run, uses its bounded proposal-state summary and checks the original iteration ceiling.

Command proposals are persisted for review but execution is closed. The discovery adapter is separate from Agent Core. Verified guest initialization, output streaming, execution lifecycle and command evidence are future adapter work.

## Command input manifests

Agent Terminal can review one to 64 explicitly selected workspace files for a blocked command. The command digest, arguments, working directory and sorted per-file SHA-256 values define the review fingerprint. Files are bounded to 96 KiB each and 512 KiB combined. For a non-root working directory, select at least one file inside it. Rechecking the same selection detects changes. A review stores only the operation outcome in the journal. The input files remain in the workspace.

Sandbox Engine captures reviewed contents once into a bounded app-memory copy and checks the exact file and command fingerprint. The resource profile is validated and bound to the copy. This operation is separate from command approval or actual guest import.

The opt-in Rust calculator integration launches the fixed developer diagnostic separately from the application. Its verified result is written to the disposable test journal and checkpoint. The application still gates command admission. The standalone pipe reports collected output after guest shutdown. Live terminal streaming, execution approval and recovery of a real application-owned guest remain open.

## Application-managed runtime

The Apple Silicon adapter starts the fixed Python unittest profile behind single-use approval. The coordinator validates inputs and records real output, exit status and cleanup in schema 007. [Runtime Integration](RUNTIME_INTEGRATION.md)
