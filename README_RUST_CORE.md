# LoyalsNFT Rust Core

This repository keeps the original Swift/Xcode iOS app and adds a Rust-dominant core for NFT metadata, wallet feed, marketplace, analytics, risk, validation, and reporting logic.

The Rust crate is dependency-free so it can build in offline fuzzing environments. The fuzzers exercise real target code rather than a header check or harness-only branch.

## Local checks

```powershell
cargo test
cargo build --release
python scripts/count_lines.py
```

## Fuzzing

The fuzz targets live under `fuzz/fuzz_targets/` and seed inputs under `fuzz/corpus/<target>/`.

For ClusterFuzzLite-style builds, `.clusterfuzzlite/build.sh` builds all targets into `$OUT`.
