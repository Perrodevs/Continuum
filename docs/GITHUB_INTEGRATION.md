# GitHub read-only integration

1. In GitHub's [fine-grained token settings](https://github.com/settings/personal-access-tokens/new), select the intended repository only, choose a short expiration, and grant **Contents: Read**. Metadata is included by GitHub. Complete any organization approval required by your account.
2. In Continuum, open **Plugin Manager → GitHub**, enter `owner/repository` and choose REST or Official GitHub MCP. Choose **Authorize with Keychain** and enter the token directly in the native dialog. Each transport is a separate credential scope.
3. Select **Test and connect**. Once connected, ask Continuum to inspect the repository's branches and recent activity, or choose a connected GitHub tool via `@`. Review the repository scope and individually approve a read or explicitly allow that exact read for up to ten minutes.

| Transport | Exact destination | Operations |
| --- | --- | --- |
| GitHub REST | `https://api.github.com` | Repository metadata, first 12 branches, and first 12 recent commits from the default branch. The application sends GET requests and projects bounded response fields. |
| Official GitHub MCP | `https://api.githubcopilot.com/mcp/x/repos/readonly` | Discovered `list_branches` and/or `list_commits`. The connector fixes owner, repo and page size using its built-in argument rules, regardless of third-party annotations. |

Continuum offers no write actions. Other repositories, paths and endpoints cannot be supplied in tool arguments. Repository file text, issues, pull requests, account name and account-wide repository discovery are outside this profile. GitHub's authorization and repository policies still apply. Account authorization is required for private repository validation. No real account is connected in Validation 002.

[GitHub token scope and expiry](https://docs.github.com/en/authentication/keeping-your-account-and-data-secure/managing-your-personal-access-tokens) · [GitHub REST branches](https://docs.github.com/en/rest/branches/branches) · [GitHub REST commits](https://docs.github.com/en/rest/commits/commits) · [Official MCP read-only endpoint](https://github.com/github/github-mcp-server/blob/main/docs/remote-server.md#remote-mcp-toolsets)
