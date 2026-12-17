//! The evs flavor: the Estonian national family — plain standards
//! (`EVS 811:2018`), the TR/TS types, the direct ISO/IEC adoptions
//! (`EVS-IEC 62368-1:2020`), the ETS and EN ISP adoption faces, and the
//! national adoptions over the embedded CEN grammar
//! (`EVS-EN 16798-1:2019`), plus the EVS-list supplement chain (the
//! `+NA` national annex, the COR/AC corrigendum, the AMD/A amendment
//! spellings, the `/IS` face), the `prEVS` draft prefix, and the
//! trailing language code.
//!
//! The artifact embeds the CEN identifier rules under the `adopted`
//! subtree (which builds through [`CenIdentifier::build`]); the ISO/
//! IEC and plain shapes carry their captures directly. The trailing
//! language code extracts before the parse (the CEN adopted spine is
//! greedy over plain text and would swallow it). The separator face (`-`
//! vs ` ` vs `/`) preserves the printed form; the default dash stays off
//! the wire.
//!
//! The supplement list is a collection in printed order (pubid#826):
//! the shop sells chains of two to seven amendments and interleaves the
//! national annex among them — `+A1+NA+A2:2021` is not the same print
//! as `+NA+A1+A2:2021`. Each item carries the separator it was printed
//! with; the separator is equality-ignored (spelling), the kind, ordinal
//! and year are identity.

use serde_json::Value;

use crate::artifact::evs_artifact;
use crate::bound::{optional_at, optional_hash_str};
use crate::cen_cenelec::CenIdentifier;
use crate::error::Result;

/// What concrete evs class an identifier belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvsKind {
    EstonianStandard,
    InternationalAdoption,
    NationalAdoption,
}

use EvsKind::*;

impl EvsKind {
    /// The shared `_type` prefix every evs tag carries (the enum's
    /// dispatch arm in the conformance router matches on it).
    pub const KIND_PREFIX: &'static str = "pubid:evs:";

    /// The polymorphic type tag carried in the canonical hash.
    pub fn type_tag(self) -> &'static str {
        match self {
            EstonianStandard => "pubid:evs:estonian-standard",
            InternationalAdoption => "pubid:evs:international-adoption",
            NationalAdoption => "pubid:evs:national-adoption",
        }
    }

    fn from_type_tag(tag: &str) -> Option<Self> {
        [EstonianStandard, InternationalAdoption, NationalAdoption]
            .into_iter()
            .find(|kind| kind.type_tag() == tag)
    }
}

/// One item of the EVS-level supplement list: the national annex, the
/// AMD amendment, the COR corrigendum, the IS face, and the CEN-style
/// A/AC faces a direct ISO/IEC adoption carries itself.
///
///   "+A1:2024"    {separator: "+", kind: "A", number: "1", year: "2024"}
///   " AMD1:2014"  {separator: " ", kind: "AMD", number: "1", year: "2014"}
///   "+NA:2010"    {separator: "+", kind: "NA", year: "2010"}
///   "/IS1:2009"   {separator: "/", kind: "IS", number: "1", year: "2009"}
///
/// The separator is semantic ("+X" a full standard plus the supplement,
/// "/X" the supplement only, " X" the space spelling) and prints as
/// captured; `==` skips it, so the same supplement written with another
/// separator is the same supplement.
#[derive(Debug, Clone)]
pub struct EvsSupplement {
    /// The printed separator (`+`, `/` or the space of the AMD/AC
    /// spelling). Spelling only, so [`PartialEq`] skips it.
    pub separator: Option<String>,
    /// The printed supplement word (`A`, `AMD`, `AC`, `COR`, `IS`, `NA`).
    pub kind: String,
    /// The supplement ordinal, when printed.
    pub number: Option<String>,
    /// The supplement year, when printed.
    pub year: Option<String>,
}

impl PartialEq for EvsSupplement {
    fn eq(&self, other: &Self) -> bool {
        self.kind == other.kind && self.number == other.number && self.year == other.year
    }
}

impl Eq for EvsSupplement {}

impl EvsSupplement {
    /// The amendment words: "A" (the CEN-style face), "AMD" (the EVS
    /// list's own spelling, which alone takes the space separator) and
    /// "prA" (the draft amendment, "EVS-ISO 6107:2021/prA1").
    fn amendment(&self) -> bool {
        matches!(self.kind.as_str(), "A" | "AMD" | "prA")
    }

