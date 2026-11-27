# Voice architecture

The Chat composer and Voice Settings use a typed Tauri channel. Rust owns saved preferences, one active voice operation, request-scoped cancellation, resource admission, the PCM buffer and provider adapters. A fixed sibling Swift helper inventories devices without starting input, requests macOS permission on explicit capture, and converts the selected CoreAudio input to 16 kHz mono PCM. Its newline-delimited records are size-bounded at the receiver. The local recognizer accepts a WAV pipe and returns text. Swift synthesis emits playback callbacks and exits after each phrase.

| Stage | Source of state |
| --- | --- |
| Waiting for microphone permission | The Swift capture worker emits a request before asking macOS. |
| Recording | AVAudioEngine has started. Accepted PCM samples produce throttled input RMS. |
| Transcribing | The input worker has stopped and the recognizer is processing the in-memory capture. |
| Thinking | The existing Chat pipeline has started filling its persistent response. |
| Speaking | Apple's playback delegate confirmed start. The backend exposes playback amplitude as unavailable. |
| Interrupted or error | Cancellation or a real subsystem error ends the active request. |

VAD is a bounded energy and silence detector. Its threshold is based on PCM amplitude. Results depend on ambient noise. Capture reserves the generation slot while active and checks host resources and VM admission. Playback joins the existing model scheduler. It prepares eligible prose from the completed durable Chat row, splits it into bounded phrases, and observes a shared deadline. The normal Chat UI continues streaming on screen. Speech begins after completion. Playback while model tokens are still arriving remains deferred because final-text and provenance checks need the completed turn.

Versioned preferences use `voice.v1` in the existing settings table. Capture and cancellation state is ephemeral. A restart opens no microphone and replays no voice operation. App events expose capture RMS, playback availability, phase and interruption for later integrations. No feature from Lexicon & Presence is included.
