# Artifact review

Terminal can create a standalone execution report as JSON, Markdown or plain text. The report comes from the durable execution record and contains the profile, operation and journal IDs, timestamp, state, exit code, reported tests and bounded output excerpts. The guest has no host mount. Direct extraction of arbitrary guest files remains disabled.

Choose a format to request a preview. Continuum displays an exact creation diff, a generated root-level report filename and the SHA-256 digest. The backend validates the current workspace identity and write permission, formats untrusted output as escaped data, and binds the decision to the execution, destination and bytes. Approving creation uses the existing exclusive staging and hash verification. It fails if a file or link occupies the destination. Publication is recorded in the Operation Journal. Interrupted publication requires review and is never replayed.

Markdown reports put the text in an indented code block to avoid rendering guest content as Markdown directives or raw HTML. Reports are bounded to 20 KiB. Credential-pattern redaction and rejection remain best-effort. Review the diff before publishing.
