//! The aami flavor: AAMI designations (pubid#921) — the AAMI store's
//! designations as the BSI storefront resells them: `AAMI TIR30:2011 (2016)`,
//! `AAMI/IEC TIR80001-2-7:2014`, `AAMI/ISO/IEC Guide 63:2019`,
//! `AAMI HIT1000-4(PS):2020`, the ANSI accreditation chain
//! (`ANSI/AAMI/IEC TIR80001-2-2:2012`, `ANSI/AAMI/UL 2800-1-3:2022`), and the
//! store's tails: the amendment chain (`…:2006 & A1:2013 & A2:2021`,
//! `…:2016/A1:2019`, `…/(R)2021+AMD1:2020`), the printing variant
//! (`(Redline)`, `(Consolidated Text)`, `(PRINT)`), the MOD adoption note, a
//! named corrigendum, the prose `w/ AMDs …` annotation and the register's
//! `[HISTORICAL]` tag.
//!
//! AAMI is always the publisher; the ANSI chain rides `accreditors` (it
//! prints *before* the mark) and the publishing partners ride `copublishers`
//! (they print *after* it), because one list cannot carry both orders. The
//! amendment separator, the adoption note, the prose annotation and the
//! currency tag are spelling facets: `EqualityIgnored`, so a search finds the
//! document whatever the spelling.

use serde_json::Value;

use crate::artifact::aami_artifact;
use crate::bound::{capture_in, check_type, hash_str, optional_at, optional_hash_str};
use crate::error::{Error, Result};
use crate::relation::EqualityIgnored;

/// One amendment of the store's amendment chain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AamiAmendment {
    /// The join it prints with (` & `, `/`, `+`); spelling only.
    pub separator: EqualityIgnored<Option<String>>,
    /// The mark (`A`, or the IEC-style `AMD`).
    pub kind: Option<String>,
    /// The amendment number.
    pub number: Option<String>,
    /// The amendment's own date.
    pub year: Option<String>,
    /// The reaffirmation the store prints after it (`… & A1:2013/(R)2017`).
    pub reaffirmation: Option<String>,
}

impl AamiAmendment {
    /// The printed form, separators included.
    pub fn printed(&self) -> String {
        let mut result = format!(
            "{}{}{}",
            self.separator.0.as_deref().unwrap_or(""),
            self.kind.as_deref().unwrap_or(""),
            self.number.as_deref().unwrap_or("")
        );
        if let Some(year) = &self.year {
            result.push_str(&format!(":{year}"));
        }
        if let Some(reaffirmation) = &self.reaffirmation {
            result.push_str(&format!("/(R){reaffirmation}"));
        }
        result
    }

    fn from_bound(item: &Value) -> Option<Self> {
        let read = |key: &'static str| capture_in(item, key).map(str::to_string);
        Some(Self {
            separator: EqualityIgnored(read("amendment_separator")),
            kind: read("amendment_kind"),
            number: read("amendment_number"),
            year: read("amendment_year"),
            reaffirmation: read("amendment_reaffirmation"),
        })
    }

    fn from_hash(item: &Value) -> Option<Self> {
        let read = |key: &'static str| item.get(key).and_then(Value::as_str).map(str::to_string);
        Some(Self {
            separator: EqualityIgnored(read("separator")),
            kind: read("kind"),
            number: read("number"),
            year: read("year"),
            reaffirmation: read("reaffirmation"),
        })
    }

    fn to_hash(&self) -> Value {
        let mut object = serde_json::Map::new();
        if let Some(sep) = &self.separator.0 {
            object.insert("separator".into(), sep.clone().into());
        }
        for (key, value) in [
            ("kind", &self.kind),
            ("number", &self.number),
            ("year", &self.year),
            ("reaffirmation", &self.reaffirmation),
        ] {
            if let Some(value) = value {
                object.insert(key.into(), value.clone().into());
            }
        }
        Value::Object(object)
    }
}

