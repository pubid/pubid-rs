//! The `aia` flavor: the Aerospace Industries Association (pubid#936) —
//! the National Aerospace Standards (NAS) program and the association's
//! own publications, as aia-aerospace.org/standards and the monthly
//! NAS/NASM mailing memoranda print them.
//!
//! Four leaf types on one attribute table, exactly as the reference's
//! `Pubid::Aia::Identifier` (`pubid:aia:<kebab type>`):
//!
//! - `PartStandard` (`part`) — the NAS family: `NAS 1149`, `NAS488`, the
//!   inch-based converted MIL-specs (`NASM 24665`, `NASM21143/2`), their
//!   metric counterparts (`NAM 1113`) and the metric `NA` prefix
//!   (`NA0132`, `NA 0132`);
//! - `MilitaryStandard` (`ms`) — the military standards the NAS program
//!   administers: `MS 24665`, `MS 24665RevA`, `MS 24665 Rev A`;
//! - `Report` (`report`) — the association's reports: `AIA R-017`;
//! - `Specification` (`spec`) — the association's numbered documents and
//!   the NAS development procedures: `AIA-07500-001`, `SGC-1`.
//!
//! The series token drives the type, so the artifact needs no type
//! marker at all: a `report_series` capture makes a report, the `MS`
//! series a military standard, `AIA`/`SGC` a specification, and every
//! other series a part standard (`Builder#select_class`).
//!
//! The artifact's single `identifier` entry binds one FLAT capture wire
//! (every binding path is the capture's own name), so the builder reads
//! the attributes straight off the bound map. The hash is the
//! reference's flat `key_value` table with the facet DEFAULTS dropped —
//! `series_separator` (empty: `NAS488` is the glued catalogue face) and
//! `revision_marker` (` Rev `) serialize only when the parse spelled
//! them otherwise — and the default `publisher` (`AIA`, which the
//! printed face never shows) never serializes. The joint face
//! `AIA/NAS 979` lands its `AIA` token in `copublishers`, which IS
//! identity and does serialize.
//!
//! The URN is `urn:aia:<part|ms|report|spec>:<number>` plus the identity
//! atoms in their canonical order —
//! `[:series.<S>][:dash.<d>][:style.<s>][:range.<r>][:rev.<v>]
//! [:rseries.<R>][:copub.<C>]` (`urn:aia:part:1149:series.NAS`,
//! `urn:aia:ms:24665:series.MS:rev.A`,
//! `urn:aia:report:017:rseries.R`). [`AiaIdentifier::parse_urn`] inverts
//! it the way the reference does: the segments rebuild the printed
//! designation (the spaced canonical face), which re-parses through the
//! same artifact (one construction path).

use serde_json::{Map, Value};

use crate::artifact::aia_artifact;
use crate::bound::{capture_str, optional_at, optional_hash_str};
use crate::error::{Error, Result};

/// The `_type` prefix every aia tag carries (the conformance router's
/// dispatch arm matches on it).
pub const KIND_PREFIX: &str = "pubid:aia:";

/// The artifact entry the grammar exposes.
pub const ENTRY: &str = "identifier";

/// The URN namespace the flavor emits under (`urn:aia:` — AIA has no
/// registered namespace, so the organization's token is the pubid-invented
/// one the reference emits).
pub const URN_NAMESPACE: &str = "urn:aia:";

/// The facet defaults: a value equal to its default never serializes.
const SERIES_SEPARATOR: &str = "";
const REVISION_MARKER: &str = " Rev ";

/// The four AIA document types (`Pubid::Aia::Identifiers`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AiaKind {
    /// A National Aerospace Standard — `NAS 1149`, `NASM21143/2`,
    /// `NA0132`, and the joint face `AIA/NAS 979`.
    PartStandard,
    /// A military standard administered under the NAS program —
    /// `MS 24665RevA`.
    MilitaryStandard,
    /// An AIA report — `AIA R-017`.
    Report,
    /// An AIA specification — `AIA-07500-001`, `SGC-1`.
    Specification,
}

