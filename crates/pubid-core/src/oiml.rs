//! The `oiml` flavor: OIML recommendations, documents, vocabularies,
//! guides, basic publications, expert reports and seminar reports, the
//! OIML Bulletin articles, the OIML-CS certification-system documents,
//! the `A|B` dual-published references and the amendment / errata / annex
//! supplements (pubid#50, the benchmark-parity round).
//!
//! Seven single-document leaves share one code column table
//! (`Identifiers::CodeNumber`: `number`, `part`, `subpart`, `suffix`,
//! `space_suffix`) — the flat index columns the relaton index keys on —
//! over `Pubid::Oiml::SingleIdentifier` (publisher, date/year, edition,
//! stage, iteration, language, `parsed_format`). `Bulletin` is the leaf
//! with no code: its locator is the `(year, issue, sequence)` tuple and
//! its issue is its `number`. `CertificationSystem` is the `OIML-CS`
//! family-number face. `DualPublished` holds two independently typed
//! members in print order, exactly one of them OIML.
//!
//! The builder mirrors `Pubid::Oiml::Builder#build`: a `cs_series` capture
//! selects the certification-system face, an `amd_marker` the short
//! amendment, a nested `base` the supplement face (Annex when an
//! `annex_*` capture is present, Errata when the marker says so, else
//! Amendment), and everything else the base document. The `A|B` split
//! (`DualPublished.build`) runs before the grammar, as in the reference.
//!
//! The hash is the reference's `key_value` table with the facet DEFAULTS
//! dropped: `parsed_format` (`short`), `space_suffix`, `space_separator`,
//! `year_on_base`, `trailing` and `joined` serialize only when they state
//! something. The URN is `urn:oiml:<type>:<code>[:<year>][:<stage>]
//! [:<iteration>][:<language>]` (the supplement layers add their ordinal
//! `number` last), the Bulletin and the certification-system faces carrying
//! their own locators.

use std::sync::OnceLock;

use regex::Regex;
use serde_json::{Map, Value};

use crate::artifact::oiml_artifact;
use crate::bound::{capture_str, optional_hash_str};
use crate::error::{Error, Result};
use crate::iso::IsoIdentifier;

/// The `_type` prefix every oiml tag carries.
pub const KIND_PREFIX: &str = "pubid:oiml:";

/// The URN namespace the flavor emits under.
pub const URN_NAMESPACE: &str = "urn:oiml:";

/// The artifact entry the grammar exposes.
pub const ENTRY: &str = "identifier";

/// The default publisher token.
const DEFAULT_PUBLISHER: &str = "OIML";

/// The year offset between the Bulletin volume and its year
/// (`Identifiers::Bulletin::BASE_YEAR_OFFSET`: volume I = 1960).
const BULLETIN_BASE_YEAR_OFFSET: i32 = 1959;

/// The roman numeral table the Bulletin citation form renders from.
const ROMAN_TABLE: [(i32, &str); 13] = [
    (1000, "M"),
    (900, "CM"),
    (500, "D"),
    (400, "CD"),
    (100, "C"),
    (90, "XC"),
    (50, "L"),
    (40, "XL"),
    (10, "X"),
    (9, "IX"),
    (5, "V"),
    (4, "IV"),
    (1, "I"),
];

/// The thirteen OIML identifier classes (`Pubid::Oiml::Identifiers`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OimlKind {
    /// `OIML R` — Recommendation.
    Recommendation,
    /// `OIML D` — Document.
    Document,
    /// `OIML V` — Vocabulary.
    Vocabulary,
    /// `OIML G` — Guide.
    Guide,
    /// `OIML B` — Basic Publication.
    BasicPublication,
    /// `OIML E` — Expert Report.
    ExpertReport,
    /// `OIML S` — Seminar Report.
    SeminarReport,
    /// `OIML Bulletin` — the periodical article.
    Bulletin,
    /// `OIML-CS` — the certification-system document.
    CertificationSystem,
    /// An amendment.
    Amendment,
    /// An errata sheet.
    Errata,
    /// An annex (lettered or the plural `Annexes`).
    Annex,
    /// The `A|B` dual-published wrapper.
    DualPublished,
}

impl OimlKind {
    /// The class's `_type` tag (`Pubid::Oiml::Identifier::OIML_TYPE_MAP`).
    pub fn type_tag(self) -> &'static str {
        match self {
            OimlKind::Recommendation => "pubid:oiml:recommendation",
            OimlKind::Document => "pubid:oiml:document",
            OimlKind::Vocabulary => "pubid:oiml:vocabulary",
            OimlKind::Guide => "pubid:oiml:guide",
            OimlKind::BasicPublication => "pubid:oiml:basic-publication",
            OimlKind::ExpertReport => "pubid:oiml:expert-report",
            OimlKind::SeminarReport => "pubid:oiml:seminar-report",
            OimlKind::Bulletin => "pubid:oiml:bulletin",
            OimlKind::CertificationSystem => "pubid:oiml:certification-system",
            OimlKind::Amendment => "pubid:oiml:amendment",
            OimlKind::Errata => "pubid:oiml:errata",
            OimlKind::Annex => "pubid:oiml:annex",
            OimlKind::DualPublished => "pubid:oiml:dual-published",
        }
    }

    /// The tag's class.
    fn from_type_tag(tag: &str) -> Option<Self> {
        Some(match tag {
            "pubid:oiml:recommendation" => OimlKind::Recommendation,
            "pubid:oiml:document" => OimlKind::Document,
            "pubid:oiml:vocabulary" => OimlKind::Vocabulary,
            "pubid:oiml:guide" => OimlKind::Guide,
            "pubid:oiml:basic-publication" => OimlKind::BasicPublication,
            "pubid:oiml:expert-report" => OimlKind::ExpertReport,
            "pubid:oiml:seminar-report" => OimlKind::SeminarReport,
            "pubid:oiml:bulletin" => OimlKind::Bulletin,
            "pubid:oiml:certification-system" => OimlKind::CertificationSystem,
            "pubid:oiml:amendment" => OimlKind::Amendment,
            "pubid:oiml:errata" => OimlKind::Errata,
            "pubid:oiml:annex" => OimlKind::Annex,
            "pubid:oiml:dual-published" => OimlKind::DualPublished,
            _ => return None,
        })
    }

    /// The class the `type` capture selects (`Builder::TYPE_CLASS_MAP`,
    /// defaulting to Recommendation).
    fn from_type_token(token: &str) -> Self {
        match token {
            "B" => OimlKind::BasicPublication,
            "D" => OimlKind::Document,
            "E" => OimlKind::ExpertReport,
            "G" => OimlKind::Guide,
            "S" => OimlKind::SeminarReport,
            "V" => OimlKind::Vocabulary,
            _ => OimlKind::Recommendation,
        }
    }

    /// The printed type token (`type_string`): a single letter for the
    /// seven document leaves, `Bulletin` / `CS` for the two special
    /// faces. A supplement reads its base's.
    fn type_string(self) -> &'static str {
        match self {
            OimlKind::Recommendation => "R",
            OimlKind::Document => "D",
            OimlKind::Vocabulary => "V",
            OimlKind::Guide => "G",
            OimlKind::BasicPublication => "B",
            OimlKind::ExpertReport => "E",
            OimlKind::SeminarReport => "S",
            OimlKind::Bulletin => "Bulletin",
            OimlKind::CertificationSystem => "CS",
            _ => "",
        }
    }

    /// Whether the class is a `SupplementIdentifier` leaf.
    fn is_supplement(self) -> bool {
        matches!(
            self,
            OimlKind::Amendment | OimlKind::Errata | OimlKind::Annex
        )
    }
}

