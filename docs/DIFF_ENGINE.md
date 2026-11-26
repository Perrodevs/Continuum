# Diff Engine

New files carry complete content. Targeted edits require a unique exact text match. Unified patch proposals can edit one existing file. Both headers must point to its exact workspace path and every hunk must match at the declared position. The preview shows a unified diff or before/after text. The proposed bytes, hashes and exact operation digest are persisted. Apply checks the current file, publishes with a sibling temporary file, and verifies the resulting bytes.

A verified edit can be reversed through a new preview and approval while its observed hash still matches. Automatic rollback of new files, directory deletion and cross-file atomic commits are unavailable.
