# Sandbox Engine · 0.3.2 Alpha

**Status: partial.** Direct Apple Virtualization is the selected candidate. The app reports setup required when its read-only host probe detects support. It never reports Ready. The standalone development tool supports a configuration probe and a native boot-smoke operation for explicitly supplied, pinned boot artifacts. The operation is outside the app and unavailable until compatible artifacts have been approved and obtained.

The current app prepares an in-memory copy of the exact reviewed workspace inputs and binds the copy to its resource profile. Diagnostics can discard the copy and update the limits. Command execution and artifact export are disabled.

Future operational transitions are Initializing → Verifying isolation → Ready → Running, with Cancelling, Stopping, Cleaning up, Destroyed and Failed as appropriate to verified backend events. The current application reports only Setup required or Unavailable. Development defaults are 1 vCPU, 1024 MiB RAM, 1024 MiB disk budget, 30 seconds, 64 KiB output and one prepared copy. These values are policy, not measured guest allocation.
