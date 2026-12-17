//! The nema flavor: NEMA designations (pubid#863) — the NEMA Standards
//! Store and ANSI co-publisher faces: `NEMA MG 10070-2026`, `ANSI NEMA
//! MW 01000-2025`, `ANSI/NEMA C78.377-2017 (R2024)`,
//! `ANSI/ASHRAE/NEMA Standard 201-2016 (RA2020)`.
//!
//! The artifact binds flat scalars (`publisher`, `series`,
//! `series_separator`, `number`, `date_separator`, `year`,
//! `standard_keyword`, `affirmation_kind`, `affirmation_year`) and the
//! `copublishers[]` array of `{copublisher}` entries. The publisher is
//! always NEMA (never serialized); the printed separators are spelling
//! facets (`EqualityIgnored`), defaulting to `" "` and `"-"`.

use serde_json::Value;

use crate::artifact::nema_artifact;
use crate::bound::{capture_in, check_type, hash_str, optional_at, optional_hash_str};
use crate::error::{Error, Result};
use crate::relation::EqualityIgnored;

/// The nema identifier (the single `pubid:nema:standard` leaf).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NemaIdentifier {
    /// The document number (`10070`, `01000`, `377`).
    pub number: String,
    /// The series token (`MG`, `MW`, `C78`).
    pub series: Option<String>,
    /// The series join (` ` for `MG 10070`, `.` for `C78.377`); spelling only.
    pub series_separator: EqualityIgnored<Option<String>>,
    /// The edition year.
    pub year: Option<String>,
    /// The year join (`-` or `:`); spelling only.
    pub date_separator: EqualityIgnored<Option<String>>,
    /// The `Standard` word; spelling only.
    pub standard_keyword: EqualityIgnored<Option<String>>,
    /// The reaffirmation/supersession kind (`R`, `RA`, `S`).
    pub affirmation_kind: Option<String>,
    /// The mark year (`2024`, `2020`); identity with the kind.
    pub affirmation_year: Option<String>,
    /// The printed co-publisher chain before NEMA (`ANSI`, `ASHRAE`).
    pub copublishers: Vec<String>,
}

impl NemaIdentifier {
    /// The artifact entry the grammar exposes.
    pub const ENTRY: &'static str = "identifier";