impl AiaKind {
    /// The class's `_type` tag.
    pub fn type_tag(self) -> &'static str {
        match self {
            AiaKind::PartStandard => "pubid:aia:part-standard",
            AiaKind::MilitaryStandard => "pubid:aia:military-standard",
            AiaKind::Report => "pubid:aia:report",
            AiaKind::Specification => "pubid:aia:specification",
        }
    }

    fn from_tag(tag: &str) -> Option<Self> {
        Some(match tag {
            "pubid:aia:part-standard" => AiaKind::PartStandard,
            "pubid:aia:military-standard" => AiaKind::MilitaryStandard,
            "pubid:aia:report" => AiaKind::Report,
            "pubid:aia:specification" => AiaKind::Specification,
            _ => return None,
        })
    }

    /// The type's `key` — the token the URN carries after the namespace
    /// (`part`, `ms`, `report`, `spec`).
    pub fn urn_token(self) -> &'static str {
        match self {
            AiaKind::PartStandard => "part",
            AiaKind::MilitaryStandard => "ms",
            AiaKind::Report => "report",
            AiaKind::Specification => "spec",
        }
    }

    /// `Builder#select_class`: a `report_series` capture makes a report,
    /// the `MS` series a military standard, `AIA`/`SGC` a specification,
    /// and every other series (including an absent one) a part standard.
    fn dispatch(report_series: bool, series: Option<&str>) -> Self {
        if report_series {
            return AiaKind::Report;
        }
        match series {
            Some("MS") => AiaKind::MilitaryStandard,
            Some("AIA") | Some("SGC") => AiaKind::Specification,
            _ => AiaKind::PartStandard,
        }
    }
}

/// An AIA identifier — one of the four types over the one flat attribute
/// table (an attribute the type does not use stays `None` and never
/// serializes).
#[derive(Debug, Clone, PartialEq)]
pub struct AiaIdentifier {
    /// The document type.
    pub kind: AiaKind,
    /// The series token: `NAS` (National Aerospace Standard), `NASM` /
    /// `NAM` (the converted MIL-specs, inch / metric), `NA` (the metric
    /// prefix), `MS` (the military standards the NAS program administers)
    /// and the `AIA` / `SGC` tokens of the association's own
    /// publications. Identity — `NAS 1149`, `NASM 1149` and `MS 24665`
    /// are three different documents. A report carries none.
    pub series: Option<String>,
    /// How the series joins its number: the space of `NAS 1149` (the
    /// issue's printing) or nothing at all (`NAS488`, the catalogue's and
    /// the mailing's own). Spelling only.
    pub series_separator: Option<String>,
    /// The designator number: `1149`, `0132` (the zero-padded metric
    /// numbers), `24665`, `07500`. The index key.
    pub number: String,
    /// The configuration inside a part standard (`NAS9300-003`) or an
    /// AIA specification (`AIA-07500-001`): the number after the dash.
    /// Identity.
    pub dash_number: Option<String>,
    /// The slash style of a converted MIL-spec (`2` of `NASM21143/2`).
    /// Identity.
    pub style: Option<String>,
    /// A range row of the mailing (`NAS1128` of `NAS1121-NAS1128`), kept
    /// verbatim with its repeated series token. Identity.
    pub range_end: Option<String>,
    /// The revision — `3` of `NAS 1149 Rev 3`, `A` of `MS 24665RevA`.
    /// Identity: a revision is a different edition of the record.
    pub revision: Option<String>,
    /// The printed revision marker: ` Rev ` on the spaced face, `Rev` on
    /// the glued one. Spelling only.
    pub revision_marker: Option<String>,
    /// The report series letter of `AIA R-017`. Identity.
    pub report_series: Option<String>,
    /// The co-publishers of a joint face (`AIA` of `AIA/NAS 979`).
    /// Identity, and the one publisher slot that serializes.
    pub copublishers: Vec<String>,
}

impl AiaIdentifier {
    /// Parse an input spelling (`Pubid::Aia::Identifier.parse`).
    pub fn parse(input: &str) -> Result<Self> {
        let artifact = aia_artifact()?;
        let bound = artifact.parse_and_bind(ENTRY, input)?;
        Self::build(&bound)
    }

