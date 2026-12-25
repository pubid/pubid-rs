//! The omg flavor: Object Management Group specifications identified by
//! their spec-family acronym (`UML`, `SysML`, `CORBA`, `DDS-XTypes`,
//! `EDMC-FIBO/BE`, `VSIPL++`, `smartant`) with an optional version (`1.0`,
//! `2.5.1`, `5 beta 3`, `2.5 beta`) and an optional document part — the
//! volume or format segment (`Superstructure`, `Infrastructure`, `PDF`).
//!
//! The artifact binds one flat map of three string captures (`acronym`,
//! `version`, `part`) and the gem's builder assigns them unchanged, so
//! the flavor layer is the renderer and the two serialization surfaces.
//! The acronym is the URL segment of `https://www.omg.org/spec/<ACRONYM>/`,
//! so it is stored verbatim: any leading letter, then letters / digits /
//! `+`, with further segments joined by `-` or `/` — before the version a
//! slash belongs to the acronym (`EDMC-FIBO/BE`), after it the slash
//! separates the part (`DDS 1.4/PDF`). The beta label needs its word
//! boundary on both halves so a bare `beta` is never swallowed as a part.
//!
//! One class ([`OmgIdentifier`]). The Ruby flavor has no URN generator, so
//! `to_urn` resolves to the base template: only `part` hits a slot —
//! `urn:omg:-PDF`, or the bare `urn:omg`. The document part always prints
//! behind a space, which makes `OMG DDS 1.4/PDF` a normalizing parse (the
//! two spellings of one document stay equal).

use serde_json::{Map, Value};

use crate::artifact::omg_artifact;
use crate::bound::{capture_str, check_type, hash_str, optional_hash_str};
use crate::error::{Error, Result};

/// The `_type` tag of the single OMG document class.
pub const TYPE: &str = "pubid:omg:specification";

/// The `_type` prefix every omg tag carries (the conformance router's
/// dispatch arm matches on it).
pub const KIND_PREFIX: &str = "pubid:omg:";

/// The publisher every OMG document prints (the gem's `Pubid::Omg::PREFIXES`
/// and the renderer's literal).
pub const PUBLISHER: &str = "OMG";

/// An OMG specification identifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OmgIdentifier {
    /// The spec family acronym, verbatim (`AMI4CCM`, `UML`, `EDMC-FIBO/BE`).
    pub acronym: String,
    /// The free-form version (`1.0`, `2.5.1`, `5 beta 3`, `2.5 beta`).
    pub version: Option<String>,
    /// The document part: the volume or format segment after the version
    /// (`Superstructure`, `PDF`).
    pub part: Option<String>,
}

impl OmgIdentifier {
    /// The artifact entry the grammar exposes.
    pub const ENTRY: &'static str = "identifier";

    /// Parse an input through the vendored artifact.
    pub fn parse(input: &str) -> Result<Self> {
        let artifact = omg_artifact()?;
        let bound = artifact.parse_and_bind(Self::ENTRY, input)?;
        Self::build(&bound)
    }

    /// Build the identifier off a bound hash (`Pubid::Omg::Builder#build`):
    /// the three captures assigned unchanged.
    pub fn build(bound: &Value) -> Result<Self> {
        let text = |key: &str| bound.get(key).and_then(capture_str);
        Ok(Self {
            acronym: text("acronym")
                .ok_or(Error::MissingAttribute { capture: "acronym" })?
                .to_string(),
            version: text("version").map(str::to_string),
            part: text("part").map(str::to_string),
        })
    }

    /// Build from a canonical hash (`_type`-tagged attribute record).
    ///
    /// A legacy named-tree version emission (`Pubid::LegacyTreeValue` — the
    /// parsanol 1.3.111 era wrote five relaton-data-omg rows with the beta
    /// tail's `digit` node list in place of the version) is assembled back
    /// into the joined scalar: the version body is lost information and the
    /// digits are the one faithful recovery, and the resulting print
    /// re-parses to the same structure. Plain scalars pass through.
    pub fn from_hash(hash: &Value) -> Result<Self> {
        check_type(hash, TYPE)?;
        let version = match hash.get("version") {
            None | Some(Value::Null) => None,
            Some(value) => match legacy_digit_values(value) {
                Some(digits) => Some(digits.join("")),
                None => Some(
                    value
                        .as_str()
                        .ok_or_else(|| Error::InvalidHash {
                            detail: "version is not a string".to_string(),
                        })?
                        .to_string(),
                ),
            },
        };
        Ok(Self {
            acronym: hash_str(hash, "acronym")?.to_string(),
            version,
            part: optional_hash_str(hash, "part").map(str::to_string),
        })
    }