/// The aami identifier (the single `pubid:aami:standard` leaf).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AamiIdentifier {
    /// The document number (`30`, `80001-2-7`, `2800-1-3`).
    pub number: String,
    /// The series token (`TIR`, `CR`, `ST`, `Guide`, or one of the
    /// two-letter subject-area codes).
    pub series: Option<String>,
    /// The performance-specification mark (`PS`), printed `(PS)`.
    pub ps_marker: Option<String>,
    /// The edition year.
    pub year: Option<String>,
    /// The reaffirmation year.
    pub reaffirmation: Option<String>,
    /// The ANSI accreditation chain before the mark.
    pub accreditors: Vec<String>,
    /// The publishing partners after the mark (IEC, ISO, UL).
    pub copublishers: Vec<String>,
    /// The store's amendment chain, in printed order.
    pub amendments: Vec<AamiAmendment>,
    /// The printing variant (`Redline`, `Consolidated Text`, `PRINT`).
    pub variant: Option<String>,
    /// The MOD adoption note; spelling only.
    pub adoption: EqualityIgnored<Option<String>>,
    /// A named corrigendum (`Corrigendum 1`).
    pub corrigendum: Option<String>,
    /// The store's prose amendment annotation; spelling only.
    pub amendments_note: EqualityIgnored<Option<String>>,
    /// The register's `[HISTORICAL]` tag; spelling only.
    pub historical: EqualityIgnored<Option<String>>,
}

/// The AAMI deposit's residual title spellings (relaton-data-aami#1,
/// pubid#1017): the performance-specification mark printed with a space before
/// it and a corrigendum printed in words before its base designation, where
/// the grammar reads the mark unspaced and the corrigendum as a tail.
fn preprocess_aami(input: &str) -> String {
    use std::sync::LazyLock;
    static PS_SPACE: LazyLock<regex::Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"\s+\(PS\)"));
    let string = PS_SPACE.replace_all(input, "(PS)").into_owned();
    static CORRIGENDUM_PREFIX: LazyLock<regex::Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"\ACorrigendum (\d+) to (.+)\z"));
    CORRIGENDUM_PREFIX
        .replace(&string, "${2} Corrigendum ${1}")
        .into_owned()
}

impl AamiIdentifier {
    /// The artifact entry the grammar exposes.
    pub const ENTRY: &'static str = "identifier";

    /// Parse an input through the vendored artifact.
    pub fn parse(input: &str) -> Result<Self> {
        let normalized = preprocess_aami(input);
        let artifact = aami_artifact()?;
        let bound = artifact.parse_and_bind(Self::ENTRY, &normalized)?;
        let read = |key: &'static str| optional_at(&bound, key).map(str::to_string);
        let bodies = |key: &'static str, capture: &'static str| {
            bound
                .get(key)
                .and_then(Value::as_array)
                .map(|items| {
                    items
                        .iter()
                        .filter_map(|item| capture_in(item, capture).map(str::to_string))
                        .collect()
                })
                .unwrap_or_default()
        };
        let amendments = bound
            .get("amendments")
            .and_then(Value::as_array)
            .map(|items| items.iter().filter_map(AamiAmendment::from_bound).collect())
            .unwrap_or_default();
        Ok(Self {
            number: read("number").ok_or(Error::MissingAttribute { capture: "number" })?,
            series: read("series"),
            // The grammar captures the printed "(PS)"; the mark itself is "PS".
            ps_marker: read("ps_marker").map(|m| m.replace(['(', ')'], "")),
            year: read("year"),
            reaffirmation: read("reaffirmation"),
            accreditors: bodies("accreditors", "accreditor"),
            copublishers: bodies("copublishers", "copublisher"),
            amendments,
            variant: read("variant"),
            adoption: EqualityIgnored(read("adoption")),
            corrigendum: read("corrigendum"),
            amendments_note: EqualityIgnored(read("amendments_note")),
            historical: EqualityIgnored(read("historical")),
        })
    }

