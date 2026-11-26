# Native UI testing

Build the arm64 bundle and launch it. Use a disposable profile for interactive coverage. Check Chat and Agent navigation, layout at small window widths, file explorer, approval controls, coordinated diffs, task blockers, diagnostics, terminal blocked state and interruption review. A running native process and successful migration are recorded separately from visual verification.

## Observed 0.3.1 build

The native window displayed 0.3.1 Alpha. Reviewed the layout and text in Diagnostics, the backend indicator, the sidebar collapsed and expanded, and the empty Agent screen. The full check displayed schema 6, verified FTS and zero foreign-key violations. An old cached schema report was initially shown before the full check. Added a regression test and cache invalidation for reports from earlier schemas.

Interactive workspace approval, grouped diffs, task graph, resize, long conversation and recovery flows remain to be checked visually. Grouped approval, diff, task and recovery behavior were checked through Rust fixtures.
