# Long-session stress testing

Run from the project directory:

```sh
cargo test --locked --manifest-path src-tauri/Cargo.toml long_sessions_remain_bounded_and_recoverable -- --nocapture
```

The isolated fixture inserts 1,000 and then 10,000 synthetic messages, builds 2,500 project memories, adds 100 from four threads, exercises repeated compaction and 12 model selections, and reconstructs prompts at 4,096, 131,072 and 262,144 token limits. It creates a validated backup, releases the connection and reopens the database. It verifies kept messages, successful concurrent commits, checkpoint counts and the hard budget. Related fault tests cover transactional migration and compaction failures, reference corruption, a tampered backup, interrupted journal entries, and a physically damaged primary.

| Sample, macOS arm64 debug test | Result |
| --- | ---: |
| 1,000 messages, cold / warm reconstruct | 9.60 / 7.68 ms |
| 10,000 messages, cold / warm reconstruct | 50.22 / 37.53 ms |
| 2,500 records, ranked retrieval | 1.72 ms |
| Sample fallback tokenizer, cold / warm | 26.25 / 8.92 µs |
| Database at 1,000 / 10,000 messages | 1,024,000 / 2,416,640 bytes |
| Backup creation / database reopen | 87.30 / 16.73 ms |

One local run, with synthetic records and no inference time. Database size is logical SQLite page allocation, excluding the WAL. Measurements are not a percentile, real-world inference latency, or an end-to-end UI responsiveness benchmark.