/// The requested output format (`to_s(format:)`, the `--long` face).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OimlFormat {
    /// The compact `:YYYY` form.
    Short,
    /// The `Edition YYYY` form.
    Long,
}

/// One side of a dual-published reference (`DualPublished#first` /
/// `#second`): independently typed, exactly one of which is OIML.
#[derive(Debug, Clone, PartialEq)]
pub enum DualMember {
    /// An OIML identifier.
    Oiml(Box<OimlIdentifier>),
    /// The other SDO's identifier — ISO is the attested flavor.
    Iso(Box<IsoIdentifier>),
}

impl DualMember {
    /// The canonical hash of the side (each side serializes itself).
    fn to_hash(&self) -> Value {
        match self {
            DualMember::Oiml(id) => id.to_hash(),
            DualMember::Iso(id) => id.to_hash(),
        }
    }

    /// The printed designation of the side.
    fn to_human(&self) -> String {
        match self {
            DualMember::Oiml(id) => id.to_human(),
            DualMember::Iso(id) => id.to_human(),
        }
    }

    /// Rebuild a side from its canonical hash (`_type` dispatch).
    fn from_hash(hash: &Value) -> Result<Self> {
        let tag = hash
            .get("_type")
            .and_then(Value::as_str)
            .ok_or_else(|| Error::InvalidHash {
                detail: "missing _type".to_string(),
            })?;
        if tag.starts_with(KIND_PREFIX) {
            Ok(DualMember::Oiml(Box::new(OimlIdentifier::from_hash(hash)?)))
        } else {
            Ok(DualMember::Iso(Box::new(IsoIdentifier::from_hash(hash)?)))
        }
    }
}

/// An OIML identifier: one of the thirteen classes over the shared
/// attribute table (an attribute the class does not use stays `None` and
/// never serializes).
#[derive(Debug, Clone, PartialEq)]
pub struct OimlIdentifier {
    /// The concrete class.
    pub kind: OimlKind,
    /// The publisher (`OIML`) — absent on the supplement leaves, which
    /// carry none of their own.
    pub publisher: Option<String>,
    /// The document number — the relaton index key (the Bulletin's issue
    /// on that leaf).
    pub number: Option<String>,
    /// The dash part of the code (`134-2`).
    pub part: Option<String>,
    /// The second part of the code.
    pub subpart: Option<String>,
    /// The trailing code suffix (`GUM 1`, `Brochure`).
    pub suffix: Option<String>,
    /// The suffix is space-separated (`D 1 Brochure`).
    pub space_suffix: bool,
    /// The edition year (the `date` component's year).
    pub year: Option<String>,
    /// The printed edition (`6th`, `6`).
    pub edition: Option<String>,
    /// The draft stage (`CD`, `WD`).
    pub stage: Option<String>,
    /// The stage iteration (`1`, `3.1`).
    pub iteration: Option<String>,
    /// The language code (`E`, `F`, `en`, `E/F`).
    pub language: Option<String>,
    /// The parsed format facet (`short` omitted, else `long`,
    /// `short_with_space`, `citation`).
    pub parsed_format: Option<String>,
    /// The OIML-CS family (`PD`, `OD`, `CID`).
    pub family: Option<String>,
    /// The OIML-CS trailing amendment number.
    pub amendment: Option<String>,
    /// The OIML-CS family-number separator is a space (`PD 05`).
    pub space_separator: bool,
    /// The Bulletin article sequence (`01`).
    pub sequence: Option<String>,
    /// The annex letter (`A`, `B-C`).
    pub letter: Option<String>,
    /// The Annex `year_on_base` flag (`OIML R 60:2017 Annexes`).
    pub year_on_base: bool,
    /// The trailing-word supplement form (`OIML R 138:2009 Amendment 1`).
    pub trailing: bool,
    /// The plus-joined supplement form (`…+Amendment:2012`).
    pub joined: bool,
    /// The wrapped base document of a supplement.
    pub base: Option<Box<OimlIdentifier>>,
    /// The first side of a dual-published reference.
    pub first: Option<Box<DualMember>>,
    /// The second side of a dual-published reference.
    pub second: Option<Box<DualMember>>,
}

impl OimlIdentifier {
    /// Parse an input spelling (`Pubid::Oiml.parse`): the `A|B`
    /// dual-published split runs first, then the grammar.
    pub fn parse(input: &str) -> Result<Self> {
        if input.contains('|') {
            if let Some(dual) = Self::dual_published(input) {
                return Ok(dual);
            }
        }
        let artifact = oiml_artifact()?;
        let bound = artifact.parse_and_bind(ENTRY, input)?;
        Self::build(&bound)
    }

