# Continuum 0.9.3 Alpha · Final validation evidence

**NOT READY for 1.0 RC.** The independently executable work is complete in this pass. Physical Voice, spoken VoiceOver, and Apple Developer ID distribution and installation remain open. Authenticated GitHub is optional and stays blocked.

## Independent reviews and dispositions

| Review | Finding and evidence |
| --- | --- |
| Security and permissions | An expired tool was already blocked at dispatch. The durable state now settles the tool and journal together and preserves the expired UI reason. The existing reference test confirms that expiry never starts a journal item or changes the fixture counter. The Ollama, workspace read, Keychain scope, redaction and MCP boundary tests passed. A custom compatible endpoint still requires independent trust. |
| Reliability and data integrity | A running guest could leave a misleading clean shutdown checkpoint. The shutdown now uses the existing durable safe boundary. AutoCompact now compares tasks, tool references and goal state before reusing a revision. Independent review reproduced repeated backup steps without progress under an external SQLite writer. The copy now bounds stalls on actual forward progress. |
| Voice and accessibility | A hold-button release could stop an unrelated click-started capture. Stops now identify the specific request and pointer. Retry enters Preparing and a deliberate Stop returns focus to the review editor if the user stayed in the panel. Agent approval, apply, request changes and rejection preserve the review focus. The physical and spoken limits below still apply. |
| Distribution | The app and nested audio and embedded VM helpers must be checked separately. The local script verifies the exact VM payload, arm64, Hardened Runtime and entitlements, packages in a clean local staging directory and verifies the mounted image. Apple submission is separate and requires the exact reviewed digest and an authorized profile. |

## Agent acceptance

Independent read-only review of the 0.9.2 validation profile recovered plan checkpoint **3**, published file checkpoint **5**, the cancelled and completed command receipts, and one guest journal record. The original marker bytes lacked the LF and the old test accepted that case because it stripped whitespace. The previous report and fixture were preserved.

The new verification fixture compares bytes. It uses the established file proposal, write grant, exact approval and offline runtime. An invalid digest, application without approval and reuse of the file and command approvals were rejected. With the LF missing, the real guest ran one unittest and failed with exit **1**. With the exact bytes, one test passed with exit **0**. Both runs verified cleanup. Reopening each disposable database preserved original receipts and checkpoints and did not replay operations. The initial test harness expected a verified passing-test count on a failed command and had to be corrected. The negative control now reads the failed unittest count from the captured output while the trusted passing-count field stays unset. Existing native cancellation/snapshot coverage and baseline receipts were reviewed separately from the new fixture.

## Automated and native results

- **192 default Rust and 27 frontend tests passed.** The **10 existing guest scenarios passed** in their run and the new exact-output guest regression passed after the assertion correction. The latter exercised two real isolated executions. Formatting, strict Clippy and Gitleaks passed.
- Five opt-in checks passed, including LM Studio Chat, the Ollama and compatible adapters on a temporary local-only daemon, bilingual synthetic recognition, local speech PCM and synthetic speech-to-Chat-to-PCM. Ollama and its compatible route reached the test output limit in the first response and preserved the incomplete diagnostic. These results establish streaming, cancellation where exercised and recovery in the controlled harness.
- The signed **Continuum Release Validation** window opened with a new profile. Setup exposed and focused its headings with keyboard navigation, selected a discovered local model, and completed in Simple. Switching to Advanced retained focus on the mode selector. A fictional explicit memory showed its receipt and conversation. Blank-title validation appeared within the dialog and Escape restored focus. Voice Mode focused its semantic heading and exposed Start recording. The microphone remained undetermined and automatic sending and playback were off. Spoken VoiceOver, physical input, and audible playback await operator evidence.
- GitHub showed authorization required with the repository unset. Loopback and synthetic tests covered protocol, credentials scope, expiration, denial and redaction. No live REST/MCP credential was used. The exact disposable repository is to be chosen only if the operator opts in.
- Native SQLite reported schema **015**, quick integrity OK and no foreign-key rows. The normal-profile inode, sizes and modification metadata matched the saved baseline without opening its database.

## Distribution result

Production and validation builds passed strict local signing checks and the guarded launcher rejected the production identifier. The arm64 development DMG was staged and verified read-only outside Git. It is **11,553,810 bytes**, SHA-256 `017061818282e5dfbc5ada5393ebc5018b23f162f3fac18c06b18494f4a48b02`. Gatekeeper rejected ad hoc production signing and system policy reported the missing notary ticket. There is no valid Developer ID Application identity on this Mac. Developer ID signing, Apple's response, stapling, normal TCC on the release identity, and clean installation on representative hardware require separate acceptance.

[Manual checklist](../FINAL_USER_VALIDATION_CHECKLIST.md) · [Release gates](RELEASE_READINESS.md) · [Packaging](MACOS_DISTRIBUTION.md) · [Measurements](PERFORMANCE.md)
