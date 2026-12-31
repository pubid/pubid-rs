//! The pubid-scheme URN (`urn:pubid:…`) codec — the Rust mirror of the
//! Ruby `Pubid::PubidUrn` encoder/decoder (`lib/pubid/pubid_urn/`) and the
//! TS `src/pubid-urn/` port (pubid#656; the IANA NID registration draft,
//! pubid#808).
//!
//! `parse_pubid_urn` decodes a canonical `urn:pubid:<flavor>:…` URN to the
//! identifier it names, checking the canonical gate (the decoded hash must
//! re-encode to exactly the input, so one identifier has exactly one URN).
//! `generate_pubid_urn` is the encoder. The schema tables live in
//! `pubid_urn/schemas.rs`, generated from the ruby declarations.

pub mod schemas;

use serde_json::{Map, Value};

use crate::conformance::Identifier;
use crate::error::{Error, Result};
use schemas::{CoreSpec, FlavorSpec, SlotSpec, TypeSpec, FLAVORS, TYPES};

pub const PREFIX: &str = "urn:pubid:";
pub const MAX_LENGTH: usize = 16_000;
const NULL: &str = "~";

/// True for `urn:pubid:…` (the NID is case-insensitive, RFC 8141).
pub fn is_pubid_urn(input: &str) -> bool {
    input
        .as_bytes()
        .get(..PREFIX.len())
        .is_some_and(|head| head.eq_ignore_ascii_case(PREFIX.as_bytes()))
}

#[derive(Clone, Copy)]
struct Schema {
    flavor: &'static FlavorSpec,
    ty: &'static TypeSpec,
}

impl Schema {
    fn atoms(self) -> impl Iterator<Item = &'static SlotSpec> {
        self.flavor.atoms.iter().chain(self.ty.atoms.iter())
    }

    fn facets(self) -> impl Iterator<Item = &'static SlotSpec> {
        self.flavor.facets.iter().chain(self.ty.facets.iter())
    }

    fn type_tag(self) -> &'static str {
        self.ty.type_tag
    }
}

fn find_flavor(flavor: &str) -> Option<&'static FlavorSpec> {
    FLAVORS.iter().find(|f| f.flavor == flavor)
}

fn find_type(type_tag: &str) -> Option<Schema> {
    let flavor = flavor_segment_of(type_tag)?;
    let flavor_spec = find_flavor(flavor)?;
    let ty = TYPES
        .iter()
        .find(|t| t.flavor == flavor && t.type_tag == type_tag)?;
    Some(Schema {
        flavor: flavor_spec,
        ty,
    })
}

fn find_token(flavor: &str, token: &str) -> Option<Schema> {
    let flavor_spec = find_flavor(flavor)?;
    let ty = TYPES
        .iter()
        .find(|t| t.flavor == flavor && t.token == token)?;
    Some(Schema {
        flavor: flavor_spec,
        ty,
    })
}

fn flavor_segment_of(type_tag: &str) -> Option<&str> {
    type_tag.split(':').nth(1)
}

fn path_parts(path: &str) -> Vec<&str> {
    path.split('.').collect()
}

/// Regenerate the pubid-scheme URN of an identifier hash (the hash is
/// `Identifier#to_hash`'s output), including the `urn:pubid:` prefix.
pub fn generate_pubid_urn(hash: &Value) -> Result<String> {
    let body = encode_body(hash).map_err(Error::Urn)?;
    let urn = format!("{PREFIX}{body}");
    if urn.len() > MAX_LENGTH {
        return Err(Error::Urn(format!(
            "pubid URN exceeds {MAX_LENGTH} characters"
        )));
    }
    Ok(urn)
}

/// Parse a canonical pubid-scheme URN back into its identifier.
pub fn parse_pubid_urn(urn: &str) -> Result<Identifier> {
    if urn.len() > MAX_LENGTH {
        return Err(Error::Urn(format!("input exceeds {MAX_LENGTH} characters")));
    }
    if !is_pubid_urn(urn) {
        return Err(Error::Urn(format!("not a pubid-scheme URN: {urn:?}")));
    }
    let body = &urn[PREFIX.len()..];
    let hash =
        decode_body(body).map_err(|detail| Error::Urn(format!("pubid URN {body:?}: {detail}")))?;
    let identifier = Identifier::from_hash(&hash)
        .map_err(|err| Error::Urn(format!("pubid URN {body:?} does not build: {err}")))?;
    let canonical = encode_body(&identifier.to_hash())
        .map_err(|detail| Error::Urn(format!("{urn:?} does not re-encode: {detail}")))?;
    if canonical != body {
        return Err(Error::Urn(format!(
            "{urn:?} is not canonical; the canonical form is {:?}",
            format!("{PREFIX}{canonical}")
        )));
    }
    Ok(identifier)
}

