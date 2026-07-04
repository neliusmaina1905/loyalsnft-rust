#!/bin/bash -eu
cd "$SRC"
export CARGO_HOME="$SRC/.cargo-home"
export RUSTFLAGS="${RUSTFLAGS:-} -C linker=clang"
if [[ -n "${LIB_FUZZING_ENGINE:-}" ]]; then
  export RUSTFLAGS="$RUSTFLAGS -C link-arg=$LIB_FUZZING_ENGINE"
fi
cargo build --manifest-path fuzz/Cargo.toml --release --bins
mkdir -p "$OUT"
for target in metadata_fuzzer wallet_feed_fuzzer marketplace_fuzzer query_fuzzer jsonish_fuzzer; do
  cp "fuzz/target/release/$target" "$OUT/$target"
  if [[ -d "fuzz/corpus/$target" ]]; then
    (cd "fuzz/corpus/$target" && zip -q -r "$OUT/${target}_seed_corpus.zip" .)
  fi
done