    /// `DualPublished.build`: two non-empty sides, exactly one of them
    /// starting with an OIML prefix, each parsed through its own flavor.
    /// `None` for anything else (the grammar then rejects).
    fn dual_published(input: &str) -> Option<Self> {
        let parts: Vec<&str> = input.split('|').map(str::trim).collect();
        if parts.len() != 2 || parts.iter().any(|part| part.is_empty()) {
            return None;
        }
        let (left, right) = (parts[0], parts[1]);
        let left_oiml = left.starts_with(DEFAULT_PUBLISHER);
        let right_oiml = right.starts_with(DEFAULT_PUBLISHER);
        if left_oiml == right_oiml {
            return None;
        }
        let first = Self::dual_side(left, left_oiml)?;
        let second = Self::dual_side(right, right_oiml)?;
        Some(Self {
            kind: OimlKind::DualPublished,
            publisher: None,
            number: None,
            part: None,
            subpart: None,
            suffix: None,
            space_suffix: false,
            year: None,
            edition: None,
            stage: None,
            iteration: None,
            language: None,
            parsed_format: None,
            family: None,
            amendment: None,
            space_separator: false,
            sequence: None,
            letter: None,
            year_on_base: false,
            trailing: false,
            joined: false,
            base: None,
            first: Some(Box::new(first)),
            second: Some(Box::new(second)),
        })
    }

    /// One dual-published side, parsed through its own flavor.
    fn dual_side(text: &str, oiml: bool) -> Option<DualMember> {
        if oiml {
            Self::parse(text)
                .ok()
                .map(|id| DualMember::Oiml(Box::new(id)))
        } else {
            IsoIdentifier::parse(text)
                .ok()
                .map(|id| DualMember::Iso(Box::new(id)))
        }
    }

    /// The builder cast over the bound hash (`Pubid::Oiml::Builder#build`).
    pub fn build(bound: &Value) -> Result<Self> {
        let tree = bound_tree(bound);
        if text(&tree, "cs_series").is_some() {
            return Ok(Self::certification_system(&tree));
        }
        if text(&tree, "amd_marker").is_some() {
            return Self::short_amendment(&tree);
        }
        if let Some(base) = tree.get("base").and_then(Value::as_object) {
            return Self::supplement(&tree, base);
        }
        Ok(Self::base_document(&tree))
    }

    /// `Builder#build_base_document`: the seven document leaves, the
    /// Bulletin and the default class.
    fn base_document(tree: &Map<String, Value>) -> Self {
        let kind = OimlKind::from_type_token(text(tree, "type").as_deref().unwrap_or_default());
        let mut id = Self {
            kind,
            publisher: text(tree, "publisher"),
            number: text(tree, "number"),
            part: text(tree, "part"),
            subpart: text(tree, "subpart"),
            suffix: None,
            space_suffix: false,
            year: text(tree, "year"),
            edition: text(tree, "edition"),
            stage: text(tree, "stage"),
            iteration: text(tree, "iteration"),
            language: text(tree, "language"),
            parsed_format: None,
            family: None,
            amendment: None,
            space_separator: false,
            sequence: None,
            letter: None,
            year_on_base: false,
            trailing: false,
            joined: false,
            base: None,
            first: None,
            second: None,
        };
        // The code suffix: `code_suffix` carries the printable value and
        // `space_suffix` is bound exactly when the space-separated
        // ("Brochure") spelling matched.
        if let Some(suffix) = text(tree, "code_suffix") {
            id.suffix = Some(suffix);
            id.space_suffix = tree.contains_key("space_suffix");
        }
        // The parsed-format facet the renderer round-trips on.
        id.parsed_format = if tree.contains_key("edition_format") {
            Some("long".to_string())
        } else if tree.contains_key("space_before_lang") {
            Some("short_with_space".to_string())
        } else if text(tree, "article_id").is_some() {
            Some("citation".to_string())
        } else {
            None
        };
        // The Bulletin locator (`Builder#apply_bulletin_locator`): the
        // citation form's 8-digit article id decodes to year/issue/sequence.
        if kind == OimlKind::Bulletin {
            if let Some(article_id) = text(tree, "article_id") {
                let bytes = article_id.as_bytes();
                if bytes.len() >= 8 {
                    id.year = Some(article_id[0..4].to_string());
                    id.number = Some(article_id[4..6].to_string());
                    id.sequence = Some(article_id[6..8].to_string());
                }
            } else {
                id.number = text(tree, "issue");
                id.sequence = text(tree, "sequence");
            }
        }
        id
    }

    /// `Builder#build_cs`: the OIML-CS certification-system documents.
    fn certification_system(tree: &Map<String, Value>) -> Self {
        Self {
            kind: OimlKind::CertificationSystem,
            publisher: text(tree, "publisher"),
            number: text(tree, "number"),
            part: None,
            subpart: None,
            suffix: None,
            space_suffix: false,
            year: None,
            edition: text(tree, "edition"),
            stage: None,
            iteration: None,
            language: None,
            parsed_format: None,
            family: text(tree, "cs_family"),
            amendment: text(tree, "cs_amendment"),
            space_separator: raw_text(tree, "cs_separator").as_deref() == Some(" "),
            sequence: None,
            letter: None,
            year_on_base: false,
            trailing: false,
            joined: false,
            base: None,
            first: None,
            second: None,
        }
    }

    /// `Builder#build_short_amendment`: the `OIML R 5 Amendment:2004`
    /// shorthand (the `amd_marker` capture).
    fn short_amendment(tree: &Map<String, Value>) -> Result<Self> {
        let mut base_tree = Map::new();
        base_tree.insert(
            "publisher".into(),
            tree.get("publisher").cloned().unwrap_or(Value::Null),
        );
        base_tree.insert(
            "type".into(),
            tree.get("type").cloned().unwrap_or(Value::Null),
        );
        if let Some(code) = tree.get("base_code").and_then(Value::as_object) {
            for key in ["number", "part", "subpart"] {
                if let Some(value) = code.get(key) {
                    base_tree.insert(key.into(), value.clone());
                }
            }
        }
        let base = Self::base_document(
            &drop_nulls(&Value::Object(base_tree))
                .as_object()
                .cloned()
                .unwrap_or_default(),
        );
        let mut id = Self::supplement_shell(OimlKind::Amendment, base);
        id.year = text(tree, "year");
        id.language = text(tree, "language");
        if tree.contains_key("edition_format") {
            id.parsed_format = Some("long".to_string());
        }
        Ok(id)
    }

