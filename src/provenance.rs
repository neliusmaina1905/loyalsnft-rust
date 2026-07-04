use crate::domain::Address;
#[derive(Debug,Clone,PartialEq,Eq)] pub struct ProvenanceStep{pub from:Option<Address>,pub to:Address,pub block:u64}
pub fn holder_at(steps:&[ProvenanceStep],block:u64)->Option<&Address>{let mut current=None;for s in steps{if s.block<=block{current=Some(&s.to)}}current}
pub fn transfer_count(steps:&[ProvenanceStep])->usize{steps.iter().filter(|s|s.from.is_some()).count()}