    /// The corrigendum words: "AC" (the CEN-style face) and "COR".
    fn corrigendum(&self) -> bool {
        matches!(self.kind.as_str(), "AC" | "COR")
    }

    fn national_annex(&self) -> bool {
        self.kind == "NA"
    }

    /// The printed face: the separator, the word, the ordinal, the date.
    fn to_human(&self) -> String {
        let mut face = format!("{}{}", self.separator.as_deref().unwrap_or(""), self.kind);
        if let Some(number) = &self.number {
            face.push_str(number);
        }
        if let Some(year) = &self.year {
            face.push(':');
            face.push_str(year);
        }
        face
    }

    fn to_hash(&self) -> Value {
        let mut object = serde_json::Map::new();
        if let Some(separator) = &self.separator {
            object.insert("separator".into(), separator.clone().into());
        }
        object.insert("kind".into(), self.kind.clone().into());
        if let Some(number) = &self.number {
            object.insert("number".into(), number.clone().into());
        }
        if let Some(year) = &self.year {
            object.insert("year".into(), year.clone().into());
        }
        Value::Object(object)
    }

    fn from_hash(hash: &Value) -> Self {
        let read = |field: &'static str| optional_hash_str(hash, field).map(str::to_string);
        Self {
            separator: read("separator"),
            kind: read("kind").unwrap_or_default(),
            number: read("number"),
            year: read("year"),
        }
    }
}

/// The evs identifier.
#[derive(Debug, Clone)]
pub struct EvsIdentifier {
    /// The concrete class (drives `_type` and the body shape).
    pub kind: EvsKind,
    /// The CEN adoption (national only).
    pub base: Option<CenIdentifier>,
    /// The printed separator (`-` default, `EVS 811` the space form,
    /// `EVS/TS 1:2025` the slash).
    pub separator: Option<String>,
    /// The `prEVS` draft prefix.
    pub draft_prefix: bool,
    /// The trailing language code (`et-en`, `et`, `en`).
    pub language: Option<String>,
    /// The document number (the direct adoption's, the plain
    /// standard's).
    pub number: Option<String>,
    /// The part (`-1`).
    pub part: Option<String>,
    /// The direct adoption's origin organization (`IEC`, `ISO`, `ETS`,
    /// `EN ISP`).
    pub intl_org: Option<String>,
    /// The year.
    pub year: Option<String>,
    /// The plain standard's type word (`TR`, `TS`).
    pub evs_type: Option<String>,
    /// The ETSI ordinal of the ETS face (`ed.1`).
    pub edition: Option<String>,
    /// The modified-adoption marker of "EVS-ISO 1928-MOD:2021".
    pub modification: bool,
    /// The EVS-level supplement list, in printed order.
    pub supplements: Vec<EvsSupplement>,
}

impl PartialEq for EvsIdentifier {
    /// The reference marks `separator` equality-ignored: the printed
    /// face is spelling, not identity.
    fn eq(&self, other: &Self) -> bool {
        self.kind == other.kind
            && self.base == other.base
            && self.draft_prefix == other.draft_prefix
            && self.language == other.language
            && self.number == other.number
            && self.part == other.part
            && self.intl_org == other.intl_org
            && self.year == other.year
            && self.evs_type == other.evs_type
            && self.edition == other.edition
            && self.modification == other.modification
            && self.supplements == other.supplements
    }
}

impl Eq for EvsIdentifier {}

/// The trailing language tail (` (et-en|et|en)$`).
fn language_tail(input: &str) -> Option<(&str, &str)> {
    for code in ["et-en", "et", "en"] {
        let tail = format!(" {code}");
        if let Some(body) = input.strip_suffix(&tail) {
            return Some((body, code));
        }
    }
    None
}

impl EvsIdentifier {
    /// The artifact entry the grammar exposes.
    pub const ENTRY: &'static str = "identifier";

    /// Parse an input through the vendored artifact and run the
    /// reference's builder cast over the bound captures.
    pub fn parse(input: &str) -> Result<Self> {
        let (body, language) = match language_tail(input) {
            Some((body, code)) => (body, Some(code.to_string())),
            None => (input, None),
        };
        let artifact = evs_artifact()?;
        let bound = artifact.parse_and_bind(Self::ENTRY, body)?;
        let mut identifier = Self::build(&bound)?;
        identifier.language = language;
        Ok(identifier)
    }

