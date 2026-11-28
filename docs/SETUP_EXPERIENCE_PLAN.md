# Simple settings, Advanced settings and Setup Wizard

The 0.9.0 experience uses the existing settings store, model discovery, Voice Engine, memory controls and workspace approval flow. The original design is retained below as planning evidence. The implementation uses four setup steps.

## Settings modes

Put a **Simple / Advanced** selector at the top of Settings and persist the choice in the existing settings store. Default to Simple on a clean profile. Change presentation independently of stored values. Keep search results navigable in both modes, with a visible link to Advanced for a matching advanced control.

| Area | Simple | Advanced |
| --- | --- | --- |
| Models | Current local provider, connection result and installed model selection | Endpoint details, context budget, tokenizer and resource diagnostics |
| Voice | Voice Engine opt-in, device availability, language and offline preview | Device selection, push-to-talk, VAD, offline artifact integrity and spoken reply preferences |
| Memory | Automatic memory toggle and link to Memory Core | Scope, pin and retrieval behavior, retention, verification, export and recovery tools |
| Appearance | Lexicon shape, animation setting and current Presence label | Animation speed and specific accessibility or reduced-resource controls |
| Workspaces and tools | Links to workspace, approvals, pending operations and recovery | Sandbox diagnostics, integrations and detailed per-tool inspection |
| Profile | Backup status and first-run help | Managed backup policy, integrity, diagnostic export and verified restore |

Put permissions, active-state feedback, recovery and exact-operation approvals at their point of use in either mode. Treat Settings mode as a presentation preference. Enforce access, exact approvals and existing budgets through the corresponding application boundaries.

## Setup Wizard

Offer **Open Setup Wizard** in Settings and one dismissible invitation from an empty Chat. A user can skip or resume it from Settings. Save each confirmed preference through the existing API. Persist only a versioned completion marker and last visited step in addition to normal settings.

| Step | Screen and decision | Recovery |
| --- | --- | --- |
| 1 | **Start with Chat**. Show the active profile type and a local data summary. Choose guided setup or open Chat. | If the app starts in recovery, show the existing recovery flow and link back to setup afterward. |
| 2 | **Connect a local model**. Read current provider configuration, probe the local endpoint on explicit retry, and list installed models with their observed readiness. | Distinguish server unreachable, connected with no model loaded, and model unavailable. Preserve setup progress and offer Skip. |
| 3 | **Choose memory behavior**. Offer opt-in automatic recall, explain the scope and how to inspect receipts. | Start with existing settings. A request to remember still works through its verified memory workflow. |
| 4 | **Try voice or skip**. Show the local helper, artifact and output voice availability. Preview offline speech with a single button. | Microphone permission opens only when the user chooses a supervised microphone test. Recognition failures link to retry, permissions or offline artifact details as applicable. |
| 5 | **Choose appearance**. Preview a Lexicon shape, honor system reduced motion and explain the Presence label. | Keep enough information visible when motion is off. Every status remains readable in text. |
| 6 | **Review and finish**. Summarize enabled capabilities and any incomplete prerequisites. Allow opening Chat, Settings or workspace selection. | Each unfinished section remains directly accessible after completing the wizard. Workspace registration and approvals use their existing explicit flows. |

## Delivery order and acceptance

1. Group the existing settings panels and introduce the persisted mode selector. Test that switching modes preserves every existing setting and permission, plus an accessibility walk-through at the minimum supported window size.
2. Implement the wizard shell with skip, resume, retry and restart persistence. Exercise configured and fresh profiles, offline mode and recovery from incomplete setup. Keep the app usable while probes run.
3. Wire status evidence for model, memory, voice and appearance. Verify that errors distinguish local provider, artifact, device and permission cases. A skipped step leaves its settings as the user last chose.
4. Run native smoke tests in a dedicated signed profile. Record allowed, denied and skipped mic paths separately. Include keyboard navigation, reduced motion, screen reader labeling and a narrow window. Keep performance and first-run completion metrics local and disclose only aggregate observations the operator authorizes.

## Implementation slices after 0.8.3

| Slice | Work | Acceptance |
| --- | --- | --- |
| Navigation | Introduce the existing-store presentation preference and group the current sidebar into primary work, workspace and tools, and a secondary Settings entry. Keep permission review, recovery and active errors reachable from either mode. | Existing and clean disposable profiles can reach every previous destination. The mode survives restart and preserves settings, permissions and navigation under narrow windows, keyboard use and VoiceOver. |
| Wizard shell | Add a versioned, resumable step marker. Use a single state reader with the existing settings APIs. Ship offline, skip and retry paths with the initial flow. | Fresh, upgraded and interrupted disposable profiles each open Chat and recover previously confirmed preferences. Focus returns to the current step after an error. |
| Provider and model detection | Check only configured or standard local endpoints. Show detected, reachable, installed, loaded and compatible as separate evidence; never start or unload another application during detection. | Offline provider, a reachable provider with no models, an installed but unloaded model and an incompatible model each have a distinct actionable state. |
| Hardware admission | Reuse the existing resource sample and provider's local estimate when available. Show observed pressure, RAM and context-dependent estimates with their confidence. Offer a smaller installed model as an explicit choice. | Under pressure or with unknown requirements the wizard gives a reason, and makes no model launch or download. |
| Optional dependencies | Use the existing verified artifact flow and consent UI. Show source, expected size, temporary storage, integrity and permission prompts before commitment. A cancelled or failed prepare can be retried, with the existing setup choice preserved. | A clean profile can skip dependencies, replay a failed verified fetch using a fixture, and launch with a valid artifact. A corrupt artifact is rejected. |
| Final native pass | Exercise normalized error messages for provider, permission, disk, missing model, recognition and restore failures. Confirm the sidebar stays legible and status remains readable in both modes. | Approved and denied mic paths, interrupted setup, signed isolated restart and screen-reader traversal have explicit evidence. |

## Shipped flow

A new profile sees a dismissible **Set up Continuum** invitation in empty Chat. The wizard opens Welcome, Local model, Optional features and Finish. The user checks for local providers on demand, chooses a detected model explicitly, and can leave optional memory and voice untouched. Progress, completion and invitation state are saved locally and resume through **Settings → Open Setup Wizard**.

**Simple** keeps Chat, history, basic Settings, model selection, a personal memory view and enabled voice controls. **Advanced** retains the complete existing navigation, tools, preferences and diagnostics. Both modes use the same data and enforce the existing approval and recovery boundaries. Setup selections and diagnostics do not install model runtimes or access the microphone. [Dependencies and installation](SETUP_DEPENDENCIES.md) · [Model recommendations](SETUP_MODEL_RECOMMENDATIONS.md) · [System Health](SYSTEM_HEALTH.md)
