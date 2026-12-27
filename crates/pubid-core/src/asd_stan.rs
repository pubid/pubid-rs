//! The `asd_stan` flavor: the standards body of the Aerospace, Security
//! and Defence Industries Association of Europe (pubid#935) — the
//! designations the ASD-STAN catalogue and the asd-europe.org pages
//! print.
//!
//! Six leaf types on one attribute table, exactly as the reference's
//! `Pubid::AsdStan::Identifier` (`pubid:asdstan:<kebab type>`):
//!
//! - the European family — `ProposedEuropeanStandard` (`prEN`),
//!   `EuropeanStandard` (`EN`) and `TechnicalReport` (`TR`): the
//!   designator `number` (its dash part included — `3545-004`), an
//!   optional `year` behind a separator, a provisional edition (`P<n>`)
//!   and a corrigendum (`ASD-STAN prEN 3014 P4-Corrigendum 1`);
//! - `IpsSpecification` — the S-Series of IPS specifications: the code
//!   is the `S` marker, a four-character block and the discipline
//!   `spec_letter` (`S1000D`, `S2000M 3.1`, `SX000i`), with an optional
//!   issue and the organization-prefixed spelling (`ASD-STAN S 1000D`);
//! - `SimplifiedTechnicalEnglish` — `ASD-STE100`, with its issue;
//! - `SafetyManagementStandard` — the SMS series (`SM-0001 Issue C`,
//!   `SM-0001.01` with its dotted `supplement`).
//!
//! The artifact's single `identifier` entry binds one FLAT capture wire:
//! every binding path is the capture's own name, so the builder reads the
//! dispatched type marker (`european_type` / `ste_marker` / `sms_marker`)
//! and the attribute captures straight off the bound map. The three
//! markers are parse-only — they never reach the model, because the
//! concrete class already carries the type (and `_type` serializes it).
//!
//! The hash is the reference's flat `key_value` table with the facet
//! DEFAULTS dropped: `date_separator` (`:`), `corrigendum_separator`
//! (` - `), `issue_separator` (` `) and `code_separator` (empty)
//! serialize only when the parse spelled them otherwise. The default
//! `publisher` (`ASD-STAN`, or `ASD` for the STE and SMS types, which
//! print no organization token) never serializes.
//!
//! The URN is `urn:asd-stan:<type-token>:<number>` plus the identity
//! atoms in their canonical order — `[:<year>][:p.<provisional_edition>]
//! [:cor[.<corrigendum_number>]][:letter.<spec_letter>][:issue.<issue>]
//! [:supp.<supplement>]` (`urn:asd-stan:pren:4650:p.3`,
//! `urn:asd-stan:ips:1000:letter.D:issue.6.0`); the values keep their
//! printed case. [`AsdStanIdentifier::parse_urn`] inverts it the way the
//! reference does: the segments rebuild the printed designation, which
//! re-parses through the same artifact (one construction path).

use serde_json::{Map, Value};

use crate::artifact::asd_stan_artifact;
use crate::bound::{capture_str, optional_at, optional_hash_str};
use crate::error::{Error, Result};

/// The `_type` prefix every asd_stan tag carries (the conformance
/// router's dispatch arm matches on it).
pub const KIND_PREFIX: &str = "pubid:asdstan:";

/// The artifact entry the grammar exposes.
pub const ENTRY: &str = "identifier";

/// The URN namespace the flavor emits under (`urn:asd-stan:` — the
/// hyphenated organization name, not the `_type` segment's `asdstan`).
pub const URN_NAMESPACE: &str = "urn:asd-stan:";

/// The facet defaults: a value equal to its default never serializes.
const DATE_SEPARATOR: &str = ":";
const CORRIGENDUM_SEPARATOR: &str = " - ";
const ISSUE_SEPARATOR: &str = " ";
const CODE_SEPARATOR: &str = "";

/// The six ASD-STAN document types (`Pubid::AsdStan::Identifiers`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AsdStanKind {
    /// A proposed European standard — `ASD-STAN prEN 4650 P3`.
    ProposedEuropeanStandard,
    /// The published EN face — `ASD-STAN EN 9100:2018`.
    EuropeanStandard,
    /// A technical report — `ASD-STAN TR 9255 P2`.
    TechnicalReport,
    /// An S-Series IPS specification — `S1000D`, `S2000M 3.1`.
    IpsSpecification,
    /// The Simplified Technical English specification — `ASD-STE100`.
    SimplifiedTechnicalEnglish,
    /// The SMS safety-management series — `SM-0001 Issue C`.
    SafetyManagementStandard,
}

