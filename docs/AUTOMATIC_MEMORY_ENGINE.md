# Automatic Memory Engine

Continuum 0.8.1 Alpha extends the existing Working, Session, Project, Long-Term and Recovery layers. SQLite remains authoritative. FTS5 locates eligible records. The optional embedding path is confined to approved project context and skips credential-like inputs. Personal recall uses local FTS and small deterministic lookups.

## Turn processing

1. Recognize supported English or Spanish remember and forget instructions before model inference or project tool routing. Personal commands can run without a selected model or approved workspace.
2. When automatic memory is enabled, evaluate new user messages for durable assertions. Supported patterns include identity, lasting goals, preferences, instructions and clearly labeled facts in approved project Chat. Assistant text, hypotheses and temporary turns are outside this path.
3. Reject credential-like content and validate scope. Project Chat requires workspace read approval and stops sending project context after revocation.
4. Deduplicate exact normalized text. A clear update to a supported preference replaces the current content on its stable record ID. Historical text stays inspectable under revisions. Ambiguous updates ask the user to clarify.
5. Commit the record and receipt together. The receipt identifies the source conversation and user message, the action, the origin and its timestamp. An explicit command commits the result message alongside the operation. A failed memory write returns a failure without a success receipt.

For selected durable cues outside the deterministic rules, the existing configured loopback model can classify one source quotation. A schema and exact quotation check reject additions and invented evidence. The separate 12-second request has a bounded context and reserved output. Eligible results enter Memory Core as **Needs review** and stay outside recall. This classifier is optional and only runs while automatic memory is active.

## Controls

- **Memory Core** has the opt-in toggle, a per-record local context permission, source and receipt inspection, editing, deletion and revisions.
- `Recuerda que soy el creador de un proyecto ficticio.` and `Remember that I am the creator of a fictional project.` take the direct local path.
- `Recuerda para este proyecto: …` and `Remember for this project: …` target the currently approved project. Deictic requests reuse only a supported previous user assertion and otherwise ask for the fact.
- `Olvida #42` and `Forget #42` target a single personal record. A request to forget the previous preference applies only when there is one unambiguous record. Regeneration does not repeat memory commands.
- The original Chat history remains available after memory deletion. Source messages are a separate retention surface.

The first version supports bounded patterns and exact-source review. It does not interpret every phrase, reconcile arbitrary topics or infer project authority from a name. Application receipts are the confirmation surface. A model's free-form wording cannot create a receipt. [Validation](MEMORY_VALIDATION_002.md) · [Privacy](MEMORY_PRIVACY.md)
