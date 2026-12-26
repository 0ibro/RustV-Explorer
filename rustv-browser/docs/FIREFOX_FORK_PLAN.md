# Firefox fork plan

RustV Browser is intended to remain a Firefox-derived browser: retain Gecko, Firefox's existing UX, branding assets where permitted, and web compatibility. This first package is a standalone Rust prototype, not a complete Firefox fork and not an installable browser.

## Why this starts as a separate crate

Firefox is a large C++/Rust codebase with its own build system (mach), generated interfaces, process model and release engineering. Replacing the UI or Gecko subsystems wholesale before measuring the existing implementation would risk regressions and would not automatically reduce memory use.

This first crate defines a narrow, testable C ABI for a future tab-discard policy. It does not unload tabs itself. Gecko must call it from a suitable tab lifecycle integration point, after native safety checks and after session restore state is persisted.

## Planned integration sequence

1. Keep the upstream Firefox UI and Gecko unchanged.
2. Build and test this crate independently on Windows x64.
3. Add the crate to the Firefox source tree and expose it through a Gecko-owned wrapper. The wrapper remains responsible for page lifecycle, session restore, before-unload prompts, media, downloads and process coordination.
4. Add telemetry / local test instrumentation and compare memory use against an unmodified Firefox build on the same machine and workload.
5. Only retain changes that demonstrate a repeatable improvement without breaking web compatibility, accessibility, security or session restore.

## Build the Rust component

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --all-targets
cargo build -p rustv-memory-policy --release
```

On Windows, the C ABI library is emitted as `rustv_memory_policy.dll` and the static library as `rustv_memory_policy.lib` under `target/release`. The matching header is `rustv-core/include/rustv_memory_policy.h`.

## Firefox source

The Firefox source is maintained by Mozilla and is deliberately not copied into this small starter archive. Work from Mozilla's official source and build instructions, and keep upstream history intact when creating a fork:

- https://github.com/mozilla-firefox/firefox
- https://firefox-source-docs.mozilla.org/setup/windows_build.html

Do not replace Gecko's existing decisions with this prototype until the Gecko integration and tests have been reviewed.