impl AsdStanKind {
    /// The class's `_type` tag.
    pub fn type_tag(self) -> &'static str {
        match self {
            AsdStanKind::ProposedEuropeanStandard => "pubid:asdstan:proposed-european-standard",
            AsdStanKind::EuropeanStandard => "pubid:asdstan:european-standard",
            AsdStanKind::TechnicalReport => "pubid:asdstan:technical-report",
            AsdStanKind::IpsSpecification => "pubid:asdstan:ips-specification",
            AsdStanKind::SimplifiedTechnicalEnglish => "pubid:asdstan:simplified-technical-english",
            AsdStanKind::SafetyManagementStandard => "pubid:asdstan:safety-management-standard",
        }
    }

    fn from_tag(tag: &str) -> Option<Self> {
        Some(match tag {
            "pubid:asdstan:proposed-european-standard" => AsdStanKind::ProposedEuropeanStandard,
            "pubid:asdstan:european-standard" => AsdStanKind::EuropeanStandard,
            "pubid:asdstan:technical-report" => AsdStanKind::TechnicalReport,
            "pubid:asdstan:ips-specification" => AsdStanKind::IpsSpecification,
            "pubid:asdstan:simplified-technical-english" => AsdStanKind::SimplifiedTechnicalEnglish,
            "pubid:asdstan:safety-management-standard" => AsdStanKind::SafetyManagementStandard,
            _ => return None,
        })
    }

    /// The type's `key` — the token the URN carries after the namespace
    /// (`pren`, `en`, `tr`, `ips`, `ste`, `sms`).
    pub fn urn_token(self) -> &'static str {
        match self {
            AsdStanKind::ProposedEuropeanStandard => "pren",
            AsdStanKind::EuropeanStandard => "en",
            AsdStanKind::TechnicalReport => "tr",
            AsdStanKind::IpsSpecification => "ips",
            AsdStanKind::SimplifiedTechnicalEnglish => "ste",
            AsdStanKind::SafetyManagementStandard => "sms",
        }
    }

    /// The type's printed `short` word, for the three European faces
    /// only (`prEN` / `EN` / `TR`): the other three types print their own
    /// marker as part of the designation body.
    pub fn european_short(self) -> Option<&'static str> {
        match self {
            AsdStanKind::ProposedEuropeanStandard => Some("prEN"),
            AsdStanKind::EuropeanStandard => Some("EN"),
            AsdStanKind::TechnicalReport => Some("TR"),
            _ => None,
        }
    }

    /// The class the grammar's `european_type` marker names
    /// (`Builder::EUROPEAN_TYPES`).
    fn from_european_type(marker: &str) -> Option<Self> {
        Some(match marker {
            "prEN" => AsdStanKind::ProposedEuropeanStandard,
            "EN" => AsdStanKind::EuropeanStandard,
            "TR" => AsdStanKind::TechnicalReport,
            _ => return None,
        })
    }
}

