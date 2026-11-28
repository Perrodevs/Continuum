# Setup, providers and optional components

Continuum uses an existing local inference server for AI replies. Chat history, explicit memory and setup preferences remain available when the server is offline. The setup inventory checks the standard loopback addresses for LM Studio and Ollama only when requested. Installed application or CLI, reachable server, installed model and loaded model are separate signals. A custom OpenAI-compatible address stays under Advanced Models and uses the existing endpoint policy.

The inventory reads the major macOS product version from the system. When Setup detects Ventura and the selected provider is unavailable, it can show the current download requirements for LM Studio or Ollama. A provider already detected locally still gets the usual server and catalog checks. Advanced System Health displays the detected macOS major version. [LM Studio requirements](https://lmstudio.ai/docs/app/system-requirements) · [Ollama requirements](https://docs.ollama.com/macos)

| Component | Purpose | Setup ownership |
| --- | --- | --- |
| LM Studio or Ollama plus a local chat model | Local AI replies | Install from the provider's own application or official CLI. Continuum checks and lets the user select verified catalog entries. |
| Optional embedding model | Local semantic recall | Use the existing LM Studio configuration and enable from the Advanced memory controls. Automatic memory and explicit recall do not require an embedding download. |
| Optional Whisper Base weights | Offline transcription | Managed in System Health after review and explicit confirmation. The supported whisper.cpp runtime is an independently installed prerequisite. |
| Optional offline guest assets | Isolated Agent runtime | Existing approved runtime setup and diagnostics. Setup Wizard does not install or run the guest. |
| macOS speech synthesis | Optional local voice previews and playback | Uses available system voices, subject to the existing resource guard and voice settings. |

Whisper download shows the source, MIT license, 147,951,465 bytes (141.1 MiB), SHA-256 and the feature it enables before the user confirms. Files are verified before use and the installation is private to the current local profile. System Health allows cancellation, retry and explicit removal. A microphone prompt is issued by the existing capture path only when the user deliberately starts recording. [Pinned official Whisper artifact](https://huggingface.co/ggerganov/whisper.cpp/blob/fb5ed9369c26eaf08392504d8446da431e0fffb9/ggml-base.bin)

Continuum relies on the respective provider for downloading and removing general-purpose model weights. The provider is responsible for catalog, size, license and download progress. No automatic model load, unload, software install or download occurs as part of discovery. [LM Studio model inventory](https://lmstudio.ai/docs/developer/rest/list) · [Ollama model inventory](https://docs.ollama.com/api/tags)
