//! The `calconnect_pfs` flavor: the PFS-compiled CalConnect scheme.
//!
//! This is a **compiled** flavor: its grammar is pubid-grammar's
//! `definitions/calconnect.pfs` compiled into the vendored
//! `artifacts/calconnect_pfs.json` envelope. The definition declares the
//! scheme's canonical wire tag (`pubid:calconnect:standard`) and URN
//! namespace (`calconnect`), so this module carries the scheme's identity:
//! the CalConnect Standard document (`CC 11001:2024`, the series faces
//! `CC/DIR 10006:2019`, `CC/A 0812-1:2008`, `CC/WD 51017:2024-07-23`).
//!
//! The crate carries no coded `calconnect` flavor, so the model lives here
//! (one scheme, one `_type`, one identity); a future coded port would
//! return this same identifier, exactly as the `doi_pfs` / `cen_pfs` twins
//! return their coded flavors' identities.
//!
//! # The wire and the two faces
//!
//! The definition's columns are flat — `series`, `number`, and the
//! publication date as the shared flat `year` / `month` / `day` scalars
//! (an absent column serializes nothing, so a yearless partial reference
//! matches by excluding the date):
//!
//! - the human prints the publisher token `CC`, the `/series` face when a
//!   series is present, the number, and the date behind a colon — with the
//!   month and day joining only when BOTH are present
//!   (`CC 11001:2024`, `CC/WD 51017:2024-07-23`);
//! - the URN is `urn:calconnect:` + the present columns in order, the date
//!   group joining its fields with `-` (`urn:calconnect:18011`,
//!   `urn:calconnect:Adv:0707.1:2007`).

use serde_json::Value;

use crate::artifact::calconnect_pfs_artifact;
use crate::bound::{bound_str, check_type, hash_str, optional_hash_str};
use crate::error::Result;

/// A CalConnect Standard identifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalconnectIdentifier {
    /// The series face (`DIR`, `Adv`, `A`, `R`, `S`, `WD`, `CD`, `FDS`).
    pub series: Option<String>,
    /// The document number (`11001`, `0707.1`, `0812-1`).
    pub number: String,
    /// The publication year.
    pub year: Option<String>,
    /// The publication month (zero-padded).
    pub month: Option<String>,
    /// The publication day.
    pub day: Option<String>,
}

impl CalconnectIdentifier {
    /// The polymorphic type tag carried first in the canonical hash (the
    /// scheme's single class).
    pub const TYPE: &'static str = "pubid:calconnect:standard";

    /// The artifact entry the grammar exposes.
    pub const ENTRY: &'static str = "identifier";

    /// Parse an input through the vendored artifact (bound hash) and bind
    /// the definition's columns.
    pub fn parse(input: &str) -> Result<Self> {
        let artifact = calconnect_pfs_artifact()?;
        let bound = artifact.parse_and_bind(Self::ENTRY, input)?;
        let read = |key: &'static str| crate::bound::optional_at(&bound, key).map(str::to_string);
        Ok(Self {
            series: read("series"),
            number: bound_str(&bound, "number")?.to_string(),
            year: read("year"),
            month: read("month"),
            day: read("day"),
        })
    }

    /// Build from a canonical hash (`_type`-tagged attribute record).
    pub fn from_hash(hash: &Value) -> Result<Self> {
        check_type(hash, Self::TYPE)?;
        let read = |field: &'static str| optional_hash_str(hash, field).map(str::to_string);
        Ok(Self {
            series: read("series"),
            number: hash_str(hash, "number")?.to_string(),
            year: read("year"),
            month: read("month"),
            day: read("day"),
        })
    }

    /// The canonical hash: `_type` first, then the present columns.
    pub fn to_hash(&self) -> Value {
        let mut object = serde_json::Map::new();
        object.insert("_type".into(), Self::TYPE.into());
        if let Some(series) = &self.series {
            object.insert("series".into(), series.clone().into());
        }
        object.insert("number".into(), self.number.clone().into());
        for (key, value) in [
            ("year", &self.year),
            ("month", &self.month),
            ("day", &self.day),
        ] {
            if let Some(value) = value {
                object.insert(key.into(), value.clone().into());
            }
        }
        Value::Object(object)
    }

