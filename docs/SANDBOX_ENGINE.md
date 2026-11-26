# Sandbox Engine · 0.3.2 Alpha

**Status: partial.** Direct Apple Virtualization is the selected candidate. The app reports setup required when its read-only host probe detects support. It never reports Ready. The standalone development tool supports a configuration probe, native boot/stop checks and fixed guest diagnostics using the verified Alpine artifacts. The tool is separate from the app execution path.

The current app prepares an in-memory copy of the exact reviewed workspace inputs and binds the copy to its resource profile. Diagnostics can discard the copy and update the limits. Command execution and artifact export are disabled.

Future operational transitions are Initializing → Verifying isolation → Ready → Running, with Cancelling, Stopping, Cleaning up, Destroyed and Failed as appropriate to verified backend events. The current application reports only Setup required or Unavailable. Development defaults are 1 vCPU, 1024 MiB RAM, 1024 MiB disk budget, 30 seconds, 64 KiB output and one prepared copy. These values are policy, not measured guest allocation.

## Real guest diagnostics

The signed developer helper started and stopped Alpine 3.24.4 ARM64. Selecting each fixture uses a fixed diagnostic mode, without a shell or arbitrary command IPC. The helper ran pinned input bytes, real stdout/stderr, nonzero exit collection, cancellation, timeout and output limit. The native app still reports setup required for its execution path. Initializing in the app, exporting artifacts and recovery of a production guest remain pending.