    /// Parse an input through the vendored artifact.
    pub fn parse(input: &str) -> Result<Self> {
        let artifact = nema_artifact()?;
        let bound = artifact.parse_and_bind(Self::ENTRY, input)?;
        let read = |key: &'static str| optional_at(&bound, key).map(str::to_string);
        let copublishers = bound
            .get("copublishers")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(|item| capture_in(item, "copublisher").map(str::to_string))
                    .collect()
            })
            .unwrap_or_default();
        Ok(Self {
            number: read("number").ok_or(Error::MissingAttribute { capture: "number" })?,
            series: read("series"),
            series_separator: EqualityIgnored(read("series_separator")),
            year: read("year"),
            date_separator: EqualityIgnored(read("date_separator")),
            standard_keyword: EqualityIgnored(read("standard_keyword")),
            affirmation_kind: read("affirmation_kind"),
            affirmation_year: read("affirmation_year"),
            copublishers,
        })
    }

    /// Build from a canonical hash (`_type`-tagged attribute record).
    pub fn from_hash(hash: &Value) -> Result<Self> {
        check_type(hash, "pubid:nema:standard")?;
        let read = |field: &'static str| optional_hash_str(hash, field).map(str::to_string);
        let copublishers = hash
            .get("copublishers")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(|item| {
                        item.as_str().map(str::to_string).or_else(|| {
                            item.get("body").and_then(Value::as_str).map(str::to_string)
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        Ok(Self {
            number: hash_str(hash, "number")?.to_string(),
            series: read("series"),
            series_separator: EqualityIgnored(read("series_separator")),
            year: read("year"),
            date_separator: EqualityIgnored(read("date_separator")),
            standard_keyword: EqualityIgnored(read("standard_keyword")),
            affirmation_kind: read("affirmation_kind"),
            affirmation_year: read("affirmation_year"),
            copublishers,
        })
    }

    /// The canonical hash: `_type` first, the present attributes, the
    /// defaults (`" "`, `"-"`) dropped.
    pub fn to_hash(&self) -> Value {
        let mut object = serde_json::Map::new();
        object.insert("_type".into(), "pubid:nema:standard".into());
        object.insert("number".into(), self.number.clone().into());
        if let Some(series) = &self.series {
            object.insert("series".into(), series.clone().into());
        }
        if let Some(sep) = &self.series_separator.0 {
            if sep != " " {
                object.insert("series_separator".into(), sep.clone().into());
            }
        }
        if let Some(year) = &self.year {
            object.insert("year".into(), year.clone().into());
        }
        if let Some(sep) = &self.date_separator.0 {
            if sep != "-" {
                object.insert("date_separator".into(), sep.clone().into());
            }
        }
        if let Some(keyword) = &self.standard_keyword.0 {
            object.insert("standard_keyword".into(), keyword.clone().into());
        }
        if let Some(kind) = &self.affirmation_kind {
            object.insert("affirmation_kind".into(), kind.clone().into());
        }
        if let Some(year) = &self.affirmation_year {
            object.insert("affirmation_year".into(), year.clone().into());
        }
        if !self.copublishers.is_empty() {
            object.insert(
                "copublishers".into(),
                Value::Array(
                    self.copublishers
                        .iter()
                        .map(|body| serde_json::json!({ "body": body }))
                        .collect(),
                ),
            );
        }
        Value::Object(object)
    }

    /// The canonical human.
    pub fn to_human(&self) -> String {
        let mut result = if self.copublishers.is_empty() {
            "NEMA".to_string()
        } else {
            format!("{}/NEMA", self.copublishers.join("/"))
        };
        result.push(' ');
        if self.standard_keyword.0.is_some() {
            result.push_str("Standard ");
        }
        match &self.series {
            Some(series) => {
                let sep = self.series_separator.0.as_deref().unwrap_or(" ");
                result.push_str(&format!("{series}{sep}{}", self.number));
            }
            None => result.push_str(&self.number),
        }
        if let Some(year) = &self.year {
            let sep = self.date_separator.0.as_deref().unwrap_or("-");
            result.push_str(&format!("{sep}{year}"));
        }
        if let (Some(kind), Some(year)) = (&self.affirmation_kind, &self.affirmation_year) {
            result.push_str(&format!(" ({kind}{year})"));
        }
        result
    }

    /// The URN:
    /// `urn:nema:<number>[:<year>][:series.<series>][:affirm.<kind><year>]
    /// [:copub.<a-b>][:stdword]:standard`.
    pub fn to_urn(&self) -> String {
        let mut parts = vec!["urn".to_string(), "nema".to_string(), self.number.clone()];
        if let Some(year) = &self.year {
            parts.push(year.clone());
        }
        if let Some(series) = &self.series {
            parts.push(format!("series.{series}"));
        }
        if let (Some(kind), Some(year)) = (&self.affirmation_kind, &self.affirmation_year) {
            parts.push(format!("affirm.{kind}{year}"));
        }
        if !self.copublishers.is_empty() {
            parts.push(format!(
                "copub.{}",
                self.copublishers
                    .iter()
                    .map(|c| c.to_lowercase())
                    .collect::<Vec<_>>()
                    .join("-")
            ));
        }
        if self.standard_keyword.0.is_some() {
            parts.push("stdword".to_string());
        }
        parts.push("standard".to_string());
        parts.join(":")
    }
}

#[cfg(test)]
mod tests {
    use super::NemaIdentifier;

    #[test]
    fn series_form_parses_and_renders() {
        let id = NemaIdentifier::parse("NEMA MG 10070-2026").expect("parse");
        assert_eq!(id.series.as_deref(), Some("MG"));
        assert_eq!(id.number, "10070");
        assert_eq!(id.year.as_deref(), Some("2026"));
        assert_eq!(id.to_human(), "NEMA MG 10070-2026");
        assert_eq!(id.to_urn(), "urn:nema:10070:2026:series.MG:standard");
    }

    #[test]
    fn space_alias_normalizes_to_the_slash_joint_prefix() {
        let id = NemaIdentifier::parse("ANSI NEMA MW 01000-2025").expect("parse");
        assert_eq!(id.copublishers, vec!["ANSI".to_string()]);
        assert_eq!(id.to_human(), "ANSI/NEMA MW 01000-2025");
        assert_eq!(
            id.to_urn(),
            "urn:nema:01000:2025:series.MW:copub.ansi:standard"
        );
    }

    #[test]
    fn reaffirmed_c78_designation() {
        let id = NemaIdentifier::parse("ANSI/NEMA C78.377-2017 (R2024)").expect("parse");
        assert_eq!(id.series.as_deref(), Some("C78"));
        assert_eq!(id.series_separator.0.as_deref(), Some("."));
        assert_eq!(id.number, "377");
        assert_eq!(id.affirmation_kind.as_deref(), Some("R"));
        assert_eq!(id.affirmation_year.as_deref(), Some("2024"));
        assert_eq!(id.to_human(), "ANSI/NEMA C78.377-2017 (R2024)");
        assert_eq!(
            id.to_urn(),
            "urn:nema:377:2017:series.C78:affirm.R2024:copub.ansi:standard"
        );
    }

    #[test]
    fn co_publisher_chain_with_standard_word() {
        let id =
            NemaIdentifier::parse("ANSI/ASHRAE/NEMA Standard 201-2016 (RA2020)").expect("parse");
        assert_eq!(
            id.copublishers,
            vec!["ANSI".to_string(), "ASHRAE".to_string()]
        );
        assert_eq!(id.standard_keyword.0.as_deref(), Some("Standard"));
        assert_eq!(id.affirmation_kind.as_deref(), Some("RA"));
        assert_eq!(id.to_human(), "ANSI/ASHRAE/NEMA Standard 201-2016 (RA2020)");
        assert_eq!(
            id.to_urn(),
            "urn:nema:201:2016:affirm.RA2020:copub.ansi-ashrae:stdword:standard"
        );
    }

    #[test]
    fn round_trips_through_the_hash() {
        let id = NemaIdentifier::parse("ANSI/NEMA C78.377-2017 (R2024)").expect("parse");
        let rebuilt = NemaIdentifier::from_hash(&id.to_hash()).expect("from_hash");
        assert_eq!(rebuilt, id);
        assert_eq!(rebuilt.to_hash(), id.to_hash());
    }
}
