# Installing and validating Continuum

The 0.9.1 native bundle targets Apple Silicon and declares macOS 13.0 as its minimum. Compatibility was observed on the host version listed in the validation report. Install a local provider and its model as a separate choice. Setup Wizard detects verified installed models and System Health explains available and missing capabilities. [Setup and dependencies](SETUP_DEPENDENCIES.md)

Developers can build with `npm run build` and `npm run tauri build -- --bundles app`. Production validation in development uses local ad hoc signing. Public installation requires a Developer ID build, notarization, a stapled ticket and a clean Gatekeeper validation. [Apple notarization guide](https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution)

For experiments build with `--config tools/voice/final-validation.config.json`. Validate the signature and identifier with `CONTINUUM_CHECK_ONLY=1 tools/voice/launch-validation.sh <bundle>` before launching. The launcher checks the profile marker, path and database artifacts, and refuses the production identifier. Use the actual dedicated profile for all input, restart, recovery and database tests. Do not transfer the operator's application database or integration configuration into a validation profile.
