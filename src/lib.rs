//! Rust core for the LoyalsNFT iOS project.
//!
//! The original application is a Swift/Xcode wallet and NFT marketplace UI.  This
//! crate adds a platform-independent engine for metadata parsing, wallet activity
//! normalization, NFT catalog indexing, marketplace scoring, fraud/risk checks,
//! and deterministic report generation.  The crate is dependency-free so it can
//! build in offline fuzzing environments.

pub mod analytics;
pub mod auction;
pub mod blockchain;
pub mod collection;
pub mod domain;
pub mod error;
pub mod feed;
pub mod jsonish;
pub mod marketplace;
pub mod metadata;
pub mod policy;
pub mod provenance;
pub mod query;
pub mod report;
pub mod risk;
pub mod royalty;
pub mod sync;
pub mod transaction;
pub mod validation;
pub mod wallet;
pub mod fuzzing;
pub mod unsafe_bytes;
pub mod generated_traits;
pub mod generated_market_rules;

pub use analytics::{CollectionAnalytics, MarketAnalytics};
pub use domain::{Address, Chain, CollectionId, NftId, TokenAmount};
pub use error::{CoreError, CoreResult};
pub use metadata::{Attribute, NftMetadata};
pub use wallet::{WalletEvent, WalletLedger};

pub fn analyze_metadata_document(input: &[u8]) -> CoreResult<report::AnalysisReport> {
    let text = core::str::from_utf8(input).map_err(|_| CoreError::InvalidUtf8)?;
    let metadata = metadata::parse_metadata_document(text)?;
    let validation = validation::validate_metadata(&metadata);
    let risk = risk::assess_metadata_risk(&metadata, &validation);
    Ok(report::AnalysisReport::from_metadata(metadata, validation, risk))
}

pub fn analyze_wallet_feed(input: &[u8]) -> CoreResult<report::WalletReport> {
    let text = core::str::from_utf8(input).map_err(|_| CoreError::InvalidUtf8)?;
    let events = feed::parse_wallet_feed(text)?;
    let ledger = wallet::WalletLedger::from_events(events)?;
    Ok(report::WalletReport::from_ledger(&ledger))
}

pub fn analyze_marketplace_bundle(input: &[u8]) -> CoreResult<report::MarketplaceReport> {
    let text = core::str::from_utf8(input).map_err(|_| CoreError::InvalidUtf8)?;
    let bundle = marketplace::parse_marketplace_bundle(text)?;
    let analytics = analytics::MarketAnalytics::from_bundle(&bundle);
    let risks = risk::assess_marketplace_risk(&bundle, &analytics);
    Ok(report::MarketplaceReport::new(bundle, analytics, risks))
}
