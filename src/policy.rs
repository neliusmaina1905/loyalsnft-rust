use crate::metadata::NftMetadata;
use crate::validation::ValidationReport;
#[derive(Debug, Clone, PartialEq, Eq)] pub struct PolicyDecision{pub allowed:bool,pub score:u32,pub reasons:Vec<String>}
pub fn evaluate_publish_policy(m:&NftMetadata,v:&ValidationReport)->PolicyDecision{ let mut score=v.normalized_score; let mut reasons=Vec::new(); if m.contract.is_none(){score=score.saturating_sub(15); reasons.push("missing contract".into());} if m.attributes.len()<2{score=score.saturating_sub(5); reasons.push("low trait coverage".into());} let allowed=score>=60 && v.error_count()==0; PolicyDecision{allowed,score,reasons}}
