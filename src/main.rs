use loyals_nft_core::{analyze_marketplace_bundle, analyze_metadata_document, analyze_wallet_feed};
use std::{env, fs, process};

fn main() {
    let mut args = env::args().skip(1);
    let mode = args.next().unwrap_or_else(|| "metadata".into());
    let path = args.next().unwrap_or_else(|| "-".into());
    let input = if path == "-" { String::new() } else { fs::read_to_string(&path).unwrap_or_else(|e| { eprintln!("failed to read {}: {}", path, e); process::exit(2) }) };
    let result = match mode.as_str() {
        "metadata" => analyze_metadata_document(input.as_bytes()).map(|r| r.to_json()),
        "wallet" => analyze_wallet_feed(input.as_bytes()).map(|r| format!("events={},net={},profit={}", r.event_count, r.net_position, r.realized_profit)),
        "market" => analyze_marketplace_bundle(input.as_bytes()).map(|r| format!("listings={},risk={}", r.analytics.listing_count, r.risk.score)),
        _ => { eprintln!("usage: loyals-nft-core [metadata|wallet|market] <file>"); process::exit(2) }
    };
    match result { Ok(s) => println!("{}", s), Err(e) => { eprintln!("analysis failed: {}", e); process::exit(1) } }
}
