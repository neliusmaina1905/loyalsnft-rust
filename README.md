# LoyalsNFT Rust

LoyalsNFT Rust is a Rust implementation of NFT marketplace and wallet-domain utilities.

It includes modules for metadata parsing, wallet activity processing, marketplace listings, collection analytics, royalty calculations, provenance records, policy checks, and report generation.

## Project layout

Main Rust source is under src/.
Fuzz targets are under fuzz/fuzz_targets/.
Seed inputs are under fuzz/corpus/.
ClusterFuzzLite files are under .clusterfuzzlite/.

## Build

Run:
cargo build
cargo test
cargo build --release

## Functionality

- NFT metadata parsing and validation
- Trait normalization
- Wallet transaction feed processing
- Marketplace listing parsing
- Royalty and payout calculations
- Collection analytics
- Provenance and ownership history utilities
- Query parsing and filtering
- Report rendering