    /// The builder cast over a bound hash.
    pub fn build(bound: &Value) -> Result<Self> {
        let draft_prefix = optional_at(bound, "draft_prefix") == Some("pr");
        let separator = optional_at(bound, "evs_separator").map(str::to_string);

        let mut identifier = if let Some(adopted) = bound.get("adopted") {
            // The adopted TS face carries no TS marker ("EVS-EN TS
            // 16798-1:2019"): the TS-ness of an EN adoption is
            // metadata, not identity — strip the type capture before
            // the CEN builder routes on it.
            let cen_tree = if optional_at(adopted, "type") == Some("TS")
                && optional_at(adopted, "publisher") == Some("EN")
            {
                let mut stripped = adopted.clone();
                if let Some(object) = stripped.as_object_mut() {
                    object.remove("type");
                }
                stripped
            } else {
                adopted.clone()
            };
            Self {
                base: Some(CenIdentifier::build(&cen_tree)?),
                separator,
                draft_prefix,
                ..empty(NationalAdoption)
            }
        } else if let Some(intl) = bound.get("intl") {
            let read = |key: &'static str| optional_at(intl, key).map(str::to_string);
            Self {
                number: read("number"),
                // The IEV paragraph part prints in parentheses
                // ("EVS-IEC 60050(161):2000"): the part is the ordinal alone.
                part: read("part").or_else(|| read("part_paren")),
                intl_org: read("intl_org"),
                year: read("year"),
                modification: optional_at(intl, "mod_mark").is_some(),
                separator,
                draft_prefix,
                ..empty(InternationalAdoption)
            }
        } else if let Some(ets) = bound.get("ets") {
            let read = |key: &'static str| optional_at(ets, key).map(str::to_string);
            Self {
                number: read("number"),
                part: read("part"),
                edition: read("edition"),
                year: read("year"),
                intl_org: Some(optional_at(ets, "ets_kind").unwrap_or("ETS").to_string()),
                separator,
                draft_prefix,
                ..empty(InternationalAdoption)
            }
        } else if let Some(isp) = bound.get("isp") {
            let read = |key: &'static str| optional_at(isp, key).map(str::to_string);
            Self {
                number: read("number"),
                part: read("part"),
                year: read("year"),
                intl_org: Some("EN ISP".to_string()),
                separator,
                draft_prefix,
                ..empty(InternationalAdoption)
            }
        } else {
            let plain = bound.get("plain").cloned().unwrap_or(Value::Null);
            let read = |key: &'static str| optional_at(&plain, key).map(str::to_string);
            Self {
                number: read("number"),
                part: read("part"),
                year: read("year"),
                evs_type: read("evs_type"),
                separator,
                draft_prefix,
                ..empty(EstonianStandard)
            }
        };

        // An amendment printed inside the ETS designation ("EVS-ETS
        // 300 135/A1 ed.1:2006") precedes everything the run carries, so
        // it opens the list.
        if let Some(ets) = bound.get("ets") {
            if let Some(amd) = ets.get("evs_amd") {
                identifier.supplements.push(build_amendment_supplement(amd));
            }
        }
        if let Some(items) = bound.get("supplements").and_then(Value::as_array) {
            for entry in items {
                if let Some(supplement) = build_supplement(entry) {
                    identifier.supplements.push(supplement);
                }
            }
        }

        Ok(identifier)
    }

    /// Build from a canonical hash (`_type`-tagged attribute record).
    pub fn from_hash(hash: &Value) -> Result<Self> {
        let kind = hash
            .get("_type")
            .and_then(Value::as_str)
            .and_then(EvsKind::from_type_tag)
            .ok_or_else(|| crate::error::Error::InvalidHash {
                detail: format!("unknown evs _type {:?}", hash.get("_type")),
            })?;
        let read = |field: &'static str| optional_hash_str(hash, field).map(str::to_string);
        let base = match hash.get("base").cloned().filter(|base| !base.is_null()) {
            Some(base) => Some(CenIdentifier::from_hash(&base)?),
            None => None,
        };
        let supplements = hash
            .get("supplements")
            .and_then(Value::as_array)
            .map(|items| items.iter().map(EvsSupplement::from_hash).collect())
            .unwrap_or_default();
        Ok(Self {
            kind,
            base,
            separator: read("separator"),
            draft_prefix: hash.get("draft_prefix") == Some(&Value::Bool(true)),
            language: read("language"),
            number: read("number"),
            part: read("part"),
            intl_org: read("intl_org"),
            year: read("year"),
            evs_type: read("evs_type"),
            edition: read("edition"),
            modification: hash.get("modification") == Some(&Value::Bool(true)),
            supplements,
        })
    }