/// An ASD-STAN identifier — one of the six types over the one flat
/// attribute table (an attribute the type does not use stays `None` and
/// never serializes).
#[derive(Debug, Clone, PartialEq)]
pub struct AsdStanIdentifier {
    /// The document type.
    pub kind: AsdStanKind,
    /// The designator number, keeping its printed dash part (`3545-004`,
    /// `2002-002`); the four-character block of an S-Series code
    /// (`1000` of `S1000D`, `X000` of `SX000i`) and the zero-padded SMS
    /// number (`0001`). The index key.
    pub number: String,
    /// The edition year of the EN family (`2018`), a plain string.
    pub year: Option<String>,
    /// The separator the year printed behind (`:` or `-`); spelling only.
    pub date_separator: Option<String>,
    /// The provisional edition of a prEN/TR — `3` of `… P3` (the `P` is
    /// the marker the type prints).
    pub provisional_edition: Option<String>,
    /// The corrigendum marker (`Corrigendum`): the fact of the
    /// corrigendum, printed with or without a number.
    pub corrigendum: Option<String>,
    /// The corrigendum's own number (`1` of `… - Corrigendum 1`).
    pub corrigendum_number: Option<String>,
    /// The join the corrigendum printed (` - ` or `-`); spelling only.
    pub corrigendum_separator: Option<String>,
    /// The discipline letter that completes an S-Series code (`D` of
    /// S1000D, `i` of SX000i) — identity, printed in its own case.
    pub spec_letter: Option<String>,
    /// The organization prefix of the S-Series face (`ASD-STAN` of
    /// `ASD-STAN S 1000D`); absent on the bare designation, so it is
    /// spelling.
    pub publisher_prefix: Option<String>,
    /// The space between the `S` marker and the code block (`ASD-STAN S
    /// 1000D`); spelling only.
    pub code_separator: Option<String>,
    /// The issue of an S-Series specification (`7`, `6.0`), of the STE
    /// specification (`8`) or of an SMS standard (`C`, the issue letter).
    pub issue: Option<String>,
    /// The `Issue` word the S-Series / STE / SMS faces print — absent
    /// from a bare decimal issue (`S2000M 3.1`); spelling only.
    pub issue_marker: Option<String>,
    /// The separator before the issue (the space of `S1000D Issue 7`, the
    /// dash of the shop's glued `ASD-STE100-Issue 8`); spelling only.
    pub issue_separator: Option<String>,
    /// The dotted supplement number of the SMS series (`01` of
    /// `SM-0001.01`).
    pub supplement: Option<String>,
}

impl AsdStanIdentifier {
    /// Parse an input spelling (`Pubid::AsdStan::Identifier.parse`).
    pub fn parse(input: &str) -> Result<Self> {
        let artifact = asd_stan_artifact()?;
        let bound = artifact.parse_and_bind(ENTRY, input)?;
        Self::build(&bound)
    }

    /// `Builder#build`: the dispatched type marker picks the class and
    /// every attribute capture lands on the model as spelled (the
    /// `publisher_prefix` capture carries the space that joins it to the
    /// code, which the model strips — the renderer prints the join).
    pub fn build(bound: &Value) -> Result<Self> {
        let read = |key: &'static str| optional_at(bound, key).map(str::to_string);
        let kind = if let Some(marker) = optional_at(bound, "european_type") {
            AsdStanKind::from_european_type(marker).ok_or_else(|| Error::InvalidHash {
                detail: format!("unknown ASD-STAN european_type {marker:?}"),
            })?
        } else if bound.get("ste_marker").and_then(capture_str).is_some() {
            AsdStanKind::SimplifiedTechnicalEnglish
        } else if bound.get("sms_marker").and_then(capture_str).is_some() {
            AsdStanKind::SafetyManagementStandard
        } else {
            AsdStanKind::IpsSpecification
        };
        let number = bound
            .get("number")
            .and_then(capture_str)
            .ok_or(Error::MissingAttribute { capture: "number" })?
            .to_string();
        Ok(AsdStanIdentifier {
            kind,
            number,
            year: read("year"),
            date_separator: read("date_separator"),
            provisional_edition: read("provisional_edition"),
            corrigendum: read("corrigendum"),
            corrigendum_number: read("corrigendum_number"),
            corrigendum_separator: read("corrigendum_separator"),
            spec_letter: read("spec_letter"),
            publisher_prefix: read("publisher_prefix").map(|prefix| prefix.trim().to_string()),
            code_separator: read("code_separator"),
            issue: read("issue"),
            issue_marker: read("issue_marker"),
            issue_separator: read("issue_separator"),
            supplement: read("supplement"),
        })
    }

    /// Build from a canonical hash (`_type`-tagged attribute record); an
    /// absent facet stays `None`, which is what its default renders as.
    pub fn from_hash(hash: &Value) -> Result<Self> {
        let tag = hash
            .get("_type")
            .and_then(Value::as_str)
            .ok_or_else(|| Error::InvalidHash {
                detail: "missing _type".to_string(),
            })?;
        let kind = AsdStanKind::from_tag(tag).ok_or_else(|| Error::InvalidHash {
            detail: format!("_type is not an asd_stan class: {tag:?}"),
        })?;
        let read = |field: &'static str| optional_hash_str(hash, field).map(str::to_string);
        Ok(AsdStanIdentifier {
            kind,
            number: read("number").ok_or(Error::MissingAttribute { capture: "number" })?,
            year: read("year"),
            date_separator: read("date_separator"),
            provisional_edition: read("provisional_edition"),
            corrigendum: read("corrigendum"),
            corrigendum_number: read("corrigendum_number"),
            corrigendum_separator: read("corrigendum_separator"),
            spec_letter: read("spec_letter"),
            publisher_prefix: read("publisher_prefix"),
            code_separator: read("code_separator"),
            issue: read("issue"),
            issue_marker: read("issue_marker"),
            issue_separator: read("issue_separator"),
            supplement: read("supplement"),
        })
    }

