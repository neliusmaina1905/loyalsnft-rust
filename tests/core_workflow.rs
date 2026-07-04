use loyals_nft_core::{analyze_marketplace_bundle, analyze_metadata_document, analyze_wallet_feed};

#[test]
fn metadata_report_parses_basic_nft() {
    let input = br#"{"name":"Loyal #1","token_id":"1","collection":"Loyals","chain":"ethereum","contract":"0x1111111111111111111111111111111111111111","image":"ipfs://image","attributes":[{"trait_type":"Background","value":"Blue0"}]}"#;
    let report = analyze_metadata_document(input).unwrap();
    assert_eq!(report.metadata.name, "Loyal #1");
    assert!(report.validation.normalized_score > 50);
}

#[test]
fn wallet_feed_produces_ledger() {
    let input = b"wallet,counterparty,token_id,chain,kind,amount,block,tx\n0x1111111111111111111111111111111111111111,0x2222222222222222222222222222222222222222,1,ethereum,purchase,1.5,100,0xabc\n";
    let report = analyze_wallet_feed(input).unwrap();
    assert_eq!(report.event_count, 1);
    assert_eq!(report.net_position, 1);
}

#[test]
fn marketplace_bundle_analyzes_csv() {
    let input = b"token,seller,chain,status,price,currency,listed_at,expires_at,royalty_bps\n1,0x1111111111111111111111111111111111111111,ethereum,active,1.0,ETH,1,9,500\n2,0x2222222222222222222222222222222222222222,ethereum,sold,3.0,ETH,2,10,500\n";
    let report = analyze_marketplace_bundle(input).unwrap();
    assert_eq!(report.analytics.listing_count, 2);
}
