use crate::domain::{Address,TokenAmount};
#[derive(Debug,Clone,PartialEq,Eq)] pub struct Bid{pub bidder:Address,pub amount:TokenAmount,pub block:u64}
pub fn winning_bid(bids:&[Bid])->Option<&Bid>{bids.iter().max_by_key(|b|(b.amount.micros,b.block))}
pub fn is_valid_increment(prev:TokenAmount,next:TokenAmount,min_bps:u16)->bool{next.micros>=prev.micros+prev.micros*(min_bps as u128)/10_000}
