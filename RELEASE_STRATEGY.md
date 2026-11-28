# Continuum release strategy

**Current assessment · 0.9.5 Alpha has open release gates.** Use the [acceptance matrix](docs/RELEASE_READINESS.md) to evaluate readiness. Keep a release candidate and a stable 1.0 publication as separate user decisions.

## Release scope

- **Critical.** Clean installation and first local reply, scoped memory and deletion behavior, exact approval and verification for included Agent features, database upgrade and backup restoration, safe restart, resource admission, and documented platform and privacy boundaries.
- **Important.** Spoken and keyboard accessibility, readable onboarding and diagnostics, usable provider failure recovery, and responsiveness on a representative Apple Silicon Mac. Accessibility for critical flows is a release gate.
- **Optional.** Authenticated GitHub, experimental orchestration and benchmarks, additional providers, and optional Voice. Keep Voice disabled in the current build. If a candidate includes Voice, physical capture, bilingual editing, permission denial and recovery, playback, cancellation and cleanup become required for that feature.

## Acceptance sequence

1. Freeze a candidate commit and record the tree, schema, platform, provider configuration, feature flags and known limitations. Run secret scanning, formatting, strict Clippy, frontend and Rust suites. Run the guest suite with verified pinned artifacts and one guest at a time.
2. Start with a new disposable native profile. Validate provider selection and the first reply, draft isolation, scoped fictional memory, exact Agent edits and offline command evidence. Exercise failure, expiry, revocation, and restart without automatic replay. Check spoken VoiceOver, narrow layout, and focus in critical dialogs.
3. Run migrations and restoration against disposable databases with verified backup. Measure time to start and reach first reply, memory and swap, idle cost, cancellation and cleanup. Record model and VM configurations with each measurement.
4. Build approved Apple Silicon artifacts with the correct application and helper entitlements. Supply the full reviewed SHA to the release script and check the commit stored in the signed app along with the artifact digest. Require an authorized Developer ID, notarization and stapling, then check Gatekeeper and a clean install on each supported macOS baseline. The bundle declares macOS 13.0. Clean installation on the declared minimum remains unverified.
5. Review README, installation, troubleshooting, privacy and changelog against the candidate behavior. Document which optional features are unavailable. Preserve historical reports and archive only sanitized evidence.
6. Tell the owner before changing any version number. Request the owner's release decision after all critical gates pass. Keep the approved digest, commit, packaging evidence and rollback instructions together. Changes to privacy policy, signing authorization, publication or repository visibility require their own decision.

## Distribution and rollback

Use isolated validation bundles and protect the normal profile. Verify upgrades with copies of existing schema versions. An older binary may be incompatible with a newer schema. Plan any downgrade around a verified pre-upgrade backup and explicitly reviewed restoration. Preserve user data, main, stable tags and Genesis evidence. Keep branches private and keep credentials, models and test profiles outside tracked artifacts.

[Installation](docs/INSTALLATION.md) · [Packaging and signing](docs/MACOS_DISTRIBUTION.md) · [Backup and restore](docs/BACKUP_RESTORE.md) · [Git workflow](docs/GITHUB_WORKFLOW.md)