    /// The canonical hash: `_type` first, then the mapped attributes (the
    /// absent optionals drop).
    pub fn to_hash(&self) -> Value {
        let mut object = Map::new();
        object.insert("_type".into(), TYPE.into());
        object.insert("acronym".into(), self.acronym.clone().into());
        if let Some(version) = &self.version {
            object.insert("version".into(), version.clone().into());
        }
        if let Some(part) = &self.part {
            object.insert("part".into(), part.clone().into());
        }
        Value::Object(object)
    }

    /// The canonical human representation (`Pubid::Omg::Renderer`):
    /// `OMG <acronym>[ <version>][ <part>]`.
    pub fn to_human(&self) -> String {
        let mut result = format!("{PUBLISHER} {}", self.acronym);
        if let Some(version) = &self.version {
            if !version.is_empty() {
                result.push_str(&format!(" {version}"));
            }
        }
        if let Some(part) = &self.part {
            if !part.is_empty() {
                result.push_str(&format!(" {part}"));
            }
        }
        result
    }

    /// The `urn:omg:…` URN (the base `UrnGenerator` template): the
    /// namespace, then the document part as `-<part>` — the acronym and the
    /// version reach no slot of the template.
    pub fn to_urn(&self) -> String {
        match &self.part {
            Some(part) => format!("urn:omg:-{part}"),
            None => "urn:omg".to_string(),
        }
    }
}