    /// Build from a canonical hash (`_type`-tagged attribute record).
    pub fn from_hash(hash: &Value) -> Result<Self> {
        check_type(hash, "pubid:aami:standard")?;
        let read = |field: &'static str| optional_hash_str(hash, field).map(str::to_string);
        let bodies = |field: &'static str| {
            hash.get(field)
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
                .unwrap_or_default()
        };
        let amendments = hash
            .get("amendments")
            .and_then(Value::as_array)
            .map(|items| items.iter().filter_map(AamiAmendment::from_hash).collect())
            .unwrap_or_default();
        Ok(Self {
            number: hash_str(hash, "number")?.to_string(),
            series: read("series"),
            ps_marker: read("ps_marker"),
            year: read("year"),
            reaffirmation: read("reaffirmation"),
            accreditors: bodies("accreditors"),
            copublishers: bodies("copublishers"),
            amendments,
            variant: read("variant"),
            adoption: EqualityIgnored(read("adoption")),
            corrigendum: read("corrigendum"),
            amendments_note: EqualityIgnored(read("amendments_note")),
            historical: EqualityIgnored(read("historical")),
        })
    }

    /// The canonical hash: `_type` first, then the present attributes.
    pub fn to_hash(&self) -> Value {
        let mut object = serde_json::Map::new();
        object.insert("_type".into(), "pubid:aami:standard".into());
        object.insert("number".into(), self.number.clone().into());
        for (key, value) in [
            ("series", &self.series),
            ("ps_marker", &self.ps_marker),
            ("year", &self.year),
            ("reaffirmation", &self.reaffirmation),
        ] {
            if let Some(value) = value {
                object.insert(key.into(), value.clone().into());
            }
        }
        for (key, bodies) in [
            ("accreditors", &self.accreditors),
            ("copublishers", &self.copublishers),
        ] {
            if !bodies.is_empty() {
                object.insert(
                    key.into(),
                    Value::Array(
                        bodies
                            .iter()
                            .map(|body| serde_json::json!({ "body": body }))
                            .collect(),
                    ),
                );
            }
        }
        if !self.amendments.is_empty() {
            object.insert(
                "amendments".into(),
                Value::Array(self.amendments.iter().map(AamiAmendment::to_hash).collect()),
            );
        }
        for (key, value) in [
            ("variant", &self.variant),
            ("adoption", &self.adoption.0),
            ("corrigendum", &self.corrigendum),
            ("amendments_note", &self.amendments_note.0),
            ("historical", &self.historical.0),
        ] {
            if let Some(value) = value {
                object.insert(key.into(), value.clone().into());
            }
        }
        Value::Object(object)
    }

    /// The canonical human: the publisher group (accreditors, AAMI,
    /// copublishers), the designation, and the tails in printed order.
    pub fn to_human(&self) -> String {
        let mut group: Vec<&str> = self.accreditors.iter().map(String::as_str).collect();
        group.push("AAMI");
        group.extend(self.copublishers.iter().map(String::as_str));
        let mut result = format!(
            "{} {}",
            group.join("/"),
            self.series.as_deref().unwrap_or("")
        );
        result.push_str(&self.number);
        if let Some(marker) = &self.ps_marker {
            result.push_str(&format!("({marker})"));
        }
        if let Some(year) = &self.year {
            result.push_str(&format!(":{year}"));
        }
        if let Some(reaffirmation) = &self.reaffirmation {
            result.push_str(&format!(" ({reaffirmation})"));
        }
        for amendment in &self.amendments {
            result.push_str(&amendment.printed());
        }
        if let Some(variant) = &self.variant {
            result.push_str(&format!(" ({variant})"));
        }
        if let Some(adoption) = &self.adoption.0 {
            result.push_str(&format!(" ({adoption})"));
        }
        if let Some(corrigendum) = &self.corrigendum {
            result.push_str(&format!(" {corrigendum}"));
        }
        if let Some(note) = &self.amendments_note.0 {
            result.push_str(&format!(" {note}"));
        }
        if let Some(historical) = &self.historical.0 {
            result.push_str(&format!(" [{historical}]"));
        }
        result
    }

    /// The URN:
    /// `urn:aami:<number>[:<year>][:series.<series>][:reaff.<year>][:ps.<mark>]
    /// [:copub.<a-b>][:amd.<A1,A2>][:amdyear.<y1,y2>][:amdreaff.<y1>]
    /// [:variant.<v>][:corrig.<c>]:standard`. The publisher group's ANSI
    /// chain, the adoption note, the prose annotation and the currency tag
    /// are not in the URN: a relation, prose and a record's currency do not
    /// identify a document.
    pub fn to_urn(&self) -> String {
        let mut parts = vec!["urn".to_string(), "aami".to_string(), self.number.clone()];
        if let Some(year) = &self.year {
            parts.push(year.clone());
        }
        if let Some(series) = &self.series {
            parts.push(format!("series.{series}"));
        }
        if let Some(reaffirmation) = &self.reaffirmation {
            parts.push(format!("reaff.{reaffirmation}"));
        }
        if let Some(marker) = &self.ps_marker {
            parts.push(format!("ps.{marker}"));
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
        if !self.amendments.is_empty() {
            parts.push(format!(
                "amd.{}",
                self.amendments
                    .iter()
                    .map(|a| format!(
                        "{}{}",
                        a.kind.as_deref().unwrap_or(""),
                        a.number.as_deref().unwrap_or("")
                    ))
                    .collect::<Vec<_>>()
                    .join(",")
            ));
            let years: Vec<String> = self
                .amendments
                .iter()
                .filter_map(|a| a.year.clone())
                .collect();
            if !years.is_empty() {
                parts.push(format!("amdyear.{}", years.join(",")));
            }
            let reaffs: Vec<String> = self
                .amendments
                .iter()
                .filter_map(|a| a.reaffirmation.clone())
                .collect();
            if !reaffs.is_empty() {
                parts.push(format!("amdreaff.{}", reaffs.join(",")));
            }
        }
        if let Some(variant) = &self.variant {
            parts.push(format!(
                "variant.{}",
                variant.to_lowercase().replace(' ', "-")
            ));
        }
        if let Some(corrigendum) = &self.corrigendum {
            parts.push(format!(
                "corrig.{}",
                corrigendum.to_lowercase().replace(' ', "-")
            ));
        }
        parts.push("standard".to_string());
        parts.join(":")
    }
}

