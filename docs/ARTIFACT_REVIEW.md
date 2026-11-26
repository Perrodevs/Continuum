# Artifact review

Guest artifact export is disabled in this milestone. The VM has no shared directory or writable host mount. Imported workspace files are read-only in the guest. The runtime captures bounded stdout and stderr as untrusted text and supports copying that text from Terminal.

A later reviewed export path must enforce explicit file selection, bounded text formats, path and hash validation, link rejection and provenance for the operation and snapshot. Writing a reviewed artifact to the workspace must use Continuum's existing diff and conflict checks and a fresh approval. Genesis remains gated on that path and native verification.
