# Contributing to Continuum

Continuum is currently private. Use a clone granted to your account and a feature branch from the agreed baseline. Read the [project state](PROJECT_STATE.md), [architecture](ARCHITECTURE.md), and [working agreements](AGENTS.md) before changing behavior.

## Local development

Use an Apple Silicon Mac with Xcode command-line tools, stable Rust and the Node version documented in the README. Install locked dependencies with `npm ci`. Build the frontend with `npm run build` and follow the dedicated profile instructions for native validation. Local provider and guest fixtures are optional for ordinary development and required for affected integration acceptance. [Build instructions](README.md#develop-on-macos) · [Native profile setup](docs/INSTALLATION.md)

## Changes and evidence

1. Keep permissions, credentials and persistence in Rust. Maintain typed IPC and use migrations for durable schema changes.
2. Reproduce a defect in a disposable profile or workspace. Add a regression for the exact failure when changing behavior.
3. Run the affected tests and record the platform, build, result and coverage limits. Never direct tests at the normal profile.
4. Keep branches and commits focused. Review the diff and scan for secrets. Exclude logs, databases, personal screenshots, models and credentials.
5. Update the owning documentation and changelog. If asked to submit a private PR, include reproduction, risk and evidence and request independent review.

[Testing strategy](docs/TESTING.md) · [Security](docs/SECURITY.md) · [Git workflow](docs/GITHUB_WORKFLOW.md) · [Release strategy](RELEASE_STRATEGY.md)
