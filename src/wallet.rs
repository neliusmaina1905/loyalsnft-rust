use crate::domain::{Address, Chain, NftId, TokenAmount};
use crate::error::{CoreError, CoreResult};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WalletEventKind { Mint, TransferIn, TransferOut, Sale, Purchase, Approval, Revoke, Unknown }

impl WalletEventKind { pub fn parse(s: &str) -> Self { match s.trim().to_ascii_lowercase().as_str() { "mint"=>Self::Mint,"in"|"transfer_in"=>Self::TransferIn,"out"|"transfer_out"=>Self::TransferOut,"sale"=>Self::Sale,"purchase"=>Self::Purchase,"approval"=>Self::Approval,"revoke"=>Self::Revoke,_=>Self::Unknown } } }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WalletEvent { pub wallet: Address, pub counterparty: Option<Address>, pub token_id: NftId, pub chain: Chain, pub kind: WalletEventKind, pub amount: TokenAmount, pub block: u64, pub tx_hash: String }

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WalletLedger { pub events: Vec<WalletEvent>, pub holdings: BTreeMap<String, i64>, pub spend: TokenAmount, pub proceeds: TokenAmount }

impl WalletLedger {
    pub fn from_events(events: Vec<WalletEvent>) -> CoreResult<Self> {
        let mut ledger = WalletLedger::default();
        for e in events { ledger.apply(e)?; }
        Ok(ledger)
    }
    pub fn apply(&mut self, event: WalletEvent) -> CoreResult<()> {
        let key = event.token_id.0.clone();
        match event.kind {
            WalletEventKind::Mint | WalletEventKind::TransferIn | WalletEventKind::Purchase => *self.holdings.entry(key).or_default() += 1,
            WalletEventKind::TransferOut | WalletEventKind::Sale => *self.holdings.entry(key).or_default() -= 1,
            WalletEventKind::Approval | WalletEventKind::Revoke | WalletEventKind::Unknown => {}
        }
        if matches!(event.kind, WalletEventKind::Purchase) { self.spend = self.spend.add(event.amount); }
        if matches!(event.kind, WalletEventKind::Sale) { self.proceeds = self.proceeds.add(event.amount); }
        self.events.push(event);
        if self.events.len() > 100_000 { return Err(CoreError::ParseLimitExceeded); }
        Ok(())
    }
    pub fn net_position(&self) -> i64 { self.holdings.values().copied().sum() }
    pub fn realized_profit(&self) -> TokenAmount { self.proceeds.sub_floor(self.spend) }
}
