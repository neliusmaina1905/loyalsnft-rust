# Fuzzing

This repository includes libFuzzer-compatible Rust fuzz targets for the main parsing and analysis entry points.

## Targets

- metadata_fuzzer
- wallet_feed_fuzzer
- marketplace_fuzzer
- query_fuzzer
- jsonish_fuzzer

## Coverage

The fuzz targets exercise metadata parsing, wallet feed parsing, marketplace listing parsing, query parsing, filtering, validation, analytics, and report generation.

## Local build

cargo test
cargo build --release

## ClusterFuzzLite build

Run .clusterfuzzlite/build.sh from a Linux-compatible environment with SRC and OUT set.
