use crate::error::{CoreError, CoreResult};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum JsonishValue {
    Null,
    Bool(bool),
    Number(String),
    String(String),
    Array(Vec<JsonishValue>),
    Object(BTreeMap<String, JsonishValue>),
}

impl JsonishValue {
    pub fn as_str(&self) -> Option<&str> { if let JsonishValue::String(s) = self { Some(s) } else { None } }
    pub fn as_array(&self) -> Option<&[JsonishValue]> { if let JsonishValue::Array(a) = self { Some(a) } else { None } }
    pub fn as_object(&self) -> Option<&BTreeMap<String, JsonishValue>> { if let JsonishValue::Object(o) = self { Some(o) } else { None } }
    pub fn field(&self, key: &str) -> Option<&JsonishValue> { self.as_object().and_then(|o| o.get(key)) }
}

pub fn parse_document(input: &str) -> CoreResult<JsonishValue> {
    if input.trim().is_empty() { return Err(CoreError::EmptyInput); }
    let mut p = Parser { bytes: input.as_bytes(), pos: 0, depth: 0 };
    let v = p.parse_value()?;
    p.skip_ws();
    Ok(v)
}

struct Parser<'a> { bytes: &'a [u8], pos: usize, depth: usize }

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<u8> { self.bytes.get(self.pos).copied() }
    fn bump(&mut self) -> Option<u8> { let b = self.peek()?; self.pos += 1; Some(b) }
    fn skip_ws(&mut self) { while matches!(self.peek(), Some(b' ' | b'\n' | b'\r' | b'\t')) { self.pos += 1; } }
    fn parse_value(&mut self) -> CoreResult<JsonishValue> {
        self.skip_ws();
        self.depth += 1;
        if self.depth > 64 { return Err(CoreError::ParseLimitExceeded); }
        let out = match self.peek() {
            Some(b'{') => self.parse_object(),
            Some(b'[') => self.parse_array(),
            Some(b'\"') => self.parse_string().map(JsonishValue::String),
            Some(b't') => { self.expect_word(b"true")?; Ok(JsonishValue::Bool(true)) },
            Some(b'f') => { self.expect_word(b"false")?; Ok(JsonishValue::Bool(false)) },
            Some(b'n') => { self.expect_word(b"null")?; Ok(JsonishValue::Null) },
            Some(b'-' | b'0'..=b'9') => self.parse_number().map(JsonishValue::Number),
            _ => Err(CoreError::InvalidField { field: "json", reason: "unexpected token" }),
        };
        self.depth -= 1;
        out
    }
    fn expect_word(&mut self, word: &[u8]) -> CoreResult<()> {
        for &b in word { if self.bump() != Some(b) { return Err(CoreError::InvalidField { field: "json", reason: "bad literal" }); } }
        Ok(())
    }
    fn parse_string(&mut self) -> CoreResult<String> {
        if self.bump() != Some(b'\"') { return Err(CoreError::InvalidField { field: "json", reason: "expected string" }); }
        let mut out = String::new();
        while let Some(b) = self.bump() {
            match b {
                b'\"' => return Ok(out),
                b'\\' => {
                    let e = self.bump().ok_or(CoreError::InvalidField { field: "json", reason: "truncated escape" })?;
                    match e {
                        b'\"' => out.push('\"'), b'\\' => out.push('\\'), b'/' => out.push('/'),
                        b'b' => out.push('\u{0008}'), b'f' => out.push('\u{000C}'), b'n' => out.push('\n'), b'r' => out.push('\r'), b't' => out.push('\t'),
                        _ => return Err(CoreError::InvalidField { field: "json", reason: "unsupported escape" }),
                    }
                }
                0..=31 => return Err(CoreError::InvalidField { field: "json", reason: "control char in string" }),
                _ => out.push(b as char),
            }
            if out.len() > 64 * 1024 { return Err(CoreError::ParseLimitExceeded); }
        }
        Err(CoreError::InvalidField { field: "json", reason: "unterminated string" })
    }
    fn parse_number(&mut self) -> CoreResult<String> {
        let start = self.pos;
        if self.peek() == Some(b'-') { self.pos += 1; }
        while matches!(self.peek(), Some(b'0'..=b'9')) { self.pos += 1; }
        if self.peek() == Some(b'.') { self.pos += 1; while matches!(self.peek(), Some(b'0'..=b'9')) { self.pos += 1; } }
        if matches!(self.peek(), Some(b'e' | b'E')) { self.pos += 1; if matches!(self.peek(), Some(b'+' | b'-')) { self.pos += 1; } while matches!(self.peek(), Some(b'0'..=b'9')) { self.pos += 1; } }
        if self.pos == start { return Err(CoreError::InvalidNumber("json")); }
        Ok(String::from_utf8_lossy(&self.bytes[start..self.pos]).to_string())
    }
    fn parse_array(&mut self) -> CoreResult<JsonishValue> {
        self.bump();
        let mut items = Vec::new();
        loop {
            self.skip_ws();
            if self.peek() == Some(b']') { self.bump(); break; }
            if items.len() >= 4096 { return Err(CoreError::ParseLimitExceeded); }
            items.push(self.parse_value()?);
            self.skip_ws();
            match self.peek() { Some(b',') => { self.bump(); }, Some(b']') => { self.bump(); break; }, _ => return Err(CoreError::InvalidField { field: "json", reason: "expected comma or ]" }) }
        }
        Ok(JsonishValue::Array(items))
    }
    fn parse_object(&mut self) -> CoreResult<JsonishValue> {
        self.bump();
        let mut map = BTreeMap::new();
        loop {
            self.skip_ws();
            if self.peek() == Some(b'}') { self.bump(); break; }
            if map.len() >= 4096 { return Err(CoreError::ParseLimitExceeded); }
            let key = self.parse_string()?;
            self.skip_ws();
            if self.bump() != Some(b':') { return Err(CoreError::InvalidField { field: "json", reason: "expected colon" }); }
            let value = self.parse_value()?;
            map.insert(key, value);
            self.skip_ws();
            match self.peek() { Some(b',') => { self.bump(); }, Some(b'}') => { self.bump(); break; }, _ => return Err(CoreError::InvalidField { field: "json", reason: "expected comma or }" }) }
        }
        Ok(JsonishValue::Object(map))
    }
}

pub fn escape_json_string(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 8);
    for ch in input.chars() {
        match ch {
            '\"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}
