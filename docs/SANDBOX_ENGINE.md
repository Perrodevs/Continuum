# Sandbox Engine · 0.3.2 Alpha

**Status: partial.** Direct Apple Virtualization is the selected candidate. The app reports setup required when its read-only host probe detects support. It never reports Ready. The standalone development tool supports a configuration probe, native boot/stop checks and fixed guest diagnostics using the verified Alpine artifacts. The tool is separate from the app execution path.

The current app prepares an in-memory copy of the exact reviewed workspace inputs and binds the copy to its resource profile. Diagnostics can discard the copy and update the limits. Command execution supports a fixed offline guest profile. The reviewed report workflow supports bounded text. Direct guest file export is disabled.

The runtime records approval, preparation, startup, running, stopping and the command outcome. Development defaults are 1 vCPU, 1024 MiB assigned RAM, 30 seconds, 64 KiB output and one prepared copy. This guest has no virtual disk and uses 8 MiB of writable temporary storage.

## Real guest diagnostics

The signed developer helper started and stopped Alpine 3.24.4 ARM64. Selecting each fixture uses a fixed diagnostic mode, without a shell or arbitrary command IPC. The helper ran pinned input bytes, real stdout/stderr, nonzero exit collection, cancellation, timeout and output limit. The native app still reports setup required for its execution path. Initializing in the app, exporting artifacts and recovery of a production guest remain pending.

## Integrated Apple Virtualization

The app can launch its embedded entitled helper on macOS arm64 with the matching Alpine inputs. The guest has no host mount or external network device. One approved unittest command may run at a time. [Runtime Integration](RUNTIME_INTEGRATION.md)

## Runtime Expansion

Sandbox Manager displays Python, JavaScript and TypeScript profiles and can disable profiles and recheck immutable inputs. One guest remains the maximum. [Profiles](RUNTIME_PROFILES.md)