/// Decode a canonical `urn:pubid:` URN for a caller that may also name
/// the flavor: the decoded flavor must agree with `requested` when one
/// is given.
pub fn urn_identifier_for(urn: &str, requested: Option<&str>) -> Result<(String, Identifier)> {
    let (name, identifier) = parse_pubid_urn_named(urn)?;
    if let Some(req) = requested {
        if req != name {
            return Err(Error::Urn(format!(
                "the URN names a {name} identifier, not {req}"
            )));
        }
    }
    Ok((name, identifier))
}

/// The ported flavor name (the conformance/testsuite name) for a URN
/// type-tag flavor segment: the three wire segments whose module name
/// differs (`cencenelec` -> `cen_cenelec`, `3gpp` -> `tgpp`,
/// `asdstan` -> `asd_stan`); every other segment is the module name.
pub fn urn_flavor_name(segment: &str) -> &str {
    match segment {
        "cencenelec" => "cen_cenelec",
        "3gpp" => "tgpp",
        "asdstan" => "asd_stan",
        other => other,
    }
}

/// Decode a canonical `urn:pubid:` URN to the ported flavor name and the
/// identifier (the resolution-service entry: the decoded identifier's
/// `_type` names the flavor).
pub fn parse_pubid_urn_named(urn: &str) -> Result<(String, Identifier)> {
    let identifier = parse_pubid_urn(urn)?;
    let hash = identifier.to_hash();
    let type_tag = hash
        .get("_type")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let segment = flavor_segment_of(type_tag).unwrap_or_default();
    let name = urn_flavor_name(segment);
    if !crate::conformance::implemented_flavors().contains(name) {
        return Err(Error::Urn(format!(
            "the URN names the unported flavor {name:?}"
        )));
    }
    Ok((name.to_string(), identifier))
}

// ---------------------------------------------------------------------------
// The escape (lib/pubid/pubid_urn/escape.rb)
// ---------------------------------------------------------------------------

fn is_safe(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '-'
}

fn escape_encode(value: &str) -> String {
    let mut out = String::new();
    for ch in value.chars() {
        if is_safe(ch) {
            out.push(ch);
        } else {
            force_char(&mut out, ch);
        }
    }
    out
}

fn force_char(out: &mut String, ch: char) {
    let mut buf = [0u8; 4];
    for byte in ch.encode_utf8(&mut buf).as_bytes() {
        out.push_str(&format!("~{byte:02X}"));
    }
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn escape_decode(token: &str) -> std::result::Result<String, String> {
    let bytes = token.as_bytes();
    let mut out: Vec<u8> = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'~' {
            let h1 =
                bytes.get(i + 1).copied().and_then(hex_val).ok_or_else(|| {
                    format!("bad character or escape in pubid URN value {token:?}")
                })?;
            let h2 =
                bytes.get(i + 2).copied().and_then(hex_val).ok_or_else(|| {
                    format!("bad character or escape in pubid URN value {token:?}")
                })?;
            out.push((h1 << 4) | h2);
            i += 3;
        } else if is_safe(b as char) {
            out.push(b);
            i += 1;
        } else {
            return Err(format!(
                "bad character or escape in pubid URN value {token:?}"
            ));
        }
    }
    String::from_utf8(out).map_err(|_| format!("escape in pubid URN value {token:?} is not UTF-8"))
}

// ---------------------------------------------------------------------------
// Structure (lib/pubid/pubid_urn.rb)
// ---------------------------------------------------------------------------

fn structural(token: &str) -> bool {
    let bytes = token.as_bytes();
    if let Some(first) = bytes.first() {
        if first.is_ascii_lowercase() {
            let mut i = 1;
            while i < bytes.len() && (bytes[i].is_ascii_lowercase() || bytes[i].is_ascii_digit()) {
                i += 1;
            }
            if i == bytes.len() || bytes[i] == b'-' {
                return true;
            }
        }
    }
    match token.split_once('.') {
        Some((left, right)) => {
            !right.is_empty()
                && right
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
                && right.as_bytes()[0].is_ascii_lowercase()
                && left
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
                && left.bytes().any(|b| b.is_ascii_lowercase())
        }
        None => false,
    }
}

fn split_token<'a>(token: &'a str, flavor: &'a str) -> (&'a str, &'a str) {
    match token.split_once('.') {
        Some((owner, name)) => (owner, name),
        None => (flavor, token),
    }
}