    /// `Builder#build_supplement`: the amendment / errata / annex faces.
    fn supplement(tree: &Map<String, Value>, base: &Map<String, Value>) -> Result<Self> {
        let marker = text(tree, "trailing_marker");
        let plus_marker = text(tree, "plus_marker");
        let kind = if text(tree, "annex_letter").is_some() || text(tree, "annex_marker").is_some() {
            OimlKind::Annex
        } else if marker.as_deref() == Some("Errata") || plus_marker.as_deref() == Some("Errata") {
            OimlKind::Errata
        } else {
            OimlKind::Amendment
        };
        let base = Self::build(&Value::Object(base.clone()))?;
        let mut id = Self::supplement_shell(kind, base);
        id.trailing = marker.is_some();
        id.joined = plus_marker.is_some();
        id.year = text(tree, "year");
        id.number = text(tree, "number");
        id.language = text(tree, "language");
        id.letter = text(tree, "annex_letter");
        // An annex with no year of its own but a dated base
        // (`OIML R 60:2017 Annexes`): the year belongs to the base.
        if kind == OimlKind::Annex
            && id.year.is_none()
            && id.base.as_ref().is_some_and(|base| base.year.is_some())
        {
            id.year_on_base = true;
        }
        if tree.contains_key("edition_format") {
            id.parsed_format = Some("long".to_string());
        }
        Ok(id)
    }

    /// A supplement shell over a built base: no fields of its own.
    fn supplement_shell(kind: OimlKind, base: OimlIdentifier) -> Self {
        Self {
            kind,
            publisher: None,
            number: None,
            part: None,
            subpart: None,
            suffix: None,
            space_suffix: false,
            year: None,
            edition: None,
            stage: None,
            iteration: None,
            language: None,
            parsed_format: None,
            family: None,
            amendment: None,
            space_separator: false,
            sequence: None,
            letter: None,
            year_on_base: false,
            trailing: false,
            joined: false,
            base: Some(Box::new(base)),
            first: None,
            second: None,
        }
    }

    /// Build from a canonical hash (`_type`-tagged attribute record).
    pub fn from_hash(hash: &Value) -> Result<Self> {
        let kind = hash
            .get("_type")
            .and_then(Value::as_str)
            .and_then(OimlKind::from_type_tag)
            .ok_or_else(|| Error::InvalidHash {
                detail: format!("unknown oiml _type {:?}", hash.get("_type")),
            })?;
        let read = |field: &'static str| optional_hash_str(hash, field).map(str::to_string);
        let flag = |field: &str| hash.get(field).and_then(Value::as_bool).unwrap_or(false);
        let mut id = Self {
            kind,
            publisher: read("publisher"),
            number: read("number"),
            part: read("part"),
            subpart: read("subpart"),
            suffix: read("suffix"),
            space_suffix: flag("space_suffix"),
            year: read("year"),
            edition: read("edition"),
            stage: read("stage"),
            iteration: read("iteration"),
            language: read("language"),
            parsed_format: read("parsed_format"),
            family: read("family"),
            amendment: read("amendment"),
            space_separator: flag("space_separator"),
            sequence: read("sequence"),
            letter: read("letter"),
            year_on_base: flag("year_on_base"),
            trailing: flag("trailing"),
            joined: flag("joined"),
            base: None,
            first: None,
            second: None,
        };
        if let Some(base) = hash.get("base").filter(|value| !value.is_null()) {
            id.base = Some(Box::new(Self::from_hash(base)?));
        }
        if let Some(first) = hash.get("first").filter(|value| !value.is_null()) {
            id.first = Some(Box::new(DualMember::from_hash(first)?));
        }
        if let Some(second) = hash.get("second").filter(|value| !value.is_null()) {
            id.second = Some(Box::new(DualMember::from_hash(second)?));
        }
        Ok(id)
    }

    /// The effective printed format: the requested one, else the parsed
    /// facet (`long` only; everything else is short).
    fn effective_format(&self, requested: Option<OimlFormat>) -> OimlFormat {
        requested.unwrap_or(if self.parsed_format.as_deref() == Some("long") {
            OimlFormat::Long
        } else {
            OimlFormat::Short
        })
    }

    /// The composed document code (`Identifiers::CodeNumber#code`).
    fn code(&self) -> Option<String> {
        let number = self.number.as_ref()?;
        let mut result = number.clone();
        if let Some(part) = &self.part {
            result.push('-');
            result.push_str(part);
        }
        if let Some(subpart) = &self.subpart {
            result.push('-');
            result.push_str(subpart);
        }
        if let Some(suffix) = &self.suffix {
            result.push(if self.space_suffix { ' ' } else { '-' });
            result.push_str(suffix);
        }
        Some(result)
    }

    /// The printed type token of the identifier (a supplement reads its
    /// base's `type_string`).
    fn type_token(&self) -> &str {
        if self.kind == OimlKind::DualPublished {
            return self
                .oiml_member()
                .map(OimlIdentifier::type_token)
                .unwrap_or("R");
        }
        if self.kind.is_supplement() {
            return self
                .base
                .as_deref()
                .map(OimlIdentifier::type_token)
                .unwrap_or("");
        }
        self.kind.type_string()
    }

    /// The OIML side of a dual-published reference.
    fn oiml_member(&self) -> Option<&OimlIdentifier> {
        [&self.first, &self.second]
            .into_iter()
            .flatten()
            .find_map(|member| match member.as_ref() {
                DualMember::Oiml(id) => Some(id.as_ref()),
                DualMember::Iso(_) => None,
            })
    }