#[cfg(test)]
mod tests {
    use super::AamiIdentifier;

    #[test]
    fn series_with_reaffirmation() {
        let id = AamiIdentifier::parse("AAMI TIR30:2011/(R)2016").expect("parse");
        assert_eq!(id.series.as_deref(), Some("TIR"));
        assert_eq!(id.number, "30");
        assert_eq!(id.year.as_deref(), Some("2011"));
        assert_eq!(id.reaffirmation.as_deref(), Some("2016"));
        assert_eq!(id.to_human(), "AAMI TIR30:2011 (2016)");
        assert_eq!(
            id.to_urn(),
            "urn:aami:30:2011:series.TIR:reaff.2016:standard"
        );
    }

    #[test]
    fn accreditation_chain_with_a_partner() {
        let id = AamiIdentifier::parse("ANSI/AAMI/UL 2800-1-3:2022").expect("parse");
        assert_eq!(id.accreditors, vec!["ANSI".to_string()]);
        assert_eq!(id.copublishers, vec!["UL".to_string()]);
        assert_eq!(id.number, "2800-1-3");
        assert_eq!(id.to_human(), "ANSI/AAMI/UL 2800-1-3:2022");
    }

    #[test]
    fn amendment_chain_and_its_urn() {
        let id = AamiIdentifier::parse("ANSI/AAMI/ISO 80369-3:2016/A1:2019").expect("parse");
        assert_eq!(id.amendments.len(), 1);
        assert_eq!(id.amendments[0].number.as_deref(), Some("1"));
        assert_eq!(id.amendments[0].year.as_deref(), Some("2019"));
        assert_eq!(id.to_human(), "ANSI/AAMI/ISO 80369-3:2016/A1:2019");
        assert_eq!(
            id.to_urn(),
            "urn:aami:80369-3:2016:copub.iso:amd.A1:amdyear.2019:standard"
        );
    }

