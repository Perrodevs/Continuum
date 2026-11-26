# Sandbox security model

The host controls the device configuration, artifact trust and application approvals. A guest must receive only the bounded snapshot through a dedicated transport. Keep host paths, home directory, keychain, credentials, browser profile, application database and management sockets outside the guest. A valid write-back is a fresh scoped proposal with diff review and hashes. Guest text can supply evidence but cannot grant authority.

The experimental Swift diagnostic configures an empty network list, no shared directories, storage, serial devices or sockets. Its optional native boot smoke accepts only explicit canonical regular local artifacts matching expected SHA-256 hashes and can report verified VZ stop. Use only trusted test artifacts in a directory protected from modification during the test. The diagnostic accepts no workspace files, guest commands or guest output. It is not the production runner.

Admission must bind exact executable, arguments, environment profile, snapshot, verified backend and approval. A timeout or lost session cannot claim success. Production admission stays closed pending the verification checklist.
