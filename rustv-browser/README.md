# RustV Browser — Firefox-based Rust development

**Goal:** keep the familiar Firefox interface and Gecko web engine, while introducing Rust implementations for suitable components and measuring whether they improve memory use or performance.

## What this first source package contains

- `rustv-core`: a small Rust memory-policy library with a stable C ABI.
- Unit tests for idle-tab policy and protected-tab cases.
- A C header for a future Gecko-side wrapper.
- A staged Firefox integration plan.

## Important status

This is **not yet a complete Firefox fork**, not a rebranded Firefox installer, and not a patch already wired into Gecko. The memory-policy crate currently builds and tests independently. Firefox must explicitly call its C ABI from Gecko before it can affect real tabs. The original Firefox UI and logo are not included or modified in this package.

The project does not promise a RAM reduction yet. A Rust rewrite can use more, less or the same memory; only controlled tests can show the result.

## Requirements

- Windows 11 x64 (development target)
- Rust stable toolchain
- MSVC C++ Build Tools are needed later for a full Firefox build, not for the standalone Rust core

## Test locally

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --all-targets
cargo build -p rustv-memory-policy --release
```

## GitHub Actions

The workflow is stored separately at `.github/workflows/rustv-browser.yml`, outside the source archive as requested. It validates this Rust component on Windows and Linux and uploads the Windows DLL/header as an artifact. It does **not** compile all of Firefox yet.

## License

The project-specific source package is offered under Mozilla Public License 2.0. Any future Firefox-derived distribution must also comply with Mozilla's upstream licensing, trademark and branding requirements.
