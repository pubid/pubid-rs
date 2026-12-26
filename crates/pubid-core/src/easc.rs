//! The easc flavor: the Euro-Asian Council for Standardization's
//! interstate documents — the `ПМГ` rules (`Правила по межгосударственной
//! стандартизации`) and the `РМГ` recommendations (`Рекомендации по
//! межгосударственной стандартизации`).
//!
//! An EASC identifier is `<series> [В ]<number>[-<year>]`: the series names
//! the document class, the optional Cyrillic `В` marks a defense-related
//! variant (stored as the Latin `V` for cross-script consistency), and the
//! year may be spelled in two or four digits behind an ASCII hyphen or a
//! Russian typographic dash.
//!
//! Both scripts parse — the Latin transliterations (`PMG`, `RMG`, `V`) are
//! accepted for round-tripping with English-language tooling — and the
//! canonical render is always Cyrillic, the form mgscatalog.by prints. The
//! hash keeps the Latin series (`PMG` / `RMG`), the `publisher: EASC`
//! default drops, and the URN is
//! `urn:easc:<series>[:<variant>]:<number>[:<year>]`
//! (`urn:easc:pmg:v:31:2001`).

use serde_json::{Map, Value};

use crate::artifact::easc_artifact;
use crate::bound::{capture_str, optional_hash_str};
use crate::error::{Error, Result};

/// The `_type` prefix every easc tag carries (the conformance router's
/// dispatch arm matches on it).
pub const KIND_PREFIX: &str = "pubid:easc:";

/// The artifact entry the grammar exposes.
pub const ENTRY: &str = "identifier";

/// The two EASC document classes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EascKind {
    /// `ПМГ` — the interstate rules (`ПМГ 03-2025`).
    Pmg,
    /// `РМГ` — the interstate recommendations (`РМГ 151-2025`).
    Rmg,
}

impl EascKind {
    /// The class's `_type` tag.
    pub fn type_tag(self) -> &'static str {
        match self {
            EascKind::Pmg => "pubid:easc:pmg",
            EascKind::Rmg => "pubid:easc:rmg",
        }
    }

    fn from_tag(tag: &str) -> Option<Self> {
        Some(match tag {
            "pubid:easc:pmg" => EascKind::Pmg,
            "pubid:easc:rmg" => EascKind::Rmg,
            _ => return None,
        })
    }

    /// The Latin canonical series (`PMG` / `RMG`).
    pub fn series(self) -> &'static str {
        match self {
            EascKind::Pmg => "PMG",
            EascKind::Rmg => "RMG",
        }
    }

    /// The Cyrillic series the canonical render prints.
    pub fn cyrillic_series(self) -> &'static str {
        match self {
            EascKind::Pmg => "ПМГ",
            EascKind::Rmg => "РМГ",
        }
    }

    /// `Easc.identifier_klass_for_series`: the class a parsed series names.
    fn from_series(series: &str) -> Option<Self> {
        Some(match series {
            "PMG" => EascKind::Pmg,
            "RMG" => EascKind::Rmg,
            _ => return None,
        })
    }
}

/// An EASC identifier — one of the two classes.
#[derive(Debug, Clone, PartialEq)]
pub struct EascIdentifier {
    /// The class.
    pub kind: EascKind,
    /// The defense-variant marker (the Latin `V`; the input may spell `В`).
    pub variant: Option<String>,
    /// The document number (`03`, `31`, `151`).
    pub number: Option<String>,
    /// The publication year, two or four digits.
    pub year: Option<String>,
}

impl EascIdentifier {
    /// Parse an input spelling (`Pubid::Easc::Identifier.parse`).
    pub fn parse(input: &str) -> Result<Self> {
        let artifact = easc_artifact()?;
        let bound = artifact.parse_and_bind(ENTRY, input)?;
        Self::build(&bound)
    }

    /// `Builder#build`: the series picks the class, the variant normalizes
    /// onto the Latin `V`, and an empty capture is absent.
    pub fn build(bound: &Value) -> Result<Self> {
        let series = bound
            .get("series")
            .and_then(capture_str)
            .unwrap_or_default();
        let series = series.to_uppercase();
        let series = match series.as_str() {
            "ПМГ" | "PMG" => "PMG",
            "РМГ" | "RMG" => "RMG",
            other => other,
        };
        let kind = EascKind::from_series(series).ok_or_else(|| Error::InvalidHash {
            detail: format!("unknown EASC series {series:?}"),
        })?;
        let variant = bound
            .get("variant")
            .and_then(capture_str)
            .filter(|variant| !variant.is_empty())
            .map(|variant| {
                let upper = variant.to_uppercase();
                if upper == "В" || upper == "V" {
                    "V".to_string()
                } else {
                    variant.to_string()
                }
            });
        Ok(EascIdentifier {
            kind,
            variant,
            number: non_empty(bound.get("number").and_then(capture_str)),
            year: non_empty(bound.get("year").and_then(capture_str)),
        })
    }

