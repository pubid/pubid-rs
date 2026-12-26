//! The tgpp flavor: the 3GPP Technical Specifications and Technical
//! Reports — `[3GPP ]<TR|TS> <NN.NNN>[suffix][-part…][:<release>][/<version>]`.
//!
//! The Ruby module is `Pubid::Tgpp` (a constant may not begin with a
//! digit) while the external contract stays `3gpp`: the `_type` tags are
//! `pubid:3gpp:…` and the URN namespace `urn:3gpp:`; only the testsuite
//! directory name follows the module (`tests/tgpp/`).
//!
//! The artifact binds one flat map (`type`, `number`, `suffix`,
//! `parts[].part`, `release`, `version`) and the builder assigns it
//! unchanged — the class comes off the type token (`TR` is the report,
//! everything else the specification), the hyphen parts collect as a
//! list of strings (`initialize_empty`: a part-less identifier holds an
//! empty list on both construction paths, and the empty list never
//! serializes), and both trailing qualifiers are optional (the bare
//! `TS 23.207` a person types is a valid partial reference).
//!
//! The canonical render omits the `3GPP ` publisher token (the default
//! `to_s` form, which the corpus attests); `to_human_with_publisher`
//! emits the printed `3GPP TS …` form. The URN drops only the TRAILING
//! empty segments: a partial reference gets the clean `urn:3gpp:ts:23.207`,
//! while the release-less form keeps the interior empty segment it has
//! always published (`TS 29.215/2.0.0` → `urn:3gpp:ts:29.215::2.0.0`).
//!
//! `from_hash` also assembles the legacy named-tree version emission
//! (`Pubid::LegacyTreeValue`): the parsanol 1.3.111 era wrote ~89,000
//! published relaton-data-3gpp rows with the version's per-digit node
//! list in place of the dotted scalar, so the digits are re-segmented
//! deterministically (the release names the major when it maps to one).

use serde_json::{Map, Value};

use crate::artifact::tgpp_artifact;
use crate::bound::{capture_str, hash_str, optional_hash_str};
use crate::error::{Error, Result};

/// The `_type` prefix every tgpp tag carries (the conformance router's
/// dispatch arm matches on it).
pub const KIND_PREFIX: &str = "pubid:3gpp:";

/// The publisher token (printed only on the `with_publisher` form).
pub const PUBLISHER: &str = "3GPP";

/// The two 3GPP document classes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TgppKind {
    /// A Technical Report (`TR 00.01U:UMTS/3.0.0`).
    TechnicalReport,
    /// A Technical Specification (`TS 23.501:REL-18/18.0.0`).
    TechnicalSpecification,
}

impl TgppKind {
    /// The class's `_type` tag.
    pub fn type_tag(self) -> &'static str {
        match self {
            TgppKind::TechnicalReport => "pubid:3gpp:technical-report",
            TgppKind::TechnicalSpecification => "pubid:3gpp:technical-specification",
        }
    }

    /// The type prefix the renderer prints (`TR` / `TS`).
    pub fn type_prefix(self) -> &'static str {
        match self {
            TgppKind::TechnicalReport => "TR",
            TgppKind::TechnicalSpecification => "TS",
        }
    }

    /// `Builder#identifier_class`: the report by its token, everything
    /// else the specification.
    fn from_stage_token(token: &str) -> Self {
        if token == "TR" {
            TgppKind::TechnicalReport
        } else {
            TgppKind::TechnicalSpecification
        }
    }

    fn from_tag(tag: &str) -> Option<Self> {
        match tag {
            "pubid:3gpp:technical-report" => Some(TgppKind::TechnicalReport),
            "pubid:3gpp:technical-specification" => Some(TgppKind::TechnicalSpecification),
            _ => None,
        }
    }
}

