//! The ul flavor: UL designations (pubid#930) — the bare UL designation
//! UL's own catalogue and the BSI storefront print: `UL 62368-1`,
//! `UL 62368-1:2020`, `UL 94`, `UL 746C`, `UL 486A-486B`, `UL 60335-2-40`,
//! and the UL Canada mark the storefront resells its Canadian standards
//! under (`ULC 125`). The ANSI/UL joint designations (`ANSI/UL 4600`) stay
//! on the ansi flavor.
//!
//! The artifact binds `publisher`, `number` and `year`. The publisher is the
//! mark the designation prints — UL (the default, never serialized) or ULC;
//! the number is one string with its dash-joined parts (`62368-1`), and the
//! year follows a colon.

use crate::artifact::ul_artifact;
use crate::bound::{check_type, hash_str, optional_at, optional_hash_str};
use crate::error::{Error, Result};

/// The ul identifier (the single `pubid:ul:standard` leaf).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UlIdentifier {
    /// The document number (`94`, `62368-1`, `746C`).
    pub number: String,
    /// The edition year (`2020`).
    pub year: Option<String>,
    /// The publisher mark (`ULC`); `None` is the default `UL`.
    pub publisher: Option<String>,
}

impl UlIdentifier {
    /// The artifact entry the grammar exposes.
    pub const ENTRY: &'static str = "identifier";

    /// The default publisher mark: UL.
    pub const DEFAULT_PUBLISHER: &'static str = "UL";

    /// Parse an input through the vendored artifact.
    pub fn parse(input: &str) -> Result<Self> {
        let artifact = ul_artifact()?;
        let bound = artifact.parse_and_bind(Self::ENTRY, input)?;
        let read = |key: &'static str| optional_at(&bound, key).map(str::to_string);
        let publisher = read("publisher").filter(|p| p != Self::DEFAULT_PUBLISHER);
        Ok(Self {
            number: read("number").ok_or(Error::MissingAttribute { capture: "number" })?,
            year: read("year"),
            publisher,
        })
    }

    /// Build from a canonical hash (`_type`-tagged attribute record).
    pub fn from_hash(hash: &serde_json::Value) -> Result<Self> {
        check_type(hash, "pubid:ul:standard")?;
        let read = |field: &'static str| optional_hash_str(hash, field).map(str::to_string);
        let publisher = hash
            .get("publisher")
            .and_then(|p| p.get("body"))
            .and_then(serde_json::Value::as_str)
            .map(str::to_string)
            .filter(|p| p != Self::DEFAULT_PUBLISHER);
        Ok(Self {
            number: hash_str(hash, "number")?.to_string(),
            year: read("year"),
            publisher,
        })
    }

    /// The canonical hash: `_type` first, the present attributes, the
    /// default publisher dropped.
    pub fn to_hash(&self) -> serde_json::Value {
        let mut object = serde_json::Map::new();
        object.insert("_type".into(), "pubid:ul:standard".into());
        object.insert("number".into(), self.number.clone().into());
        if let Some(year) = &self.year {
            object.insert("year".into(), year.clone().into());
        }
        if let Some(publisher) = &self.publisher {
            object.insert("publisher".into(), serde_json::json!({ "body": publisher }));
        }
        serde_json::Value::Object(object)
    }

    /// The canonical human: `<publisher> <number>[:<year>]`.
    pub fn to_human(&self) -> String {
        let publisher = self.publisher.as_deref().unwrap_or(Self::DEFAULT_PUBLISHER);
        let mut result = format!("{publisher} {}", self.number);
        if let Some(year) = &self.year {
            result.push_str(&format!(":{year}"));
        }
        result
    }

    /// The URN: `urn:ul:<number>[:<year>]:standard`. The publisher mark is
    /// not in the URN (the gem drops it for ULC too).
    pub fn to_urn(&self) -> String {
        let mut parts = vec!["urn".to_string(), "ul".to_string(), self.number.clone()];
        if let Some(year) = &self.year {
            parts.push(year.clone());
        }
        parts.push("standard".to_string());
        parts.join(":")
    }
}

#[cfg(test)]
mod tests {
    use super::UlIdentifier;

    #[test]
    fn bare_and_dated_designations() {
        let id = UlIdentifier::parse("UL 62368-1:2020").expect("parse");
        assert_eq!(id.number, "62368-1");
        assert_eq!(id.year.as_deref(), Some("2020"));
        assert_eq!(id.publisher, None);
        assert_eq!(id.to_human(), "UL 62368-1:2020");
        assert_eq!(id.to_urn(), "urn:ul:62368-1:2020:standard");
    }

    #[test]
    fn ulc_mark_is_the_publisher_not_the_default() {
        let id = UlIdentifier::parse("ULC 125").expect("parse");
        assert_eq!(id.number, "125");
        assert_eq!(id.publisher.as_deref(), Some("ULC"));
        assert_eq!(id.to_human(), "ULC 125");
        assert_eq!(id.to_urn(), "urn:ul:125:standard");
        assert_eq!(
            id.to_hash(),
            serde_json::json!({
                "_type": "pubid:ul:standard",
                "number": "125",
                "publisher": { "body": "ULC" }
            })
        );
    }

    #[test]
    fn round_trips_through_the_hash() {
        let id = UlIdentifier::parse("UL 486A-486B").expect("parse");
        let rebuilt = UlIdentifier::from_hash(&id.to_hash()).expect("from_hash");
        assert_eq!(rebuilt, id);
    }
}
