# Workspace Engine

Agent workspace access is rooted in a registered, explicitly approved directory. The Rust backend checks the root identity, bounds depth and entry count, excludes symbolic links, rejects absolute and traversal paths, and applies `.gitignore`, local `.continuumignore` and built-in exclusions for artifacts and sensitive paths.

Git reads workspace refs and bounded v2 SHA-1 indexes and loose objects without launching subprocesses. It shows the current branch, HEAD, visible working changes and untracked files. Packed-only objects, linked worktrees, additional index formats and complete staged status require further support. Diff coverage depends on the available index blob.