    /// The canonical hash: `_type` first, then the present attributes.
    /// The default dash separator stays off the wire; the draft prefix
    /// only carries when true.
    pub fn to_hash(&self) -> Value {
        let mut object = serde_json::Map::new();
        object.insert("_type".into(), self.kind.type_tag().into());
        if let Some(base) = &self.base {
            object.insert("base".into(), base.to_hash());
        }
        if let Some(number) = &self.number {
            object.insert("number".into(), number.clone().into());
        }
        if let Some(part) = &self.part {
            object.insert("part".into(), part.clone().into());
        }
        if let Some(intl_org) = &self.intl_org {
            object.insert("intl_org".into(), intl_org.clone().into());
        }
        if let Some(year) = &self.year {
            object.insert("year".into(), year.clone().into());
        }
        if let Some(evs_type) = &self.evs_type {
            object.insert("evs_type".into(), evs_type.clone().into());
        }
        if let Some(edition) = &self.edition {
            object.insert("edition".into(), edition.clone().into());
        }
        if self.modification {
            object.insert("modification".into(), Value::Bool(true));
        }
        if !self.supplements.is_empty() {
            object.insert(
                "supplements".into(),
                Value::Array(
                    self.supplements
                        .iter()
                        .map(EvsSupplement::to_hash)
                        .collect(),
                ),
            );
        }
        if let Some(separator) = &self.separator {
            if separator != "-" {
                object.insert("separator".into(), separator.clone().into());
            }
        }
        if let Some(language) = &self.language {
            object.insert("language".into(), language.clone().into());
        }
        if self.draft_prefix {
            object.insert("draft_prefix".into(), Value::Bool(true));
        }
        Value::Object(object)
    }

    /// The canonical human: `pr?EVS<separator>body`, the supplement
    /// list in printed order, and the language tail.
    pub fn to_human(&self) -> String {
        let mut result = String::new();
        if self.draft_prefix {
            result.push_str("pr");
        }
        result.push_str("EVS");
        result.push_str(self.separator.as_deref().unwrap_or("-"));
        result.push_str(&self.body());
        for supplement in &self.supplements {
            result.push_str(&supplement.to_human());
        }
        if let Some(language) = &self.language {
            result.push(' ');
            result.push_str(language);
        }
        result
    }

    /// The URN: `urn:evs:` over the shape's segments, then the
    /// supplement chain and the language.
    pub fn to_urn(&self) -> String {
        let mut body = String::new();
        if self.draft_prefix {
            body.push_str("pr:");
        }
        if let Some(base) = &self.base {
            let adopted_urn = base.to_urn();
            const CEN_NAMESPACE: &str = "urn:cen:";
            match adopted_urn.strip_prefix(CEN_NAMESPACE) {
                Some(rest) => body.push_str(rest),
                None => body.push_str(&adopted_urn),
            }
        } else if self.kind == InternationalAdoption {
            let org = self
                .intl_org
                .as_deref()
                .unwrap_or("")
                .to_lowercase()
                .replace(['/', ' '], "-");
            body.push_str(&org);
            body.push(':');
            body.push_str(self.number.as_deref().unwrap_or(""));
            if let Some(part) = &self.part {
                body.push_str(&format!("-{part}"));
            }
            if let Some(edition) = &self.edition {
                body.push_str(&format!(":ed:{edition}"));
            }
            if let Some(year) = &self.year {
                body.push_str(&format!(":{year}"));
            }
        } else {
            if let Some(evs_type) = &self.evs_type {
                body.push_str(&evs_type.to_lowercase());
                body.push(':');
            }
            body.push_str(self.number.as_deref().unwrap_or(""));
            if let Some(part) = &self.part {
                body.push_str(&format!("-{part}"));
            }
            if let Some(year) = &self.year {
                body.push_str(&format!(":{year}"));
            }
        }
        for supplement in &self.supplements {
            for segment in supplement_urn_segments(supplement) {
                body.push(':');
                body.push_str(&segment);
            }
        }
        if let Some(language) = &self.language {
            body.push(':');
            body.push_str(language);
        }
        format!("urn:evs:{body}")
    }