    /// The canonical hash: `_type` first, then the class's key_value
    /// mapping with the facet defaults dropped.
    pub fn to_hash(&self) -> Value {
        let mut object = Map::new();
        object.insert("_type".into(), self.kind.type_tag().into());
        if let Some(language) = &self.language {
            object.insert("language".into(), language.clone().into());
        }
        if let Some(parsed_format) = &self.parsed_format {
            object.insert("parsed_format".into(), parsed_format.clone().into());
        }
        if let Some(publisher) = &self.publisher {
            object.insert("publisher".into(), publisher.clone().into());
        }
        if let Some(year) = &self.year {
            object.insert("year".into(), year.clone().into());
        }
        if let Some(edition) = &self.edition {
            object.insert("edition".into(), edition.clone().into());
        }
        if let Some(stage) = &self.stage {
            object.insert("stage".into(), stage.clone().into());
        }
        if let Some(iteration) = &self.iteration {
            object.insert("iteration".into(), iteration.clone().into());
        }
        if let Some(number) = &self.number {
            object.insert("number".into(), number.clone().into());
        }
        if let Some(part) = &self.part {
            object.insert("part".into(), part.clone().into());
        }
        if let Some(subpart) = &self.subpart {
            object.insert("subpart".into(), subpart.clone().into());
        }
        if let Some(suffix) = &self.suffix {
            object.insert("suffix".into(), suffix.clone().into());
        }
        if self.space_suffix {
            object.insert("space_suffix".into(), true.into());
        }
        if let Some(sequence) = &self.sequence {
            object.insert("sequence".into(), sequence.clone().into());
        }
        if let Some(letter) = &self.letter {
            object.insert("letter".into(), letter.clone().into());
        }
        if self.year_on_base {
            object.insert("year_on_base".into(), true.into());
        }
        if self.trailing {
            object.insert("trailing".into(), true.into());
        }
        if self.joined {
            object.insert("joined".into(), true.into());
        }
        if let Some(amendment) = &self.amendment {
            object.insert("amendment".into(), amendment.clone().into());
        }
        if let Some(family) = &self.family {
            object.insert("family".into(), family.clone().into());
        }
        if self.space_separator {
            object.insert("space_separator".into(), true.into());
        }
        if let Some(base) = &self.base {
            object.insert("base".into(), base.to_hash());
        }
        if let Some(first) = &self.first {
            object.insert("first".into(), first.to_hash());
        }
        if let Some(second) = &self.second {
            object.insert("second".into(), second.to_hash());
        }
        Value::Object(object)
    }

    /// The canonical human representation (`Pubid::Oiml::Renderer`).
    pub fn to_human(&self) -> String {
        self.to_human_with(None)
    }

    /// The canonical human representation, honouring an explicit
    /// requested format (`to_s(format: :long)`).
    pub fn to_human_with(&self, requested: Option<OimlFormat>) -> String {
        match self.kind {
            OimlKind::DualPublished => self.render_dual(),
            OimlKind::Annex => self.render_annex(requested),
            OimlKind::Bulletin => self.render_bulletin(requested),
            OimlKind::CertificationSystem => self.render_certification_system(),
            OimlKind::Amendment | OimlKind::Errata => self.render_supplement(requested),
            _ => self.render_single(requested),
        }
    }

    /// `Renderer#render_dual_published`: the bare `|` join, print order.
    fn render_dual(&self) -> String {
        let first = self
            .first
            .as_ref()
            .map(|member| member.to_human())
            .unwrap_or_default();
        let second = self
            .second
            .as_ref()
            .map(|member| member.to_human())
            .unwrap_or_default();
        format!("{first}|{second}")
    }

    /// `Renderer#render_single`: `OIML R 60:2000`, with the edition, the
    /// stage and the language the input spelled.
    fn render_single(&self, requested: Option<OimlFormat>) -> String {
        let format = self.effective_format(requested);
        let mut result = format!(
            "{} {} {}",
            self.publisher.as_deref().unwrap_or(DEFAULT_PUBLISHER),
            self.kind.type_string(),
            self.code().unwrap_or_default()
        );
        let mut using_edition_format = false;
        match (&self.edition, &self.year) {
            (Some(edition), Some(year)) => {
                result.push_str(&format!(" {edition} Edition {year}"));
                using_edition_format = true;
            }
            (Some(edition), None) => {
                result.push_str(&format!(" {edition}"));
                using_edition_format = true;
            }
            (None, Some(year)) => {
                if format == OimlFormat::Long {
                    result.push_str(&format!(" Edition {year}"));
                    using_edition_format = true;
                } else {
                    result.push_str(&format!(":{year}"));
                }
            }
            (None, None) => {}
        }
        if self.stage.is_some() || self.iteration.is_some() {
            result.push(' ');
            if let Some(iteration) = &self.iteration {
                result.push_str(iteration);
            }
            if let Some(stage) = &self.stage {
                result.push_str(stage);
            }
        }
        if let Some(language) = &self.language {
            if using_edition_format || self.parsed_format.as_deref() == Some("short_with_space") {
                result.push_str(&format!(" ({language})"));
            } else {
                result.push_str(&format!("({language})"));
            }
        }
        result
    }

    /// `Renderer#render_cs`: `OIML-CS PD-05 Edition 6 (Amendment 1)`.
    fn render_certification_system(&self) -> String {
        let mut result = format!(
            "{}-CS {}{}{}",
            self.publisher.as_deref().unwrap_or(DEFAULT_PUBLISHER),
            self.family.as_deref().unwrap_or_default(),
            if self.space_separator { ' ' } else { '-' },
            self.number.as_deref().unwrap_or_default()
        );
        if let Some(edition) = &self.edition {
            result.push_str(&format!(" Edition {edition}"));
        }
        if let Some(amendment) = &self.amendment {
            result.push_str(&format!(" (Amendment {amendment})"));
        }
        result
    }