    /// The canonical hash: the flat `key_value` table — the attributes
    /// present, the facet defaults and the default `publisher` dropped.
    pub fn to_hash(&self) -> Value {
        let mut object = Map::new();
        object.insert("_type".into(), self.kind.type_tag().into());
        put(&mut object, "number", Some(&self.number));
        put(&mut object, "year", self.year.as_ref());
        put_defaulting(
            &mut object,
            "date_separator",
            &self.date_separator,
            DATE_SEPARATOR,
        );
        put(
            &mut object,
            "provisional_edition",
            self.provisional_edition.as_ref(),
        );
        put(&mut object, "corrigendum", self.corrigendum.as_ref());
        put(
            &mut object,
            "corrigendum_number",
            self.corrigendum_number.as_ref(),
        );
        put_defaulting(
            &mut object,
            "corrigendum_separator",
            &self.corrigendum_separator,
            CORRIGENDUM_SEPARATOR,
        );
        put(&mut object, "spec_letter", self.spec_letter.as_ref());
        put(
            &mut object,
            "publisher_prefix",
            self.publisher_prefix.as_ref(),
        );
        put_defaulting(
            &mut object,
            "code_separator",
            &self.code_separator,
            CODE_SEPARATOR,
        );
        put(&mut object, "issue", self.issue.as_ref());
        put(&mut object, "issue_marker", self.issue_marker.as_ref());
        put_defaulting(
            &mut object,
            "issue_separator",
            &self.issue_separator,
            ISSUE_SEPARATOR,
        );
        put(&mut object, "supplement", self.supplement.as_ref());
        Value::Object(object)
    }

    /// The canonical human representation (`Pubid::AsdStan::Renderer`).
    pub fn to_human(&self) -> String {
        match self.kind {
            AsdStanKind::ProposedEuropeanStandard
            | AsdStanKind::EuropeanStandard
            | AsdStanKind::TechnicalReport => self.render_european(),
            AsdStanKind::IpsSpecification => self.render_ips(),
            AsdStanKind::SimplifiedTechnicalEnglish => {
                format!("ASD-STE{}{}", self.number, self.issue_portion())
            }
            AsdStanKind::SafetyManagementStandard => {
                let supplement = match &self.supplement {
                    Some(supplement) => format!(".{supplement}"),
                    None => String::new(),
                };
                format!("SM-{}{supplement}{}", self.number, self.issue_portion())
            }
        }
    }

    /// `ASD-STAN prEN 9100:2018`, `ASD-STAN prEN 4650 P3`, `ASD-STAN prEN
    /// 3014 P4-Corrigendum 1`, `ASD-STAN EN 9120`.
    fn render_european(&self) -> String {
        let mut result = format!(
            "ASD-STAN {} {}",
            self.kind.european_short().unwrap_or_default(),
            self.number
        );
        if let Some(year) = &self.year {
            let separator = self.date_separator.as_deref().unwrap_or(DATE_SEPARATOR);
            result.push_str(&format!("{separator}{year}"));
        }
        if let Some(provisional_edition) = &self.provisional_edition {
            result.push_str(&format!(" P{provisional_edition}"));
        }
        if let Some(corrigendum) = &self.corrigendum {
            let separator = self
                .corrigendum_separator
                .as_deref()
                .unwrap_or(CORRIGENDUM_SEPARATOR);
            result.push_str(&format!("{separator}{corrigendum}"));
            if let Some(number) = &self.corrigendum_number {
                result.push_str(&format!(" {number}"));
            }
        }
        result
    }

    /// `S1000D`, `S1000D Issue 7`, `S2000M 3.1`, `ASD-STAN S 1000D`.
    fn render_ips(&self) -> String {
        let mut result = String::new();
        if let Some(prefix) = &self.publisher_prefix {
            result.push_str(&format!("{prefix} "));
        }
        result.push_str(&format!(
            "S{}{}{}",
            self.code_separator.as_deref().unwrap_or(CODE_SEPARATOR),
            self.number,
            self.spec_letter.as_deref().unwrap_or_default()
        ));
        result.push_str(&self.issue_portion());
        result
    }