    /// The shape's body between the separator and the supplements.
    fn body(&self) -> String {
        match self.kind {
            NationalAdoption => self
                .base
                .as_ref()
                .map(CenIdentifier::to_human)
                .unwrap_or_default(),
            InternationalAdoption => {
                let mut body = format!(
                    "{} {}",
                    self.intl_org.as_deref().unwrap_or(""),
                    self.number.as_deref().unwrap_or("")
                );
                if let Some(part) = &self.part {
                    body.push('-');
                    body.push_str(part);
                }
                if self.modification {
                    body.push_str("-MOD");
                }
                if let Some(edition) = &self.edition {
                    body.push_str(&format!(" ed.{edition}"));
                }
                if let Some(year) = &self.year {
                    body.push(':');
                    body.push_str(year);
                }
                body
            }
            EstonianStandard => {
                let mut body = String::new();
                if let Some(evs_type) = &self.evs_type {
                    body.push_str(evs_type);
                    body.push(' ');
                }
                body.push_str(self.number.as_deref().unwrap_or(""));
                if let Some(part) = &self.part {
                    body.push('-');
                    body.push_str(part);
                }
                if let Some(year) = &self.year {
                    body.push(':');
                    body.push_str(year);
                }
                body
            }
        }
    }
}

/// One supplement's URN segments, in the urn's own vocabulary: the
/// consolidation marker ("+A1" is "plus:amd:1"; the slash and space
/// spellings carry no marker), the column word, the ordinal and the
/// date. A kind outside the three families (the IS face) carries its own
/// printed word rather than an amd/cor column it does not belong to.
fn supplement_urn_segments(supplement: &EvsSupplement) -> Vec<String> {
    let mut segments = Vec::new();
    if supplement.national_annex() {
        segments.push("na".to_string());
    } else {
        if supplement.separator.as_deref() == Some("+") {
            segments.push("plus".to_string());
        }
        if supplement.corrigendum() {
            segments.push("cor".to_string());
        } else if supplement.amendment() {
            segments.push("amd".to_string());
        } else {
            segments.push(supplement.kind.to_lowercase());
        }
        if let Some(number) = &supplement.number {
            segments.push(number.clone());
        }
    }
    if let Some(year) = &supplement.year {
        segments.push(year.clone());
    }
    segments
}

/// The EVS-list supplement separator capture (`supp_plus` / `supp_slash`
/// / `supp_space`) mapped to its printed face.
fn supplement_separator(node: &Value) -> Option<&str> {
    for (key, face) in [("supp_plus", "+"), ("supp_slash", "/"), ("supp_space", " ")] {
        if node.get(key).is_some() {
            return Some(face);
        }
    }
    None
}

/// The amendment words of the list and of the ETS face: the "A" of the
/// CEN-style face and the "AMD" of the EVS spelling, which alone takes
/// the space separator.
fn build_amendment_supplement(amd: &Value) -> EvsSupplement {
    EvsSupplement {
        separator: supplement_separator(amd).map(str::to_string),
        kind: optional_at(amd, "amd_kind").unwrap_or("AMD").to_string(),
        number: optional_at(amd, "amd_number").map(str::to_string),
        year: optional_at(amd, "amd_year").map(str::to_string),
    }
}

/// One item of the run. The grammar binds every item as
/// `{supplement: {<wrapper> => {…}}}`, where the wrapper names the face
/// the item was read with: `evs_amd` (the AMD and A spellings), `evs_cor`
/// (the COR and AC spellings), `is` (the IS face) or `na`.
fn build_supplement(entry: &Value) -> Option<EvsSupplement> {
    let item = entry.get("supplement").unwrap_or(entry);
    if let Some(amd) = item.get("evs_amd") {
        Some(build_amendment_supplement(amd))
    } else if let Some(cor) = item.get("evs_cor") {
        Some(EvsSupplement {
            separator: supplement_separator(cor).map(str::to_string),
            kind: optional_at(cor, "cor_kind").unwrap_or("COR").to_string(),
            number: optional_at(cor, "cor_number").map(str::to_string),
            year: optional_at(cor, "cor_year").map(str::to_string),
        })
    } else if let Some(is) = item.get("is") {
        // "/IS1:2009" — the IS face ("EVS-EN 50131-1:2006/IS1:2009"). The
        // printed word is neither COR nor AC, so the kind is the word
        // itself and renders as captured.
        Some(EvsSupplement {
            separator: supplement_separator(is).map(str::to_string),
            kind: "IS".to_string(),
            number: optional_at(is, "is_number").map(str::to_string),
            year: optional_at(is, "is_year").map(str::to_string),
        })
    } else {
        item.get("na").map(|na| EvsSupplement {
            separator: supplement_separator(na).map(str::to_string),
            kind: "NA".to_string(),
            number: None,
            year: optional_at(na, "na_year").map(str::to_string),
        })
    }
}

