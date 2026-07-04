use crate::metadata::NftMetadata; use std::collections::BTreeMap;
#[derive(Debug,Clone,Default,PartialEq,Eq)] pub struct CollectionIndex{pub by_collection:BTreeMap<String,Vec<String>>}
impl CollectionIndex{pub fn build(items:&[NftMetadata])->Self{let mut idx=Self::default();for m in items{idx.by_collection.entry(m.collection.0.clone()).or_default().push(m.token_id.0.clone());}idx} pub fn count(&self,c:&str)->usize{self.by_collection.get(c).map(Vec::len).unwrap_or(0)}}
