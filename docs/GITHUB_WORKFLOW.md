# GitHub workflow

Continuum 0.2.1 Alpha is authorized for private publication under the verified GitHub account `Perrodevs`. The requested destination is `Perrodevs/Continuum`, with `main` as the default branch and `v0.2.1-alpha` pointing to the initial source commit. At preflight, the authenticated connector could not find a repository at that destination.

The first commit is limited to an explicit local inventory of application source, migrations, tests, dependency manifests and lockfiles, the app icon, and project documentation. The ignore rules exclude credentials, databases and sidecars, backups, diagnostic and recovery data, model files, and build output. Before pushing, confirm that authenticated GitHub metadata reports PRIVATE. Check the branch and tag against local Git after pushing.

The project’s local application data stays outside the repository. GitHub publishing does not start work on 0.3.0.

## Publication status

The first commit is `e757783a07ba83671ae0bcc8da62f725ddd789bc` on local `main`. The local `v0.2.1-alpha` tag resolves to that commit. Gitleaks found no matches in the reviewed staged tree or local history. After authenticating GitHub CLI as `Perrodevs`, the repository was created with private visibility. Authenticated GitHub metadata confirmed owner `Perrodevs`, visibility `private` and default branch `main`. The initial push published `main` and `v0.2.1-alpha` atomically. The GitHub API returned the same SHA for both refs immediately after that push. Subsequent documentation commits on `main` do not move the release tag. [Private repository](https://github.com/Perrodevs/Continuum)
