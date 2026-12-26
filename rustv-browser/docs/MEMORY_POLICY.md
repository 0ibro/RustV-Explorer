# Rust memory-policy prototype

Default behavior:

- Active, pinned, audible, media-playing, downloading, dirty-form, devtools-attached and device-sharing tabs are protected.
- An ordinary background tab becomes eligible after five idle minutes.
- When free physical memory is below 15%, an ordinary background tab becomes eligible after one idle minute.
- This is an eligibility decision only. It does not terminate a process, discard a page, or persist a session. Gecko must do those operations safely.

These defaults are conservative prototype values, not measured optimal values. They must be evaluated and tuned using Firefox telemetry / local benchmarks.