fn split_top(body: &str, sep: char, allow_empty: bool) -> std::result::Result<Vec<String>, String> {
    let mut parts = Vec::new();
    let mut depth: i32 = 0;
    let mut current = String::new();
    for ch in body.chars() {
        if ch == '(' {
            depth += 1;
        }
        if ch == ')' {
            depth -= 1;
            if depth < 0 {
                return Err(format!("unbalanced bracket in {body:?}"));
            }
        }
        if ch == sep && depth == 0 {
            parts.push(std::mem::take(&mut current));
        } else {
            current.push(ch);
        }
    }
    if depth != 0 {
        return Err(format!("unbalanced bracket in {body:?}"));
    }
    parts.push(current);
    if !allow_empty && parts.iter().any(|part| part.is_empty()) {
        return Err(format!("empty segment in {body:?}"));
    }
    Ok(parts)
}

// ---------------------------------------------------------------------------
// Paths (lib/pubid/pubid_urn/paths.rb)
// ---------------------------------------------------------------------------

fn blank(value: &Value) -> bool {
    match value {
        Value::Object(map) => map.values().all(blank),
        Value::Array(items) => items.iter().all(blank),
        _ => false,
    }
}

/// Write `value` at the dotted path (a null value writes nothing).
fn put(container: &mut Map<String, Value>, parts: &[&str], value: Value) {
    if value.is_null() || parts.is_empty() {
        return;
    }
    let key = parts[0];
    let rest = &parts[1..];
    if rest.is_empty() {
        container.insert(key.to_string(), value);
    } else if rest[0] == "*" {
        put_elements(container, key, value, &rest[1..]);
    } else {
        let entry = container
            .entry(key.to_string())
            .or_insert_with(|| Value::Object(Map::new()));
        if !entry.is_object() {
            *entry = Value::Object(Map::new());
        }
        if let Value::Object(map) = entry {
            put(map, rest, value);
        }
    }
}

fn put_elements(container: &mut Map<String, Value>, key: &str, values: Value, rest: &[&str]) {
    if rest.is_empty() {
        container.insert(key.to_string(), values);
        return;
    }
    let entry = container
        .entry(key.to_string())
        .or_insert_with(|| Value::Array(Vec::new()));
    if !entry.is_array() {
        *entry = Value::Array(Vec::new());
    }
    let items = match values {
        Value::Array(items) => items,
        other => vec![other],
    };
    if let Value::Array(elements) = entry {
        for (i, value) in items.into_iter().enumerate() {
            if value.is_null() {
                continue;
            }
            if elements.len() <= i {
                elements.resize(i + 1, Value::Null);
            }
            if !elements[i].is_object() {
                elements[i] = Value::Object(Map::new());
            }
            if let Value::Object(map) = &mut elements[i] {
                put(map, rest, value);
            }
        }
    }
}

/// Take (remove) the value at the dotted path; null when absent.
fn take(container: &mut Map<String, Value>, parts: &[&str]) -> Value {
    if parts.is_empty() {
        return Value::Null;
    }
    let key = parts[0];
    let rest = &parts[1..];
    if !container.contains_key(key) {
        return Value::Null;
    }
    if rest.is_empty() {
        return container.remove(key).unwrap_or(Value::Null);
    }
    if rest[0] == "*" {
        return take_elements(container, key, &rest[1..]);
    }
    match container.get_mut(key) {
        Some(Value::Object(map)) => take(map, rest),
        Some(_) => {
            if rest.len() == 1 {
                container.remove(key).unwrap_or(Value::Null)
            } else {
                Value::Null
            }
        }
        None => Value::Null,
    }
}

fn take_elements(container: &mut Map<String, Value>, key: &str, rest: &[&str]) -> Value {
    if rest.is_empty() {
        return container.remove(key).unwrap_or(Value::Null);
    }
    let Some(Value::Array(elements)) = container.get_mut(key) else {
        return Value::Null;
    };
    let mut values: Vec<Value> = Vec::with_capacity(elements.len());
    for element in elements.iter_mut() {
        if element.is_object() {
            if let Value::Object(map) = element {
                values.push(take(map, rest));
            }
        } else if rest.len() == 1 && !element.is_null() {
            let scalar = element.clone();
            *element = Value::Object(Map::new());
            values.push(scalar);
        } else {
            values.push(Value::Null);
        }
    }
    if values.iter().all(Value::is_null) {
        Value::Null
    } else {
        Value::Array(values)
    }
}

// ---------------------------------------------------------------------------
// The decoder (lib/pubid/pubid_urn/decoder.rb)
// ---------------------------------------------------------------------------

fn decode_body(body: &str) -> std::result::Result<Value, String> {
    let Some((flavor, rest)) = body.split_once(':') else {
        return Err("no type segment".to_string());
    };
    if rest.is_empty() {
        return Err("no type segment".to_string());
    }
    decode_identifier(rest, flavor)
}