    #[test]
    fn the_store_tails_render_and_stay_out_of_identity() {
        let id = AamiIdentifier::parse("AAMI TIR30:2011/(R)2016 [HISTORICAL]").expect("parse");
        assert_eq!(id.historical.0.as_deref(), Some("HISTORICAL"));
        assert_eq!(id.to_human(), "AAMI TIR30:2011 (2016) [HISTORICAL]");

        let plain = AamiIdentifier::parse("AAMI TIR30:2011/(R)2016").expect("parse");
        assert_eq!(id, plain, "the currency tag is not identity");
        assert_ne!(id.to_hash(), plain.to_hash(), "but the hash keeps it");
    }

    #[test]
    fn round_trips_through_the_hash() {
        let id = AamiIdentifier::parse("ANSI/AAMI/IEC 60601-1-8:2006 & A1:2013 & A2:2021")
            .expect("parse");
        let rebuilt = AamiIdentifier::from_hash(&id.to_hash()).expect("from_hash");
        assert_eq!(rebuilt, id);
        assert_eq!(rebuilt.to_hash(), id.to_hash());
        assert_eq!(
            id.to_urn(),
            "urn:aami:60601-1-8:2006:copub.iec:amd.A1,A2:amdyear.2013,2021:standard"
        );
    }

    #[test]
    fn the_deposit_title_spellings_fold_and_keep_identity() {
        for (printed, canonical) in [
            ("AAMI HIT1000-3 (PS):2019", "AAMI HIT1000-3(PS):2019"),
            ("AAMI HIT1000-4 (PS):2020", "AAMI HIT1000-4(PS):2020"),
            (
                "Corrigendum 1 to ANSI/AAMI EQ110:2024",
                "ANSI/AAMI EQ110:2024 Corrigendum 1",
            ),
        ] {
            assert_eq!(super::preprocess_aami(printed), canonical, "{printed}");
            let id =
                AamiIdentifier::parse(printed).unwrap_or_else(|err| panic!("{printed}: {err}"));
            assert_eq!(id.to_human(), canonical, "{printed}");
            assert_eq!(
                id.to_hash(),
                AamiIdentifier::parse(canonical).expect(canonical).to_hash(),
                "{printed}"
            );
            let reparsed = AamiIdentifier::parse(&id.to_human()).expect("re-parse");
            assert_eq!(reparsed.to_hash(), id.to_hash(), "{printed}");
            let from_hash = AamiIdentifier::from_hash(&id.to_hash()).expect("from_hash");
            assert_eq!(from_hash.to_hash(), id.to_hash(), "{printed}");
            assert!(!id.to_urn().is_empty(), "{printed}");
        }
        for canonical in [
            "AAMI HIT1000-4(PS):2020",
            "ANSI/AAMI EQ110:2024 Corrigendum 1",
            "AAMI TIR30:2011 (2016)",
        ] {
            assert_eq!(super::preprocess_aami(canonical), canonical, "{canonical}");
        }
        let id = AamiIdentifier::parse("Corrigendum 1 to ANSI/AAMI EQ110:2024").expect("parse");
        assert_eq!(id.series.as_deref(), Some("EQ"));
        assert_eq!(id.number, "110");
        assert_eq!(id.year.as_deref(), Some("2024"));
        assert_eq!(id.corrigendum.as_deref(), Some("Corrigendum 1"));
    }

    #[test]
    fn the_and_amendment_chain_parses_and_equals_the_other_separators() {
        let id = AamiIdentifier::parse("ANSI/AAMI/IEC 62304:2006 and A1:2016").expect("parse");
        assert_eq!(id.to_human(), "ANSI/AAMI/IEC 62304:2006 and A1:2016");
        assert_eq!(id.year.as_deref(), Some("2006"));
        let amendment = &id.amendments[0];
        assert_eq!(amendment.separator.0.as_deref(), Some(" and "));
        assert_eq!(amendment.kind.as_deref(), Some("A"));
        assert_eq!(amendment.number.as_deref(), Some("1"));
        assert_eq!(amendment.year.as_deref(), Some("2016"));
        assert_eq!(
            id,
            AamiIdentifier::parse("ANSI/AAMI/IEC 62304:2006 & A1:2016").expect("amp")
        );
        assert_eq!(
            id,
            AamiIdentifier::parse("ANSI/AAMI/IEC 62304:2006/A1:2016").expect("slash")
        );
    }
}