/// A 3GPP identifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TgppIdentifier {
    /// The class.
    pub kind: TgppKind,
    /// The dotted core (`23.207`), a string so leading zeros survive
    /// (`00.01`).
    pub number: String,
    /// The optional letter suffix directly after the number (`U`, `dcs`,
    /// `ext`).
    pub suffix: Option<String>,
    /// The 1–2 hyphen parts (`04`, `1` of `29.198-04-1`); empty when the
    /// document has none.
    pub parts: Vec<String>,
    /// The raw release token, stored verbatim (`REL-4`, `Ph1`, `UMTS`,
    /// `Release 2000`).
    pub release: Option<String>,
    /// The three-part version (`2.0.0`).
    pub version: Option<String>,
}

/// The version major a legacy year-release names (`LEGACY_RELEASE_MAJORS`):
/// 3GPP's numbering starts Release 1999 = version 3.x.y; the earlier
/// year-releases continue the ETSI sequence backwards.
const LEGACY_RELEASE_MAJORS: &[(&str, &str)] = &[
    ("REL-96", "5"),
    ("REL-97", "6"),
    ("REL-98", "7"),
    ("REL-99", "3"),
    ("UMTS", "3"),
    ("Ph1", "3"),
    ("Ph2", "4"),
];

impl TgppIdentifier {
    /// The artifact entry the grammar exposes.
    pub const ENTRY: &'static str = "identifier";

    /// Parse an input through the vendored artifact.
    pub fn parse(input: &str) -> Result<Self> {
        let artifact = tgpp_artifact()?;
        let bound = artifact.parse_and_bind(Self::ENTRY, input)?;
        Self::build(&bound)
    }