    /// The canonical human representation.
    pub fn to_human(&self) -> String {
        let mut out = String::from("CC");
        if let Some(series) = &self.series {
            out.push('/');
            out.push_str(series);
        }
        out.push(' ');
        out.push_str(&self.number);
        if let Some(year) = &self.year {
            out.push(':');
            out.push_str(year);
            // The calendar tail prints only when both fields are present.
            if let (Some(month), Some(day)) = (&self.month, &self.day) {
                out.push('-');
                out.push_str(month);
                out.push('-');
                out.push_str(day);
            }
        }
        out
    }

    /// The URN: the namespace, then the present columns in order (the date
    /// group joins its fields with `-`).
    pub fn to_urn(&self) -> String {
        let mut segments = vec![String::from("urn"), String::from("calconnect")];
        if let Some(series) = &self.series {
            segments.push(series.clone());
        }
        segments.push(self.number.clone());
        let date: Vec<String> = [&self.year, &self.month, &self.day]
            .into_iter()
            .flatten()
            .cloned()
            .collect();
        if !date.is_empty() {
            segments.push(date.join("-"));
        }
        segments.join(":")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conformance::{flavor_impl, Identifier};

    /// The published faces: the bare number, the year, the series and the
    /// full date.
    #[test]
    fn parses_the_printed_faces() {
        for (input, hash, human, urn) in [
            (
                "CC 18011",
                serde_json::json!({"_type": "pubid:calconnect:standard", "number": "18011"}),
                "CC 18011",
                "urn:calconnect:18011",
            ),
            (
                "CC 11001:2024",
                serde_json::json!({
                    "_type": "pubid:calconnect:standard",
                    "number": "11001",
                    "year": "2024",
                }),
                "CC 11001:2024",
                "urn:calconnect:11001:2024",
            ),
            (
                "CC/Adv 0707.1:2007",
                serde_json::json!({
                    "_type": "pubid:calconnect:standard",
                    "series": "Adv",
                    "number": "0707.1",
                    "year": "2007",
                }),
                "CC/Adv 0707.1:2007",
                "urn:calconnect:Adv:0707.1:2007",
            ),
            (
                "CC/WD 51017:2024-07-23",
                serde_json::json!({
                    "_type": "pubid:calconnect:standard",
                    "series": "WD",
                    "number": "51017",
                    "year": "2024",
                    "month": "07",
                    "day": "23",
                }),
                "CC/WD 51017:2024-07-23",
                "urn:calconnect:WD:51017:2024-07-23",
            ),
        ] {
            let identifier = CalconnectIdentifier::parse(input).unwrap();
            assert_eq!(identifier.to_hash(), hash, "{input}");
            assert_eq!(identifier.to_human(), human, "{input}");
            assert_eq!(identifier.to_urn(), urn, "{input}");
            assert_eq!(CalconnectIdentifier::from_hash(&hash).unwrap(), identifier);
        }
    }

    /// The reference's rejection surface.
    #[test]
    fn rejects_the_reference_negatives() {
        for input in [
            "CC 18011:",
            "CC18011:2018",
            "XX 18011:2018",
            "CC/DIR:2019",
            "18011:2018",
            "CC -:2018",
            "CC .:2018",
            "CC/A 0812-1-2:2008",
        ] {
            assert!(
                CalconnectIdentifier::parse(input).is_err(),
                "{input} unexpectedly parsed"
            );
        }
    }

    /// The flavor is wired under its own name and owns the `CC` leading
    /// token.
    #[test]
    fn the_flavor_is_wired_and_detects() {
        assert_eq!(
            flavor_impl("calconnect_pfs").unwrap().name(),
            "calconnect_pfs"
        );
        let (flavor, identifier) = crate::resolver::detect_identifier("CC 11001:2024").unwrap();
        assert_eq!(flavor, "calconnect_pfs");
        assert_eq!(
            identifier,
            Identifier::Calconnect(CalconnectIdentifier::parse("CC 11001:2024").unwrap())
        );
    }
}