fn decode_identifier(body: &str, flavor: &str) -> std::result::Result<Value, String> {
    let tokens = split_top(body, ':', false)?;
    let mut nodes: Vec<Map<String, Value>> = Vec::new();
    let mut schemas: Vec<Schema> = Vec::new();
    let mut i = 0usize;
    while i < tokens.len() {
        let token = tokens[i].as_str();
        if token == "f" {
            decode_facets(&tokens[i + 1..], &mut nodes, &schemas)?;
            break;
        }
        let schema = node_schema(token, flavor)?;
        let mut node = Map::new();
        node.insert(
            "_type".to_string(),
            Value::String(schema.type_tag().to_string()),
        );
        i = decode_core(&tokens, i + 1, &mut node, schema)?;
        i = decode_atoms(&tokens, i, &mut node, schema)?;
        nodes.push(node);
        schemas.push(schema);
    }
    if nodes.is_empty() {
        return Err("no identifier".to_string());
    }
    let mut value: Option<Value> = None;
    for node in nodes {
        let mut map = node;
        if let Some(previous) = value.take() {
            map.insert("base".to_string(), previous);
        }
        value = Some(Value::Object(map));
    }
    Ok(value.unwrap_or(Value::Null))
}

fn node_schema(token: &str, flavor: &str) -> std::result::Result<Schema, String> {
    if token == "type" {
        return Err("type-metadata URN names a type, not a document".to_string());
    }
    if structural(token) {
        let (owner, name) = split_token(token, flavor);
        if let Some(schema) = find_token(owner, name) {
            return Ok(schema);
        }
    }
    Err(format!("unknown type or segment {token:?}"))
}

fn decode_core(
    tokens: &[String],
    index: usize,
    node: &mut Map<String, Value>,
    schema: Schema,
) -> std::result::Result<usize, String> {
    let mut i = index;
    for core in schema.ty.core {
        if i >= tokens.len() {
            break;
        }
        let token = tokens[i].as_str();
        if structural(token) {
            break;
        }
        if token != NULL {
            let value = core_value(token, core.kind)?;
            put(node, &path_parts(core.path), value);
        }
        i += 1;
    }
    Ok(i)
}

fn core_value(token: &str, kind: &str) -> std::result::Result<Value, String> {
    if kind == "int" {
        integer(token)
    } else {
        Ok(Value::String(escape_decode(token)?))
    }
}

fn decode_atoms(
    tokens: &[String],
    index: usize,
    node: &mut Map<String, Value>,
    schema: Schema,
) -> std::result::Result<usize, String> {
    let mut last: i64 = -1;
    let mut i = index;
    while i < tokens.len() {
        let token = tokens[i].as_str();
        let Some(position) = atom_position(schema, token) else {
            break;
        };
        if position as i64 <= last {
            return Err(format!("atom {token:?} is out of order or repeated"));
        }
        last = position as i64;
        let atom = schema
            .atoms()
            .nth(position)
            .ok_or_else(|| format!("atom {token:?} has no schema slot"))?;
        let raw = token.split_once('-').map(|(_, rest)| rest).unwrap_or("");
        let value = atom_value(raw, atom)?;
        put(node, &path_parts(atom.path), value);
        i += 1;
    }
    Ok(i)
}

fn atom_position(schema: Schema, token: &str) -> Option<usize> {
    let prefix = token.split_once('-').map(|(p, _)| p)?;
    if let Some(position) = schema.atoms().position(|a| a.name == prefix) {
        return Some(position);
    }
    // Legacy atom spellings, decode-only (iho `checks-<NNN>` -> `product`).
    if schema.flavor.flavor == "iho" && prefix == "checks" {
        return schema.atoms().position(|a| a.name == "product");
    }
    None
}

fn atom_value(raw: &str, atom: &SlotSpec) -> std::result::Result<Value, String> {
    match atom.kind {
        "int" => integer(raw),
        "id" => nested(raw),
        "ids" => {
            let mut out = Vec::new();
            for item in split_top(raw, ',', false)? {
                out.push(nested(&item)?);
            }
            Ok(Value::Array(out))
        }
        "edges" => decode_edges(raw),
        kind => slot_value(raw, kind),
    }
}

fn decode_edges(raw: &str) -> std::result::Result<Value, String> {
    let mut out = Vec::new();
    for item in split_top(raw, ',', false)? {
        out.push(decode_edge(&item)?);
    }
    Ok(Value::Array(out))
}

