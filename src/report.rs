use crate::analytics::{CollectionAnalytics, MarketAnalytics};
use crate::jsonish::escape_json_string;
use crate::marketplace::MarketplaceBundle;
use crate::metadata::NftMetadata;
use crate::risk::RiskReport;
use crate::validation::ValidationReport;
use crate::wallet::WalletLedger;

#[derive(Debug, Clone, PartialEq)]
pub struct AnalysisReport { pub metadata: NftMetadata, pub validation: ValidationReport, pub risk: RiskReport }

impl AnalysisReport {
    pub fn from_metadata(metadata: NftMetadata, validation: ValidationReport, risk: RiskReport) -> Self { AnalysisReport { metadata, validation, risk } }
    pub fn to_json(&self) -> String {
        format!("{{\"token_id\":\"{}\",\"name\":\"{}\",\"validation_score\":{},\"risk_score\":{},\"issue_count\":{}}}", escape_json_string(&self.metadata.token_id.0), escape_json_string(&self.metadata.name), self.validation.normalized_score, self.risk.score, self.validation.issues.len())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct WalletReport { pub event_count: usize, pub net_position: i64, pub spend: String, pub proceeds: String, pub realized_profit: String }
impl WalletReport { pub fn from_ledger(l: &WalletLedger) -> Self { WalletReport { event_count: l.events.len(), net_position: l.net_position(), spend: l.spend.to_string(), proceeds: l.proceeds.to_string(), realized_profit: l.realized_profit().to_string() } } }

#[derive(Debug, Clone, PartialEq)]
pub struct MarketplaceReport { pub bundle: MarketplaceBundle, pub analytics: MarketAnalytics, pub risk: RiskReport }
impl MarketplaceReport { pub fn new(bundle: MarketplaceBundle, analytics: MarketAnalytics, risk: RiskReport) -> Self { MarketplaceReport { bundle, analytics, risk } } }

pub fn collection_summary_json(items: &[NftMetadata]) -> String {
    let a = CollectionAnalytics::from_items(items);
    format!("{{\"item_count\":{},\"avg_traits\":{},\"rare_traits\":{},\"duplicate_names\":{}}}", a.item_count, a.average_trait_count, a.rare_trait_count, a.duplicate_name_count)
}