fn empty(kind: EvsKind) -> EvsIdentifier {
    EvsIdentifier {
        kind,
        base: None,
        separator: None,
        draft_prefix: false,
        language: None,
        number: None,
        part: None,
        intl_org: None,
        year: None,
        evs_type: None,
        edition: None,
        modification: false,
        supplements: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::{EvsIdentifier, EvsSupplement};
    use serde_json::json;

    #[test]
    fn the_plain_standard_parses_and_keeps_the_separator_off_the_wire() {
        let id = EvsIdentifier::parse("EVS 906:2026").expect("parse");
        // The space between EVS and the number IS the separator face.
        assert_eq!(
            id.to_hash(),
            json!({
                "_type": "pubid:evs:estonian-standard",
                "number": "906",
                "separator": " ",
                "year": "2026",
            })
        );
        assert_eq!(id.to_human(), "EVS 906:2026");
        assert_eq!(id.to_urn(), "urn:evs:906:2026");

        let spaced = EvsIdentifier::parse("EVS 811:2018 et-en").expect("parse");
        assert_eq!(
            spaced.to_hash(),
            json!({
                "_type": "pubid:evs:estonian-standard",
                "number": "811",
                "separator": " ",
                "language": "et-en",
                "year": "2018",
            })
        );
        assert_eq!(spaced.to_human(), "EVS 811:2018 et-en");
        assert_eq!(spaced.to_urn(), "urn:evs:811:2018:et-en");
    }

    #[test]
    fn the_tr_and_ts_types_use_their_faces() {
        let tr = EvsIdentifier::parse("EVS-TR 1:2019").expect("parse");
        assert_eq!(
            tr.to_hash(),
            json!({
                "_type": "pubid:evs:estonian-standard",
                "number": "1",
                "year": "2019",
                "evs_type": "TR",
            })
        );
        assert_eq!(tr.to_human(), "EVS-TR 1:2019");
        assert_eq!(tr.to_urn(), "urn:evs:tr:1:2019");

        let slash = EvsIdentifier::parse("EVS/TS 1:2025").expect("parse");
        assert_eq!(slash.separator.as_deref(), Some("/"));
        assert_eq!(slash.to_human(), "EVS/TS 1:2025");
        assert_eq!(slash.to_urn(), "urn:evs:ts:1:2025");
    }

    #[test]
    fn the_international_adoption_carries_the_org() {
        let id = EvsIdentifier::parse("EVS-IEC 62368-1:2020").expect("parse");
        assert_eq!(
            id.to_hash(),
            json!({
                "_type": "pubid:evs:international-adoption",
                "number": "62368",
                "part": "1",
                "intl_org": "IEC",
                "year": "2020",
            })
        );
        assert_eq!(id.to_human(), "EVS-IEC 62368-1:2020");
        assert_eq!(id.to_urn(), "urn:evs:iec:62368-1:2020");
    }

    #[test]
    fn the_national_adoption_builds_the_cen_base() {
        let id = EvsIdentifier::parse("EVS-EN 16798-1:2019").expect("parse");
        assert_eq!(
            id.to_hash(),
            json!({
                "_type": "pubid:evs:national-adoption",
                "base": {
                    "_type": "pubid:cencenelec:european-norm",
                    "number": "16798",
                    "part": "1",
                    "year": "2019",
                },
            })
        );
        assert_eq!(id.to_human(), "EVS-EN 16798-1:2019");
        assert_eq!(id.to_urn(), "urn:evs:en:16798-1:2019");

        // The TS alias is metadata: the same document, no TS marker.
        let alias = EvsIdentifier::parse("EVS-EN TS 16798-1:2019").expect("parse");
        assert_eq!(alias.to_hash(), id.to_hash());
    }

    #[test]
    fn the_supplements_render_and_chain_the_urn() {
        let na = EvsIdentifier::parse("EVS-EN 1993-1-1:2005+NA").expect("parse");
        assert_eq!(
            na.to_hash()["supplements"],
            json!([{ "separator": "+", "kind": "NA" }])
        );
        assert_eq!(na.to_human(), "EVS-EN 1993-1-1:2005+NA");
        assert_eq!(na.to_urn(), "urn:evs:en:1993-1-1:2005:na");

        let cor = EvsIdentifier::parse("EVS-EN 50581:2012 AC:2015").expect("parse");
        assert_eq!(cor.to_human(), "EVS-EN 50581:2012 AC:2015");
        assert_eq!(cor.to_urn(), "urn:evs:en:50581:2012:cor:2015");

        let amd = EvsIdentifier::parse("EVS-EN 71-1:2011 AMD1:2014").expect("parse");
        assert_eq!(
            amd.to_hash()["supplements"],
            json!([{ "separator": " ", "kind": "AMD", "number": "1", "year": "2014" }])
        );
        assert_eq!(amd.to_human(), "EVS-EN 71-1:2011 AMD1:2014");
        assert_eq!(amd.to_urn(), "urn:evs:en:71-1:2011:amd:1:2014");
    }

    #[test]
    fn the_supplement_chain_keeps_the_printed_order() {
        let id = EvsIdentifier::parse("EVS 807:2016+A1+A2:2022").expect("parse");
        assert_eq!(
            id.to_hash(),
            json!({
                "_type": "pubid:evs:estonian-standard",
                "number": "807",
                "separator": " ",
                "supplements": [
                    { "separator": "+", "kind": "A", "number": "1" },
                    { "separator": "+", "kind": "A", "number": "2", "year": "2022" },
                ],
                "year": "2016",
            })
        );
        assert_eq!(id.to_human(), "EVS 807:2016+A1+A2:2022");
        assert_eq!(id.to_urn(), "urn:evs:807:2016:plus:amd:1:plus:amd:2:2022");

        let interleaved =
            EvsIdentifier::parse("EVS-EN 1993-1-4:2006+A1+NA+A2:2021").expect("parse");
        assert_eq!(interleaved.to_human(), "EVS-EN 1993-1-4:2006+A1+NA+A2:2021");
        assert_eq!(
            interleaved.to_hash()["supplements"],
            json!([
                { "separator": "+", "kind": "NA" },
                { "separator": "+", "kind": "A", "number": "2", "year": "2021" },
            ])
        );
    }

    #[test]
    fn the_supplement_separator_is_spelling_only() {
        let plus = EvsSupplement {
            separator: Some("+".into()),
            kind: "A".into(),
            number: Some("1".into()),
            year: None,
        };
        let slash = EvsSupplement {
            separator: Some("/".into()),
            ..plus.clone()
        };
        assert_eq!(plus, slash);
    }

    #[test]
    fn the_consolidated_base_slices_the_cen_urn() {
        let id = EvsIdentifier::parse("EVS-EN 50581:2012+COR:2015").expect("parse");
        assert_eq!(id.to_human(), "EVS-EN 50581:2012+COR:2015");
        assert_eq!(id.to_urn(), "urn:evs:en:50581:2012:plus:cor:2015");
    }

    #[test]
    fn the_iso_iec_copublisher_face_renders_and_urns() {
        let id = EvsIdentifier::parse("EVS-EN ISO/IEC 27017:2026").expect("parse");
        assert_eq!(id.to_human(), "EVS-EN ISO/IEC 27017:2026");
        assert_eq!(id.to_urn(), "urn:evs:en:iso-iec:27017:2026");
    }

    #[test]
    fn the_draft_prefix_leads_every_face() {
        let id = EvsIdentifier::parse("prEVS-EN 100:2026").expect("parse");
        assert_eq!(id.to_hash()["draft_prefix"], json!(true));
        assert_eq!(id.to_human(), "prEVS-EN 100:2026");
        assert_eq!(id.to_urn(), "urn:evs:pr:en:100:2026");
    }

    #[test]
    fn the_wave3_faces_parse_and_render() {
        // The joint ISO/IEC/IEEE adoption.
        let joint = EvsIdentifier::parse("EVS-ISO/IEC/IEEE 12207:2021").expect("parse");
        assert_eq!(joint.intl_org.as_deref(), Some("ISO/IEC/IEEE"));
        assert_eq!(joint.to_human(), "EVS-ISO/IEC/IEEE 12207:2021");
        assert_eq!(joint.to_urn(), "urn:evs:iso-iec-ieee:12207:2021");

        // The typed prefixes keep the printed prefix as the org token.
        let tr = EvsIdentifier::parse("EVS-ISO/IEC TR 15271:1999").expect("parse");
        assert_eq!(tr.intl_org.as_deref(), Some("ISO/IEC TR"));
        assert_eq!(tr.to_human(), "EVS-ISO/IEC TR 15271:1999");
        assert_eq!(tr.to_urn(), "urn:evs:iso-iec-tr:15271:1999");

        // The IEV paragraph part in parentheses is the dash part.
        let iev = EvsIdentifier::parse("EVS-IEC 60050(161):2000").expect("parse");
        assert_eq!(iev.part.as_deref(), Some("161"));
        assert_eq!(iev.to_human(), "EVS-IEC 60050-161:2000");

        // The modified-adoption marker.
        let modified = EvsIdentifier::parse("EVS-ISO 1928-MOD:2021").expect("parse");
        assert!(modified.modification);
        assert_eq!(modified.to_human(), "EVS-ISO 1928-MOD:2021");
        assert_eq!(modified.to_hash()["modification"], json!(true));
        assert_eq!(modified.to_urn(), "urn:evs:iso:1928:2021");
        let plain = EvsIdentifier::parse("EVS-ISO 1928:2021").expect("parse");
        assert!(!plain.modification);
        assert!(plain.to_hash().get("modification").is_none());

        // The draft amendment kind.
        let draft_amd = EvsIdentifier::parse("EVS-ISO 6107:2021/prA1").expect("parse");
        assert_eq!(draft_amd.supplements[0].kind, "prA");
        assert_eq!(draft_amd.to_human(), "EVS-ISO 6107:2021/prA1");
        assert_eq!(draft_amd.to_urn(), "urn:evs:iso:6107:2021:amd:1");

        // The JUHEND guide plain standard.
        let guide = EvsIdentifier::parse("EVS JUHEND 1:1998").expect("parse");
        assert_eq!(guide.evs_type.as_deref(), Some("JUHEND"));
        assert_eq!(guide.to_human(), "EVS JUHEND 1:1998");

        // The TBR and I-ETS adoption kinds.
        let tbr = EvsIdentifier::parse("EVS-TBR 031 ed.1:2005").expect("parse");
        assert_eq!(tbr.intl_org.as_deref(), Some("TBR"));
        assert_eq!(tbr.to_human(), "EVS-TBR 031 ed.1:2005");
        assert_eq!(tbr.to_urn(), "urn:evs:tbr:031:ed:1:2005");
        let iets = EvsIdentifier::parse("EVS-I-ETS 300 131:2001").expect("parse");
        assert_eq!(iets.intl_org.as_deref(), Some("I-ETS"));
        assert_eq!(iets.to_human(), "EVS-I-ETS 300 131:2001");

        // The shop's ETS typos normalize through the grammar.
        for (face, canonical) in [
            ("EVS-ETS 300 213 ed.1:", "EVS-ETS 300 213 ed.1"),
            ("EVS-ETS 300 332 ed.2 .2006", "EVS-ETS 300 332 ed.2:2006"),
            (
                "EVS-ETS 300 441 ed.1:1996:2005",
                "EVS-ETS 300 441 ed.1:1996",
            ),
            ("EVS-ETS 300 607-3 ed.4:200", "EVS-ETS 300 607-3 ed.4:200"),
            ("EVS-ETS 300 910 ed..7:2006", "EVS-ETS 300 910 ed.7:2006"),
            ("EVS-ETS 300 392.10-14:2000", "EVS-ETS 300 392-10-14:2000"),
        ] {
            let id = EvsIdentifier::parse(face).expect(face);
            assert_eq!(id.to_human(), canonical, "{face}");
        }
    }

    #[test]
    fn round_trips_through_the_hash() {
        for spelling in [
            "EVS 811:2018 et-en",
            "EVS-TR 1:2019",
            "EVS-EN 16798-1:2019",
            "EVS-EN 1993-1-1:2005+NA:2010 et",
            "EVS 807:2016+A1+A2:2022",
            "prEVS-EN 100:2026",
            "EVS-ISO 1928-MOD:2021",
            "EVS-ISO 6107:2021/prA1",
            "EVS-ISO/IEC TR 15271:1999",
            "EVS-IEC 60050(161):2000",
        ] {
            let id = EvsIdentifier::parse(spelling).expect(spelling);
            let rebuilt = EvsIdentifier::from_hash(&id.to_hash()).expect("from_hash");
            assert_eq!(rebuilt.to_hash(), id.to_hash(), "{spelling}");
            assert_eq!(rebuilt.to_human(), id.to_human(), "{spelling}");
        }
    }
}