fn decode_edge(item: &str) -> std::result::Result<Value, String> {
    let mut parts = split_top(item, '-', false)?;
    if parts.len() < 2 {
        return Err(format!("bad relation edge {item:?}"));
    }
    let edge_type = parts.remove(0);
    if edge_type.is_empty()
        || !edge_type.as_bytes()[0].is_ascii_lowercase()
        || !edge_type
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
    {
        return Err(format!("bad relation type {edge_type:?}"));
    }
    let targets = identifier_group(&parts.remove(0))?;
    let mut edge = Map::new();
    edge.insert("type".to_string(), Value::String(edge_type));
    edge.insert("targets".to_string(), Value::Array(targets));
    let mut intermediates = Vec::new();
    for part in parts {
        if part == "approved" {
            edge.insert("approved_amendments_flag".to_string(), Value::Bool(true));
        } else if part.starts_with('(') {
            intermediates.extend(identifier_group(&part)?);
        } else {
            return Err(format!("bad relation clause {part:?}"));
        }
    }
    if !intermediates.is_empty() {
        edge.insert(
            "intermediate_amendments".to_string(),
            Value::Array(intermediates),
        );
    }
    Ok(Value::Object(edge))
}

fn identifier_group(raw: &str) -> std::result::Result<Vec<Value>, String> {
    if !raw.starts_with('(') || !raw.ends_with(')') {
        return Err(format!("nested identifier list {raw:?} needs brackets"));
    }
    let inner = &raw[1..raw.len() - 1];
    let mut out = Vec::new();
    for item in split_top(inner, ',', false)? {
        out.push(nested(&item)?);
    }
    Ok(out)
}

fn slot_value(raw: &str, kind: &str) -> std::result::Result<Value, String> {
    if kind == "list" || kind == "bools" {
        let mut out = Vec::new();
        for item in split_top(raw, ',', true)? {
            if item == NULL {
                out.push(Value::Null);
            } else {
                out.push(scalar(&item, kind)?);
            }
        }
        return Ok(Value::Array(out));
    }
    scalar(raw, kind)
}

fn scalar(raw: &str, kind: &str) -> std::result::Result<Value, String> {
    if kind == "bool" || kind == "bools" {
        return match raw {
            "true" => Ok(Value::Bool(true)),
            "false" => Ok(Value::Bool(false)),
            _ => Err(format!("{raw:?} is not a boolean")),
        };
    }
    Ok(Value::String(escape_decode(raw)?))
}

fn integer(raw: &str) -> std::result::Result<Value, String> {
    let digits = raw.strip_prefix('-').unwrap_or(raw);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("{raw:?} is not an integer"));
    }
    let value: i64 = raw
        .parse()
        .map_err(|_| format!("{raw:?} is not an integer"))?;
    Ok(Value::Number(value.into()))
}

fn nested(raw: &str) -> std::result::Result<Value, String> {
    if !raw.starts_with('(') || !raw.ends_with(')') {
        return Err(format!("nested identifier {raw:?} needs brackets"));
    }
    decode_body(&raw[1..raw.len() - 1])
}

