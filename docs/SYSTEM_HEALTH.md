# System Health

Open **Settings → System Health** to review local provider, selected model, memory, voice, isolated execution, integrations, storage and hardware availability. Refresh requests are explicit for provider discovery and deeper runtime inspection. Each source can report its own unavailable result without concealing other available services.

- **Provider and model.** The server may be reachable while the chosen model is missing or not loaded. The provider's own manager handles general-purpose model installation. Local chat content is not included in the discovery requests.
- **Memory and storage.** Saved memories and automatic recall preferences are shown separately. Storage health includes the state of the available diagnostic report. Run detailed checks from Advanced diagnostics and recover through the existing recovery interface.
- **Voice.** A speech model, a local recognition helper and microphone permission are separate. Verifying or removing the optional artifact lives in this view. The operator controls microphone access in macOS.
- **Sandbox and tools.** Runtime presence and integrity-gated availability are distinct from process activity. Integration state is based on the existing local connector state. Discovery does not authenticate GitHub or dispatch operations.
- **Resources.** Installed RAM, swap and memory pressure are observations. Refreshing status never loads a model or shuts down an unrelated program.

In Simple mode the screen explains the next useful action. Advanced mode includes evidence details and a link to the existing deeper diagnostics. The app never surfaces credential values or raw MCP payloads in System Health.
