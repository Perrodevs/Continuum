# Continuum privacy boundaries

Chats and structured memories live in the local profile. Memory is scoped by conversation and workspace permissions. An explicit forget operation retires the source for automatic recapture. A retained chat may still contain the original statement, and a backup taken before deletion may contain the old memory. A restore preserves source history and requires a fresh automatic-memory opt-in. Permission to recall a fact stays separate from permission to export or share it. [Memory privacy](MEMORY_PRIVACY.md)

Voice is hidden in the current working build. When qualified and enabled, native capture requires the operator's macOS permission and a deliberate start. Audio is processed in bounded volatile storage during capture and recognition. Edited dictation becomes a draft or is sent through the configured Voice Mode preference. Sent text follows Chat and backup retention. [Audio privacy](AUDIO_PRIVACY.md)

Approved integrations have a distinct permission and transport path. Continuum records redacted receipts and uses Keychain for GitHub credentials. Validation and custom test data paths have their own Keychain services. The local profile stores a credential reference. The in-app filter catches recognizable private or credential patterns and cannot establish complete prevention of indirect disclosure.

Continuum reaches a configured model service on loopback. For standard Ollama routes it requires local installed weights and local-model metadata before it sends content. A separately configured compatible service remains responsible for the routing and retention of prompts it receives. [Boundary assessment](SECURITY_VALIDATION_091.md)