fn decode_facets(
    tokens: &[String],
    nodes: &mut [Map<String, Value>],
    schemas: &[Schema],
) -> std::result::Result<(), String> {
    if tokens.is_empty() {
        return Err("empty facet group".to_string());
    }
    for token in tokens {
        let Some((index_part, rest)) = token.split_once('.') else {
            return Err(format!("bad facet {token:?}"));
        };
        if index_part.is_empty() || !index_part.bytes().all(|b| b.is_ascii_digit()) {
            return Err(format!("bad facet {token:?}"));
        }
        let index: usize = index_part
            .parse()
            .map_err(|_| format!("bad facet {token:?}"))?;
        let Some((name, raw)) = rest.split_once('-') else {
            return Err(format!("bad facet {token:?}"));
        };
        if name.is_empty()
            || !name
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        {
            return Err(format!("bad facet {token:?}"));
        }
        let Some(schema) = schemas.get(index) else {
            return Err(format!("facet {token:?} has no node"));
        };
        let Some(facet) = schema.facets().find(|f| f.name == name) else {
            return Err(format!("bad facet {token:?}"));
        };
        let value = slot_value(raw, facet.kind)?;
        put(&mut nodes[index], &path_parts(facet.path), value);
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// The encoder (lib/pubid/pubid_urn/encoder.rb)
// ---------------------------------------------------------------------------

fn encode_body(hash: &Value) -> std::result::Result<String, String> {
    let flavor = hash
        .get("_type")
        .and_then(Value::as_str)
        .and_then(flavor_segment_of)
        .ok_or_else(|| format!("identifier hash has no _type: {}", inspect(hash)))?;
    let body = encode_identifier(hash, flavor)?;
    Ok(format!("{flavor}:{body}"))
}

fn encode_identifier(hash: &Value, flavor: &str) -> std::result::Result<String, String> {
    let mut segments: Vec<String> = Vec::new();
    let mut facets: Vec<String> = Vec::new();
    for (index, node) in chain(hash)?.into_iter().enumerate() {
        let type_tag = node
            .get("_type")
            .and_then(Value::as_str)
            .ok_or_else(|| "identifier node has no _type".to_string())?;
        let schema =
            find_type(type_tag).ok_or_else(|| format!("no pubid URN schema for {type_tag:?}"))?;
        let mut copy = node;
        copy.remove("_type");
        segments.push(token(schema, Some(flavor)));
        segments.extend(core_segments(&mut copy, schema)?);
        segments.extend(atom_segments(&mut copy, schema)?);
        facets.extend(facet_segments(&mut copy, schema, index)?);
        check_placed(&copy, schema)?;
    }
    if !facets.is_empty() {
        segments.push("f".to_string());
        segments.extend(facets);
    }
    Ok(segments.join(":"))
}

fn chain(hash: &Value) -> std::result::Result<Vec<Map<String, Value>>, String> {
    let mut nodes: Vec<Map<String, Value>> = Vec::new();
    let mut node = hash.clone();
    loop {
        let Some(object) = node.as_object() else {
            return Err(format!(
                "a pubid URN base must be an identifier hash, got {}",
                inspect(&node)
            ));
        };
        if !object.get("_type").is_some_and(Value::is_string) {
            return Err(format!(
                "a pubid URN base must be an identifier hash, got {}",
                inspect(&node)
            ));
        }
        let mut copy = object.clone();
        let base = copy.remove("base");
        nodes.push(copy);
        match base {
            Some(next) if !next.is_null() => node = next,
            _ => break,
        }
    }
    nodes.reverse();
    Ok(nodes)
}

fn token(schema: Schema, flavor: Option<&str>) -> String {
    if Some(schema.flavor.flavor) == flavor {
        schema.ty.token.to_string()
    } else {
        format!("{}.{}", schema.ty.flavor, schema.ty.token)
    }
}

fn core_segments(
    node: &mut Map<String, Value>,
    schema: Schema,
) -> std::result::Result<Vec<String>, String> {
    let mut values: Vec<Value> = schema
        .ty
        .core
        .iter()
        .map(|core| take(node, &path_parts(core.path)))
        .collect();
    while values.last().is_some_and(Value::is_null) {
        values.pop();
    }
    let mut out = Vec::new();
    for (i, value) in values.into_iter().enumerate() {
        if value.is_null() {
            out.push(NULL.to_string());
        } else if schema.ty.core[i].kind == "int" {
            out.push(core_integer(&value, schema, &schema.ty.core[i])?);
        } else {
            out.push(encode_core_value(&value, schema)?);
        }
    }
    Ok(out)
}

fn core_integer(
    value: &Value,
    schema: Schema,
    core: &CoreSpec,
) -> std::result::Result<String, String> {
    match value.as_i64() {
        Some(number) => Ok(number.to_string()),
        None => Err(format!(
            "{} {}: {} is not int",
            schema.type_tag(),
            core.path,
            inspect(value)
        )),
    }
}

fn encode_core_value(value: &Value, schema: Schema) -> std::result::Result<String, String> {
    let Some(text) = value.as_str() else {
        return Err(format!(
            "core value of {} must be a non-empty String, got {}",
            schema.type_tag(),
            inspect(value)
        ));
    };
    if text.is_empty() {
        return Err(format!(
            "core value of {} must be a non-empty String, got {}",
            schema.type_tag(),
            inspect(value)
        ));
    }
    let encoded = escape_encode(text);
    if !structural(&encoded) {
        return Ok(encoded);
    }
    let mut chars = text.chars();
    let Some(first) = chars.next() else {
        return Ok(encoded);
    };
    let mut out = String::new();
    force_char(&mut out, first);
    out.push_str(&escape_encode(&chars.collect::<String>()));
    Ok(out)
}

fn atom_segments(
    node: &mut Map<String, Value>,
    schema: Schema,
) -> std::result::Result<Vec<String>, String> {
    let mut out = Vec::new();
    for atom in schema.atoms() {
        let value = take(node, &path_parts(atom.path));
        if value.is_null() {
            continue;
        }
        out.push(format!(
            "{}-{}",
            atom.name,
            encode_atom_value(&value, atom, schema)?
        ));
    }
    Ok(out)
}

fn encode_atom_value(
    value: &Value,
    atom: &SlotSpec,
    schema: Schema,
) -> std::result::Result<String, String> {
    match atom.kind {
        "int" => match value.as_i64() {
            Some(number) => Ok(number.to_string()),
            None => Err(format!(
                "{} {}: {} is not int",
                schema.type_tag(),
                atom.path,
                inspect(value)
            )),
        },
        "id" => match value.as_object() {
            Some(_) => nested_encoded(value),
            None => Err(format!(
                "{} {}: {} is not id",
                schema.type_tag(),
                atom.path,
                inspect(value)
            )),
        },
        "ids" => {
            let Some(items) = value.as_array() else {
                return Err(format!(
                    "{} {}: {} is not ids",
                    schema.type_tag(),
                    atom.path,
                    inspect(value)
                ));
            };
            let mut out = Vec::new();
            for item in items {
                if !item.is_object() {
                    return Err(format!(
                        "{} {}: {} is not a hash",
                        schema.type_tag(),
                        atom.path,
                        inspect(item)
                    ));
                }
                out.push(nested_encoded(item)?);
            }
            Ok(out.join(","))
        }
        "edges" => {
            let Some(items) = value.as_array() else {
                return Err(format!(
                    "{} {}: {} is not edges",
                    schema.type_tag(),
                    atom.path,
                    inspect(value)
                ));
            };
            let mut out = Vec::new();
            for item in items {
                out.push(edge_value(item, atom, schema)?);
            }
            Ok(out.join(","))
        }
        kind => slot_value_out(value, kind, atom, schema),
    }
}

fn slot_value_out(
    value: &Value,
    kind: &str,
    slot: &SlotSpec,
    schema: Schema,
) -> std::result::Result<String, String> {
    if kind == "list" || kind == "bools" {
        let Some(items) = value.as_array() else {
            return Err(format!(
                "{} {}: {} is not {}",
                schema.type_tag(),
                slot.path,
                inspect(value),
                kind
            ));
        };
        let element_kind = if kind == "bools" { "bool" } else { "string" };
        let mut out = Vec::new();
        for item in items {
            if item.is_null() {
                out.push(NULL.to_string());
            } else {
                out.push(scalar_out(item, element_kind, slot, schema)?);
            }
        }
        return Ok(out.join(","));
    }
    scalar_out(value, kind, slot, schema)
}

fn scalar_out(
    value: &Value,
    kind: &str,
    slot: &SlotSpec,
    schema: Schema,
) -> std::result::Result<String, String> {
    if kind == "bool" || kind == "bools" {
        return match value.as_bool() {
            Some(true) => Ok("true".to_string()),
            Some(false) => Ok("false".to_string()),
            None => Err(format!(
                "{} {}: {} is not bool",
                schema.type_tag(),
                slot.path,
                inspect(value)
            )),
        };
    }
    match value.as_str() {
        Some(text) => Ok(escape_encode(text)),
        None => Err(format!(
            "{} {}: {} is not string",
            schema.type_tag(),
            slot.path,
            inspect(value)
        )),
    }
}

fn facet_segments(
    node: &mut Map<String, Value>,
    schema: Schema,
    index: usize,
) -> std::result::Result<Vec<String>, String> {
    let mut out = Vec::new();
    for facet in schema.facets() {
        let value = take(node, &path_parts(facet.path));
        if value.is_null() {
            continue;
        }
        out.push(format!(
            "{index}.{}-{}",
            facet.name,
            slot_value_out(&value, facet.kind, facet, schema)?
        ));
    }
    Ok(out)
}

fn nested_encoded(hash: &Value) -> std::result::Result<String, String> {
    Ok(format!("({})", encode_body(hash)?))
}

fn edge_value(
    edge: &Value,
    atom: &SlotSpec,
    schema: Schema,
) -> std::result::Result<String, String> {
    let Some(object) = edge.as_object() else {
        return Err(format!(
            "{} {}: {} is not a relation edge",
            schema.type_tag(),
            atom.path,
            inspect(edge)
        ));
    };
    let edge_type = object.get("type").and_then(Value::as_str).unwrap_or("");
    if edge_type.is_empty()
        || !edge_type.as_bytes()[0].is_ascii_lowercase()
        || !edge_type
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
    {
        return Err(format!(
            "{} {}: {} is not a relation type",
            schema.type_tag(),
            atom.path,
            inspect(&object.get("type").cloned().unwrap_or(Value::Null))
        ));
    }
    let Some(targets) = object.get("targets").and_then(Value::as_array) else {
        return Err(format!(
            "{} {}: the {edge_type:?} edge states no targets",
            schema.type_tag(),
            atom.path
        ));
    };
    if targets.is_empty() {
        return Err(format!(
            "{} {}: the {edge_type:?} edge states no targets",
            schema.type_tag(),
            atom.path
        ));
    }
    let rendered_targets = targets
        .iter()
        .map(nested_encoded)
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let mut parts = vec![format!("{edge_type}-({})", rendered_targets.join(","))];
    if let Some(intermediates) = object
        .get("intermediate_amendments")
        .and_then(Value::as_array)
    {
        if !intermediates.is_empty() {
            let rendered = intermediates
                .iter()
                .map(nested_encoded)
                .collect::<std::result::Result<Vec<_>, _>>()?;
            parts.push(format!("({})", rendered.join(",")));
        }
    }
    if object.get("approved_amendments_flag") == Some(&Value::Bool(true)) {
        parts.push("approved".to_string());
    }
    Ok(parts.join("-"))
}

fn check_placed(node: &Map<String, Value>, schema: Schema) -> std::result::Result<(), String> {
    let left: Map<String, Value> = node
        .iter()
        .filter(|(_, value)| !blank(value))
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect();
    if left.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "the pubid URN schema of {} does not place {}",
            schema.type_tag(),
            inspect(&Value::Object(left))
        ))
    }
}