    /// `Builder#build`: the series token picks the class and every
    /// attribute capture lands on the model as spelled (the one
    /// `copublisher` capture becomes the inherited `copublishers`
    /// collection).
    pub fn build(bound: &Value) -> Result<Self> {
        let read = |key: &'static str| optional_at(bound, key).map(str::to_string);
        let series = read("series");
        let kind = AiaKind::dispatch(
            optional_at(bound, "report_series").is_some(),
            series.as_deref(),
        );
        let number = bound
            .get("number")
            .and_then(capture_str)
            .ok_or(Error::MissingAttribute { capture: "number" })?
            .to_string();
        let copublishers = match read("copublisher") {
            Some(body) => vec![body],
            None => Vec::new(),
        };
        Ok(AiaIdentifier {
            kind,
            series,
            series_separator: read("series_separator"),
            number,
            dash_number: read("dash_number"),
            style: read("style"),
            range_end: read("range_end"),
            revision: read("revision"),
            revision_marker: read("revision_marker"),
            report_series: read("report_series"),
            copublishers,
        })
    }

    /// Build from a canonical hash (`_type`-tagged attribute record); an
    /// absent facet stays `None`, which is what its default renders as.
    /// The co-publishers carry the reference's nested `body` objects, and
    /// the default `publisher` never reaches the hash (it is the one
    /// attribute the printed face cannot spell).
    pub fn from_hash(hash: &Value) -> Result<Self> {
        let tag = hash
            .get("_type")
            .and_then(Value::as_str)
            .ok_or_else(|| Error::InvalidHash {
                detail: "missing _type".to_string(),
            })?;
        let kind = AiaKind::from_tag(tag).ok_or_else(|| Error::InvalidHash {
            detail: format!("_type is not an aia class: {tag:?}"),
        })?;
        let read = |field: &'static str| optional_hash_str(hash, field).map(str::to_string);
        let copublishers = match hash.get("copublishers") {
            None | Some(Value::Null) => Vec::new(),
            Some(Value::Array(items)) => items
                .iter()
                .map(|item| {
                    item.get("body")
                        .and_then(Value::as_str)
                        .map(str::to_string)
                        .ok_or_else(|| Error::InvalidHash {
                            detail: "copublishers entry has no body".to_string(),
                        })
                })
                .collect::<Result<Vec<_>>>()?,
            Some(other) => {
                return Err(Error::InvalidHash {
                    detail: format!("copublishers is {other:?}"),
                })
            }
        };
        Ok(AiaIdentifier {
            kind,
            series: read("series"),
            series_separator: read("series_separator"),
            number: read("number").ok_or(Error::MissingAttribute { capture: "number" })?,
            dash_number: read("dash_number"),
            style: read("style"),
            range_end: read("range_end"),
            revision: read("revision"),
            revision_marker: read("revision_marker"),
            report_series: read("report_series"),
            copublishers,
        })
    }

