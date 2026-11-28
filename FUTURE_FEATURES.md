# Future capabilities and research

The current implementation and its evidence are listed in [Project state](PROJECT_STATE.md). This document records design direction.

## Ideas to validate after 1.0

| Priority | Idea | First version and success check |
| --- | --- | --- |
| 1 | **Interactive first-run demo** | Give new users a short guided tour with fictional examples of visual explanations, memory and Agent review. The tour runs without a downloaded model. Ask first-time users to find and finish it without coaching. Show which examples are prerecorded demonstrations. |
| 2 | **Study mode and visual lessons** | Let users turn an explanation into a step-by-step diagram and a short quiz, with keyboard navigation and PNG export. Start with a small set of original examples and verify that a user can follow the steps and share a result. |
| 3 | **Memory used in this answer** | Show which saved facts were included, their source and scope. Link to review, correction or removal. Test that unrelated projects and private facts stay out of a shared view. |
| 4 | **Project recipes with evidence** | Offer one repeatable flow that reads a project, proposes a change and runs an approved offline test. Show the diff, approval, test result and checkpoint together. Start with one local project recipe before adding read-only GitHub and MCP integrations. |
| 5 | **Telegram progress notifications** | Build on the existing companion after its live test. Send only an opt-in status update for a selected run, with local revocation and no project contents. Verify delivery, revocation and restart behavior. |

## Persistent Intelligence

Build a stable user-configured identity and long-term personal and per-project memory. Record durable facts, updateable preferences, transient details, confidential material, and material that must be excluded. Keep source references, decisions, and verified evidence. Detect conflicting facts and let users inspect or resolve them. Replace superseded facts with source-linked revisions. After deletion, use retirement evidence to block recreation from retained conversation history and handle explicit re-creation under the applicable policy.

**Remembering information and being allowed to share it are independent properties.** Recall, project export, synchronization and third-party disclosure each need scope checks. Explain deletion and retained conversations, historical backups and external copies separately. Test every boundary with fictional information and independent expected results. [Automatic memory](docs/AUTOMATIC_MEMORY_ENGINE.md) · [Memory privacy](docs/MEMORY_PRIVACY.md)

## Agent ecosystem

| Role | Bounded responsibility |
| --- | --- |
| Architect | Propose design and acceptance criteria. |
| Developer | Propose exact changes in the approved workspace. |
| Tester | Request appropriate checks and attach actual results. |
| Reviewer | Compare evidence with requirements and reviewed file versions. |
| Researcher | Gather scoped source evidence through authorized tools. |
| Security Auditor | Review permission boundaries, data flow and defensive test evidence. |
| Coordinator | Schedule eligible work, reconcile handoffs and preserve checkpoints. |

Goal Mode already has four sequential advisory stages. Future delegation uses typed tasks, prerequisite completion, scoped evidence and one owner for each write. Revocation, approval, retries, cancellation and checkpoints remain centrally enforced. Benchmark memory and recovery before considering parallel role execution. [Goal Mode](docs/GOAL_MODE.md) · [Orchestration](docs/AGENT_ORCHESTRATION.md)

## Model intelligence

Current local adapters cover LM Studio, Ollama and numeric loopback OpenAI-compatible endpoints. Investigate direct llama.cpp and MLX support and separately qualified external OpenAI, Anthropic, Gemini and compatible providers. A provider is eligible only with compatible capabilities, endpoint authorization, effective context limits and resource admission. Prefer a manual override, disclose why fallback was selected, and require external prompt-sharing consent before a local task crosses that boundary. Preserve separately reported token counts and local estimates.

Add installed/loaded model management, download sizes and consent, measurement of RAM and token counts, and reproducible comparison. Test unload and admission before automatic loading. Existing Genesis evidence defines historical workloads and limits. [Routing](docs/MODEL_ROUTING.md) · [Resource management](docs/RESOURCE_MANAGEMENT.md) · [Genesis](docs/GENESIS.md)

Evaluate hardware detection and recommendations with a recorded hardware profile, free memory and swap, model footprint, time to first token and tokens per second. Tintero is a research candidate. Establish what it is, what it requires, and how it affects privacy and resource admission before any implementation commitment.

## Tools, automation and experience

Plan approved file analysis, document creation, project management, isolated code execution, authorized navigation, scheduled tasks, reminders, workflows and service calls. Integrate them through the existing permission and journal boundaries. Notifications, scheduled runs and external mutations need cancellable, bounded execution and durable evidence.

Consider specialized MCP tools such as an INE connector after transport, endpoint authority and documented data scopes pass review. Treat test generation and project builds as supervised Agent capabilities with independent verification and measured resource limits.

Keep everyday Chat and history visible in Simple. Keep Agent, model controls, memory, integrations and diagnostics discoverable in Advanced. Start newcomers with the resumable Setup Wizard, clear provider and model status, and honest hardware and download guidance. Explore a distinct ASCII-inspired presence for actual activity. Treat Voice as an independently gated opt-in experience.

## Research products

| Initiative | First question |
| --- | --- |
| Continuum Mobile | Which local profile functions and authorization flows fit a companion client? |
| Continuum Cloud | Can opt-in sync preserve scope, conflict handling and deletion without centralizing unnecessary data? |
| Continuum Companion | Which external surfaces can show status or accept explicitly scoped requests safely? |
| Continuum Browser | How can read and action permissions reflect the exact page, account and intended effects? |
| Continuum Developer | Which development workflows merit dedicated UI after native Agent verification is dependable? |
| Continuum Knowledge | How can source-backed personal knowledge remain searchable and independently revocable? |
| Continuum Automation | Which workflows can remain bounded, inspectable and cancellable during background scheduling? |
| Continuum API | Which stable capabilities can third-party clients access with versioned, revocable grants? |

These initiatives may share infrastructure when their dependencies are proven. Orbit Pets, Memory Galaxy, cross-platform distribution and Genesis follow-up experiments remain separately scoped.