    /// `Renderer#render_bulletin`: the structured `YYYY-II-SS` form, or
    /// the citation form when the identifier was parsed from one.
    fn render_bulletin(&self, requested: Option<OimlFormat>) -> String {
        let citation = match requested {
            Some(OimlFormat::Long) => true,
            Some(OimlFormat::Short) => false,
            None => self.parsed_format.as_deref() == Some("citation"),
        };
        if citation && self.year.is_some() && self.number.is_some() && self.sequence.is_some() {
            return format!(
                "{} Bulletin {}({}) {}",
                self.publisher.as_deref().unwrap_or(DEFAULT_PUBLISHER),
                self.volume_roman().unwrap_or_default(),
                self.number
                    .as_deref()
                    .unwrap_or_default()
                    .parse::<u32>()
                    .unwrap_or(0),
                self.article_id().unwrap_or_default()
            );
        }
        let mut result = format!(
            "{} Bulletin",
            self.publisher.as_deref().unwrap_or(DEFAULT_PUBLISHER)
        );
        if let Some(year) = &self.year {
            result.push_str(&format!(" {year}"));
            if let Some(number) = &self.number {
                result.push_str(&format!("-{number}"));
            }
            if let Some(sequence) = &self.sequence {
                result.push_str(&format!("-{sequence}"));
            }
        }
        if let Some(language) = &self.language {
            result.push_str(&format!(" ({language})"));
        }
        result
    }

    /// `Bulletin#volume_roman`: the year - 1959 volume in roman numerals.
    fn volume_roman(&self) -> Option<String> {
        let year: i32 = self.year.as_deref()?.parse().ok()?;
        let volume = year - BULLETIN_BASE_YEAR_OFFSET;
        if volume <= 0 {
            return None;
        }
        let mut number = volume;
        let mut result = String::new();
        for (value, symbol) in ROMAN_TABLE {
            let quotient = number / value;
            number %= value;
            for _ in 0..quotient {
                result.push_str(symbol);
            }
        }
        Some(result)
    }

    /// `Bulletin#article_id`: year + issue + sequence.
    fn article_id(&self) -> Option<String> {
        Some(format!(
            "{}{}{}",
            self.year.as_deref()?,
            self.number.as_deref()?,
            self.sequence.as_deref()?
        ))
    }

    /// The supplement type word (`supplement_type`).
    fn supplement_type(&self) -> String {
        match self.kind {
            OimlKind::Annex => match &self.letter {
                Some(letter) => format!("Annex {letter}"),
                None => "Annexes".to_string(),
            },
            OimlKind::Errata => "Errata".to_string(),
            _ => "Amendment".to_string(),
        }
    }

    /// `Renderer#render_supplement`: the three faces (plus-joined,
    /// trailing word, prose `Amendment (YYYY) to BASE`).
    fn render_supplement(&self, requested: Option<OimlFormat>) -> String {
        let format = self.effective_format(requested);
        let base = self
            .base
            .as_deref()
            .map(|base| base.to_human())
            .unwrap_or_default();
        if self.joined {
            let mut result = format!("{}+{}", strip_language(&base), self.supplement_type());
            if let Some(year) = &self.year {
                result.push_str(&format!(":{year}"));
            }
            if let Some(language) = &self.language {
                result.push_str(&format!(" ({language})"));
            }
            return result;
        }
        if self.trailing {
            let mut result = format!("{} {}", strip_language(&base), self.supplement_type());
            if let Some(number) = &self.number {
                result.push_str(&format!(" {number}"));
            }
            if let Some(language) = &self.language {
                result.push_str(&format!(" ({language})"));
            }
            return result;
        }
        let base_format = if format != OimlFormat::Short {
            format
        } else if self
            .base
            .as_ref()
            .is_some_and(|base| base.parsed_format.as_deref() == Some("long"))
        {
            OimlFormat::Long
        } else {
            OimlFormat::Short
        };
        let base_str = strip_language(
            &self
                .base
                .as_deref()
                .map(|base| base.to_human_with(Some(base_format)))
                .unwrap_or_default(),
        );
        let year_str = self
            .year
            .as_ref()
            .map(|year| format!(" ({year})"))
            .unwrap_or_default();
        let mut result = format!("{}{} to {base_str}", self.supplement_type(), year_str);
        if let Some(language) = &self.language {
            result.push_str(&format!(" ({language})"));
        }
        result
    }

    /// `Renderer#render_annex`: the glued year (`Annexes:2021`), the
    /// `Edition YYYY` face, and the lettered `Annex A Edition 2013`.
    fn render_annex(&self, requested: Option<OimlFormat>) -> String {
        let format = self.effective_format(requested);
        let base = self.base.as_deref();
        if self.year_on_base {
            let base_str = strip_language(&base.map(|b| b.to_human()).unwrap_or_default());
            let marker = match &self.letter {
                Some(letter) => format!("Annex {letter}"),
                None => "Annexes".to_string(),
            };
            let mut result = format!("{base_str} {marker}");
            if let Some(language) = &self.language {
                result.push_str(&format!(" ({language})"));
            }
            return result;
        }
        let base_format = if base.is_some_and(|b| b.parsed_format.as_deref() == Some("long")) {
            OimlFormat::Long
        } else {
            OimlFormat::Short
        };
        let annex_format = if format == OimlFormat::Long {
            OimlFormat::Long
        } else {
            OimlFormat::Short
        };
        let base_str = base
            .map(|b| b.to_human_with(Some(base_format)))
            .unwrap_or_default();
        let mut result = strip_annex_decoration(&base_str);
        match &self.letter {
            Some(letter) => {
                result.push_str(&format!(" Annex {letter}"));
                if let Some(year) = &self.year {
                    result.push_str(&format!(" Edition {year}"));
                }
            }
            None => {
                result.push_str(" Annexes");
                if let Some(year) = &self.year {
                    if annex_format == OimlFormat::Long {
                        result.push_str(&format!(" Edition {year}"));
                    } else {
                        result.push_str(&format!(":{year}"));
                    }
                } else if let Some(year) = base.and_then(|b| b.year.as_ref()) {
                    if annex_format == OimlFormat::Long {
                        result.push_str(&format!(" Edition {year}"));
                    } else {
                        result.push_str(&format!(":{year}"));
                    }
                }
            }
        }
        if let Some(language) = &self.language {
            result.push_str(&format!(" ({language})"));
        }
        result
    }

