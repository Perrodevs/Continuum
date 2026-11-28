# Continuum 0.9.4 Alpha · Product Reliability

## Native onboarding and Chat

The optimized arm64 Tauri bundle launched on macOS 27.0 in a fresh disposable profile. Its bundle metadata and sidebar both reported 0.9.4. The normal profile was kept out of the test. The app already had access to installed local providers on this Mac.

| Scenario | Observed outcome |
| --- | --- |
| Ollama installed with its server stopped | Setup displayed the provider-specific action, left the save control disabled, and let the user choose a model later. |
| Empty catalog | A synthetic loopback endpoint reported an empty catalog. Setup explained how to add a chat model. The user completed setup, entered Chat without a model, and reopened the model step from Chat. |
| Catalog temporarily unavailable | A synthetic HTTP 503 produced a separate incomplete-catalog diagnostic on manual refresh. No model selection was offered. |
| First reply | The installed Qwen3.5 9B model through LM Studio answered a short arithmetic question correctly. The app preserved the selected model and conversation after restart. |
| Exact-text reply | The initial native attempt refused a harmless literal request and cited the factual-accuracy instruction. A compact Chat-only instruction clarified that ordinary creative and exact-text requests are permitted. With the same model and a fresh conversation, the app displayed exactly `Blue lantern.`. The native restart restored the reply. The provider reported 179 input tokens and 4 output tokens for the successful run. Continuum estimated 528 input tokens. The operation journal timestamps span one second at their stored resolution. |
| Accessibility | Accessible model labels, heading focus, keyboard provider selection and the native focus outline were observed. Spoken VoiceOver remains open. |

Missing-installation logic was tested as a fixture because both providers were installed on this Mac. The loopback fixtures furnished catalog status only. The reply came from the existing model. Setup does not install providers or models.

## Memory and integrity

The integration regression reopened a disposable SQLite database and assembled model prompts for three separate scopes using fictional facts. Each fresh chat received only the memory from its own scope. Revoking one workspace stopped its next generation before a new message was stored. The tested external argument checks rejected the stored facts and accepted unrelated text. These checks cover known boundaries and examples. Broader semantic disclosure behavior remains an active test area.

SQLite reported schema 015, a passing integrity check and zero foreign-key violations for the disposable native profile. The Chat journal still held three completed operations and zero pending or running operations after restart. No migration was added. The existing automatic memory, permissions and tool approval implementations remain in place. [Memory privacy](MEMORY_PRIVACY.md)

## Distribution

The internal Apple Silicon test bundle was built without distribution signing. Voice controls remain hidden. Release-candidate evidence still requires spoken VoiceOver and a signed, notarized clean installation on supported Apple Silicon, including the declared macOS floor. [Release readiness](RELEASE_READINESS.md)

## Regression runs

- Frontend production build and 37 frontend tests passed.
- Rust formatting, strict Clippy and 196 Rust tests passed. The standard run left 31 opt-in tests ignored.
- All 11 selected Apple Virtualization guest scenarios passed serially in 131.14 seconds. They used the verified pinned Alpine assets and covered Python, Node, TypeScript, cancellation, timeout, crash recovery, mutation review and exact-byte verification.
- The optimized native validation build reported arm64 and 0.9.4 in its bundle metadata.
