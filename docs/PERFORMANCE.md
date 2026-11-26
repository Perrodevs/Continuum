# Performance

Measurements use a Mac17,9 with Apple silicon and 24 GiB RAM, local providers and disposable workspaces. Rust test timings are from debug builds and are individual observations. The prior release was not benchmarked on the identical grouped workload.

- Qwen3.5 9B two-file calculator planning took about 7.9 seconds in one run.
- Two small diff previews took about 0.12 ms and coordinated publication including durable database and filesystem updates took about 73 ms.
- Opening the interrupted fixture database and reviewing the targets took about 158 ms.
- The synthetic 10,000-message context fixture reconstructed in about 49 ms cold and 37 ms with the cached path. Its data file was about 2.5 MB.
- Terminal throughput and guest resource use are unavailable because the command backend is disabled.

On the final source a successful grouped Qwen planning call took 6.77 seconds. A separate request took 15.52 seconds and omitted the required unittest implementation. Five repeated warm Chat requests took 113–147 ms each.

## Sandbox Engine

On Mac17,9 with 24 GiB RAM, a single one-file, in-memory snapshot with journal writes took about 0.33 ms in a Rust debug fixture. The standalone native probe took 0.12 s wall clock and about 9.5 MiB maximum RSS. The probe allocates no guest; launch, terminal, command, guest memory and cleanup performance are unmeasured.