    /// ` Issue 7`, ` 3.1`, `-Issue 8`: the separator, the optional
    /// `Issue` marker and its space, then the value.
    fn issue_portion(&self) -> String {
        let Some(issue) = &self.issue else {
            return String::new();
        };
        let mut result = self
            .issue_separator
            .as_deref()
            .unwrap_or(ISSUE_SEPARATOR)
            .to_string();
        if let Some(marker) = &self.issue_marker {
            result.push_str(&format!("{marker} "));
        }
        result.push_str(issue);
        result
    }

    /// The `urn:asd-stan:…` URN (`Pubid::AsdStan::UrnGenerator`).
    pub fn to_urn(&self) -> String {
        let mut parts = vec![
            "urn".to_string(),
            "asd-stan".to_string(),
            self.kind.urn_token().to_string(),
            self.number.clone(),
        ];
        if let Some(year) = &self.year {
            parts.push(year.clone());
        }
        if let Some(provisional_edition) = &self.provisional_edition {
            parts.push(format!("p.{provisional_edition}"));
        }
        if let Some(_corrigendum) = &self.corrigendum {
            parts.push(match &self.corrigendum_number {
                Some(number) => format!("cor.{number}"),
                None => "cor".to_string(),
            });
        }
        if let Some(spec_letter) = &self.spec_letter {
            parts.push(format!("letter.{spec_letter}"));
        }
        if let Some(issue) = &self.issue {
            parts.push(format!("issue.{issue}"));
        }
        if let Some(supplement) = &self.supplement {
            parts.push(format!("supp.{supplement}"));
        }
        parts.join(":")
    }

    /// Parse an `urn:asd-stan:` URN back into an identifier
    /// (`Pubid::AsdStan::UrnParser`): the namespace, the type token, the
    /// number, the optional four-digit year, then the keyed segments
    /// (`p.<n>`, the bare `cor` / `cor.<n>`, `letter.<L>`, `issue.<i>`,
    /// `supp.<s>`) — which rebuild the printed designation so the text
    /// parser constructs the identifier (the reference's one path).
    pub fn parse_urn(urn: &str) -> Result<Self> {
        // The namespace check is caseless (the reference's
        // `downcase.start_with?`); the segment values keep their case.
        if !urn.to_lowercase().starts_with(URN_NAMESPACE) {
            return Err(urn_error(format!("invalid ASD-STAN URN: {urn:?}")));
        }
        let mut segments = urn.split(':').skip(2);
        let type_key = segments
            .next()
            .ok_or_else(|| urn_error(format!("invalid ASD-STAN URN: {urn:?}")))?;
        let number = segments
            .next()
            .ok_or_else(|| urn_error(format!("invalid ASD-STAN URN: {urn:?}")))?;
        let rest: Vec<&str> = segments.collect();
        let (year, rest) = match rest.first() {
            Some(first) if is_year(first) => (Some(*first), &rest[1..]),
            _ => (None, &rest[..]),
        };
        // `keyed_tokens`: a bare `cor` is the unnumbered corrigendum
        // marker; every other token splits once on its dot. A repeated
        // key keeps the last token, as the reference's hash does.
        let mut keyed: Vec<(String, Option<String>)> = Vec::new();
        for token in rest {
            let entry = if *token == "cor" {
                ("cor".to_string(), Some(String::new()))
            } else {
                let mut split = token.splitn(2, '.');
                (
                    split.next().unwrap_or_default().to_string(),
                    split.next().map(str::to_string),
                )
            };
            match keyed.iter_mut().find(|(name, _)| *name == entry.0) {
                Some(existing) => existing.1 = entry.1,
                None => keyed.push(entry),
            }
        }
        let value = |key: &str| {
            keyed
                .iter()
                .find(|(name, _)| name == key)
                .and_then(|(_, value)| value.clone())
        };
        let designation = match type_key {
            "pren" | "en" | "tr" => format!(
                "ASD-STAN {} {number}",
                match type_key {
                    "pren" => "prEN",
                    "tr" => "TR",
                    _ => "EN",
                }
            ),
            "ips" => format!("S{number}{}", value("letter").unwrap_or_default()),
            "ste" => format!("ASD-STE{number}"),
            "sms" => match value("supp") {
                Some(supplement) => format!("SM-{number}.{supplement}"),
                None => format!("SM-{number}"),
            },
            other => {
                return Err(urn_error(format!(
                    "unknown ASD-STAN identifier type: {other:?}"
                )))
            }
        };
        let mut printed = designation;
        if let Some(year) = year {
            printed.push_str(&format!(":{year}"));
        }
        if let Some(provisional_edition) = value("p") {
            printed.push_str(&format!(" P{provisional_edition}"));
        }
        if let Some(corrigendum_number) = value("cor") {
            printed.push_str(" - Corrigendum");
            if !corrigendum_number.is_empty() {
                printed.push_str(&format!(" {corrigendum_number}"));
            }
        }
        if let Some(issue) = value("issue") {
            printed.push_str(&format!(" Issue {issue}"));
        }
        Self::parse(&printed)
    }
}