    /// The URN (`Pubid::Oiml::UrnGenerator#generate`).
    pub fn to_urn(&self) -> String {
        if self.kind == OimlKind::Bulletin {
            let mut parts = vec![
                "urn".to_string(),
                "oiml".to_string(),
                "bulletin".to_string(),
            ];
            if let Some(year) = &self.year {
                let mut locator = year.clone();
                if let Some(number) = &self.number {
                    locator.push_str(&format!("-{number}"));
                }
                if let Some(sequence) = &self.sequence {
                    locator.push_str(&format!("-{sequence}"));
                }
                parts.push(locator);
            }
            if let Some(language) = &self.language {
                parts.push(language.to_lowercase());
            }
            return parts.join(":");
        }
        if self.kind == OimlKind::CertificationSystem {
            return [
                "urn".to_string(),
                "oiml".to_string(),
                "cs".to_string(),
                format!(
                    "{}-{}",
                    self.family.as_deref().unwrap_or_default().to_lowercase(),
                    self.number.as_deref().unwrap_or_default()
                ),
            ]
            .join(":");
        }
        let mut parts = vec!["urn".to_string(), "oiml".to_string()];
        parts.push(urn_type(self));
        if let Some(number) = urn_number(self) {
            parts.push(number);
        }
        if let Some(year) = urn_year(self) {
            parts.push(year);
        }
        if let Some(stage) = &self.stage {
            parts.push(stage.to_lowercase());
        }
        if let Some(iteration) = &self.iteration {
            parts.push(iteration.clone());
        }
        if let Some(language) = &self.language {
            parts.push(language.to_lowercase());
        }
        if let Some(publisher) = &self.publisher {
            parts[1] = publisher.to_lowercase();
        }
        // The supplement layers append their own ordinal.
        if self.kind.is_supplement() {
            if let Some(number) = &self.number {
                parts.push(number.clone());
            }
        }
        parts.join(":")
    }

    /// Invert a URN (`Pubid::Oiml::UrnParser`): the type letter and the
    /// locator rebuild the printed designation.
    pub fn parse_urn(urn: &str) -> Result<Self> {
        if !urn.to_lowercase().starts_with(URN_NAMESPACE) {
            return Err(Error::InvalidHash {
                detail: format!("invalid OIML URN: {urn:?}"),
            });
        }
        let body = &urn[URN_NAMESPACE.len()..];
        let mut parts = body.split(':');
        let type_token = parts.next().unwrap_or_default();
        let number = parts.next();
        let display = if type_token.eq_ignore_ascii_case("bulletin") {
            "Bulletin".to_string()
        } else {
            type_token.to_uppercase()
        };
        let mut text = format!("OIML {display}");
        if let Some(number) = number {
            text.push(' ');
            text.push_str(number);
        }
        Self::parse(&text)
    }
}

/// `UrnGenerator#urn_type`: the identifier's type lowercased, defaulting to
/// `r` when the class states none (the supplement leaves).
fn urn_type(id: &OimlIdentifier) -> String {
    if id.kind == OimlKind::DualPublished {
        return id
            .oiml_member()
            .map(|member| member.type_token().to_lowercase())
            .filter(|token| !token.is_empty())
            .unwrap_or_else(|| "r".to_string());
    }
    if id.kind.is_supplement() {
        // A supplement states no `type` of its own (the reference's
        // inherited `type` attribute is nil), so the type slot reads `r`.
        return "r".to_string();
    }
    let token = id.type_token();
    if token.is_empty() {
        "r".to_string()
    } else {
        token.to_lowercase()
    }
}

/// `UrnGenerator#urn_number`: the composed code (`identifier.code`).
fn urn_number(id: &OimlIdentifier) -> Option<String> {
    match id.kind {
        OimlKind::DualPublished => id.oiml_member().and_then(OimlIdentifier::code),
        OimlKind::Amendment | OimlKind::Errata | OimlKind::Annex => {
            id.base.as_deref().and_then(OimlIdentifier::code)
        }
        _ => id.code(),
    }
}

/// `UrnGenerator#urn_year`: the date's year; a supplement falls back to its
/// base's year when it states none (`OIML R 138:2009 Amendment 1`).
fn urn_year(id: &OimlIdentifier) -> Option<String> {
    match id.kind {
        OimlKind::DualPublished => id.oiml_member().and_then(|member| member.year.clone()),
        OimlKind::Amendment | OimlKind::Errata | OimlKind::Annex => id
            .year
            .clone()
            .or_else(|| id.base.as_deref().and_then(|base| base.year.clone())),
        _ => id.year.clone(),
    }
}

/// `Renderer#strip_language`: drop a trailing parenthesised language group.
fn strip_language(text: &str) -> String {
    static RUN: OnceLock<Regex> = OnceLock::new();
    RUN.get_or_init(|| Regex::new(r"\s*\([^)]+\)\s*$").expect("a valid pattern"))
        .replace(text, "")
        .trim()
        .to_string()
}

/// The annex base cleanup (`render_annex`): drop the base's own date and
/// edition decoration before re-attaching the annex's.
fn strip_annex_decoration(text: &str) -> String {
    static COLON: OnceLock<Regex> = OnceLock::new();
    static EDITION: OnceLock<Regex> = OnceLock::new();
    static PARENS: OnceLock<Regex> = OnceLock::new();
    let after_colon = COLON
        .get_or_init(|| Regex::new(r":.*").expect("a valid pattern"))
        .replace(text, "")
        .to_string();
    let after_edition = EDITION
        .get_or_init(|| Regex::new(r"\s+Edition\s+\d{4}").expect("a valid pattern"))
        .replace(&after_colon, "")
        .to_string();
    PARENS
        .get_or_init(|| Regex::new(r"\(.*\)").expect("a valid pattern"))
        .replace(&after_edition, "")
        .trim()
        .to_string()
}

/// The bound hash → the builder tree (the span-wrapped capture leaves
/// scalarized, the null-valued members dropped).
fn bound_tree(bound: &Value) -> Map<String, Value> {
    drop_nulls(&normalize_shape(bound))
        .as_object()
        .cloned()
        .unwrap_or_default()
}

/// The span-wrapped capture leaves scalarize (`{value, offset, …}` → the
/// captured text).
fn normalize_shape(node: &Value) -> Value {
    match node {
        Value::Array(items) => Value::Array(items.iter().map(normalize_shape).collect()),
        Value::Object(object) => {
            let is_leaf =
                object.get("offset").is_some() && object.get("value").is_some_and(Value::is_string);
            if is_leaf {
                return object["value"].clone();
            }
            let mut out = Map::new();
            for (key, value) in object {
                out.insert(key.clone(), normalize_shape(value));
            }
            Value::Object(out)
        }
        other => other.clone(),
    }
}

