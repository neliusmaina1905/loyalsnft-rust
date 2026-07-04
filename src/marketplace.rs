use crate::domain::{Address, Chain, ListingStatus, NftId, TokenAmount};
use crate::error::{CoreError, CoreResult};
use crate::jsonish::{parse_document, JsonishValue};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarketplaceItem {
    pub token_id: NftId,
    pub seller: Address,
    pub chain: Chain,
    pub status: ListingStatus,
    pub price: TokenAmount,
    pub currency: String,
    pub listed_at: u64,
    pub expires_at: Option<u64>,
    pub royalty_bps: u16,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MarketplaceBundle { pub items: Vec<MarketplaceItem>, pub source: String }

pub fn parse_marketplace_bundle(input: &str) -> CoreResult<MarketplaceBundle> {
    if input.trim().starts_with('{') || input.trim().starts_with('[') { parse_json_bundle(input) } else { parse_csv_bundle(input) }
}

fn parse_json_bundle(input: &str) -> CoreResult<MarketplaceBundle> {
    let root = parse_document(input)?;
    let arr = root.field("items").and_then(JsonishValue::as_array).or_else(|| root.as_array()).ok_or(CoreError::MissingField("items"))?;
    let mut items = Vec::new();
    for v in arr.iter().take(4096) {
        let obj = v.as_object().ok_or(CoreError::InvalidField { field: "item", reason: "expected object" })?;
        items.push(item_from_object(obj)?);
    }
    Ok(MarketplaceBundle { items, source: "json".into() })
}

fn item_from_object(obj: &BTreeMap<String, JsonishValue>) -> CoreResult<MarketplaceItem> {
    let get = |k: &'static str| obj.get(k).and_then(JsonishValue::as_str).ok_or(CoreError::MissingField(k));
    let token_id = NftId::parse(get("token_id").or_else(|_| get("id"))?)?;
    let seller = Address::parse(get("seller")?)?;
    let chain = obj.get("chain").and_then(JsonishValue::as_str).map(Chain::parse).transpose()?.unwrap_or(Chain::Unknown);
    let status = obj.get("status").and_then(JsonishValue::as_str).map(ListingStatus::parse).unwrap_or(ListingStatus::Active);
    let price = TokenAmount::from_decimal(get("price")?)?;
    let currency = obj.get("currency").and_then(JsonishValue::as_str).unwrap_or("ETH").to_string();
    let listed_at = parse_u64(obj.get("listed_at").and_then(JsonishValue::as_str).unwrap_or("0"), "listed_at")?;
    let expires_at = obj.get("expires_at").and_then(JsonishValue::as_str).map(|s| parse_u64(s, "expires_at")).transpose()?;
    let royalty_bps = obj.get("royalty_bps").and_then(JsonishValue::as_str).map(|s| parse_u16(s, "royalty_bps")).transpose()?.unwrap_or(0);
    Ok(MarketplaceItem { token_id, seller, chain, status, price, currency, listed_at, expires_at, royalty_bps })
}

fn parse_csv_bundle(input: &str) -> CoreResult<MarketplaceBundle> {
    let mut items = Vec::new();
    for (idx, line) in input.lines().enumerate().take(4096) {
        let line = line.trim(); if line.is_empty() { continue; }
        if idx == 0 && line.to_ascii_lowercase().contains("token") { continue; }
        let parts: Vec<&str> = line.split(',').map(str::trim).collect();
        if parts.len() < 5 { continue; }
        items.push(MarketplaceItem {
            token_id: NftId::parse(parts[0])?,
            seller: Address::parse(parts[1])?,
            chain: Chain::parse(parts.get(2).copied().unwrap_or("unknown"))?,
            status: ListingStatus::parse(parts.get(3).copied().unwrap_or("active")),
            price: TokenAmount::from_decimal(parts.get(4).copied().unwrap_or("0"))?,
            currency: parts.get(5).copied().unwrap_or("ETH").to_string(),
            listed_at: parts.get(6).map(|s| parse_u64(s, "listed_at")).transpose()?.unwrap_or(0),
            expires_at: parts.get(7).map(|s| parse_u64(s, "expires_at")).transpose()?,
            royalty_bps: parts.get(8).map(|s| parse_u16(s, "royalty_bps")).transpose()?.unwrap_or(0),
        });
    }
    if items.is_empty() { Err(CoreError::EmptyInput) } else { Ok(MarketplaceBundle { items, source: "csv".into() }) }
}

fn parse_u64(s: &str, f: &'static str) -> CoreResult<u64> { s.trim().parse().map_err(|_| CoreError::InvalidNumber(f)) }
fn parse_u16(s: &str, f: &'static str) -> CoreResult<u16> { s.trim().parse().map_err(|_| CoreError::InvalidNumber(f)) }
