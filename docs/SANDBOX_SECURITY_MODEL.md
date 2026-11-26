# Sandbox security model

The host controls the device configuration, artifact trust and application approvals. A guest must receive only the bounded snapshot through a dedicated transport. Keep host paths, home directory, keychain, credentials, browser profile, application database and management sockets outside the guest. A valid write-back is a fresh scoped proposal with diff review and hashes. Guest text can supply evidence but cannot grant authority.

The experimental Swift diagnostic configures an empty network list, no shared directories, storage, serial devices or sockets. Its optional native boot smoke accepts only explicit canonical regular local artifacts matching expected SHA-256 hashes and can report verified VZ stop. Use only trusted test artifacts in a directory protected from modification during the test. Boot-smoke accepts no command or serial input. Fixed diagnostics use a separate output-only console and a purpose-built fixture archive. It is not the production runner.

Admission must bind exact executable, arguments, environment profile, snapshot, verified backend and approval. A timeout or lost session cannot claim success. Production admission stays closed pending the verification checklist.

The developer helper also has a diagnostic mode with a single guest-to-host serial output pipe and no serial input. Direct boot has no network, directory share, disks or sockets. A synthetic host-only sentinel was inaccessible, guest network had loopback only and external connection failed. Guest commands ran as UID and GID 65534 with no effective capabilities and a small explicit environment. Scratch is tmpfs limited to 8 MiB. The prepared overlay imported only two verified calculator files and provided no write-back channel. These observations are established for the developer fixture; no production isolation approval or arbitrary artifact ingest exists.

## Runtime boundary

The boot overlay contains only explicitly selected input files and bundled supervisor code. The guest root is read-only. The privileged supervisor owns the output-only console and launches the command under UID/GID 65534. Guest tests get a bounded 8 MiB temporary filesystem. The tests validate the configured boundary. Hypervisor vulnerabilities and malicious local host changes under the same account are outside this evidence. Host artifact export remains disabled.

## Runtime Expansion

Node and TypeScript are verified layers, with no package manager execution. A fixed command descriptor cannot authorize host actions. Report review handles only bounded escaped text from the journal and creates a new workspace file through the existing write gate.