/// The reference's `YEAR` check: a four-digit segment is the year.
fn is_year(segment: &str) -> bool {
    segment.len() == 4 && segment.bytes().all(|byte| byte.is_ascii_digit())
}

fn urn_error(detail: impl Into<String>) -> Error {
    Error::Urn(detail.into())
}

/// Insert an attribute that is present and non-empty.
fn put(object: &mut Map<String, Value>, key: &str, value: Option<&String>) {
    if let Some(value) = value {
        if !value.is_empty() {
            object.insert(key.to_string(), value.clone().into());
        }
    }
}

/// Insert a spelling facet that differs from its default (the reference's
/// `key_value` drops a default-valued attribute).
fn put_defaulting(
    object: &mut Map<String, Value>,
    key: &str,
    value: &Option<String>,
    default: &str,
) {
    if let Some(value) = value {
        if value != default {
            put(object, key, Some(value));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{AsdStanIdentifier, AsdStanKind};
    use serde_json::json;

    fn parse(input: &str) -> AsdStanIdentifier {
        AsdStanIdentifier::parse(input).unwrap_or_else(|err| panic!("{input}: {err}"))
    }

    #[test]
    fn the_european_family() {
        // The prEN face with its provisional edition.
        let pren = parse("ASD-STAN prEN 4650 P3");
        assert_eq!(pren.kind, AsdStanKind::ProposedEuropeanStandard);
        assert_eq!(
            pren.to_hash(),
            json!({
                "_type": "pubid:asdstan:proposed-european-standard",
                "number": "4650",
                "provisional_edition": "3",
            })
        );
        assert_eq!(pren.to_human(), "ASD-STAN prEN 4650 P3");
        assert_eq!(pren.to_urn(), "urn:asd-stan:pren:4650:p.3");

        // The dash part of a designator number, and the two corrigendum
        // spellings: the separator is a facet, so only the glued one
        // serializes.
        let dash_part = parse("ASD-STAN prEN 3545-004 P4");
        assert_eq!(dash_part.number, "3545-004");
        assert_eq!(dash_part.to_urn(), "urn:asd-stan:pren:3545-004:p.4");
        let spaced = parse("ASD-STAN prEN 6128 P3 - Corrigendum");
        assert_eq!(spaced.to_human(), "ASD-STAN prEN 6128 P3 - Corrigendum");
        assert_eq!(spaced.to_urn(), "urn:asd-stan:pren:6128:p.3:cor");
        assert!(spaced.to_hash().get("corrigendum_separator").is_none());
        let glued = parse("ASD-STAN prEN 3014 P4-Corrigendum 1");
        assert_eq!(glued.to_human(), "ASD-STAN prEN 3014 P4-Corrigendum 1");
        assert_eq!(glued.to_urn(), "urn:asd-stan:pren:3014:p.4:cor.1");
        assert_eq!(glued.to_hash()["corrigendum_separator"], json!("-"));

        // The EN face: the year behind the colon (the default separator,
        // so it drops from the hash).
        let en = parse("ASD-STAN EN 9100:2018");
        assert_eq!(en.kind, AsdStanKind::EuropeanStandard);
        assert_eq!(
            en.to_hash(),
            json!({
                "_type": "pubid:asdstan:european-standard",
                "number": "9100",
                "year": "2018",
            })
        );
        assert_eq!(en.to_urn(), "urn:asd-stan:en:9100:2018");
        // A dash before a four-digit run is the number's dash part, not a
        // date face: the grammar's `number_value` claims it first (the
        // ordered choice), so the catalogue's `EN 9100-2018` spelling is
        // one dash-part number with no year at all.
        let dash_part = parse("ASD-STAN EN 9100-2018");
        assert_eq!(dash_part.year, None);
        assert_eq!(
            dash_part.to_hash(),
            json!({
                "_type": "pubid:asdstan:european-standard",
                "number": "9100-2018",
            })
        );
        assert_eq!(dash_part.to_urn(), "urn:asd-stan:en:9100-2018");
        // The yearless EN face, and the TR with its provisional edition.
        assert_eq!(parse("ASD-STAN EN 9120").to_human(), "ASD-STAN EN 9120");
        assert_eq!(parse("ASD-STAN EN 9120").to_urn(), "urn:asd-stan:en:9120");
        let tr = parse("ASD-STAN TR 9255 P2");
        assert_eq!(tr.kind, AsdStanKind::TechnicalReport);
        assert_eq!(tr.to_urn(), "urn:asd-stan:tr:9255:p.2");
    }

    #[test]
    fn the_s_series_the_ste_specification_and_the_sms_series() {
        let ips = parse("S1000D");
        assert_eq!(ips.kind, AsdStanKind::IpsSpecification);
        assert_eq!(
            ips.to_hash(),
            json!({
                "_type": "pubid:asdstan:ips-specification",
                "number": "1000",
                "spec_letter": "D",
            })
        );
        assert_eq!(ips.to_urn(), "urn:asd-stan:ips:1000:letter.D");

        // The issue word and the bare decimal issue; the SX guides keep
        // their lowercase letter.
        let issued = parse("S1000D Issue 6.0");
        assert_eq!(issued.to_human(), "S1000D Issue 6.0");
        assert_eq!(issued.to_urn(), "urn:asd-stan:ips:1000:letter.D:issue.6.0");
        let decimal = parse("S2000M 3.1");
        assert!(decimal.issue_marker.is_none());
        assert_eq!(decimal.to_urn(), "urn:asd-stan:ips:2000:letter.M:issue.3.1");
        assert_eq!(parse("SX000i").to_urn(), "urn:asd-stan:ips:X000:letter.i");

        // The organization-prefixed spelling: the prefix and the code
        // separator are facets of one document with the bare code.
        let prefixed = parse("ASD-STAN S 1000D");
        assert_eq!(
            prefixed.to_hash(),
            json!({
                "_type": "pubid:asdstan:ips-specification",
                "number": "1000",
                "spec_letter": "D",
                "publisher_prefix": "ASD-STAN",
                "code_separator": " ",
            })
        );
        assert_eq!(prefixed.to_urn(), "urn:asd-stan:ips:1000:letter.D");

        // STE, with the spaced and the glued issue marker.
        let ste = parse("ASD-STE100");
        assert_eq!(ste.kind, AsdStanKind::SimplifiedTechnicalEnglish);
        assert_eq!(
            ste.to_hash(),
            json!({
                "_type": "pubid:asdstan:simplified-technical-english",
                "number": "100",
            })
        );
        assert_eq!(ste.to_urn(), "urn:asd-stan:ste:100");
        assert_eq!(
            parse("ASD-STE100 Issue 8").to_urn(),
            "urn:asd-stan:ste:100:issue.8"
        );
        let glued = parse("ASD-STE100-Issue 8");
        assert_eq!(glued.to_human(), "ASD-STE100-Issue 8");
        assert_eq!(glued.to_urn(), "urn:asd-stan:ste:100:issue.8");

        // The SMS series: the issue letter and the dotted supplement.
        let sms = parse("SM-0001 Issue C");
        assert_eq!(sms.kind, AsdStanKind::SafetyManagementStandard);
        assert_eq!(sms.to_urn(), "urn:asd-stan:sms:0001:issue.C");
        let supplement = parse("SM-0001.01");
        assert_eq!(supplement.to_human(), "SM-0001.01");
        assert_eq!(supplement.to_urn(), "urn:asd-stan:sms:0001:supp.01");
    }

    #[test]
    fn round_trips_through_the_hash() {
        for input in [
            "ASD-STAN prEN 9100:2018",
            "ASD-STAN prEN 9100-2018",
            "ASD-STAN prEN 4650 P3",
            "ASD-STAN prEN 3545-004 P4",
            "ASD-STAN prEN 6128 P3 - Corrigendum",
            "ASD-STAN prEN 3014 P4-Corrigendum 1",
            "ASD-STAN EN 9100:2018",
            "ASD-STAN EN 9100:2018 - Corrigendum 1",
            "ASD-STAN EN 9120",
            "ASD-STAN TR 9255 P2",
            "S1000D",
            "S1000D Issue 6.0",
            "S2000M 3.1",
            "SX000i",
            "ASD-STAN S 1000D",
            "ASD-STE100",
            "ASD-STE100 Issue 8",
            "ASD-STE100-Issue 8",
            "SM-0001",
            "SM-0001 Issue C",
            "SM-0001.01",
        ] {
            let id = parse(input);
            let rebuilt = AsdStanIdentifier::from_hash(&id.to_hash()).expect(input);
            // A default-valued facet is not in the hash (the reference's
            // `key_value` drops it), so the rebuild carries it as unset —
            // which is what the default renders as.
            assert_eq!(rebuilt.to_hash(), id.to_hash(), "{input}");
            assert_eq!(rebuilt.to_human(), id.to_human(), "{input}");
            assert_eq!(rebuilt.to_urn(), id.to_urn(), "{input}");
        }
    }

    #[test]
    fn the_urn_parser_inverts_the_generator() {
        for input in [
            "ASD-STAN prEN 9100:2018",
            "ASD-STAN prEN 4650 P3",
            "ASD-STAN prEN 6128 P3 - Corrigendum",
            "ASD-STAN EN 9100:2018",
            "ASD-STAN TR 9255 P2",
            "S1000D",
            "SX000i",
            "ASD-STE100",
            "SM-0001",
            "SM-0001.01",
        ] {
            let urn = parse(input).to_urn();
            let parsed = AsdStanIdentifier::parse_urn(&urn).expect(&urn);
            assert_eq!(parsed.to_urn(), urn, "{urn}");
            assert_eq!(parsed.to_human(), parse(input).to_human(), "{urn}");
        }
        // The corrigendum segment rebuilds the spaced spelling, so a glued
        // input comes back on its spaced face (the facet is spelling only:
        // one document, one URN).
        let glued = AsdStanIdentifier::parse_urn("urn:asd-stan:pren:3014:p.4:cor.1").unwrap();
        assert_eq!(glued.to_human(), "ASD-STAN prEN 3014 P4 - Corrigendum 1");
        assert_eq!(glued.to_urn(), "urn:asd-stan:pren:3014:p.4:cor.1");
        // A URN that rebuilds a spelling the render normalizes: the
        // issue segment always prints the `Issue` word, so the decimal
        // issue comes back on its worded face (the reference's shape).
        assert_eq!(
            AsdStanIdentifier::parse_urn("urn:asd-stan:ips:2000:letter.M:issue.3.1")
                .unwrap()
                .to_human(),
            "S2000M Issue 3.1"
        );
        // The namespace check is caseless; the segment values are not —
        // they keep their printed case, exactly as the reference reads
        // them off the original string.
        assert_eq!(
            AsdStanIdentifier::parse_urn("URN:ASD-STAN:ste:100:issue.8")
                .unwrap()
                .to_urn(),
            "urn:asd-stan:ste:100:issue.8"
        );
        // The namespace and the type token are gated.
        for urn in [
            "urn:asdstan:pren:4650:p.3",
            "urn:asd-stan:nonsense:4650",
            "urn:asd-stan:STE:100:issue.8",
            "urn:asd-stan:",
            "nonsense",
        ] {
            assert!(
                AsdStanIdentifier::parse_urn(urn).is_err(),
                "{urn} unexpectedly parsed"
            );
        }
    }

    #[test]
    fn rejects_what_the_gem_rejects() {
        for input in [
            "",
            "nonsense",
            "ISO 9001:2015",
            "ASD-STAN prEN",
            "ASD-STAN prEN P3",
            "EN 9100:2018",
            "DIN EN 9300-210:2026-04",
            "ASD-STE",
            "ASD-STE100 Issue",
            "S1000D Issue",
            "SM-0001.",
            "AS 200-9",
            "AGS609-9",
            "S100D",
            "S10000D",
        ] {
            assert!(
                AsdStanIdentifier::parse(input).is_err(),
                "{input} unexpectedly parsed"
            );
        }
    }
}
