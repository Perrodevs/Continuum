# Continuum 0.9.3 Alpha · Final Validation & Release Preparation

**Engineering candidate.** Continuum on Apple Silicon connects to a locally installed LM Studio or Ollama provider and supports Chat, project-scoped memory and individually approved Agent operations. Simple and Advanced share the same profile. Voice uses local recognition and eligible local speech; the microphone requires macOS consent.

- Agent release validation checks the exact file bytes, including the final newline. File and command approval remain separate, and restarting preserves evidence without replay.
- Expired tool approvals retire their journal rows before dispatch. AutoCompact updates its snapshot when task or tool state changes. A running guest prevents a clean-shutdown receipt. Backup progress now has a bounded stall allowance.
- Voice preserves click-started capture when an unrelated Hold to talk pointer is released, exposes preparation on retry, and hands focus to the review editor after an explicit stop. Agent review actions preserve the review focus.
- The Apple Silicon package declares macOS 13.0. Development builds use a local signature. The distribution script checks the signed architecture, application identity, audio entitlements and exact embedded virtualization helper before staging. Apple notarization is a separate operator-approved action.

Physical voice, spoken VoiceOver and notarized clean installation remain acceptance gates. Live authenticated GitHub REST/MCP is optional and was deferred. [Installation](INSTALLATION.md) · [Privacy](PRIVACY.md) · [Security](SECURITY.md) · [Release checklist](RELEASE_READINESS.md)
