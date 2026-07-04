#![no_main]
use libfuzzer_sys::fuzz_target;
fuzz_target!(|data: &[u8]| { loyals_nft_core::fuzzing::fuzz_metadata(data); });