/// The digit values of a legacy named-tree emission (`Pubid::LegacyTreeValue.
/// digit_values`): the Ruby-inspect string (`[{digit: "3"}, …]`) or the
/// real array of one-key `digit` hashes; `None` for any other shape (a
/// plain `3.0.0`, a nil, a hash), so callers leave it alone.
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
/// {digit" => "0"}]` — every node a `digit` key (quoted or not, `:` or
/// `=>`) holding one digit run, comma-separated inside the brackets.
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
    use super::OmgIdentifier;
    use serde_json::json;

    fn parse(input: &str) -> OmgIdentifier {
        OmgIdentifier::parse(input).unwrap_or_else(|err| panic!("{input}: {err}"))
    }

    #[test]
    fn the_acronym_the_version_and_the_part() {
        let plain = parse("OMG AMI4CCM 1.0");
        assert_eq!(
            plain.to_hash(),
            json!({"_type": "pubid:omg:specification", "acronym": "AMI4CCM", "version": "1.0"})
        );
        assert_eq!(plain.to_human(), "OMG AMI4CCM 1.0");
        assert_eq!(plain.to_urn(), "urn:omg");

        let bare = parse("OMG CORBA");
        assert!(bare.version.is_none());
        assert!(bare.to_hash().get("version").is_none());

        let part = parse("OMG UML 2.1.1 Superstructure");
        assert_eq!(part.part.as_deref(), Some("Superstructure"));
        assert_eq!(part.to_hash()["part"], "Superstructure");
        assert_eq!(part.to_urn(), "urn:omg:-Superstructure");
    }

    #[test]
    fn the_beta_labels() {
        let numbered = parse("OMG DDS 5 beta 3");
        assert_eq!(numbered.version.as_deref(), Some("5 beta 3"));
        assert!(numbered.part.is_none());
        // The bare `beta` is the version, not a document part named beta
        // (OMG's own `/spec/UML/2.5/Beta1/` page gives `2.5 beta`).
        let bare = parse("OMG UML 2.5 beta");
        assert_eq!(bare.version.as_deref(), Some("2.5 beta"));
        assert!(bare.part.is_none());
        // A bare beta followed by a part.
        let with_part = parse("OMG UML 2.5 beta PDF");
        assert_eq!(with_part.version.as_deref(), Some("2.5 beta"));
        assert_eq!(with_part.part.as_deref(), Some("PDF"));
        assert_eq!(with_part.to_urn(), "urn:omg:-PDF");
        // The glued lowercase form stays a document part (the DDS ruling);
        // the word boundary keeps a `beta2` from killing the parse.
        let glued = parse("OMG DDS 1.4 beta2");
        assert_eq!(glued.version.as_deref(), Some("1.4"));
        assert_eq!(glued.part.as_deref(), Some("beta2"));
        // The glued capitalized catalogue label classifies into the version.
        let cap = parse("OMG ALMAS 1.5 Beta1");
        assert_eq!(cap.version.as_deref(), Some("1.5 Beta1"));
        assert!(cap.part.is_none());
    }

    #[test]
    fn the_acronym_takes_every_character_omg_puts_in_its_url() {
        for (input, acronym) in [
            ("OMG DDS-XTypes 1.3", "DDS-XTypes"),
            ("OMG DDS-PSM-Cxx", "DDS-PSM-Cxx"),
            ("OMG VSIPL++ 1.3", "VSIPL++"),
            ("OMG smartant 1.0", "smartant"),
            ("OMG SysML 1.6", "SysML"),
            ("OMG BPMN 2.0 beta 1", "BPMN"),
        ] {
            let id = parse(input);
            assert_eq!(id.acronym, acronym, "{input}");
            assert_eq!(id.to_human(), input, "{input}");
        }
        // Before the version a slash belongs to the acronym; after it the
        // slash separates the part.
        let fibo = parse("OMG EDMC-FIBO/BE");
        assert_eq!(fibo.acronym, "EDMC-FIBO/BE");
        assert!(fibo.part.is_none());
        assert_eq!(fibo.to_urn(), "urn:omg");
        let both = parse("OMG EDMC-FIBO/BE 1.1/PDF");
        assert_eq!(both.acronym, "EDMC-FIBO/BE");
        assert_eq!(both.version.as_deref(), Some("1.1"));
        assert_eq!(both.part.as_deref(), Some("PDF"));
        // The slash part spelling is a normalizing parse: the renderer
        // prints a space, so the two spellings stay one document.
        let slash = parse("OMG DDS 1.4/PDF");
        assert_eq!(slash, parse("OMG DDS 1.4 PDF"));
        assert_eq!(slash.to_human(), "OMG DDS 1.4 PDF");
    }

    #[test]
    fn round_trips_through_the_hash_and_recovers_the_legacy_tree_version() {
        for input in [
            "OMG CORBA",
            "OMG AMI4CCM 1.0",
            "OMG DDS 5 beta 3",
            "OMG UML 2.1.1 Superstructure",
            "OMG UML 2.5 beta PDF",
            "OMG EDMC-FIBO/BE 1.1/PDF",
        ] {
            let id = parse(input);
            let rebuilt = OmgIdentifier::from_hash(&id.to_hash()).expect(input);
            assert_eq!(rebuilt, id, "{input}");
            assert_eq!(rebuilt.to_hash(), id.to_hash(), "{input}");
            assert_eq!(rebuilt.to_human(), id.to_human(), "{input}");
            assert_eq!(rebuilt.to_urn(), id.to_urn(), "{input}");
        }
        // The legacy named-tree emission (the inspect string and the real
        // node array) assembles into the joined digits.
        for legacy in [
            json!("[{digit: \"2\"}, {digit: \"5\"}, {digit: \"1\"}]"),
            json!([{"digit": "2"}, {"digit": "5"}, {"digit": "1"}]),
            json!([{"digit": 2}, {"digit": 5}, {"digit": 1}]),
        ] {
            let id = OmgIdentifier::from_hash(&json!({
                "_type": "pubid:omg:specification", "acronym": "UML", "version": legacy
            }))
            .expect("legacy row");
            assert_eq!(id.version.as_deref(), Some("251"));
            assert_eq!(id.to_human(), "OMG UML 251");
        }
        // Anything else passes through untouched.
        let plain = OmgIdentifier::from_hash(&json!({
            "_type": "pubid:omg:specification", "acronym": "UML", "version": "2.5 beta"
        }))
        .expect("plain");
        assert_eq!(plain.version.as_deref(), Some("2.5 beta"));
        assert!(super::legacy_digit_values(&json!("[{digit: \"2\"}, {foo: \"5\"}]")).is_none());
        assert!(super::legacy_digit_values(&json!([])).is_none());
        assert!(super::legacy_digit_values(&json!({"digit": "2"})).is_none());
    }

    #[test]
    fn rejects_what_the_grammar_rejects() {
        for input in [
            "nonsense",
            "OMG",
            "OMG 123",
            "foo OMG UML",
            "OMGuml",
            "OMG Model Driven Architecture Guide rev. 2.0",
        ] {
            assert!(
                OmgIdentifier::parse(input).is_err(),
                "{input} unexpectedly parsed"
            );
        }
    }
}
