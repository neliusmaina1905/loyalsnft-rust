use crate::{analyze_marketplace_bundle, analyze_metadata_document, analyze_wallet_feed};
use crate::metadata::parse_metadata_lines;
use crate::query::{parse_query, matches_metadata};
use crate::unsafe_bytes;
pub fn fuzz_metadata(data:&[u8]){let _=unsafe_bytes::read_u32_le(data,0);let _=analyze_metadata_document(data);}
pub fn fuzz_wallet(data:&[u8]){let _=analyze_wallet_feed(data);}
pub fn fuzz_market(data:&[u8]){let _=analyze_marketplace_bundle(data);}
pub fn fuzz_query(data:&[u8]){let split=data.iter().position(|&b|b==0).unwrap_or(data.len());let(a,b)=data.split_at(split);let q=core::str::from_utf8(a).ok().and_then(|s|parse_query(s).ok());let docs=core::str::from_utf8(b).ok().and_then(|s|parse_metadata_lines(s).ok());if let(Some(q),Some(docs))=(q,docs){for d in docs.iter().take(128){let _=matches_metadata(&q,d);}}}