    /// Build from a canonical hash (`_type`-tagged attribute record).
    pub fn from_hash(hash: &Value) -> Result<Self> {
        let tag = hash
            .get("_type")
            .and_then(Value::as_str)
            .ok_or_else(|| Error::InvalidHash {
                detail: "missing _type".to_string(),
            })?;
        let kind = EascKind::from_tag(tag).ok_or_else(|| Error::InvalidHash {
            detail: format!("_type is not an easc class: {tag:?}"),
        })?;
        let series = optional_hash_str(hash, "series").unwrap_or_default();
        if !series.is_empty() && series != kind.series() {
            return Err(Error::InvalidHash {
                detail: format!("series {series:?} does not match {tag:?}"),
            });
        }
        Ok(EascIdentifier {
            kind,
            variant: optional_hash_str(hash, "variant").map(str::to_string),
            number: optional_hash_str(hash, "number").map(str::to_string),
            year: optional_hash_str(hash, "year").map(str::to_string),
        })
    }

    /// The canonical hash (the flat `key_value` table; the `publisher: EASC`
    /// default drops).
    pub fn to_hash(&self) -> Value {
        let mut object = Map::new();
        object.insert("_type".into(), self.kind.type_tag().into());
        object.insert("series".into(), self.kind.series().into());
        if let Some(variant) = &self.variant {
            object.insert("variant".into(), variant.clone().into());
        }
        if let Some(number) = &self.number {
            object.insert("number".into(), number.clone().into());
        }
        if let Some(year) = &self.year {
            object.insert("year".into(), year.clone().into());
        }
        Value::Object(object)
    }

    /// The canonical human representation — always Cyrillic
    /// (`Pubid::Easc::Renderer`).
    pub fn to_human(&self) -> String {
        let mut rendered = self.kind.cyrillic_series().to_string();
        if self.variant.as_deref() == Some("V") {
            rendered.push_str(" \u{0412}");
        }
        if let Some(number) = &self.number {
            rendered.push_str(&format!(" {number}"));
        }
        if let Some(year) = &self.year {
            rendered.push_str(&format!("-{year}"));
        }
        rendered
    }

    /// The `urn:easc:…` URN (`Pubid::Easc::UrnGenerator`).
    pub fn to_urn(&self) -> String {
        let mut parts = vec!["urn:easc".to_string(), self.kind.series().to_lowercase()];
        if let Some(variant) = &self.variant {
            parts.push(variant.to_lowercase());
        }
        parts.push(self.number.clone().unwrap_or_default());
        if let Some(year) = &self.year {
            parts.push(year.clone());
        }
        parts.join(":")
    }
}

/// An optional capture that is absent when empty (`Builder#stringify`).
fn non_empty(value: Option<&str>) -> Option<String> {
    value.filter(|value| !value.is_empty()).map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::{EascIdentifier, EascKind};
    use serde_json::json;

    fn parse(input: &str) -> EascIdentifier {
        EascIdentifier::parse(input).unwrap_or_else(|err| panic!("{input}: {err}"))
    }

    #[test]
    fn the_two_series() {
        let rmg = parse("\u{420}\u{41c}\u{413} 10-94");
        assert_eq!(rmg.kind, EascKind::Rmg);
        assert_eq!(
            rmg.to_hash(),
            json!({
                "_type": "pubid:easc:rmg",
                "series": "RMG",
                "number": "10",
                "year": "94",
            })
        );
        assert_eq!(rmg.to_human(), "\u{420}\u{41c}\u{413} 10-94");
        assert_eq!(rmg.to_urn(), "urn:easc:rmg:10:94");

        let pmg = parse("\u{41f}\u{41c}\u{413} 03-2025");
        assert_eq!(pmg.kind, EascKind::Pmg);
        assert_eq!(pmg.to_urn(), "urn:easc:pmg:03:2025");

        // The defense variant, and the Latin transliterations.
        let variant = parse("\u{41f}\u{41c}\u{413} \u{412} 31-2001");
        assert_eq!(variant.variant.as_deref(), Some("V"));
        assert_eq!(variant.to_human(), "\u{41f}\u{41c}\u{413} \u{412} 31-2001");
        assert_eq!(variant.to_urn(), "urn:easc:pmg:v:31:2001");
        let latin = parse("PMG V 31-2001");
        assert_eq!(latin, variant);
        assert_eq!(
            parse("RMG 151-2025").to_human(),
            "\u{420}\u{41c}\u{413} 151-2025"
        );
    }

    #[test]
    fn the_partial_reference() {
        let undated = parse("\u{420}\u{41c}\u{413} 29");
        assert!(undated.year.is_none());
        assert_eq!(undated.to_human(), "\u{420}\u{41c}\u{413} 29");
        assert_eq!(undated.to_urn(), "urn:easc:rmg:29");
    }

    #[test]
    fn round_trips_through_the_hash() {
        for input in [
            "\u{420}\u{41c}\u{413} 10-94",
            "\u{41f}\u{41c}\u{413} 03-2025",
            "\u{41f}\u{41c}\u{413} \u{412} 31-2001",
            "PMG V 31-2001",
            "\u{420}\u{41c}\u{413} 29",
        ] {
            let id = parse(input);
            let rebuilt = EascIdentifier::from_hash(&id.to_hash()).expect(input);
            assert_eq!(rebuilt, id, "{input}");
            assert_eq!(rebuilt.to_hash(), id.to_hash(), "{input}");
            assert_eq!(rebuilt.to_human(), id.to_human(), "{input}");
            assert_eq!(rebuilt.to_urn(), id.to_urn(), "{input}");
        }
    }

    #[test]
    fn rejects_what_the_gem_rejects() {
        for input in ["", "nonsense", "ISO 9001:2015", "\u{41f}\u{41c}\u{413}"] {
            assert!(
                EascIdentifier::parse(input).is_err(),
                "{input} unexpectedly parsed"
            );
        }
    }
}
