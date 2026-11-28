# Presence Engine

Presence projects current lifecycle events onto a status label and a Lexicon shape. The shape is decorative. State names remain visible and available to assistive technology.

| Source | Evidence | Presentation |
| --- | --- | --- |
| Chat | Started and visible text channel events | Thinking and Responding |
| Voice | Voice worker capture, recognition and playback events | Listening, Transcribing and Speaking |
| Agent | Committed analysis start and planning outcome | Thinking, Interrupted or Error |
| Runtime | Status of an approved operation recorded by the runtime | Executing approved operation, Interrupted or Error |
| Approval | An unresolved Agent proposal | Waiting for approval |

An operation can hold only one lease for its source. Replacing or clearing a lease prevents late callbacks from publishing through it. The selected-session view resolves only entries for that session. The global view can show active operations while the user navigates. Active operations take precedence over waiting and past terminal states. Terminal indicators expire after six seconds so older failures do not cover current approval requests. A recognized inactive state returns to Idle. An approved command must reach an active runtime phase before it appears as executing.

Presence accepts microphone amplitude only from the current Voice lease in Listening. Leaving Listening resets the level. Presence has no microphone access and consumes no playback level, transcript, prompt, tool payload or credential data. The store writes nothing to disk. Personality maps warmth to a small speed adjustment. User animation settings and reduced-motion preferences take precedence without altering state, approvals, or errors.

The title bar subscribes to a native event carrying an opaque operation ID, source, session ID and phase. Runtime publishes its start only after validating and consuming the exact approval and committing the preparation record. Completion is emitted after commit. The Agent panel uses its current persisted proposals to identify the approval wait. Presence never grants access or executes an operation.
