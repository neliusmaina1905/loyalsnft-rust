use crate::domain::Chain;
pub fn native_currency(chain:Chain)->&'static str{match chain{Chain::Ethereum|Chain::Base|Chain::Arbitrum|Chain::Optimism=>"ETH",Chain::Polygon=>"MATIC",Chain::Avalanche=>"AVAX",Chain::Solana=>"SOL",Chain::Unknown=>"UNKNOWN"}}
pub fn finality_blocks(chain:Chain)->u64{match chain{Chain::Ethereum=>64,Chain::Polygon=>128,Chain::Base|Chain::Arbitrum|Chain::Optimism=>32,Chain::Avalanche=>20,Chain::Solana=>150,Chain::Unknown=>10_000}}