    /// The canonical hash: the flat `key_value` table — the attributes
    /// present, the two facet defaults and the default `publisher`
    /// dropped.
    pub fn to_hash(&self) -> Value {
        let mut object = Map::new();
        object.insert("_type".into(), self.kind.type_tag().into());
        put(&mut object, "series", self.series.as_ref());
        put_defaulting(
            &mut object,
            "series_separator",
            &self.series_separator,
            SERIES_SEPARATOR,
        );
        put(&mut object, "number", Some(&self.number));
        put(&mut object, "dash_number", self.dash_number.as_ref());
        put(&mut object, "style", self.style.as_ref());
        put(&mut object, "range_end", self.range_end.as_ref());
        put(&mut object, "revision", self.revision.as_ref());
        put_defaulting(
            &mut object,
            "revision_marker",
            &self.revision_marker,
            REVISION_MARKER,
        );
        put(&mut object, "report_series", self.report_series.as_ref());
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

    /// The canonical human representation (`Pubid::Aia::Renderer`): the
    /// report and specification faces print their own shapes, everything
    /// else the standard face.
    pub fn to_human(&self) -> String {
        match self.kind {
            AiaKind::Report => self.render_report(),
            AiaKind::Specification => self.render_specification(),
            AiaKind::PartStandard | AiaKind::MilitaryStandard => self.render_standard(),
        }
    }

    /// `NAS 1149`, `NAS488`, `NAS9300-003`, `NASM21143/2`,
    /// `NAS1121-NAS1128`, `MS 24665RevA`, `AIA/NAS 979`.
    fn render_standard(&self) -> String {
        let mut result = self.copublisher_portion();
        result.push_str(&format!(
            "{}{}{}",
            self.series.as_deref().unwrap_or_default(),
            self.series_separator.as_deref().unwrap_or(SERIES_SEPARATOR),
            self.number
        ));
        if let Some(dash_number) = &self.dash_number {
            result.push_str(&format!("-{dash_number}"));
        }
        if let Some(style) = &self.style {
            result.push_str(&format!("/{style}"));
        }
        if let Some(range_end) = &self.range_end {
            result.push_str(&format!("-{range_end}"));
        }
        if let Some(revision) = &self.revision {
            result.push_str(&format!(
                "{}{revision}",
                self.revision_marker.as_deref().unwrap_or(REVISION_MARKER)
            ));
        }
        result
    }

    /// `AIA R-017`: the association mark, the report series letter, the
    /// report number.
    fn render_report(&self) -> String {
        format!(
            "AIA {}-{}",
            self.report_series.as_deref().unwrap_or_default(),
            self.number
        )
    }

    /// `AIA-07500-001`, `SGC-1`: the series token joined to its number by
    /// a dash, with the specification's own part number after a second
    /// dash.
    fn render_specification(&self) -> String {
        let mut result = format!(
            "{}-{}",
            self.series.as_deref().unwrap_or_default(),
            self.number
        );
        if let Some(dash_number) = &self.dash_number {
            result.push_str(&format!("-{dash_number}"));
        }
        result
    }

    /// `AIA/` when the standard is co-published (`AIA/NAS 979`): the
    /// group joined by slashes, closed by the slash that joins it to the
    /// series.
    fn copublisher_portion(&self) -> String {
        if self.copublishers.is_empty() {
            return String::new();
        }
        format!("{}/", self.copublishers.join("/"))
    }

    /// The `urn:aia:…` URN (`Pubid::Aia::UrnGenerator`).
    pub fn to_urn(&self) -> String {
        let mut parts = vec![
            "urn".to_string(),
            "aia".to_string(),
            self.kind.urn_token().to_string(),
            self.number.clone(),
        ];
        if let Some(series) = &self.series {
            parts.push(format!("series.{series}"));
        }
        if let Some(dash_number) = &self.dash_number {
            parts.push(format!("dash.{dash_number}"));
        }
        if let Some(style) = &self.style {
            parts.push(format!("style.{style}"));
        }
        if let Some(range_end) = &self.range_end {
            parts.push(format!("range.{range_end}"));
        }
        if let Some(revision) = &self.revision {
            parts.push(format!("rev.{revision}"));
        }
        if let Some(report_series) = &self.report_series {
            parts.push(format!("rseries.{report_series}"));
        }
        if !self.copublishers.is_empty() {
            parts.push(format!("copub.{}", self.copublishers.join("-")));
        }
        parts.join(":")
    }

    /// Parse an `urn:aia:` URN back into an identifier
    /// (`Pubid::Aia::UrnParser`): the namespace, the type token, the
    /// number, then the keyed segments (`series.<S>`, `dash.<d>`,
    /// `style.<s>`, `range.<r>`, `rev.<v>`, `rseries.<R>`,
    /// `copub.<C>`) — which rebuild the printed designation so the text
    /// parser constructs the identifier (the reference's one path, so the
    /// identifier comes back as the same class).
    pub fn parse_urn(urn: &str) -> Result<Self> {
        // The namespace check is caseless (the reference's
        // `downcase.start_with?`); the segment values keep their case.
        if !urn.to_lowercase().starts_with(URN_NAMESPACE) {
            return Err(urn_error(format!("invalid AIA URN: {urn:?}")));
        }
        let mut segments = urn.split(':').skip(2);
        let type_key = segments
            .next()
            .ok_or_else(|| urn_error(format!("invalid AIA URN: {urn:?}")))?;
        let number = segments
            .next()
            .ok_or_else(|| urn_error(format!("invalid AIA URN: {urn:?}")))?;
        // `keyed_tokens`: every token splits once on its dot (a dotless
        // one keeps a `None` value, as the reference's hash does). A
        // repeated key keeps the last token.
        let mut keyed: Vec<(String, Option<String>)> = Vec::new();
        for token in segments {
            let mut split = token.splitn(2, '.');
            let entry = (
                split.next().unwrap_or_default().to_string(),
                split.next().map(str::to_string),
            );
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
        let printed = match type_key {
            "report" => format!("AIA {}-{number}", value("rseries").unwrap_or_default()),
            "spec" => {
                let mut printed = format!("{}-{number}", value("series").unwrap_or_default());
                if let Some(dash) = value("dash") {
                    printed.push_str(&format!("-{dash}"));
                }
                printed
            }
            "part" | "ms" => {
                // The spaced canonical face (`NAS 9300-003` for
                // `NAS9300-003`), which the grammar accepts: the
                // separator is a facet, so one document, one rebuild.
                let mut printed = String::new();
                if let Some(copub) = value("copub") {
                    printed.push_str(&format!("{}/", copub.replace('-', "/")));
                }
                printed.push_str(&format!("{} {number}", value("series").unwrap_or_default()));
                if let Some(dash) = value("dash") {
                    printed.push_str(&format!("-{dash}"));
                }
                if let Some(style) = value("style") {
                    printed.push_str(&format!("/{style}"));
                }
                if let Some(range) = value("range") {
                    printed.push_str(&format!("-{range}"));
                }
                if let Some(rev) = value("rev") {
                    printed.push_str(&format!(" Rev {rev}"));
                }
                printed
            }
            other => return Err(urn_error(format!("unknown AIA identifier type: {other:?}"))),
        };
        Self::parse(&printed)
    }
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
    use super::{AiaIdentifier, AiaKind};
    use serde_json::json;

    fn parse(input: &str) -> AiaIdentifier {
        AiaIdentifier::parse(input).unwrap_or_else(|err| panic!("{input}: {err}"))
    }

    #[test]
    fn the_nas_family() {
        // The spaced face and the glued one: one document, two spellings
        // (the separator is a facet, so only the spaced one serializes).
        let spaced = parse("NAS 1149");
        assert_eq!(spaced.kind, AiaKind::PartStandard);
        assert_eq!(
            spaced.to_hash(),
            json!({
                "_type": "pubid:aia:part-standard",
                "series": "NAS",
                "series_separator": " ",
                "number": "1149",
            })
        );
        assert_eq!(spaced.to_human(), "NAS 1149");
        assert_eq!(spaced.to_urn(), "urn:aia:part:1149:series.NAS");
        let glued = parse("NAS488");
        assert_eq!(glued.to_human(), "NAS488");
        assert_eq!(glued.to_urn(), "urn:aia:part:488:series.NAS");
        assert!(glued.to_hash().get("series_separator").is_none());

        // The revision: ` Rev ` is the default marker, so only the glued
        // `Rev` of `MS 24665RevA` reaches the hash.
        let revised = parse("NAS 1149 Rev 3");
        assert_eq!(
            revised.to_hash(),
            json!({
                "_type": "pubid:aia:part-standard",
                "series": "NAS",
                "series_separator": " ",
                "number": "1149",
                "revision": "3",
            })
        );
        assert_eq!(revised.to_human(), "NAS 1149 Rev 3");
        assert_eq!(revised.to_urn(), "urn:aia:part:1149:series.NAS:rev.3");

        // The dash number, the slash style and the range row.
        let dash = parse("NAS9300-003");
        assert_eq!(dash.number, "9300");
        assert_eq!(dash.dash_number.as_deref(), Some("003"));
        assert_eq!(dash.to_human(), "NAS9300-003");
        assert_eq!(dash.to_urn(), "urn:aia:part:9300:series.NAS:dash.003");
        let style = parse("NASM21143/2");
        assert_eq!(style.series.as_deref(), Some("NASM"));
        assert_eq!(style.to_urn(), "urn:aia:part:21143:series.NASM:style.2");
        let range = parse("NAS1121-NAS1128");
        assert_eq!(range.range_end.as_deref(), Some("NAS1128"));
        assert_eq!(range.to_human(), "NAS1121-NAS1128");
        assert_eq!(range.to_urn(), "urn:aia:part:1121:series.NAS:range.NAS1128");

        // The converted MIL-specs and the metric prefixes: `NASM`/`NAM`
        // are tried before `NAS`/`NA`, so the metric `M` never falls to
        // the number.
        assert_eq!(
            parse("NASM 24665").to_urn(),
            "urn:aia:part:24665:series.NASM"
        );
        assert_eq!(parse("NAM 1113").to_urn(), "urn:aia:part:1113:series.NAM");
        // The zero-padded metric numbers keep their padding in both faces.
        assert_eq!(parse("NA0132").to_human(), "NA0132");
        assert_eq!(parse("NA 0132").to_human(), "NA 0132");
        assert_eq!(parse("NA0132").to_urn(), "urn:aia:part:0132:series.NA");
        assert_eq!(
            parse("NA0001-NA0006").to_urn(),
            "urn:aia:part:0001:series.NA:range.NA0006"
        );
    }

    #[test]
    fn the_military_standards_the_reports_and_the_specifications() {
        // `MS` is the series that makes a military standard, and the
        // revision is identity: three spellings, one URN.
        let ms = parse("MS 24665");
        assert_eq!(ms.kind, AiaKind::MilitaryStandard);
        assert_eq!(
            ms.to_hash(),
            json!({
                "_type": "pubid:aia:military-standard",
                "series": "MS",
                "series_separator": " ",
                "number": "24665",
            })
        );
        assert_eq!(ms.to_urn(), "urn:aia:ms:24665:series.MS");
        let glued_revision = parse("MS 24665RevA");
        assert_eq!(glued_revision.to_human(), "MS 24665RevA");
        assert_eq!(glued_revision.to_hash()["revision_marker"], json!("Rev"));
        assert_eq!(glued_revision.to_urn(), "urn:aia:ms:24665:series.MS:rev.A");
        let spaced_revision = parse("MS 24665 Rev A");
        assert_eq!(spaced_revision.to_human(), "MS 24665 Rev A");
        assert!(spaced_revision.to_hash().get("revision_marker").is_none());
        assert_eq!(spaced_revision.to_urn(), "urn:aia:ms:24665:series.MS:rev.A");

        // The report: the association mark is the renderer's, and the
        // report series letter is identity.
        let report = parse("AIA R-017");
        assert_eq!(report.kind, AiaKind::Report);
        assert!(report.series.is_none());
        assert_eq!(
            report.to_hash(),
            json!({
                "_type": "pubid:aia:report",
                "number": "017",
                "report_series": "R",
            })
        );
        assert_eq!(report.to_human(), "AIA R-017");
        assert_eq!(report.to_urn(), "urn:aia:report:017:rseries.R");

        // The two specification faces: a dash-joined series with its own
        // part number, and the bare development-procedures row.
        let numbered = parse("AIA-07500-001");
        assert_eq!(numbered.kind, AiaKind::Specification);
        assert_eq!(
            numbered.to_hash(),
            json!({
                "_type": "pubid:aia:specification",
                "series": "AIA",
                "number": "07500",
                "dash_number": "001",
            })
        );
        assert_eq!(numbered.to_human(), "AIA-07500-001");
        assert_eq!(numbered.to_urn(), "urn:aia:spec:07500:series.AIA:dash.001");
        let sgc = parse("SGC-1");
        assert_eq!(sgc.kind, AiaKind::Specification);
        assert_eq!(sgc.to_urn(), "urn:aia:spec:1:series.SGC");
    }

    #[test]
    fn the_joint_face_lands_in_copublishers() {
        // `AIA/NAS 979`: the association is the co-publisher of a
        // National Aerospace Standard, and the token serializes as the
        // reference's nested publisher body.
        let joint = parse("AIA/NAS 979");
        assert_eq!(joint.kind, AiaKind::PartStandard);
        assert_eq!(joint.copublishers, vec!["AIA".to_string()]);
        assert_eq!(
            joint.to_hash(),
            json!({
                "_type": "pubid:aia:part-standard",
                "series": "NAS",
                "series_separator": " ",
                "number": "979",
                "copublishers": [{"body": "AIA"}],
            })
        );
        assert_eq!(joint.to_human(), "AIA/NAS 979");
        assert_eq!(joint.to_urn(), "urn:aia:part:979:series.NAS:copub.AIA");
    }

    #[test]
    fn round_trips_through_the_hash() {
        for input in [
            "NAS 1149",
            "NAS488",
            "NAS 1149 Rev 3",
            "NAS9300-003",
            "NASM 24665",
            "NASM21143/2",
            "NAS1121-NAS1128",
            "NAM 1113",
            "NA0132",
            "NA 0132",
            "NA0001-NA0006",
            "MS 24665",
            "MS 24665RevA",
            "MS 24665 Rev A",
            "SGC-1",
            "AIA-07500-001",
            "AIA R-017",
            "AIA/NAS 979",
        ] {
            let id = parse(input);
            let rebuilt = AiaIdentifier::from_hash(&id.to_hash()).expect(input);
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
            "NAS 1149",
            "NAS488",
            "NAS 1149 Rev 3",
            "NAS9300-003",
            "NASM21143/2",
            "NAS1121-NAS1128",
            "NA0132",
            "MS 24665",
            "MS 24665RevA",
            "SGC-1",
            "AIA-07500-001",
            "AIA R-017",
            "AIA/NAS 979",
        ] {
            let urn = parse(input).to_urn();
            let parsed = AiaIdentifier::parse_urn(&urn).expect(&urn);
            assert_eq!(parsed.to_urn(), urn, "{urn}");
            assert_eq!(parsed.kind, parse(input).kind, "{urn}");
        }
        // The standard segments rebuild the SPACED face, so a glued input
        // comes back spelled with its gaps (the facets are spelling only:
        // one document, one URN).
        let glued = AiaIdentifier::parse_urn("urn:aia:part:9300:series.NAS:dash.003").unwrap();
        assert_eq!(glued.to_human(), "NAS 9300-003");
        assert_eq!(glued.to_urn(), "urn:aia:part:9300:series.NAS:dash.003");
        let rev = AiaIdentifier::parse_urn("urn:aia:ms:24665:series.MS:rev.A").unwrap();
        assert_eq!(rev.to_human(), "MS 24665 Rev A");
        // The joint face rebuilds the slash-joined co-publisher group.
        assert_eq!(
            AiaIdentifier::parse_urn("urn:aia:part:979:series.NAS:copub.AIA")
                .unwrap()
                .to_human(),
            "AIA/NAS 979"
        );
        // The namespace check is caseless; the segment values are not —
        // they keep their printed case, exactly as the reference reads
        // them off the original string.
        assert_eq!(
            AiaIdentifier::parse_urn("URN:AIA:spec:1:series.SGC")
                .unwrap()
                .to_urn(),
            "urn:aia:spec:1:series.SGC"
        );
        // The namespace and the type token are gated.
        for urn in [
            "urn:aia:part:1149",
            "urn:aia:nonsense:1149:series.NAS",
            "urn:aia:PART:1149:series.NAS",
            "urn:aia:",
            "nonsense",
        ] {
            // A URN with no series segment rebuilds ` 1149`, which the
            // grammar rejects — the same gate as the reference's.
            assert!(
                AiaIdentifier::parse_urn(urn).is_err(),
                "{urn} unexpectedly parsed"
            );
        }
    }

    #[test]
    fn rejects_what_the_gem_rejects() {
        for input in [
            "",
            "nonsense",
            // A bare series token: the designator number is required.
            "NAS",
            "NAS Rev 3",
            "NAS 1149 Rev",
            "AIA",
            "AIA R-",
            // The S-Series IPS codes the AIA site also lists stay on the
            // asd_stan flavor — one designation, one flavor.
            "S1000D",
            "SX000i",
            // BSI's national annex shares the `NA` token; with no number
            // behind it, the AIA grammar rejects the string.
            "NA to BS EN 1996-1-2:2005",
            // The mis-parses the routing half of pubid#936 names.
            "UL 94",
            "UL940",
            "ASD-STAN prEN 4650 P3",
        ] {
            assert!(
                AiaIdentifier::parse(input).is_err(),
                "{input} unexpectedly parsed"
            );
        }
    }
}
