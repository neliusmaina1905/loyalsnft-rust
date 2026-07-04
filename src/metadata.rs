use crate::domain::{Address, Chain, CollectionId, NftId};
use crate::error::{CoreError, CoreResult};
use crate::jsonish::{parse_document, JsonishValue};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attribute {
    pub trait_type: String,
    pub value: String,
    pub display_type: Option<String>,
}

impl Attribute {
    pub fn normalized_key(&self) -> String {
        self.trait_type.trim().to_ascii_lowercase().replace(' ', "_")
    }
    pub fn entropy_hint(&self) -> u32 {
        let unique = self.value.chars().collect::<std::collections::BTreeSet<_>>().len() as u32;
        unique.saturating_mul(3).saturating_add(self.value.len() as u32)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NftMetadata {
    pub token_id: NftId,
    pub name: String,
    pub description: String,
    pub collection: CollectionId,
    pub contract: Option<Address>,
    pub chain: Chain,
    pub image_uri: String,
    pub animation_uri: Option<String>,
    pub external_url: Option<String>,
    pub attributes: Vec<Attribute>,
}

impl NftMetadata {
    pub fn trait_value(&self, key: &str) -> Option<&str> {
        let needle = key.trim().to_ascii_lowercase();
        self.attributes.iter().find(|a| a.trait_type.to_ascii_lowercase() == needle).map(|a| a.value.as_str())
    }
    pub fn attribute_density(&self) -> usize { self.attributes.len().saturating_mul(self.name.len().max(1)) }
    pub fn identity_key(&self) -> String { format!("{}:{}", self.collection.0, self.token_id.0) }
}

pub fn parse_metadata_document(input: &str) -> CoreResult<NftMetadata> {
    let root = parse_document(input)?;
    metadata_from_value(&root)
}

pub fn metadata_from_value(value: &JsonishValue) -> CoreResult<NftMetadata> {
    let name = required_str(value, "name")?.trim().to_string();
    let token = required_str(value, "token_id").or_else(|_| required_str(value, "id"))?;
    let collection = required_str(value, "collection").or_else(|_| required_str(value, "collection_name"))?;
    let image = required_str(value, "image").or_else(|_| required_str(value, "image_url"))?;
    let description = value.field("description").and_then(JsonishValue::as_str).unwrap_or("").to_string();
    let chain = value.field("chain").and_then(JsonishValue::as_str).map(Chain::parse).transpose()?.unwrap_or(Chain::Unknown);
    let contract = value.field("contract").or_else(|| value.field("contract_address")).and_then(JsonishValue::as_str).map(Address::parse).transpose()?;
    let animation_uri = value.field("animation_url").and_then(JsonishValue::as_str).map(str::to_string);
    let external_url = value.field("external_url").and_then(JsonishValue::as_str).map(str::to_string);
    let mut attributes = Vec::new();
    if let Some(arr) = value.field("attributes").and_then(JsonishValue::as_array) {
        for item in arr.iter().take(512) {
            if let Some(obj) = item.as_object() {
                let trait_type = obj.get("trait_type").and_then(JsonishValue::as_str).unwrap_or("unknown").trim().to_string();
                let value = obj.get("value").and_then(JsonishValue::as_str).unwrap_or("").trim().to_string();
                let display_type = obj.get("display_type").and_then(JsonishValue::as_str).map(str::to_string);
                if !trait_type.is_empty() && !value.is_empty() { attributes.push(Attribute { trait_type, value, display_type }); }
            }
        }
    }
    if name.is_empty() { return Err(CoreError::MissingField("name")); }
    Ok(NftMetadata {
        token_id: NftId::parse(token)?,
        name,
        description,
        collection: CollectionId::normalized(collection)?,
        contract,
        chain,
        image_uri: image.to_string(),
        animation_uri,
        external_url,
        attributes,
    })
}

fn required_str<'a>(value: &'a JsonishValue, key: &'static str) -> CoreResult<&'a str> {
    value.field(key).and_then(JsonishValue::as_str).ok_or(CoreError::MissingField(key))
}

pub fn parse_metadata_lines(input: &str) -> CoreResult<Vec<NftMetadata>> {
    let mut out = Vec::new();
    for line in input.lines().take(2048) {
        let l = line.trim();
        if l.is_empty() { continue; }
        match parse_metadata_document(l) { Ok(m) => out.push(m), Err(e) => if out.is_empty() { return Err(e); } }
    }
    if out.is_empty() { Err(CoreError::EmptyInput) } else { Ok(out) }
}
