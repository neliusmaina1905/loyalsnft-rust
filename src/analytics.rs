use crate::domain::{ListingStatus, TokenAmount};
use crate::marketplace::MarketplaceBundle;
use crate::metadata::NftMetadata;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Default, PartialEq)]
pub struct CollectionAnalytics {
    pub item_count: usize,
    pub average_trait_count: f64,
    pub rare_trait_count: usize,
    pub duplicate_name_count: usize,
    pub chain_distribution: BTreeMap<String, usize>,
}

impl CollectionAnalytics {
    pub fn from_items(items: &[NftMetadata]) -> Self {
        let mut names = BTreeMap::<String, usize>::new();
        let mut trait_counts = 0usize;
        let mut trait_freq = BTreeMap::<String, usize>::new();
        let mut chains = BTreeMap::<String, usize>::new();
        for item in items {
            *names.entry(item.name.to_ascii_lowercase()).or_default() += 1;
            trait_counts += item.attributes.len();
            *chains.entry(format!("{:?}", item.chain)).or_default() += 1;
            for a in &item.attributes { *trait_freq.entry(format!("{}={}", a.normalized_key(), a.value.to_ascii_lowercase())).or_default() += 1; }
        }
        let rare = trait_freq.values().filter(|&&v| v == 1).count();
        let dup = names.values().filter(|&&v| v > 1).count();
        CollectionAnalytics { item_count: items.len(), average_trait_count: if items.is_empty(){0.0}else{trait_counts as f64/items.len() as f64}, rare_trait_count: rare, duplicate_name_count: dup, chain_distribution: chains }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct MarketAnalytics {
    pub listing_count: usize,
    pub active_count: usize,
    pub sold_count: usize,
    pub unique_seller_count: usize,
    pub floor_price: TokenAmount,
    pub median_price: TokenAmount,
    pub max_price_to_floor_ratio: f64,
    pub suspicious_listing_ratio: f64,
}

impl MarketAnalytics {
    pub fn from_bundle(bundle: &MarketplaceBundle) -> Self {
        let mut sellers = BTreeSet::new();
        let mut prices: Vec<TokenAmount> = Vec::new();
        let mut active = 0usize; let mut sold = 0usize; let mut suspicious = 0usize;
        for item in &bundle.items {
            sellers.insert(item.seller.as_str().to_string());
            prices.push(item.price);
            match item.status { ListingStatus::Active => active += 1, ListingStatus::Sold => sold += 1, ListingStatus::Flagged => suspicious += 1, _ => {} }
            if item.royalty_bps > 2500 { suspicious += 1; }
        }
        prices.sort();
        let floor = prices.first().copied().unwrap_or(TokenAmount::zero());
        let median = prices.get(prices.len()/2).copied().unwrap_or(TokenAmount::zero());
        let max = prices.last().copied().unwrap_or(TokenAmount::zero());
        let ratio = if floor.micros == 0 { 0.0 } else { max.as_f64() / floor.as_f64().max(0.000001) };
        MarketAnalytics { listing_count: bundle.items.len(), active_count: active, sold_count: sold, unique_seller_count: sellers.len(), floor_price: floor, median_price: median, max_price_to_floor_ratio: ratio, suspicious_listing_ratio: if bundle.items.is_empty(){0.0}else{suspicious as f64/bundle.items.len() as f64} }
    }
}

pub fn rolling_average(values: &[u64], window: usize) -> Vec<f64> {
    if window == 0 || values.is_empty() { return Vec::new(); }
    let mut out = Vec::new(); let mut sum = 0u128;
    for (i, v) in values.iter().enumerate() {
        sum += *v as u128;
        if i >= window { sum -= values[i-window] as u128; }
        let denom = (i+1).min(window) as f64;
        out.push(sum as f64 / denom);
    }
    out
}
