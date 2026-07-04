use crate::analytics::MarketAnalytics;
use crate::marketplace::MarketplaceBundle;
use crate::metadata::NftMetadata;
use crate::validation::{Severity, ValidationReport};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RiskLevel { Low, Medium, High, Critical }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RiskFinding { pub level: RiskLevel, pub code: &'static str, pub detail: String }

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RiskReport { pub findings: Vec<RiskFinding>, pub score: u32 }

impl RiskReport {
    pub fn push(&mut self, level: RiskLevel, code: &'static str, detail: impl Into<String>) { self.findings.push(RiskFinding { level, code, detail: detail.into() }); }
    pub fn recompute_score(&mut self) {
        let mut score = 0u32;
        for f in &self.findings {
            score = score.saturating_add(match f.level { RiskLevel::Low => 5, RiskLevel::Medium => 18, RiskLevel::High => 35, RiskLevel::Critical => 70 });
        }
        self.score = score.min(100);
    }
}

pub fn assess_metadata_risk(m: &NftMetadata, validation: &ValidationReport) -> RiskReport {
    let mut r = RiskReport::default();
    for issue in &validation.issues {
        match issue.severity {
            Severity::Error => r.push(RiskLevel::High, "validation.error", issue.message.clone()),
            Severity::Warning => r.push(RiskLevel::Medium, "validation.warning", issue.message.clone()),
            Severity::Info => r.push(RiskLevel::Low, "validation.info", issue.message.clone()),
        }
    }
    if m.contract.is_none() { r.push(RiskLevel::Medium, "contract.missing", "Metadata has no contract address"); }
    if m.chain.risk_weight() >= 30 { r.push(RiskLevel::High, "chain.unknown", "NFT chain is unknown"); }
    if m.image_uri.starts_with("http://") { r.push(RiskLevel::High, "image.insecure", "Image URI uses insecure HTTP"); }
    if m.name.to_ascii_lowercase().contains("airdrop") { r.push(RiskLevel::Medium, "copy.airdrop", "Name contains airdrop marketing language"); }
    r.recompute_score();
    r
}

pub fn assess_marketplace_risk(bundle: &MarketplaceBundle, analytics: &MarketAnalytics) -> RiskReport {
    let mut r = RiskReport::default();
    if bundle.items.is_empty() { r.push(RiskLevel::High, "market.empty", "Marketplace bundle has no items"); }
    if analytics.suspicious_listing_ratio > 0.4 { r.push(RiskLevel::Critical, "listing.suspicious_ratio", "High ratio of suspicious listings"); }
    if analytics.unique_seller_count < 2 && bundle.items.len() > 8 { r.push(RiskLevel::Medium, "seller.concentration", "Listings are concentrated with one seller"); }
    if analytics.max_price_to_floor_ratio > 50.0 { r.push(RiskLevel::High, "price.outlier", "A listing price is an extreme floor outlier"); }
    r.recompute_score();
    r
}