/// The null-valued members drop.
fn drop_nulls(node: &Value) -> Value {
    match node {
        Value::Array(items) => Value::Array(items.iter().map(drop_nulls).collect()),
        Value::Object(object) => {
            let mut out = Map::new();
            for (key, value) in object {
                if value.is_null() {
                    continue;
                }
                out.insert(key.clone(), drop_nulls(value));
            }
            Value::Object(out)
        }
        other => other.clone(),
    }
}

/// A captured scalar, trimmed; an empty or absent capture reads as `None`.
fn text(tree: &Map<String, Value>, key: &str) -> Option<String> {
    let value = capture_str(tree.get(key)?)?.trim();
    (!value.is_empty()).then(|| value.to_string())
}

/// A captured scalar as bound, with no trimming (a space is data: the
/// certification-system family-number separator).
fn raw_text(tree: &Map<String, Value>, key: &str) -> Option<String> {
    capture_str(tree.get(key)?).map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::{OimlIdentifier, OimlKind};
    use serde_json::json;

    fn parse(input: &str) -> OimlIdentifier {
        OimlIdentifier::parse(input).unwrap_or_else(|err| panic!("{input}: {err}"))
    }

    #[test]
    fn the_document_leaves_key_on_their_number() {
        let id = parse("OIML R 111:2004");
        assert_eq!(id.kind, OimlKind::Recommendation);
        assert_eq!(id.number.as_deref(), Some("111"));
        assert_eq!(id.to_human(), "OIML R 111:2004");
        assert_eq!(id.to_urn(), "urn:oiml:r:111:2004");
        let part = parse("OIML G 1-100:2008");
        assert_eq!(part.part.as_deref(), Some("100"));
        assert_eq!(part.to_urn(), "urn:oiml:g:1-100:2008");
    }

    #[test]
    fn the_edition_and_language_facets_round_trip() {
        let long = parse("OIML B 22 Edition 2023 (E)");
        assert_eq!(long.to_human(), "OIML B 22 Edition 2023 (E)");
        assert_eq!(long.to_hash()["parsed_format"], "long");
        let spaced = parse("OIML B 10-1:2004 (F)");
        assert_eq!(spaced.to_human(), "OIML B 10-1:2004 (F)");
        assert_eq!(spaced.to_hash()["parsed_format"], "short_with_space");
        let compact = parse("OIML B 18:2025(E)");
        assert_eq!(compact.to_human(), "OIML B 18:2025(E)");
        assert_eq!(compact.to_urn(), "urn:oiml:b:18:2025:e");
    }

    #[test]
    fn the_drafts_carry_stage_and_iteration() {
        let draft = parse("OIML D 31 1CD");
        assert_eq!(draft.stage.as_deref(), Some("CD"));
        assert_eq!(draft.iteration.as_deref(), Some("1"));
        assert_eq!(draft.to_urn(), "urn:oiml:d:31:cd:1");
        let dotted = parse("OIML R 91-1 3.1CD");
        assert_eq!(dotted.iteration.as_deref(), Some("3.1"));
        assert_eq!(dotted.to_urn(), "urn:oiml:r:91-1:cd:3.1");
    }

    #[test]
    fn the_certification_system_face_keeps_its_family() {
        let cs = parse("OIML-CS PD-05 Edition 6 (Amendment 1)");
        assert_eq!(cs.kind, OimlKind::CertificationSystem);
        assert_eq!(cs.to_human(), "OIML-CS PD-05 Edition 6 (Amendment 1)");
        assert_eq!(cs.to_urn(), "urn:oiml:cs:pd-05");
        let spaced = parse("OIML-CS PD 05 Edition 6");
        assert_eq!(spaced.to_human(), "OIML-CS PD 05 Edition 6");
        assert_eq!(spaced.to_hash()["space_separator"], true);
    }

    #[test]
    fn the_supplements_ride_their_base() {
        let amendment = parse("Amendment (2004) to OIML D 2 (E)");
        assert_eq!(amendment.kind, OimlKind::Amendment);
        assert_eq!(amendment.to_human(), "Amendment (2004) to OIML D 2 (E)");
        assert_eq!(amendment.to_urn(), "urn:oiml:r:2:2004:e");
        let trailing = parse("OIML R 138:2009 Amendment 1");
        assert_eq!(trailing.to_human(), "OIML R 138:2009 Amendment 1");
        assert_eq!(trailing.to_urn(), "urn:oiml:r:138:2009:1");
        let annex = parse("OIML R 60 Annex A Edition 2013 (E)");
        assert_eq!(annex.to_human(), "OIML R 60 Annex A Edition 2013 (E)");
        assert_eq!(annex.letter.as_deref(), Some("A"));
    }

    #[test]
    fn the_dual_published_join_splits_on_the_bar() {
        let dual = parse("ISO 4064-1:2024|OIML R 49-1:2024");
        assert_eq!(dual.kind, OimlKind::DualPublished);
        assert_eq!(dual.to_human(), "ISO 4064-1:2024|OIML R 49-1:2024");
        assert_eq!(dual.to_urn(), "urn:oiml:r:49-1:2024");
        assert!(OimlIdentifier::parse("ISO 4064-1:2024|ISO 1:2024").is_err());
    }

    #[test]
    fn round_trips_through_the_hash() {
        let id = parse("OIML R 134-2 Edition 2004 (E)");
        let hash = id.to_hash();
        assert_eq!(
            hash,
            json!({
                "_type": "pubid:oiml:recommendation",
                "language": "E",
                "parsed_format": "long",
                "publisher": "OIML",
                "year": "2004",
                "number": "134",
                "part": "2",
            })
        );
        let rebuilt = OimlIdentifier::from_hash(&hash).expect("from_hash");
        assert_eq!(rebuilt, id);
        assert_eq!(rebuilt.to_human(), id.to_human());
        assert_eq!(rebuilt.to_urn(), id.to_urn());
    }
}