    /// Build the identifier off a bound hash (`Pubid::Tgpp::Builder#build`):
    /// the class off the type token, the captures assigned unchanged, the
    /// parts read out of their `parts[].part` node list.
    pub fn build(bound: &Value) -> Result<Self> {
        let text = |key: &str| bound.get(key).and_then(capture_str);
        let kind = TgppKind::from_stage_token(text("type").unwrap_or_default());
        let number = text("number")
            .ok_or(Error::MissingAttribute { capture: "number" })?
            .to_string();
        Ok(Self {
            kind,
            number,
            suffix: text("suffix").map(str::to_string),
            parts: extract_parts(bound.get("parts")),
            release: text("release").map(str::to_string),
            version: text("version").map(str::to_string),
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
        let kind = TgppKind::from_tag(tag).ok_or_else(|| Error::InvalidHash {
            detail: format!("_type is not a 3gpp class: {tag:?}"),
        })?;
        let release = optional_hash_str(hash, "release").map(str::to_string);
        let version = match hash.get("version") {
            None | Some(Value::Null) => None,
            Some(value) => {
                let assembled = legacy_digit_values(value)
                    .and_then(|digits| assemble_legacy_tree_version(&digits, release.as_deref()));
                Some(match assembled {
                    Some(version) => version,
                    None => value
                        .as_str()
                        .ok_or_else(|| Error::InvalidHash {
                            detail: "version is not a string".to_string(),
                        })?
                        .to_string(),
                })
            }
        };
        let parts = match hash.get("parts") {
            None | Some(Value::Null) => Vec::new(),
            Some(Value::Array(items)) => items
                .iter()
                .map(|part| {
                    part.as_str()
                        .map(str::to_string)
                        .ok_or_else(|| Error::InvalidHash {
                            detail: "a part is not a string".to_string(),
                        })
                })
                .collect::<Result<Vec<_>>>()?,
            Some(_) => {
                return Err(Error::InvalidHash {
                    detail: "parts is not an array".to_string(),
                })
            }
        };
        Ok(Self {
            kind,
            number: hash_str(hash, "number")?.to_string(),
            suffix: optional_hash_str(hash, "suffix").map(str::to_string),
            parts,
            release,
            version,
        })
    }

    /// The canonical hash: `_type` first, then the mapped attributes (the
    /// absent optionals and the empty `parts` list drop).
    pub fn to_hash(&self) -> Value {
        let mut object = Map::new();
        object.insert("_type".into(), self.kind.type_tag().into());
        object.insert("number".into(), self.number.clone().into());
        if let Some(suffix) = &self.suffix {
            object.insert("suffix".into(), suffix.clone().into());
        }
        if !self.parts.is_empty() {
            object.insert(
                "parts".into(),
                Value::Array(self.parts.iter().map(|part| part.clone().into()).collect()),
            );
        }
        if let Some(release) = &self.release {
            object.insert("release".into(), release.clone().into());
        }
        if let Some(version) = &self.version {
            object.insert("version".into(), version.clone().into());
        }
        Value::Object(object)
    }

    /// The rendered document code (`Identifier#code`): the number, its
    /// suffix and the hyphen parts (`29.198-04-1`).
    pub fn code(&self) -> String {
        let mut result = format!(
            "{}{}",
            self.number,
            self.suffix.as_deref().unwrap_or_default()
        );
        for part in &self.parts {
            result.push_str(&format!("-{part}"));
        }
        result
    }

    /// The canonical human representation (`Pubid::Tgpp::Renderer` with
    /// the default `with_publisher: false`): `TS 23.207:REL-4/2.0.0`,
    /// each qualifier printed only when present.
    pub fn to_human(&self) -> String {
        format!(
            "{} {}{}",
            self.kind.type_prefix(),
            self.code(),
            self.qualifiers()
        )
    }

    /// The printed `3GPP TS …` form (`to_s(with_publisher: true)` — the
    /// relaton docidentifier and the lane-key spelling).
    pub fn to_human_with_publisher(&self) -> String {
        format!(
            "{PUBLISHER} {} {}{}",
            self.kind.type_prefix(),
            self.code(),
            self.qualifiers()
        )
    }

    /// The trailing `:<release>` and `/<version>` qualifiers. Blank, not
    /// just nil: the grammar cannot produce `""`, but a hand-built hash
    /// can, and a dangling `TS 23.207:` would not re-parse.
    fn qualifiers(&self) -> String {
        let mut result = String::new();
        if let Some(release) = &self.release {
            if !release.is_empty() {
                result.push_str(&format!(":{release}"));
            }
        }
        if let Some(version) = &self.version {
            if !version.is_empty() {
                result.push_str(&format!("/{version}"));
            }
        }
        result
    }

    /// The `urn:3gpp:…` URN (`Pubid::Tgpp::UrnGenerator`):
    /// `urn:3gpp:<type>:<code>[:<release>][:<version>]`, only the TRAILING
    /// empty segments dropped.
    pub fn to_urn(&self) -> String {
        let mut parts = vec![
            "urn".to_string(),
            "3gpp".to_string(),
            self.kind.type_prefix().to_lowercase(),
            self.code(),
        ];
        let mut tail: Vec<Option<&str>> = vec![
            self.release.as_deref().filter(|s| !s.is_empty()),
            self.version.as_deref().filter(|s| !s.is_empty()),
        ];
        while tail.last().is_some_and(|segment| segment.is_none()) {
            tail.pop();
        }
        parts.extend(
            tail.into_iter()
                .map(|segment| segment.unwrap_or("").to_string()),
        );
        parts.join(":")
    }
}

/// `Builder#extract_part_strings`: the `parts` capture is a node list of
/// `{part}` hashes (or a single hash for one part); the part numbers come
/// back as strings.
fn extract_parts(parts: Option<&Value>) -> Vec<String> {
    let Some(parts) = parts else {
        return Vec::new();
    };
    let nodes: Vec<&Value> = match parts {
        Value::Array(items) => items.iter().collect(),
        Value::Object(_) => vec![parts],
        _ => return Vec::new(),
    };
    nodes
        .into_iter()
        .filter_map(|node| node.get("part").and_then(capture_str))
        .map(str::to_string)
        .collect()
}

/// `Identifier#assemble_legacy_tree_version`: split a digit run into the
/// three version segments. `major` pins the first segment when the
/// release names it; the run then carries the minor and patch digits.
fn assemble_legacy_tree_version(digits: &[String], release: Option<&str>) -> Option<String> {
    let major = release_major(release);
    if let Some(major) = major {
        let head: String = digits.iter().take(major.len()).cloned().collect();
        let rest = &digits[major.len()..];
        if head == major && (2..=4).contains(&rest.len()) {
            return Some(assemble_version_segments(Some(major), rest));
        }
    }
    Some(assemble_version_segments(None, digits))
}

/// The version major a release row names (`REL-18` → `18`, the legacy
/// year-releases per the table).
fn release_major(release: Option<&str>) -> Option<&str> {
    let release = release?;
    if let Some((_, major)) = LEGACY_RELEASE_MAJORS
        .iter()
        .find(|(name, _)| *name == release)
    {
        return Some(major);
    }
    release
        .strip_prefix("REL-")
        .filter(|rest| !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit()))
}

fn assemble_version_segments(major: Option<&str>, rest: &[String]) -> String {
    let joined = |range: &[String]| range.concat();
    match major {
        Some(major) => match rest.len() {
            2 => format!("{major}.{}.{}", rest[0], rest[1]),
            3 => format!("{major}.{}{}.{}", rest[0], rest[1], rest[2]),
            4 => format!("{major}.{}{}.{}{}", rest[0], rest[1], rest[2], rest[3]),
            _ => rest.concat(),
        },
        None => match rest.len() {
            3 => rest.join("."),
            4 => {
                let pair = format!("{}{}", rest[0], rest[1]);
                if rest[0] == "0" {
                    format!("0.{}.{}", joined(&rest[1..3]), joined(&rest[3..]))
                } else if pair.parse::<u32>().is_ok_and(|n| n <= 21) {
                    format!("{pair}.{}.{}", rest[2], rest[3])
                } else {
                    format!("{}.{}.{}", rest[0], joined(&rest[1..3]), rest[3])
                }
            }
            5 => format!("{}{}.{}.{}{}", rest[0], rest[1], rest[2], rest[3], rest[4]),
            _ => rest.join("."),
        },
    }
}

/// The digit values of a legacy named-tree emission (`Pubid::LegacyTreeValue.
/// digit_values`): the Ruby-inspect string (`[{digit: "3"}, …]`) or the
/// real array of one-key `digit` hashes; `None` for any other shape.
fn legacy_digit_values(value: &Value) -> Option<Vec<String>> {
    match value {
        Value::String(text) => legacy_inspect_digits(text),
        Value::Array(items) if !items.is_empty() => items
            .iter()
            .map(|node| {
                let digit = node.get("digit")?;
                digit
                    .as_str()
                    .map(str::to_string)
                    .or_else(|| digit.as_u64().map(|d| d.to_string()))
            })
            .collect(),
        _ => None,
    }
}

/// The inspect spelling of the emission, node by node: `[{digit: "3"},
/// {digit" => "0"}]`.
fn legacy_inspect_digits(text: &str) -> Option<Vec<String>> {
    let mut rest = text
        .trim()
        .strip_prefix('[')?
        .strip_suffix(']')?
        .trim_start();
    if rest.is_empty() {
        return None;
    }
    let quote = ['"', '\''];
    let mut digits = Vec::new();
    loop {
        rest = rest.strip_prefix('{')?.trim_start();
        rest = rest.strip_prefix(quote).unwrap_or(rest);
        rest = rest.strip_prefix("digit")?;
        rest = rest.strip_prefix(quote).unwrap_or(rest).trim_start();
        rest = match rest.strip_prefix("=>") {
            Some(after) => after,
            None => rest.strip_prefix(':')?,
        }
        .trim_start();
        rest = rest.strip_prefix(quote).unwrap_or(rest);
        let end = rest.find(quote).unwrap_or(rest.len());
        let digit = &rest[..end];
        if digit.is_empty() || !digit.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        digits.push(digit.to_string());
        rest = rest[end..].trim_start();
        rest = rest.strip_prefix(quote).unwrap_or(rest).trim_start();
        rest = rest.strip_prefix('}')?.trim_start();
        match rest.strip_prefix(',') {
            Some(tail) => rest = tail.trim_start(),
            None if rest.is_empty() => return Some(digits),
            None => return None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::TgppIdentifier;
    use serde_json::json;

    fn parse(input: &str) -> TgppIdentifier {
        TgppIdentifier::parse(input).unwrap_or_else(|err| panic!("{input}: {err}"))
    }

    #[test]
    fn the_specifications_and_their_qualifiers() {
        let ts = parse("3GPP TS 23.501:REL-18/18.0.0");
        assert_eq!(
            ts.to_hash(),
            json!({
                "_type": "pubid:3gpp:technical-specification",
                "number": "23.501",
                "release": "REL-18",
                "version": "18.0.0",
            })
        );
        // The canonical render omits the publisher token; the printed form
        // keeps it.
        assert_eq!(ts.to_human(), "TS 23.501:REL-18/18.0.0");
        assert_eq!(ts.to_human_with_publisher(), "3GPP TS 23.501:REL-18/18.0.0");
        assert_eq!(ts.to_urn(), "urn:3gpp:ts:23.501:REL-18:18.0.0");
        // The prefixed spelling is a normalizing parse.
        assert_eq!(parse("TS 23.501:REL-18/18.0.0"), ts);

        // The release token is stored verbatim — spaces included.
        let release = parse("TS 02.68:Release 2000/9.0.0");
        assert_eq!(release.release.as_deref(), Some("Release 2000"));
        assert_eq!(release.to_urn(), "urn:3gpp:ts:02.68:Release 2000:9.0.0");
    }

    #[test]
    fn the_reports_the_suffixes_and_the_parts() {
        let tr = parse("TR 00.01U:UMTS/3.0.0");
        assert_eq!(
            tr.to_hash(),
            json!({
                "_type": "pubid:3gpp:technical-report",
                "number": "00.01",
                "suffix": "U",
                "release": "UMTS",
                "version": "3.0.0",
            })
        );
        assert_eq!(tr.to_human(), "TR 00.01U:UMTS/3.0.0");
        assert_eq!(tr.to_urn(), "urn:3gpp:tr:00.01U:UMTS:3.0.0");

        let dcs = parse("TS 02.06dcs:Ph1/2.0.0");
        assert_eq!(dcs.suffix.as_deref(), Some("dcs"));
        assert_eq!(dcs.to_urn(), "urn:3gpp:ts:02.06dcs:Ph1:2.0.0");

        let one = parse("TS 11.10-1:REL-96/5.0.0");
        assert_eq!(one.parts, vec!["1"]);
        assert_eq!(one.to_hash()["parts"], json!(["1"]));
        assert_eq!(one.to_urn(), "urn:3gpp:ts:11.10-1:REL-96:5.0.0");

        let two = parse("TS 29.198-04-1:REL-5/5.0.0");
        assert_eq!(two.parts, vec!["04", "1"]);
        assert_eq!(two.to_hash()["parts"], json!(["04", "1"]));
        assert_eq!(two.code(), "29.198-04-1");
        assert_eq!(two.to_human(), "TS 29.198-04-1:REL-5/5.0.0");
        assert_eq!(two.to_urn(), "urn:3gpp:ts:29.198-04-1:REL-5:5.0.0");
        // A part-less identifier holds an empty list that never serializes.
        assert!(ts_parts_absent());
    }

    fn ts_parts_absent() -> bool {
        let id = parse("TS 23.207:REL-4/2.0.0");
        id.parts.is_empty() && id.to_hash().get("parts").is_none()
    }

    #[test]
    fn the_partial_references() {
        // Both trailing qualifiers are optional.
        let bare = parse("3GPP TS 23.207");
        assert_eq!(
            bare.to_hash(),
            json!({
                "_type": "pubid:3gpp:technical-specification", "number": "23.207"
            })
        );
        assert_eq!(bare.to_human(), "TS 23.207");
        assert_eq!(bare.to_urn(), "urn:3gpp:ts:23.207");

        let release_only = parse("TS 23.207:REL-4");
        assert_eq!(release_only.to_urn(), "urn:3gpp:ts:23.207:REL-4");

        // The release-less form keeps its interior empty segment.
        let version_only = parse("TS 29.215/2.0.0");
        assert!(version_only.release.is_none());
        assert_eq!(version_only.to_human(), "TS 29.215/2.0.0");
        assert_eq!(version_only.to_urn(), "urn:3gpp:ts:29.215::2.0.0");
    }

    #[test]
    fn round_trips_through_the_hash_and_assembles_the_legacy_tree_version() {
        for input in [
            "3GPP TS 23.501:REL-18/18.0.0",
            "TR 00.01U:UMTS/3.0.0",
            "TS 02.68:Release 2000/9.0.0",
            "TS 29.198-04-1:REL-5/5.0.0",
            "TS 23.207",
            "TS 29.215/2.0.0",
        ] {
            let id = parse(input);
            let rebuilt = TgppIdentifier::from_hash(&id.to_hash()).expect(input);
            assert_eq!(rebuilt, id, "{input}");
            assert_eq!(rebuilt.to_hash(), id.to_hash(), "{input}");
            assert_eq!(rebuilt.to_human(), id.to_human(), "{input}");
            assert_eq!(rebuilt.to_urn(), id.to_urn(), "{input}");
        }
        // The legacy emission: the release names the major, else the
        // leading pair wins when it is a plausible major, and a leading
        // zero is always the minor's.
        let legacy = |version: serde_json::Value, release: &str| {
            TgppIdentifier::from_hash(&json!({
                "_type": "pubid:3gpp:technical-specification",
                "number": "23.501",
                "release": release,
                "version": version,
            }))
            .expect("legacy row")
            .version
        };
        assert_eq!(
            legacy(
                json!("[{digit: \"3\"}, {digit: \"0\"}, {digit: \"0\"}]"),
                "REL-99"
            ),
            Some("3.0.0".to_string())
        );
        assert_eq!(
            legacy(
                json!([{"digit": "1"}, {"digit": "8"}, {"digit": "1"}, {"digit": "0"}]),
                "REL-18"
            ),
            Some("18.1.0".to_string())
        );
        assert_eq!(
            legacy(
                json!([{"digit": "1"}, {"digit": "8"}, {"digit": "1"}, {"digit": "0"}]),
                "REL-8"
            ),
            Some("18.1.0".to_string())
        );
        assert_eq!(
            legacy(
                json!([{"digit": "0"}, {"digit": "1"}, {"digit": "0"}, {"digit": "0"}]),
                "REL-5"
            ),
            Some("0.10.0".to_string())
        );
        assert_eq!(
            legacy(
                json!([{"digit": "1"}, {"digit": "0"}, {"digit": "0"}, {"digit": "0"}]),
                "REL-21"
            ),
            Some("10.0.0".to_string())
        );
        // Any REL-<n> names the major, however large.
        assert_eq!(
            legacy(
                json!([{"digit": "2"}, {"digit": "2"}, {"digit": "0"}, {"digit": "0"}]),
                "REL-22"
            ),
            Some("22.0.0".to_string())
        );
        // Without a release that names the major, an implausible leading
        // pair (above REL-21) splits as major.minor.
        assert_eq!(
            legacy(
                json!([{"digit": "2"}, {"digit": "2"}, {"digit": "0"}, {"digit": "0"}]),
                "Release 2000"
            ),
            Some("2.20.0".to_string())
        );
        assert_eq!(legacy(json!("3.0.0"), "REL-99"), Some("3.0.0".to_string()));
    }

    #[test]
    fn rejects_what_the_grammar_rejects() {
        for input in [
            "nonsense",
            "TS",
            "TS foo",
            "TS 23.207/4.0",
            "TS 23.207/",
            "TS 23.207:",
            // The mistyped separator: the version misfiled as the release.
            "TS 23.207:2.0.0",
            "ISO 9001:2015",
        ] {
            assert!(
                TgppIdentifier::parse(input).is_err(),
                "{input} unexpectedly parsed"
            );
        }
    }
}
