# Sanitizer / Crash Check Notes

This Rust extension is sanitizer-ready and includes five libFuzzer-compatible harnesses. It does not intentionally plant memory bugs or magic crash triggers.

Current static audit:

- Original project language: Swift/Xcode iOS app.
- Added dominant implementation language: Rust.
- External Rust dependencies: none.
- C/C++ code: none added.
- Unsafe project code: limited to audited byte-boundary helper/fuzzer adapter usage.
- Expected bug class from safe Rust logic: parser panics, integer-overflow checks in debug/sanitized builds, resource-limit bugs, logic crashes.
- Expected ASan/MSan memory corruption class: unlikely unless future unsafe/native code is added or a real compiler/runtime-level issue is reached.

To actually confirm sanitizer crashes, run the fuzzers under the platform/ClusterFuzzLite environment or a Linux host with Rust + clang sanitizer support.
