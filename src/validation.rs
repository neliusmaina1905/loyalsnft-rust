use crate::metadata::NftMetadata;
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Severity { Info, Warning, Error }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationIssue { pub severity: Severity, pub code: &'static str, pub message: String }

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ValidationReport { pub issues: Vec<ValidationIssue>, pub normalized_score: u32 }

impl ValidationReport {
    pub fn push(&mut self, severity: Severity, code: &'static str, message: impl Into<String>) { self.issues.push(ValidationIssue { severity, code, message: message.into() }); }
    pub fn error_count(&self) -> usize { self.issues.iter().filter(|i| matches!(i.severity, Severity::Error)).count() }
    pub fn warning_count(&self) -> usize { self.issues.iter().filter(|i| matches!(i.severity, Severity::Warning)).count() }
}

pub fn validate_metadata(m: &NftMetadata) -> ValidationReport {
    let mut r = ValidationReport::default();
    if m.name.len() < 2 { r.push(Severity::Error, "name.too_short", "NFT name is too short"); }
    if m.name.len() > 120 { r.push(Severity::Warning, "name.long", "NFT name is unusually long"); }
    if m.description.len() > 4096 { r.push(Severity::Warning, "description.long", "Description exceeds mobile preview limits"); }
    if !has_supported_uri(&m.image_uri) { r.push(Severity::Error, "image.unsupported", "Image URI is empty or unsupported"); }
    if let Some(anim) = &m.animation_uri { if !has_supported_uri(anim) { r.push(Severity::Warning, "animation.unsupported", "Animation URI has unsupported scheme"); } }
    let mut seen = BTreeSet::new();
    for a in &m.attributes {
        let key = a.normalized_key();
        if key.len() > 64 { r.push(Severity::Warning, "trait.long_key", format!("Trait key {} is long", a.trait_type)); }
        if !seen.insert(key.clone()) { r.push(Severity::Warning, "trait.duplicate", format!("Duplicate trait {}", a.trait_type)); }
        if a.value.len() > 256 { r.push(Severity::Warning, "trait.long_value", format!("Trait {} value is long", a.trait_type)); }
    }
    if m.attributes.is_empty() { r.push(Severity::Info, "trait.none", "Metadata has no traits"); }
    let penalties = r.error_count() as u32 * 35 + r.warning_count() as u32 * 8;
    r.normalized_score = 100u32.saturating_sub(penalties).min(100);
    r
}

fn has_supported_uri(uri: &str) -> bool {
    let u = uri.trim().to_ascii_lowercase();
    u.starts_with("ipfs://") || u.starts_with("https://") || u.starts_with("ar://") || u.starts_with("data:image/")
}
