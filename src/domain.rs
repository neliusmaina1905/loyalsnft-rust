use crate::error::{CoreError, CoreResult};
use core::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Chain {
    Ethereum,
    Polygon,
    Base,
    Arbitrum,
    Optimism,
    Avalanche,
    Solana,
    Unknown,
}

impl Chain {
    pub fn parse(input: &str) -> CoreResult<Self> {
        match input.trim().to_ascii_lowercase().as_str() {
            "eth" | "ethereum" | "mainnet" => Ok(Chain::Ethereum),
            "polygon" | "matic" => Ok(Chain::Polygon),
            "base" => Ok(Chain::Base),
            "arbitrum" | "arb" => Ok(Chain::Arbitrum),
            "optimism" | "op" => Ok(Chain::Optimism),
            "avax" | "avalanche" => Ok(Chain::Avalanche),
            "sol" | "solana" => Ok(Chain::Solana),
            "unknown" | "" => Ok(Chain::Unknown),
            _ => Err(CoreError::InvalidChain),
        }
    }
    pub fn risk_weight(self) -> u32 {
        match self {
            Chain::Ethereum => 8,
            Chain::Polygon => 5,
            Chain::Base => 6,
            Chain::Arbitrum => 6,
            Chain::Optimism => 6,
            Chain::Avalanche => 7,
            Chain::Solana => 7,
            Chain::Unknown => 40,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Address(String);

impl Address {
    pub fn parse(input: &str) -> CoreResult<Self> {
        let trimmed = input.trim();
        if trimmed.is_empty() || trimmed.len() > 96 { return Err(CoreError::InvalidAddress); }
        let eth_like = trimmed.starts_with("0x") && trimmed.len() == 42 && trimmed[2..].chars().all(|c| c.is_ascii_hexdigit());
        let sol_like = trimmed.len() >= 32 && trimmed.len() <= 44 && trimmed.chars().all(|c| c.is_ascii_alphanumeric());
        if eth_like || sol_like { Ok(Address(trimmed.to_string())) } else { Err(CoreError::InvalidAddress) }
    }
    pub fn as_str(&self) -> &str { &self.0 }
    pub fn short(&self) -> String {
        if self.0.len() <= 12 { self.0.clone() } else { format!("{}…{}", &self.0[..6], &self.0[self.0.len()-4..]) }
    }
}

impl fmt::Display for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{}", self.0) }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CollectionId(pub String);

impl CollectionId {
    pub fn normalized(input: &str) -> CoreResult<Self> {
        let mut out = String::new();
        for ch in input.trim().chars().take(80) {
            if ch.is_ascii_alphanumeric() { out.push(ch.to_ascii_lowercase()); }
            else if ch == '-' || ch == '_' || ch.is_whitespace() { out.push('-'); }
        }
        while out.contains("--") { out = out.replace("--", "-"); }
        let out = out.trim_matches('-').to_string();
        if out.is_empty() { Err(CoreError::MissingField("collection")) } else { Ok(CollectionId(out)) }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NftId(pub String);

impl NftId {
    pub fn parse(input: &str) -> CoreResult<Self> {
        let trimmed = input.trim();
        if trimmed.is_empty() { return Err(CoreError::MissingField("token_id")); }
        if trimmed.len() > 128 { return Err(CoreError::InvalidField { field: "token_id", reason: "too long" }); }
        if !trimmed.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | ':' | '#')) {
            return Err(CoreError::InvalidField { field: "token_id", reason: "unsupported character" });
        }
        Ok(NftId(trimmed.to_string()))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct TokenAmount {
    pub micros: u128,
}

impl TokenAmount {
    pub fn zero() -> Self { TokenAmount { micros: 0 } }
    pub fn from_decimal(input: &str) -> CoreResult<Self> {
        let s = input.trim();
        if s.is_empty() { return Err(CoreError::InvalidNumber("amount")); }
        let mut parts = s.split('.');
        let whole = parts.next().ok_or(CoreError::InvalidNumber("amount"))?;
        let frac = parts.next().unwrap_or("");
        if parts.next().is_some() || !whole.chars().all(|c| c.is_ascii_digit()) || !frac.chars().all(|c| c.is_ascii_digit()) || frac.len() > 6 {
            return Err(CoreError::InvalidNumber("amount"));
        }
        let whole_num: u128 = whole.parse().map_err(|_| CoreError::InvalidNumber("amount"))?;
        let mut frac_s = frac.to_string();
        while frac_s.len() < 6 { frac_s.push('0'); }
        let frac_num: u128 = if frac_s.is_empty() { 0 } else { frac_s.parse().map_err(|_| CoreError::InvalidNumber("amount"))? };
        Ok(TokenAmount { micros: whole_num.saturating_mul(1_000_000).saturating_add(frac_num) })
    }
    pub fn add(self, other: Self) -> Self { TokenAmount { micros: self.micros.saturating_add(other.micros) } }
    pub fn sub_floor(self, other: Self) -> Self { TokenAmount { micros: self.micros.saturating_sub(other.micros) } }
    pub fn as_f64(self) -> f64 { self.micros as f64 / 1_000_000.0 }
}

impl fmt::Display for TokenAmount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{:06}", self.micros / 1_000_000, self.micros % 1_000_000)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListingStatus { Draft, Active, Sold, Cancelled, Expired, Flagged }

impl ListingStatus {
    pub fn parse(input: &str) -> Self {
        match input.trim().to_ascii_lowercase().as_str() {
            "active" | "listed" => ListingStatus::Active,
            "sold" | "filled" => ListingStatus::Sold,
            "cancelled" | "canceled" => ListingStatus::Cancelled,
            "expired" => ListingStatus::Expired,
            "flagged" => ListingStatus::Flagged,
            _ => ListingStatus::Draft,
        }
    }
}
