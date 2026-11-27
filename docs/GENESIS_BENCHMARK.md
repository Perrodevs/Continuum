# Genesis Benchmark v1

The fixture catalog freezes 30 tasks with SHA-256 seals. The 25 development tasks include 8 surgical edits, 6 compiler corrections, 6 behavioral exercises and 5 test-generation tasks. The last 5 are held out. Python, JavaScript and TypeScript use the existing offline command profiles. The benchmark supervisor runs in a dedicated development test worker. Open **Genesis Benchmark** in the desktop sidebar to inspect or export actual checkpoint evidence and pause or allow worker dispatch at a boundary.

## Reproduce a development cell

1. Set up the verified Apple Virtualization runtime assets using [Sandbox setup](SANDBOX_SETUP.md).
2. Use a disposable benchmark run directory. Use the application's separate `benchmarks` data subdirectory if the native inspector should see the run. Keep all resulting SQLite files out of Git.
3. Load an already installed local model in LM Studio with exactly 8,192 context tokens and one parallel request. Verify the loaded alias and hash the ordered weight files to record revision provenance. Keep one benchmark worker.
4. Set the variables below and start the supervisor. For an edit candidate, it prints a diff and a key of the form `C01:hash_bound:SHA256`.
5. Inspect the diff and exact fixture commands. Relaunch with `CONTINUUM_BENCH_APPROVE` set to the exact key for the reviewed candidate. The runner reconstructs the same disposable files, verifies the digest, creates the normal agent proposal and approvals, and executes the fixed commands in the offline guest. Multiple already reviewed keys can be comma separated. Repeat on `retry_ready` within the correction budget, with a fresh review for any new hash.
6. Reopen with the same run configuration to inspect receipts. Terminal cells do not replay. An interrupted generation or verification cell requires review. It is not restarted automatically. Use the report exporter after the final worker pass.

```sh
export CONTINUUM_BENCH_DIR=/absolute/path/to/a/disposable/benchmarks
export CONTINUUM_RUNTIME_DATA=/absolute/path/to/the/profile/with/sandbox-artifacts
export CONTINUUM_BENCH_RUN=local-run-001
export CONTINUUM_LM_MODEL=local-loaded-alias
export CONTINUUM_BENCH_MODEL_REVISION=local-weight-revision
export CONTINUUM_BENCH_WEIGHTS_SHA256=your-64-hex-weight-manifest-digest
export CONTINUUM_BENCH_TASKS=C01
export CONTINUUM_BENCH_VARIANTS=anchored,hash_bound
cargo test --locked --manifest-path src-tauri/Cargo.toml live_genesis_benchmark -- --ignored --nocapture 2>&1 | tee benchmark.log
python3 tools/genesis/export-report.py benchmark.log benchmark-report
```

A benchmark run stores only synthetic fixture evidence in its separate SQLite database. The main app schema stays 012. The worker is a developer workflow and the native inspector does not issue file or command approvals. [Methodology](GENESIS_BENCHMARK_METHODOLOGY.md) · [A/B results](SURGICAL_EDIT_COMPARISON.md)