fn inspect(value: &Value) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| value.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLES: &[(&str, &str)] = &[
        ("urn:pubid:iso:is:9001:year-2015", "ISO 9001:2015"),
        (
            "urn:pubid:iso:is:29500:co-IEC:part-1:year-2011",
            "ISO/IEC 29500-1:2011",
        ),
        (
            "urn:pubid:iec:is:60050:part-111:year-1996",
            "IEC 60050-111:1996",
        ),
        (
            "urn:pubid:bsi:cencenelec.en:1073:part-2:year-2002:aen",
            "BS EN 1073-2:2002",
        ),
        ("urn:pubid:bsi:bs:5950:part-1:year-2000", "BS 5950-1:2000"),
        (
            "urn:pubid:ieee:std:802:part-3:year-2022:stage-Std:f:0.sep-.",
            "IEEE Std 802.3-2022",
        ),
        ("urn:pubid:itu:rec:711:sector-T:series-G", "ITU-T G.711"),
        (
            "urn:pubid:etsi:es:300~20175:type-EN:part-1",
            "ETSI EN 300 175-1",
        ),
        // BSI Tranche B atoms (pubid#912): the slash sub-part, the Section
        // Chapter suffix, the DC suffix/prefix spellings and the EP edition.
        (
            "urn:pubid:bsi:bs:1673:part-5:year-1963:ssub-~2F5.1",
            "BS 1673-5/5.1:1963",
        ),
        (
            "urn:pubid:bsi:section:1133:year-1981:secid-7:secfmt-space:chapid-7.5",
            "BS 1133 Section 7 Chapter 7.5:1981",
        ),
        ("urn:pubid:bsi:cd:30342695:year-2017:dctail-DC", "17/30342695DC"),
        ("urn:pubid:bsi:cd:30366495:year-2017:dcprefix-DC", "DC17/30366495"),
        (
            "urn:pubid:bsi:eb:200:ed-3.0:typeabbr-EP:typename-Electronic~20Publication:typetypecode-ep:stageabbr-EP:stagename-Electronic~20Publication:stagecode-published:stagehs-60.00,60.60:tsabbr-EP:tsname-Electronic~20Publication:tscode-pubep:tsstagecode-published:tstypecode-ep:tshs-60.00,60.60",
            "EP 200 Version 3.0",
        ),
    ];

    #[test]
    fn decodes_and_reencodes_sample_urns() {
        for (urn, human) in SAMPLES {
            let (flavor, identifier) =
                parse_pubid_urn_named(urn).unwrap_or_else(|err| panic!("{urn}: {err}"));
            assert!(!flavor.is_empty());
            assert_eq!(identifier.to_human(), *human, "{urn}");
            assert_eq!(
                generate_pubid_urn(&identifier.to_hash()).unwrap(),
                *urn,
                "{urn}"
            );
        }
    }

    #[test]
    fn rejects_non_canonical_and_malformed_urns() {
        // decodes to 9001 but through redundant escapes: not canonical
        assert!(parse_pubid_urn("urn:pubid:iso:is:~39~30~30~31:year-2015").is_err());
        // atom out of order
        assert!(parse_pubid_urn("urn:pubid:iso:is:29500:part-1:co-IEC:year-2011").is_err());
        assert!(parse_pubid_urn("urn:pubid:iso:").is_err());
        assert!(parse_pubid_urn("urn:pubid:nope:is:1").is_err());
        assert!(parse_pubid_urn("not-a-urn").is_err());
        // a multibyte character across the prefix width is not a urn (the
        // prefix check must not slice the string at a non-char boundary)
        assert!(!is_pubid_urn("123456789–x"));
        assert!(!is_pubid_urn("urn:pubid"));
        assert!(is_pubid_urn("URN:PUBID:iso:is:9001"));
    }
}
