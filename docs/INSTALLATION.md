# Installing and validating Continuum

The native bundle targets Apple Silicon and declares macOS 13.0 as its minimum. A clean installation on the oldest declared version still needs evidence. Simple keeps everyday Chat controls available, while Advanced exposes tools, runtime and diagnostics. Both modes share the profile. [Setup and dependencies](SETUP_DEPENDENCIES.md) · [Privacy](PRIVACY.md) · [Security](SECURITY.md)

Choose LM Studio or Ollama in Setup. If the app is missing, use the official download address shown by the wizard. If the server is offline, open Ollama or start the server from LM Studio's Developer tab. If the server lists no chat models, add one in the provider after checking storage and memory. Return to Continuum to refresh the list, or choose a model later. [LM Studio server](https://lmstudio.ai/docs/developer/core/server) · [LM Studio models](https://lmstudio.ai/docs/app/basics/download-model) · [Ollama for macOS](https://docs.ollama.com/macos)

Current LM Studio and Ollama releases require macOS 14 (Sonoma) or newer. On Ventura, Setup can finish without a model and still accepts a working local server when it discovers one. To qualify AI replies on Ventura for release, validate an actual provider that supports that system. [LM Studio requirements](https://lmstudio.ai/docs/app/system-requirements) · [Ollama requirements](https://docs.ollama.com/macos)

If a reply ends during reasoning before any text appears, reduce reasoning in the local provider or raise the output limit in Models. For LM Studio, select its named adapter to let Continuum use reasoning controls advertised by the model. The generic OpenAI-compatible local adapter uses the server's reasoning defaults. [Observed troubleshooting cases](PERFORMANCE.md#095-chat-output-budget-follow-up)

## Build from source on Apple Silicon

Run these commands from a clean checkout on an Apple Silicon Mac with Xcode, Node.js, Rust and Python 3.11 or later.

```sh
npm ci
python3 tools/release/macos-release.py build --source-commit "$(git rev-parse HEAD)"
```

Open the local `Continuum.app` in `src-tauri/target/aarch64-apple-darwin/release/bundle/macos/`. The script uses local ad hoc signing. Sharing the source on GitHub requires no Apple distribution identity. A downloadable prebuilt app or DMG needs its own Developer ID, notarization and Gatekeeper validation. This also applies to free downloads. [macOS distribution](MACOS_DISTRIBUTION.md) · [Release strategy](../RELEASE_STRATEGY.md)

For local model failures, check whether the provider's local server is running, whether the model is installed or loaded, and the configured context. Voice is currently hidden. Whisper is an optional dependency for future Voice qualification in a dedicated profile.

For 0.9.3 experiments build with `--config tools/voice/release-validation.config.json`. Validate the signature and identifier with `CONTINUUM_CHECK_ONLY=1 tools/voice/launch-validation.sh <bundle>` before launching. The launcher checks the profile marker, path and database artifacts, and refuses the production identifier. Use the dedicated profile for all input, restart, recovery and database tests. Keep the operator's application database and integration configuration outside this profile. The new profile also preserves the earlier 0.9.2 Agent receipts in their original location. [Operator checklist](../FINAL_USER_VALIDATION_CHECKLIST.md)
