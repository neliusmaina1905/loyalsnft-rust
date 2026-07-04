use crate::domain::TokenAmount;
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub struct RoyaltyPolicy { pub creator_bps:u16, pub platform_bps:u16, pub max_bps:u16 }
impl Default for RoyaltyPolicy{fn default()->Self{Self{creator_bps:500,platform_bps:250,max_bps:1500}}}
pub fn compute_royalty(price:TokenAmount, policy:RoyaltyPolicy)->TokenAmount{ let bps=(policy.creator_bps.saturating_add(policy.platform_bps)).min(policy.max_bps) as u128; TokenAmount{micros: price.micros.saturating_mul(bps)/10_000} }
pub fn validate_royalty_bps(bps:u16)->bool{bps<=10_000}
