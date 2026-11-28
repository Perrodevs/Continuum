# GitHub workflow

Keep the default branch `main` current with reviewed, verified source after owner authorization. Confirm the destination and private visibility, inspect the incoming history and tracked files, run Gitleaks and tests, and verify the remote commit and stable tag afterward. Publish candidate or release artifacts only under separate authorization. Prefer a fast-forward when the reviewed history already descends from remote `main`.

## Historical publication

Continuum 0.2.1 Alpha is authorized for private publication under the verified GitHub account `Perrodevs`. The requested destination is `Perrodevs/Continuum`, with `main` as the default branch and `v0.2.1-alpha` pointing to the initial source commit. At preflight, the authenticated connector could not find a repository at that destination.

The first commit is limited to an explicit local inventory of application source, migrations, tests, dependency manifests and lockfiles, the app icon, and project documentation. The ignore rules exclude credentials, databases and sidecars, backups, diagnostic and recovery data, model files, and build output. Before pushing, confirm that authenticated GitHub metadata reports PRIVATE. Check the branch and tag against local Git after pushing.

The project’s local application data stays outside the repository. GitHub publishing does not start work on 0.3.0.

## Publication status

The first commit is `e757783a07ba83671ae0bcc8da62f725ddd789bc` on local `main`. The local `v0.2.1-alpha` tag resolves to that commit. Gitleaks found no matches in the reviewed staged tree or local history. After authenticating GitHub CLI as `Perrodevs`, the repository was created with private visibility. Authenticated GitHub metadata confirmed owner `Perrodevs`, visibility `private` and default branch `main`. The initial push published `main` and `v0.2.1-alpha` atomically. The GitHub API returned the same SHA for both refs immediately after that push. Subsequent documentation commits on `main` do not move the release tag. [Private repository](https://github.com/Perrodevs/Continuum)

## Agent Core development

The 0.3.0 Alpha changes are prepared locally on `feature/agent-core` against the verified private GitHub repository. Preserve `v0.2.1-alpha` and `main`. Review the staged inventory and run Gitleaks before committing. Push, merge, tags and releases require separate authorization. Application data and generated test workspaces stay outside Git.

Authenticated verification showed private visibility, `main` at `a9f2292a36cbaea06e8de826ad18e7749b0b5a03` and `v0.2.1-alpha` at `e757783a07ba83671ae0bcc8da62f725ddd789bc`. The source commit for Agent Core is `153036a35b53a0a5d441c493e99e5c6c3a16f362` on the local feature branch. The remote has no `feature/agent-core` branch.

## Execution Engine baseline

The authorized re-sync of `feature/agent-core` reported up to date and GitHub confirmed the existing two Agent Core commits. The stable tag and main commit were checked before branching. `feature/execution-engine` is local. Publishing the new branch, merging or creating a tag requires separate authorization.
