use crate::domain::{Address, Chain, NftId, TokenAmount};
use crate::error::{CoreError, CoreResult};
use crate::wallet::{WalletEvent, WalletEventKind};

pub fn parse_wallet_feed(input: &str) -> CoreResult<Vec<WalletEvent>> {
    let mut events = Vec::new();
    for (idx, line) in input.lines().enumerate().take(20_000) {
        let line = line.trim(); if line.is_empty() { continue; }
        if idx == 0 && line.to_ascii_lowercase().contains("wallet") { continue; }
        let p: Vec<&str> = line.split(',').map(str::trim).collect();
        if p.len() < 7 { continue; }
        events.push(WalletEvent { wallet: Address::parse(p[0])?, counterparty: if p[1].is_empty(){None}else{Some(Address::parse(p[1])?)}, token_id: NftId::parse(p[2])?, chain: Chain::parse(p[3])?, kind: WalletEventKind::parse(p[4]), amount: TokenAmount::from_decimal(p[5])?, block: p[6].parse().map_err(|_| CoreError::InvalidNumber("block"))?, tx_hash: p.get(7).copied().unwrap_or("").to_string() });
    }
    if events.is_empty() { Err(CoreError::EmptyInput) } else { Ok(events) }
}
