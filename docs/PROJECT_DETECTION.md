# Project detection

Terminal recommends profiles from bounded, read-only workspace inventory. Python uses `pyproject.toml` or `requirements.txt`, JavaScript uses `package.json`, TypeScript uses `tsconfig.json`, and Rust uses `Cargo.toml` or `Cargo.lock`. README and test directories are supplementary evidence. Multiple matches remain visible for mixed projects.

The existing permission, workspace identity, gitignore and sensitive-path rules apply. Recommendations do not install dependencies, select files, grant permission or start a command. Marker files are treated as untrusted project data.
