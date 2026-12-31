//! The IEEE identifier model: the class family, the human renders, the
//! canonical hash and the URN.
//!
//! Port of pubid-ts `flavors/ieee/model.ts` (the mirror of the gem's
//! `lib/pubid/ieee/identifiers/*` + `renderer.rb` + `urn_generator.rb` +
//! `compaction.rb`). One struct carries every class's attributes; the
//! kind decides which ones serialize, how the human renders and which
//! URN segments emit.

use serde_json::{Map, Value};

use super::code::IeeeCode;
use super::draft::IeeeDraft;
use super::stages::{IeeeTypedStage, TYPED_STAGES};

/// What concrete IEEE class an identifier belongs to (`Pubid::Ieee::
/// Identifiers::*` in the reference).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IeeeKind {
    /// A published standard (`IEEE Std 802.3-2022`).
    Standard,
    /// A project draft (`IEEE P802.11/D3.0, March 2012`).
    ProjectDraftIdentifier,
    /// The IEEE/ASTM SI family (`IEEE/ASTM SI 10-2010`, `PSI 10/D2`).
    SiStandard,
    /// A corrigendum (`/Cor. 1-2019`).
    Corrigendum,
    /// An amendment (`/Amd 1-2015`).
    Amendment,
    /// An interpretation sheet (`/INT-1992`).
    InterpretationIdentifier,
    /// A conformance document (`/Conformance01-2014`).
    ConformanceIdentifier,
    /// Two designations of one document (`A and B`).
    DualPublished,
    /// The `and`-joined dual wrapper.
    DualIdentifier,
    /// A base with a parenthetical annotation.
    ParentheticalIdentifier,
    /// IEEE's adoption of another body's standard.
    AdoptedStandard,
    /// The IEEE/CSA dual publication.
    CsaDualPublished,
    /// One document under two numbers.
    MultiNumberedIdentifier,
    /// The multi-publisher joint development (ISO/IEC/IEEE faces).
    JointDevelopment,
    /// The IEC/IEEE copublished wrapper.
    IecIeeeCopublished,
    /// The AIEE historical series.
    Aiee,
    /// The IRE historical series.
    Ire,
    /// A NESC edition.
    NescEdition,
    /// A NESC handbook.
    NescHandbook,
    /// A NESC redline.
    NescRedline,
    /// A NESC code edition (`C2-2012 National Electrical Safety Code`).
    NescStandard,
    /// A NESC draft.
    NescDraft,
    /// A NESC preprint.
    NescPreprint,
}

use IeeeKind::*;

impl IeeeKind {
    /// The shared `_type` prefix every ieee tag carries.
    pub const KIND_PREFIX: &'static str = "pubid:ieee:";

    /// The polymorphic type tag carried in the canonical hash.
    pub fn type_tag(self) -> &'static str {
        match self {
            Standard => "pubid:ieee:standard",
            ProjectDraftIdentifier => "pubid:ieee:project-draft-identifier",
            SiStandard => "pubid:ieee:si-standard",
            Corrigendum => "pubid:ieee:corrigendum",
            Amendment => "pubid:ieee:amendment",
            InterpretationIdentifier => "pubid:ieee:interpretation-identifier",
            ConformanceIdentifier => "pubid:ieee:conformance-identifier",
            DualPublished => "pubid:ieee:dual-published",
            DualIdentifier => "pubid:ieee:dual-identifier",
            ParentheticalIdentifier => "pubid:ieee:parenthetical-identifier",
            AdoptedStandard => "pubid:ieee:adopted-standard",
            CsaDualPublished => "pubid:ieee:csa-dual-published",
            MultiNumberedIdentifier => "pubid:ieee:multi-numbered-identifier",
            JointDevelopment => "pubid:ieee:joint-development",
            IecIeeeCopublished => "pubid:ieee:iec-ieee-copublished",
            Aiee => "pubid:ieee:aiee",
            Ire => "pubid:ieee:ire",
            NescEdition => "pubid:ieee:nesc-edition",
            NescHandbook => "pubid:ieee:nesc-handbook",
            NescRedline => "pubid:ieee:nesc-redline",
            NescStandard => "pubid:ieee:nesc-standard",
            NescDraft => "pubid:ieee:nesc-draft",
            NescPreprint => "pubid:ieee:nesc-preprint",
        }
    }

    /// The tag -> kind dispatch (`from_hash`).
    pub fn from_type_tag(tag: &str) -> Option<Self> {
        [
            Standard,
            ProjectDraftIdentifier,
            SiStandard,
            Corrigendum,
            Amendment,
            InterpretationIdentifier,
            ConformanceIdentifier,
            DualPublished,
            DualIdentifier,
            ParentheticalIdentifier,
            AdoptedStandard,
            CsaDualPublished,
            MultiNumberedIdentifier,
            JointDevelopment,
            IecIeeeCopublished,
            Aiee,
            Ire,
            NescEdition,
            NescHandbook,
            NescRedline,
            NescStandard,
            NescDraft,
            NescPreprint,
        ]
        .into_iter()
        .find(|kind| kind.type_tag() == tag)
    }

    /// Whether the class carries the split code columns (`number` /
    /// `prefix` / `parts` / `separator` are the document code, not an
    /// ordinal).
    pub fn has_code_columns(self) -> bool {
        matches!(
            self,
            Standard
                | ProjectDraftIdentifier
                | SiStandard
                | JointDevelopment
                | Aiee
                | Ire
                | NescEdition
                | NescHandbook
                | NescRedline
                | NescStandard
                | NescDraft
                | NescPreprint
        )
    }

    /// Whether the class is a supplement over a `base`.
    pub fn is_supplement(self) -> bool {
        matches!(
            self,
            Corrigendum | Amendment | InterpretationIdentifier | ConformanceIdentifier
        )
    }

    /// The class's attribute default publisher.
    pub fn default_publisher(self) -> &'static str {
        match self {
            Aiee => "AIEE",
            Ire => "IRE",
            _ => "IEEE",
        }
    }

    /// The class's attribute default type word (`Std` on every class but
    /// the AIEE/IRE families, which declare none).
    pub fn default_type(self) -> Option<&'static str> {
        match self {
            Aiee | Ire => None,
            _ => Some("Std"),
        }
    }

    /// The URN's special type segment (the classes whose URN carries a
    /// fixed segment in place of the type).
    pub fn special_urn(self) -> Option<&'static str> {
        match self {
            SiStandard => Some("si"),
            InterpretationIdentifier => Some("interpretation"),
            ConformanceIdentifier => Some("conformance"),
            _ => None,
        }
    }
}

/// A relationship an identifier states toward other documents (the
/// `Revision of …` prose the builder classifies instead of swallowing).
#[derive(Debug, Clone, PartialEq)]
pub struct IeeeRelationship {
    /// The relationship kind (`revision_of`, `amendment_to`, ...).
    pub relationship_type: String,
    /// The documents the prose names.
    pub related_ids: Vec<IeeeIdentifier>,
    /// The intermediate amendments of a revision chain.
    pub intermediate_amendments: Vec<IeeeIdentifier>,
    /// The `approved amendments` flag.
    pub approved_amendments: bool,
}

/// The prose prefixes of the relationship kinds.
const RELATIONSHIP_PREFIXES: &[(&str, &str)] = &[
    ("revision_of", "Revision of"),
    ("amendment_to", "Amendment to"),
    ("corrigendum_to", "Corrigendum to"),
    ("incorporates", "incorporates"),
    ("adoption_of", "Adoption of"),
    ("supplement_to", "Supplement to"),
    ("draft_amendment_to", "Draft Amendment to"),
    ("draft_revision_of", "Draft Revision of"),
    ("reaffirmation_of", "Reaffirmation of"),
    ("redesignation_of", "Redesignation of"),
    ("supersedes", "Supersedes"),
    ("previously_designated_as", "Previously designated as"),
    ("includes", "Includes"),
];

impl IeeeRelationship {
    /// The rendered prose (`Revision of IEEE Std 328-1971`).
    pub fn render(&self) -> String {
        if self.related_ids.is_empty() {
            return String::new();
        }
        let prefix = RELATIONSHIP_PREFIXES
            .iter()
            .find(|(kind, _)| *kind == self.relationship_type)
            .map(|(_, prefix)| *prefix)
            .unwrap_or(self.relationship_type.as_str());
        let humans: Vec<String> = self
            .related_ids
            .iter()
            .map(IeeeIdentifier::to_human)
            .collect();
        let ids = match humans.len() {
            1 => humans[0].clone(),
            2 => format!("{} and {}", humans[0], humans[1]),
            _ => format!(
                "{}, and {}",
                humans[..humans.len() - 1].join(", "),
                humans[humans.len() - 1]
            ),
        };
        format!("{prefix} {ids}")
    }

    /// The wire form: the relationship kind only (the prose is not
    /// identity).
    pub fn to_hash(&self) -> Value {
        Value::Object(
            [(
                "relationship_type".to_string(),
                Value::String(self.relationship_type.clone()),
            )]
            .into_iter()
            .collect(),
        )
    }
}

/// An adopted designation: an IEEE identifier, or a cross-flavor one
/// (the `ANSI …` / `IEC …` halves an adoption stores through their own
/// flavor).
#[derive(Debug, Clone, PartialEq)]
pub enum AdoptedIdentifier {
    /// An IEEE-family designation.
    Ieee(Box<IeeeIdentifier>),
    /// An ANSI designation.
    Ansi(crate::ansi::AnsiIdentifier),
    /// An IEC designation.
    Iec(Box<crate::iec::IecIdentifier>),
}

impl AdoptedIdentifier {
    fn to_hash(&self) -> Value {
        match self {
            AdoptedIdentifier::Ieee(id) => id.to_hash(),
            AdoptedIdentifier::Ansi(id) => id.to_hash(),
            AdoptedIdentifier::Iec(id) => id.to_hash(),
        }
    }

    fn to_human(&self) -> String {
        match self {
            AdoptedIdentifier::Ieee(id) => id.to_human(),
            AdoptedIdentifier::Ansi(id) => id.to_human(),
            AdoptedIdentifier::Iec(id) => id.to_human(),
        }
    }

    fn from_hash(hash: &Value) -> Result<Self, crate::error::Error> {
        let tag = hash
            .get("_type")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if tag.starts_with("pubid:ansi:") {
            return Ok(AdoptedIdentifier::Ansi(
                crate::ansi::AnsiIdentifier::from_hash(hash)?,
            ));
        }
        if tag.starts_with("pubid:iec:") {
            return Ok(AdoptedIdentifier::Iec(Box::new(
                crate::iec::IecIdentifier::from_hash(hash)?,
            )));
        }
        Ok(AdoptedIdentifier::Ieee(Box::new(
            IeeeIdentifier::from_hash(hash)?,
        )))
    }
}

/// The IEEE identifier.
#[derive(Debug, Clone, PartialEq)]
pub struct IeeeIdentifier {
    /// The concrete class.
    pub kind: IeeeKind,
    /// The publisher (`IEEE` by class default).
    pub publisher: String,
    /// The copublishers.
    pub copublisher: Vec<String>,
    /// The publication year.
    pub year: Option<String>,
    /// The spelled type word (`Std`, `P`, `No`).
    pub type_word: Option<String>,
    /// The draft status word (`Approved`, `Unapproved`, `Active`).
    pub draft_status: Option<String>,
    /// The draft designator, WITH its leading slash (`/D3.0, Mar 2012`).
    pub draft: Option<String>,
    /// The lettered/numbered revision.
    pub revision: Option<String>,
    /// The separator the revision printed before `Rev`.
    pub rev_sep: Option<String>,
    /// The bare `Rev` word with no revision id.
    pub rev_bare: bool,
    /// The edition.
    pub edition: Option<String>,
    /// The month.
    pub month: Option<String>,
    /// The day.
    pub day: Option<String>,
    /// The `- Redline` marker.
    pub redline: bool,
    /// The IEEE trademark mark (™ / ®) the input printed: round-trippable,
    /// rendered back by the symbol the fixed list gives the number.
    pub trademark: bool,
    /// The month arrived glued to the identity year.
    pub month_glued: bool,
    /// The edition month.
    pub edition_month: Option<String>,
    /// The draft printed with a space before its slash.
    pub space_before_draft: bool,
    /// The typed stage.
    pub typed_stage: Option<IeeeTypedStage>,
    /// The parenthetical content (`R1992`, `E`).
    pub parenthetical_content: Option<String>,
    /// The bracketed nickname.
    pub nickname: Option<String>,
    /// The adoption prose.
    pub adoption: Option<String>,
    /// The amendment-to prose.
    pub amendment_to: Option<String>,
    /// The note prose.
    pub note: Option<String>,
    /// The ISO identifier prose.
    pub iso_identifier: Option<String>,
    /// The revision-of prose.
    pub revision_of: Option<String>,
    /// The ASHRAE guideline number.
    pub ashrae_number: Option<String>,
    /// The ASHRAE guideline year.
    pub ashrae_year: Option<String>,
    /// The cross-reference (`/C62.22`).
    pub crossref: Option<String>,
    /// The reaffirmation year.
    pub reaffirmed: Option<String>,
    /// The interpretation marker.
    pub interpretation: bool,
    /// The stated relationships.
    pub relationships: Vec<IeeeRelationship>,
    /// The document number (the code's, or a supplement's ordinal).
    pub number: Option<String>,
    /// The code's letter prefix.
    pub prefix: Option<String>,
    /// The code's parts.
    pub parts: Vec<String>,
    /// The code's original separator.
    pub separator: Option<String>,
    /// The runtime code object a fresh parse carries (per-part printed
    /// separators); never serialized.
    pub code_obj: Option<IeeeCode>,
    /// The project marker (the spelled `P`).
    pub project_marker: bool,
    /// The joint publishers, in printed order.
    pub publishers: Option<Vec<String>>,
    /// The joint lead party (`ISO` / `IEEE`).
    pub lead_party: Option<String>,
    /// The joint ISO stage word.
    pub iso_stage: Option<String>,
    /// The joint `D=` designator.
    pub ieee_draft: Option<String>,
    /// The AIEE date separator.
    pub date_separator: Option<String>,
    /// The AIEE original format (`short` / `long`).
    pub original_format: Option<String>,
    /// The NESC variant word (`Handbook` / `Redline`).
    pub variant: Option<String>,
    /// The NESC `(R)` after the full name.
    pub registered: bool,
    /// The NESC `(NESC)` abbreviation suffix was present.
    pub abbr_suffix: bool,
    /// The `(R)` inside the NESC abbreviation suffix.
    pub abbr_suffix_registered: bool,
    /// The copublished per-part separators.
    pub separators: Vec<String>,
    /// The copublished year separator (`-` or `:`).
    pub year_sep: Option<String>,
    /// The copublished draft information (`/D5`).
    pub draft_info: Option<String>,
    /// The copublished IEC year.
    pub iec_year: Option<String>,
    /// The copublished date information.
    pub date_info: Option<String>,
    /// The CSA designation, as printed.
    pub csa_string: Option<String>,
    /// The supplement's base document.
    pub base: Option<Box<IeeeIdentifier>>,
    /// The dual publication's first member.
    pub first_identifier: Option<Box<IeeeIdentifier>>,
    /// The dual publication's second member.
    pub second_identifier: Option<Box<IeeeIdentifier>>,
    /// The multi-numbered primary designation.
    pub primary_identifier: Option<Box<IeeeIdentifier>>,
    /// The multi-numbered secondary designation.
    pub secondary_identifier: Option<Box<IeeeIdentifier>>,
    /// The wrapper's IEEE designation.
    pub ieee_identifier: Option<Box<IeeeIdentifier>>,
    /// The adoption's adopted designations.
    pub adopted_identifiers: Vec<AdoptedIdentifier>,
    /// The parenthetical annotation identifier.
    pub parenthetical_identifier: Option<Box<IeeeIdentifier>>,
}

impl IeeeIdentifier {
    /// An identifier with the class defaults materialized (the TS
    /// constructor's default fill).
    pub fn new(kind: IeeeKind) -> Self {
        Self {
            kind,
            publisher: kind.default_publisher().to_string(),
            copublisher: Vec::new(),
            year: None,
            type_word: kind.default_type().map(str::to_string),
            draft_status: None,
            draft: None,
            revision: None,
            rev_sep: None,
            rev_bare: false,
            edition: None,
            month: None,
            day: None,
            redline: false,
            trademark: false,
            month_glued: false,
            edition_month: None,
            space_before_draft: false,
            typed_stage: None,
            parenthetical_content: None,
            nickname: None,
            adoption: None,
            amendment_to: None,
            note: None,
            iso_identifier: None,
            revision_of: None,
            ashrae_number: None,
            ashrae_year: None,
            crossref: None,
            reaffirmed: None,
            interpretation: false,
            relationships: Vec::new(),
            number: None,
            prefix: None,
            parts: Vec::new(),
            separator: None,
            code_obj: None,
            project_marker: false,
            publishers: None,
            lead_party: None,
            iso_stage: None,
            ieee_draft: None,
            date_separator: None,
            original_format: None,
            variant: None,
            registered: false,
            abbr_suffix: false,
            abbr_suffix_registered: false,
            separators: Vec::new(),
            year_sep: (kind == IecIeeeCopublished).then(|| "-".to_string()),
            draft_info: None,
            iec_year: None,
            date_info: None,
            csa_string: None,
            base: None,
            first_identifier: None,
            second_identifier: None,
            primary_identifier: None,
            secondary_identifier: None,
            ieee_identifier: None,
            adopted_identifiers: Vec::new(),
            parenthetical_identifier: None,
        }
    }

    /// The parsed code object: the runtime object a fresh parse carries,
    /// else the split columns (only on a code-carrying class).
    pub fn code_obj(&self) -> Option<IeeeCode> {
        if let Some(code) = &self.code_obj {
            return Some(code.clone());
        }
        if !self.kind.has_code_columns() {
            return None;
        }
        let number = self.number.as_deref()?;
        if number.is_empty() {
            return None;
        }
        Some(IeeeCode::from_columns(
            self.prefix.clone(),
            number.to_string(),
            self.parts.clone(),
            self.separator.clone(),
        ))
    }

    /// The parsed draft designator.
    pub fn draft_object(&self) -> Option<IeeeDraft> {
        let draft = self.draft.as_deref()?;
        if draft.is_empty() {
            return None;
        }
        IeeeDraft::parse(draft)
    }

    /// The document the identifier stands for (`Identifier#root`).
    pub fn root(&self) -> &IeeeIdentifier {
        match self.kind {
            Corrigendum
            | Amendment
            | InterpretationIdentifier
            | ConformanceIdentifier
            | ParentheticalIdentifier => self.base.as_deref().map_or(self, |base| base.root()),
            DualPublished => self
                .first_identifier
                .as_deref()
                .map_or(self, |first| first.root()),
            AdoptedStandard | CsaDualPublished => self
                .ieee_identifier
                .as_deref()
                .map_or(self, |ieee| ieee.root()),
            MultiNumberedIdentifier => self
                .primary_identifier
                .as_deref()
                .map_or(self, |primary| primary.root()),
            _ => self,
        }
    }

    /// The year the URN reads (`yearForUrn`).
    fn year_for_urn(&self) -> Option<&str> {
        match self.kind {
            DualPublished => self
                .first_identifier
                .as_deref()
                .and_then(|first| first.year.as_deref()),
            AdoptedStandard | CsaDualPublished => self
                .ieee_identifier
                .as_deref()
                .and_then(|ieee| ieee.year.as_deref()),
            _ => self.year.as_deref(),
        }
    }

    /// Whether the joint `D=` designator rides this identifier.
    fn joint_draft(&self) -> Option<&str> {
        self.ieee_draft.as_deref()
    }

    // -----------------------------------------------------------------------
    // Render
    // -----------------------------------------------------------------------

    /// The canonical human representation.
    pub fn to_human(&self) -> String {
        match self.kind {
            Corrigendum => {
                let Some(base) = &self.base else {
                    return render_ieee_base(self);
                };
                let mut result = base.to_human();
                result.push_str("/Cor");
                if self.number.is_some() {
                    result.push_str(". ");
                    result.push_str(self.number.as_deref().unwrap_or_default());
                }
                if let Some(year) = &self.year {
                    result.push('-');
                    result.push_str(year);
                    if let Some(month) = &self.month {
                        result.push('-');
                        result.push_str(month);
                    }
                }
                result
            }
            Amendment => {
                let Some(base) = &self.base else {
                    return render_ieee_base(self);
                };
                let mut result = base.to_human();
                result.push_str("/Amd");
                if let Some(number) = &self.number {
                    result.push(' ');
                    result.push_str(number);
                }
                if let Some(year) = &self.year {
                    result.push('-');
                    result.push_str(year);
                }
                result
            }
            InterpretationIdentifier => {
                let Some(base) = &self.base else {
                    return render_ieee_base(self);
                };
                let mut result = base.to_human();
                result.push_str("/INT");
                if let Some(year) = &self.year {
                    result.push('-');
                    result.push_str(year);
                }
                result
            }
            ConformanceIdentifier => {
                let Some(base) = &self.base else {
                    return render_ieee_base(self);
                };
                let mut result = base.to_human();
                if let Some(number) = &self.number {
                    result.push_str("/Conformance");
                    result.push_str(number);
                }
                if let Some(year) = &self.year {
                    result.push('-');
                    result.push_str(year);
                }
                result
            }
            DualPublished | DualIdentifier => {
                let first = self
                    .first_identifier
                    .as_deref()
                    .map(IeeeIdentifier::to_human)
                    .unwrap_or_default();
                let second = self
                    .second_identifier
                    .as_deref()
                    .map(IeeeIdentifier::to_human)
                    .unwrap_or_default();
                format!("{first} and {second}")
            }
            ParentheticalIdentifier => {
                let mut result = self
                    .base
                    .as_deref()
                    .map(IeeeIdentifier::to_human)
                    .unwrap_or_default();
                if let Some(parenthetical) = &self.parenthetical_identifier {
                    result.push_str(&format!(" ({})", parenthetical.to_human()));
                }
                result
            }
            AdoptedStandard => {
                let mut result = self
                    .ieee_identifier
                    .as_deref()
                    .map(IeeeIdentifier::to_human)
                    .unwrap_or_default();
                if !self.adopted_identifiers.is_empty() {
                    let adopted: Vec<String> = self
                        .adopted_identifiers
                        .iter()
                        .map(AdoptedIdentifier::to_human)
                        .collect();
                    result.push_str(&format!(" ({})", adopted.join(" and ")));
                }
                if let Some(parenthetical) = &self.parenthetical_content {
                    result.push_str(&format!(" ({parenthetical})"));
                }
                if self.redline {
                    result.push_str(" - Redline");
                }
                result
            }
            CsaDualPublished => {
                let ieee = self
                    .ieee_identifier
                    .as_deref()
                    .map(IeeeIdentifier::to_human)
                    .unwrap_or_default();
                let mut csa = self.csa_string.clone().unwrap_or_default();
                if !csa.starts_with("CSA") && !csa.starts_with("CAN/") {
                    csa = format!("CSA {csa}");
                }
                format!("{ieee}/{csa}")
            }
            MultiNumberedIdentifier => {
                let primary = self
                    .primary_identifier
                    .as_deref()
                    .map(IeeeIdentifier::to_human)
                    .unwrap_or_default();
                let Some(secondary) = self.secondary_identifier.as_deref() else {
                    return primary;
                };
                let secondary_code = secondary
                    .code_obj()
                    .map(|code| code.render())
                    .unwrap_or_default();
                static C_PREFIX: std::sync::LazyLock<regex::Regex> =
                    std::sync::LazyLock::new(|| crate::regex_cache::cached_regex(r"^C\d+\."));
                if secondary_code.starts_with('C') && C_PREFIX.is_match(&secondary_code) {
                    return format!("{primary}/{secondary_code}");
                }
                format!("{primary} and {}", secondary.to_human())
            }
            JointDevelopment => self.render_joint(),
            IecIeeeCopublished => self.render_copublished(),
            SiStandard => self.render_si(),
            Aiee => self.render_aiee(),
            Ire => self.render_ire(),
            NescEdition => {
                let mut parts: Vec<String> = vec!["IEEE Std".to_string()];
                if let Some(year) = &self.year {
                    parts.push(year.clone());
                }
                parts.push(self.nesc_name_portion());
                let mut result = parts.join(" ");
                if self.trademark {
                    result.push_str(&nesc_trademark_symbol(self));
                }
                result
            }
            NescHandbook => {
                let abbr = if self.registered { "NESC(R)" } else { "NESC" };
                let mut inner: Vec<String> = vec!["IEEE Std".to_string()];
                if let Some(year) = &self.year {
                    inner.push(year.clone());
                }
                inner.push(format!("{abbr} Handbook"));
                let mut parts = vec![inner.join(" ")];
                if let Some(edition) = &self.edition {
                    parts.push(format!(", {edition}"));
                }
                let mut result = parts.join("");
                if self.trademark {
                    result.push_str(&nesc_trademark_symbol(self));
                }
                result
            }
            NescRedline => {
                let mut parts: Vec<String> = Vec::new();
                if let Some(year) = &self.year {
                    parts.push(year.clone());
                }
                parts.push("NESC Redline".to_string());
                let mut result = parts.join(" ");
                if self.trademark {
                    result.push_str(&nesc_trademark_symbol(self));
                }
                result
            }
            NescStandard => {
                let mut code_part = "C2".to_string();
                if self.trademark {
                    code_part.push_str(&nesc_trademark_symbol(self));
                }
                if let Some(year) = &self.year {
                    code_part.push('-');
                    code_part.push_str(year);
                }
                format!("{code_part} National Electrical Safety Code")
            }
            NescDraft => {
                let mut parts: Vec<String> =
                    vec!["Draft National Electrical Safety Code".to_string()];
                if let (Some(month), Some(year)) = (&self.month, &self.year) {
                    static NUMERIC_MONTH: std::sync::LazyLock<regex::Regex> =
                        std::sync::LazyLock::new(|| crate::regex_cache::cached_regex(r"^\d{1,2}$"));
                    if NUMERIC_MONTH.is_match(month) {
                        parts.push(format!(
                            " {}-{year}-{month}",
                            self.number.clone().unwrap_or_default()
                        ));
                    } else {
                        parts.push(format!(", {month} {year}"));
                    }
                }
                let mut result = parts.join("");
                if self.trademark {
                    result.push_str(&nesc_trademark_symbol(self));
                }
                result
            }
            NescPreprint => {
                let mut parts: Vec<String> = vec!["C2".to_string()];
                if let Some(year) = &self.year {
                    parts.push(year.clone());
                }
                parts.push("Preprint".to_string());
                let mut result = format!("IEEE Std {}", parts.join("."));
                if self.trademark {
                    result.push_str(&nesc_trademark_symbol(self));
                }
                result
            }
            Standard | ProjectDraftIdentifier => render_ieee_base(self),
        }
    }

    /// The NESC's name portion, with its registered and abbreviation
    /// markers.
    fn nesc_name_portion(&self) -> String {
        let mut name = "National Electrical Safety Code".to_string();
        if self.registered {
            name.push_str("(R)");
        }
        if self.abbr_suffix {
            let mut suffix = "NESC".to_string();
            if self.abbr_suffix_registered {
                suffix.push_str("(R)");
            }
            name.push_str(&format!(" ({suffix})"));
        }
        name
    }

    /// The joint-development render: the ISO-led face or the IEEE face.
    fn render_joint(&self) -> String {
        let publishers = self.publishers.as_deref().unwrap_or(&[]);
        let iso_stage = self.iso_stage.as_deref();
        let ieee_draft = self.ieee_draft.as_deref();
        let code = self.code_obj();
        let tm_mark = if self.trademark {
            trademark_symbol_for(
                code.as_ref().map(|code| code.number.as_str()),
                code.as_ref().and_then(|code| code.prefix.as_deref()),
                Some(publishers),
            )
        } else {
            String::new()
        };
        if self.lead_party.as_deref() == Some("ISO")
            && !self
                .joint_draft()
                .is_some_and(|draft| draft.starts_with("D="))
        {
            // ISO-led renders the ISO format (the stage-less published
            // form "ISO/IEC/IEEE 12207.2:2020" prints colon-year).
            let mut stage_word = iso_stage.unwrap_or("").to_string();
            let mut draft_year: Option<&str> = None;
            if stage_word.is_empty() {
                if let Some(draft) = ieee_draft {
                    static DECOMPOSED: std::sync::LazyLock<regex::Regex> =
                        std::sync::LazyLock::new(|| {
                            crate::regex_cache::cached_regex(
                                r"^D=([A-Z]+)(?:\.(\d+[a-z]?))?(?:[-:](\d{4}))?$",
                            )
                        });
                    if let Some(caps) = DECOMPOSED.captures(draft) {
                        stage_word = caps
                            .get(1)
                            .map(|m| m.as_str().to_string())
                            .unwrap_or_default();
                        draft_year = caps.get(3).map(|m| m.as_str());
                    }
                }
            }
            let mut parts: Vec<String> = Vec::new();
            if !publishers.is_empty() {
                parts.push(publishers.join("/"));
            }
            if !stage_word.is_empty() {
                parts.push(stage_word);
            }
            // Canonical (uniform-separator) code: both the dotted IEEE
            // face and the dashed IEC face render identically.
            let mut code_str = code
                .as_ref()
                .map(IeeeCode::canonical_render)
                .unwrap_or_default();
            if code_str.starts_with('P') {
                code_str = code_str.replace('-', ".");
            }
            if !code_str.is_empty() {
                code_str.push_str(&tm_mark);
            }
            // A STAGE-TRACKED joint draft prints its IEEE ordinal beside the
            // stage word on the ISO face ("IEC/IEEE CDV P60980.344/D1",
            // "ISO/IEC/IEEE FDIS P15288/D3:2007"). A stage-less joint row
            // drops the plain ordinal — its canonical face is the printed
            // joint form ("IEEE/IEC P62659/D2" → "IEEE/IEC P62659").
            if let (Some(draft), Some(_)) = (ieee_draft, iso_stage) {
                if !draft.starts_with("D=") {
                    code_str.push('/');
                    code_str.push_str(draft);
                }
            }
            if !code_str.is_empty() {
                parts.push(code_str);
            }
            let mut result = parts.join(" ");
            let date_year = self.year.as_deref().or(draft_year);
            if let Some(edition) = joint_edition_face(self) {
                result.push_str(&joint_edition_suffix(
                    edition,
                    date_year,
                    self.edition_month.as_deref(),
                ));
            } else if let Some(date_year) = date_year {
                match &self.month {
                    None => result.push_str(&format!(":{date_year}")),
                    Some(month)
                        if month.chars().all(|c| c.is_ascii_digit()) && !month.is_empty() =>
                    {
                        result.push_str(&format!("-{date_year}-{month:0>2}"));
                    }
                    Some(month) => result.push_str(&format!(", {month} {date_year}")),
                }
            }
            if let Some(marker) = &self.parenthetical_content {
                result.push_str(&format!(" ({marker})"));
            }
            if self.redline {
                result.push_str(" - Redline");
            }
            return result;
        }
        // IEEE format
        let mut parts: Vec<String> = Vec::new();
        if !publishers.is_empty() {
            parts.push(publishers.join("/"));
        }
        if let Some(status) = &self.draft_status {
            parts.push(status.clone());
        }
        let mut code_str = code
            .as_ref()
            .map(IeeeCode::canonical_render)
            .unwrap_or_default();
        if !code_str.is_empty() {
            code_str.push_str(&tm_mark);
        }
        let mut designator_carries_year = false;
        if let Some(draft) = self.joint_draft().filter(|d| d.starts_with("D=")) {
            if let Some(year) = &self.year {
                code_str.push(':');
                code_str.push_str(year);
                code_str.push('/');
                code_str.push_str(draft);
                designator_carries_year = true;
            } else {
                code_str.push('/');
                code_str.push_str(draft);
            }
        } else if let Some(draft) = &self.ieee_draft {
            code_str.push('/');
            code_str.push_str(draft);
        } else if let Some(stage) = iso_stage {
            static GLUED: std::sync::LazyLock<regex::Regex> =
                std::sync::LazyLock::new(|| crate::regex_cache::cached_regex(r"([A-Z]+?)(\d+)"));
            match GLUED.captures(stage) {
                Some(caps) => {
                    let word = caps.get(1).map(|m| m.as_str()).unwrap_or_default();
                    let iter = caps.get(2).map(|m| m.as_str()).unwrap_or_default();
                    code_str.push_str(&format!("/D={word}.{iter}"));
                }
                None => code_str.push_str(&format!("/D={stage}")),
            }
        } else if let Some(equivalent) = self
            .typed_stage
            .as_ref()
            .and_then(|stage| stage.ieee_draft_equivalent.as_deref())
        {
            if !code_str.starts_with(equivalent) {
                code_str.push('/');
                code_str.push_str(equivalent);
            }
        }
        if !code_str.is_empty() {
            parts.push(code_str);
        }
        let mut result = parts.join(" ");
        if let Some(edition) = joint_edition_face(self) {
            result.push_str(&joint_edition_suffix(
                edition,
                self.year.as_deref(),
                self.edition_month.as_deref(),
            ));
        } else if let Some(year) = &self.year {
            let draft_ends_with_year = self
                .joint_draft()
                .is_some_and(|draft| draft.ends_with(&format!("-{year}")));
            if !designator_carries_year && !draft_ends_with_year {
                match &self.month {
                    Some(month)
                        if !month.is_empty() && month.chars().all(|c| c.is_ascii_digit()) =>
                    {
                        result.push_str(&format!("-{year}-{month:0>2}"));
                    }
                    Some(month) => result.push_str(&format!(", {month} {year}")),
                    None => result.push_str(&format!("-{year}")),
                }
            }
        }
        if let Some(marker) = &self.parenthetical_content {
            result.push_str(&format!(" ({marker})"));
        }
        if self.redline {
            result.push_str(" - Redline");
        }
        result
    }

    /// The IEC/IEEE copublished render.
    fn render_copublished(&self) -> String {
        let mut result = "IEC/IEEE".to_string();
        if let Some(number) = self.number.as_deref() {
            if !number.is_empty() {
                let mut code = number.to_string();
                for (index, separator) in self.separators.iter().enumerate() {
                    code.push_str(separator);
                    code.push_str(self.parts.get(index).map(String::as_str).unwrap_or(""));
                }
                if self.trademark {
                    let mark = trademark_symbol_for(
                        Some(number),
                        None,
                        Some(&["IEC".to_string(), "IEEE".to_string()]),
                    );
                    code = iec_ieee_marked_code(&code, &mark);
                }
                if let Some(year) = &self.year {
                    code.push_str(self.year_sep.as_deref().unwrap_or("-"));
                    code.push_str(year);
                }
                result.push(' ');
                result.push_str(&code);
            }
        }
        if let Some(draft_info) = &self.draft_info {
            result.push_str(draft_info);
        }
        if let Some(iec_year) = &self.iec_year {
            result.push_str(&format!(" IEC:{iec_year}"));
        }
        if let Some(date_info) = &self.date_info {
            result.push_str(&format!(" {date_info}"));
        }
        result
    }

    /// The IEEE/ASTM SI render.
    fn render_si(&self) -> String {
        let is_psi = self
            .typed_stage
            .as_ref()
            .is_some_and(|stage| stage.abbr.iter().any(|abbr| abbr == "PSI"));
        let mut parts: Vec<String> = vec!["IEEE/ASTM".to_string()];
        parts.push(if is_psi { "PSI" } else { "SI" }.to_string());
        let code = self.code_obj();
        let mut code_part = code
            .as_ref()
            .map(IeeeCode::canonical_render)
            .unwrap_or_default();
        if self.trademark {
            if let Some(code) = &code {
                let mut publishers = vec![self.publisher.clone()];
                publishers.extend(self.copublisher.iter().cloned());
                code_part.push_str(&trademark_symbol_for(
                    Some(&code.number),
                    code.prefix.as_deref(),
                    Some(&publishers),
                ));
            }
        }
        if let Some(draft) = self.draft_object() {
            code_part.push_str(&format!("/D{}", draft.version));
        }
        if code.is_some() {
            parts.push(code_part);
        }
        let mut result = String::new();
        for part in &parts {
            if result.is_empty() || part.starts_with('-') || part.starts_with(',') {
                result.push_str(part);
            } else {
                result.push(' ');
                result.push_str(part);
            }
        }
        if let (Some(month), Some(year)) = (&self.month, &self.year) {
            // The date always prints ", <month> <year>" — the month is
            // verbatim (numeric or named), as the reference's
            // render_si_standard prints it ("IEEE PSI.10/D-1-2010-05" →
            // "IEEE/ASTM PSI 10/D1, 05 2010").
            result.push_str(&format!(", {month} {year}"));
        } else if let Some(year) = &self.year {
            result.push('-');
            result.push_str(year);
        }
        result
    }

    /// The AIEE render.
    fn render_aiee(&self) -> String {
        let mut result: Vec<String> = vec![self.publisher.clone()];
        if let Some(type_word) = &self.type_word {
            if !type_word.is_empty() {
                result.push(type_word.clone());
            }
        }
        if let Some(code) = self.code_obj() {
            result.push(code.render());
        }
        let mut base = result.join(" ");
        if self.trademark {
            base.push_str(&trademark_symbol_for(
                self.code_obj().as_ref().map(|code| code.number.as_str()),
                self.code_obj()
                    .as_ref()
                    .and_then(|code| code.prefix.as_deref()),
                Some(std::slice::from_ref(&self.publisher)),
            ));
        }
        if let Some(year) = &self.year {
            let month = self.month.as_deref();
            let date_sep = self.date_separator.as_deref();
            if self.original_format.as_deref() == Some("short") {
                base.push('-');
                base.push_str(year);
            } else if self.original_format.as_deref() == Some("long")
                || month.is_some()
                || date_sep.is_some()
            {
                let sep = date_sep.unwrap_or(",");
                base.push_str(sep);
                base.push(' ');
                if let Some(month) = month {
                    base.push_str(month);
                    base.push(' ');
                }
                base.push_str(year);
            } else {
                base.push('-');
                base.push_str(year);
            }
        }
        base
    }

    /// The IRE render: the short 20th-century year, publisher, type,
    /// code.
    fn render_ire(&self) -> String {
        let short_year = self.year.as_deref().and_then(|year| {
            year.parse::<i64>().ok().map(|value| {
                if (1900..=1999).contains(&value) {
                    (value - 1900).to_string()
                } else {
                    value.to_string()
                }
            })
        });
        let mut result: Vec<String> = Vec::new();
        if let Some(short_year) = short_year {
            result.push(short_year);
        }
        result.push(self.publisher.clone());
        if let Some(type_word) = &self.type_word {
            if !type_word.is_empty() {
                result.push(type_word.clone());
            }
        }
        if let Some(code) = self.code_obj() {
            result.push(code.render());
        }
        let mut joined = result.join(" ");
        if self.trademark {
            joined.push_str(&trademark_symbol_for(
                self.code_obj().as_ref().map(|code| code.number.as_str()),
                self.code_obj()
                    .as_ref()
                    .and_then(|code| code.prefix.as_deref()),
                Some(std::slice::from_ref(&self.publisher)),
            ));
        }
        joined
    }

    // -----------------------------------------------------------------------
    // URN
    // -----------------------------------------------------------------------

    /// The emitted URN (`urn:ieee:<publisher>[:<type>][:<code>][:<year>]
    /// [:draft.…]…`).
    pub fn to_urn(&self) -> String {
        let mut parts: Vec<String> = vec!["urn".to_string(), "ieee".to_string()];
        let special = self.kind.special_urn();
        push(&mut parts, self.urn_publisher_component());
        if let Some(special) = special {
            parts.push(special.to_string());
        }
        push(&mut parts, self.urn_type_component());
        push(&mut parts, self.urn_code_component());
        push(&mut parts, self.urn_year_component());
        push(&mut parts, self.urn_draft_component());
        if let Some(edition) = &self.edition {
            parts.push(format!("ed.{edition}"));
        }
        let mut month_day: Vec<String> = Vec::new();
        if let Some(month) = &self.month {
            month_day.push(month.clone());
        }
        if let Some(day) = &self.day {
            month_day.push(day.clone());
        }
        if !month_day.is_empty() {
            parts.push(month_day.join("-"));
        }
        if let Some(status) = &self.draft_status {
            parts.push(status.to_lowercase().replace(' ', "."));
        }
        if special.is_none() && self.redline {
            parts.push("redline".to_string());
        }
        if special.is_none() && self.interpretation {
            parts.push("int".to_string());
        }
        if self.kind == NescPreprint {
            parts.push("preprint".to_string());
        }
        if let Some(number) = &self.ashrae_number {
            let mut ashrae = format!("ashrae.{number}");
            if let Some(year) = &self.ashrae_year {
                ashrae.push('-');
                ashrae.push_str(year);
            }
            parts.push(ashrae);
        }
        if let Some(crossref) = &self.crossref {
            parts.push(format!("xref.{crossref}"));
        }
        if !self.relationships.is_empty() {
            let rendered: Vec<String> = self
                .relationships
                .iter()
                .map(IeeeRelationship::render)
                .collect();
            parts.push(format!("rel.{}", rendered.join("/")));
        }
        if let Some(revision_of) = &self.revision_of {
            parts.push(format!("revof.{revision_of}"));
        }
        if let Some(amendment_to) = &self.amendment_to {
            parts.push(format!("amdto.{amendment_to}"));
        }
        if let Some(adoption) = &self.adoption {
            parts.push(format!("adopt.{adoption}"));
        }
        if let Some(reaffirmed) = &self.reaffirmed {
            parts.push(format!("reaff.{reaffirmed}"));
        }
        if let Some(note) = &self.note {
            parts.push(format!("note.{note}"));
        }
        if let Some(nickname) = &self.nickname {
            parts.push(format!("nick.{nickname}"));
        }
        parts.join(":")
    }

    /// The URN's publisher segment: the wrapper's member publisher(s),
    /// the supplement's base publisher, else the identifier's own.
    fn urn_publisher_component(&self) -> Option<String> {
        if self.kind == IecIeeeCopublished {
            return Some("iec-ieee".to_string());
        }
        let derived: Option<Vec<String>> = match (&self.first_identifier, &self.second_identifier) {
            (Some(first), Some(second)) => {
                Some(vec![first.publisher.clone(), second.publisher.clone()])
            }
            _ => None,
        };
        let single = self
            .base
            .as_deref()
            .or(self.ieee_identifier.as_deref())
            .or(self.primary_identifier.as_deref());
        let names: Vec<String> = match derived {
            Some(names) => names,
            None => match single {
                Some(wrapped) => vec![wrapped.publisher.clone()],
                None => vec![self.publisher.clone()],
            },
        };
        let cleaned: Vec<String> = names
            .iter()
            .map(|name| name.to_lowercase())
            .filter(|name| !name.is_empty())
            .collect();
        let mut publisher = if cleaned.is_empty() {
            "ieee".to_string()
        } else {
            cleaned.join("-")
        };
        if !self.copublisher.is_empty() {
            let mut names = vec![publisher];
            names.extend(
                self.copublisher
                    .iter()
                    .map(|copublisher| copublisher.to_lowercase()),
            );
            publisher = names.join("-");
        }
        Some(publisher)
    }

    /// The URN's type segment.
    fn urn_type_component(&self) -> Option<String> {
        if self
            .joint_draft()
            .is_some_and(|draft| draft.starts_with("D="))
        {
            return None;
        }
        let type_word = self.type_word.as_deref()?;
        if type_word.trim().is_empty() || type_word == "Std" {
            return None;
        }
        Some(type_word.to_lowercase().replace(' ', "."))
    }

    /// The URN's code segment: the canonical (uniform-separator) code of
    /// the identifier or of the designation a wrapper stands for.
    fn urn_code_component(&self) -> Option<String> {
        if self.kind == IecIeeeCopublished {
            let number = self.number.as_deref()?;
            if number.is_empty() {
                return None;
            }
            let mut code = number.to_string();
            for (index, separator) in self.separators.iter().enumerate() {
                code.push_str(separator);
                code.push_str(self.parts.get(index).map(String::as_str).unwrap_or(""));
            }
            return Some(code);
        }
        // InterpretationIdentifier's code_obj falls back to the base's.
        let wrapped = if self.kind == InterpretationIdentifier {
            self.ieee_identifier
                .as_deref()
                .or(self.primary_identifier.as_deref())
                .or(self.first_identifier.as_deref())
                .or(self.base.as_deref())
        } else {
            self.ieee_identifier
                .as_deref()
                .or(self.primary_identifier.as_deref())
                .or(self.first_identifier.as_deref())
        };
        let source = wrapped.unwrap_or(self);
        source.code_obj().map(|code| code.canonical_render())
    }

    /// The URN's year segment (the wrapper's member year).
    fn urn_year_component(&self) -> Option<String> {
        if let Some(year) = &self.year {
            return Some(year.clone());
        }
        let root = self.root();
        if std::ptr::eq(root, self) {
            return None;
        }
        root.year_for_urn().map(str::to_string)
    }

    /// The URN's draft segment.
    fn urn_draft_component(&self) -> Option<String> {
        if let Some(draft) = self.joint_draft().filter(|d| d.starts_with("D=")) {
            return Some(format!("draft.{draft}"));
        }
        if let Some(draft_info) = &self.draft_info {
            if self.kind == IecIeeeCopublished {
                return (!draft_info.is_empty()).then(|| format!("draft.{draft_info}"));
            }
        }
        self.draft_object()
            .map(|draft| format!("draft.{}", draft.render()))
    }

    // -----------------------------------------------------------------------
    // Hash
    // -----------------------------------------------------------------------

    /// Whether the class serializes the publisher / copublisher keys.
    fn emits_publisher(&self) -> bool {
        !matches!(
            self.kind,
            Corrigendum
                | Amendment
                | InterpretationIdentifier
                | ConformanceIdentifier
                | JointDevelopment
                | DualPublished
                | AdoptedStandard
                | MultiNumberedIdentifier
        )
    }

    fn emits_copublisher(&self) -> bool {
        !matches!(
            self.kind,
            Corrigendum
                | Amendment
                | InterpretationIdentifier
                | ConformanceIdentifier
                | JointDevelopment
        )
    }

    /// Whether the class serializes the `year` key.
    fn emits_year(&self) -> bool {
        self.kind != MultiNumberedIdentifier
    }

    /// The canonical hash (`_type`-tagged attribute record).
    pub fn to_hash(&self) -> Value {
        let mut object = Map::new();
        object.insert(
            "_type".to_string(),
            Value::String(self.kind.type_tag().to_string()),
        );
        if self.emits_publisher() && self.publisher != self.kind.default_publisher() {
            object.insert("publisher".to_string(), self.publisher.clone().into());
        }
        if self.emits_copublisher() && !self.copublisher.is_empty() {
            object.insert(
                "copublisher".to_string(),
                Value::Array(
                    self.copublisher
                        .iter()
                        .map(|copublisher| Value::String(copublisher.clone()))
                        .collect(),
                ),
            );
        }
        if self.emits_year() {
            set_text(&mut object, "year", &self.year);
        }
        if let Some(type_word) = &self.type_word {
            if !type_word.is_empty() && Some(type_word.as_str()) != self.kind.default_type() {
                object.insert("type".to_string(), type_word.clone().into());
            }
        }
        set_text(&mut object, "draft_status", &self.draft_status);
        if let Some(draft) = &self.draft {
            let serialized = draft.strip_prefix('/').unwrap_or(draft);
            if !serialized.is_empty() {
                object.insert("draft".to_string(), serialized.to_string().into());
            }
        }
        set_text(&mut object, "revision", &self.revision);
        set_text(&mut object, "rev_sep", &self.rev_sep);
        if self.rev_bare {
            object.insert("rev_bare".to_string(), true.into());
        }
        set_text(&mut object, "edition", &self.edition);
        set_text(&mut object, "month", &self.month);
        set_text(&mut object, "day", &self.day);
        if self.redline {
            object.insert("redline".to_string(), true.into());
        }
        if self.trademark {
            object.insert("trademark".to_string(), true.into());
        }
        if self.month_glued {
            object.insert("month_glued".to_string(), true.into());
        }
        set_text(&mut object, "edition_month", &self.edition_month);
        if self.space_before_draft {
            object.insert("space_before_draft".to_string(), true.into());
        }
        if let Some(stage) = &self.typed_stage {
            match stage.collapsible_stage() {
                Some(collapsed) => {
                    object.insert("stage".to_string(), collapsed.into());
                }
                None => {
                    object.insert("typed_stage".to_string(), stage.to_wire());
                }
            }
        }
        set_text(
            &mut object,
            "parenthetical_content",
            &self.parenthetical_content,
        );
        set_text(&mut object, "nickname", &self.nickname);
        set_text(&mut object, "adoption", &self.adoption);
        set_text(&mut object, "amendment_to", &self.amendment_to);
        set_text(&mut object, "note", &self.note);
        set_text(&mut object, "iso_identifier", &self.iso_identifier);
        set_text(&mut object, "revision_of", &self.revision_of);
        set_text(&mut object, "ashrae_number", &self.ashrae_number);
        set_text(&mut object, "ashrae_year", &self.ashrae_year);
        set_text(&mut object, "crossref", &self.crossref);
        set_text(&mut object, "reaffirmed", &self.reaffirmed);
        if self.interpretation {
            object.insert("interpretation".to_string(), true.into());
        }
        if !self.relationships.is_empty() {
            object.insert(
                "relationships".to_string(),
                Value::Array(
                    self.relationships
                        .iter()
                        .map(IeeeRelationship::to_hash)
                        .collect(),
                ),
            );
        }
        match self.kind {
            Standard | ProjectDraftIdentifier | SiStandard | JointDevelopment | Aiee | Ire => {
                set_text(&mut object, "number", &self.number);
                set_text(&mut object, "prefix", &self.prefix);
                set_strings(&mut object, "parts", &self.parts);
                set_text(&mut object, "separator", &self.separator);
            }
            NescEdition | NescHandbook | NescRedline | NescStandard | NescDraft | NescPreprint => {
                set_text(&mut object, "number", &self.number);
                set_text(&mut object, "prefix", &self.prefix);
                set_strings(&mut object, "parts", &self.parts);
                set_text(&mut object, "separator", &self.separator);
                set_text(&mut object, "variant", &self.variant);
                if self.registered {
                    object.insert("registered".to_string(), true.into());
                }
                if self.abbr_suffix {
                    object.insert("abbr_suffix".to_string(), true.into());
                }
                if self.abbr_suffix_registered {
                    object.insert("abbr_suffix_registered".to_string(), true.into());
                }
            }
            Corrigendum | Amendment | ConformanceIdentifier => {
                set_text(&mut object, "number", &self.number);
                if let Some(base) = &self.base {
                    object.insert("base".to_string(), base.to_hash());
                }
            }
            InterpretationIdentifier => {
                if let Some(base) = &self.base {
                    object.insert("base".to_string(), base.to_hash());
                }
            }
            DualPublished | DualIdentifier => {
                if let Some(first) = &self.first_identifier {
                    object.insert("first_identifier".to_string(), first.to_hash());
                }
                if let Some(second) = &self.second_identifier {
                    object.insert("second_identifier".to_string(), second.to_hash());
                }
            }
            ParentheticalIdentifier => {
                if let Some(base) = &self.base {
                    object.insert("base".to_string(), base.to_hash());
                }
                if let Some(parenthetical) = &self.parenthetical_identifier {
                    object.insert(
                        "parenthetical_identifier".to_string(),
                        parenthetical.to_hash(),
                    );
                }
            }
            AdoptedStandard => {
                if let Some(ieee) = &self.ieee_identifier {
                    object.insert("ieee_identifier".to_string(), ieee.to_hash());
                }
                if !self.adopted_identifiers.is_empty() {
                    object.insert(
                        "adopted_identifiers".to_string(),
                        Value::Array(
                            self.adopted_identifiers
                                .iter()
                                .map(AdoptedIdentifier::to_hash)
                                .collect(),
                        ),
                    );
                }
            }
            CsaDualPublished => {
                if let Some(ieee) = &self.ieee_identifier {
                    object.insert("ieee_identifier".to_string(), ieee.to_hash());
                }
            }
            MultiNumberedIdentifier => {
                if let Some(primary) = &self.primary_identifier {
                    object.insert("primary_identifier".to_string(), primary.to_hash());
                }
                if let Some(secondary) = &self.secondary_identifier {
                    object.insert("secondary_identifier".to_string(), secondary.to_hash());
                }
            }
            IecIeeeCopublished => {
                set_text(&mut object, "number", &self.number);
                set_strings(&mut object, "parts", &self.parts);
                set_strings(&mut object, "separators", &self.separators);
                if self.year_sep.as_deref() != Some("-") {
                    set_text(&mut object, "year_sep", &self.year_sep);
                }
                set_text(&mut object, "draft_info", &self.draft_info);
                set_text(&mut object, "iec_year", &self.iec_year);
                set_text(&mut object, "date_info", &self.date_info);
            }
        }
        if self.kind == ProjectDraftIdentifier && self.project_marker {
            object.insert("project_marker".to_string(), true.into());
        }
        if self.kind == JointDevelopment {
            if let Some(publishers) = &self.publishers {
                if !publishers.is_empty() {
                    object.insert(
                        "publishers".to_string(),
                        Value::Array(
                            publishers
                                .iter()
                                .map(|publisher| Value::String(publisher.clone()))
                                .collect(),
                        ),
                    );
                }
            }
            set_text(&mut object, "lead_party", &self.lead_party);
            set_text(&mut object, "iso_stage", &self.iso_stage);
            set_text(&mut object, "ieee_draft", &self.ieee_draft);
        }
        if self.kind == Aiee {
            set_text(&mut object, "date_separator", &self.date_separator);
            set_text(&mut object, "original_format", &self.original_format);
        }
        Value::Object(object)
    }

    /// Build from a canonical hash (the polymorphic `_type` dispatch).
    pub fn from_hash(hash: &Value) -> Result<Self, crate::error::Error> {
        let expanded = expand_hash(hash);
        Self::from_expanded(&expanded)
    }

    /// The from-hash construction over an already stage-expanded hash.
    fn from_expanded(hash: &Value) -> Result<Self, crate::error::Error> {
        use crate::error::Error;
        let tag = hash
            .get("_type")
            .and_then(Value::as_str)
            .ok_or_else(|| Error::InvalidHash {
                detail: "missing _type".to_string(),
            })?;
        let kind = IeeeKind::from_type_tag(tag).ok_or_else(|| Error::InvalidHash {
            detail: format!("_type is not an ieee tag: {tag}"),
        })?;
        let mut identifier = IeeeIdentifier::new(kind);
        if let Some(publisher) = hash.get("publisher").and_then(Value::as_str) {
            identifier.publisher = publisher.to_string();
        }
        if let Some(Value::Array(copublishers)) = hash.get("copublisher") {
            identifier.copublisher = copublishers
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect();
        }
        identifier.year = hash.get("year").and_then(Value::as_str).map(str::to_string);
        if let Some(type_word) = hash.get("type").and_then(Value::as_str) {
            identifier.type_word = Some(type_word.to_string());
        }
        identifier.draft_status = get_text(hash, "draft_status");
        if let Some(draft) = get_text(hash, "draft") {
            // The wire form carries no slash: re-parse so the render and
            // the draft object read the component form.
            identifier.draft = Some(match IeeeDraft::parse(&draft) {
                Some(parsed) => parsed.render(),
                None => draft,
            });
        }
        identifier.revision = get_text(hash, "revision");
        identifier.rev_sep = get_text(hash, "rev_sep");
        identifier.rev_bare = hash.get("rev_bare").and_then(Value::as_bool) == Some(true);
        identifier.edition = get_text(hash, "edition");
        identifier.month = get_text(hash, "month");
        identifier.day = get_text(hash, "day");
        identifier.redline = hash.get("redline").and_then(Value::as_bool) == Some(true);
        identifier.trademark = hash.get("trademark").and_then(Value::as_bool) == Some(true);
        identifier.month_glued = hash.get("month_glued").and_then(Value::as_bool) == Some(true);
        identifier.edition_month = get_text(hash, "edition_month");
        identifier.space_before_draft =
            hash.get("space_before_draft").and_then(Value::as_bool) == Some(true);
        if let Some(stage) = hash.get("typed_stage") {
            identifier.typed_stage = super::stages::typed_stage_from_wire(stage);
        }
        identifier.parenthetical_content = get_text(hash, "parenthetical_content");
        identifier.nickname = get_text(hash, "nickname");
        identifier.adoption = get_text(hash, "adoption");
        identifier.amendment_to = get_text(hash, "amendment_to");
        identifier.note = get_text(hash, "note");
        identifier.iso_identifier = get_text(hash, "iso_identifier");
        identifier.revision_of = get_text(hash, "revision_of");
        identifier.ashrae_number = get_text(hash, "ashrae_number");
        identifier.ashrae_year = get_text(hash, "ashrae_year");
        identifier.crossref = get_text(hash, "crossref");
        identifier.reaffirmed = get_text(hash, "reaffirmed");
        identifier.interpretation =
            hash.get("interpretation").and_then(Value::as_bool) == Some(true);
        if let Some(Value::Array(relationships)) = hash.get("relationships") {
            for relationship in relationships {
                identifier.relationships.push(IeeeRelationship {
                    relationship_type: relationship
                        .get("relationship_type")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string(),
                    related_ids: Vec::new(),
                    intermediate_amendments: Vec::new(),
                    approved_amendments: false,
                });
            }
        }
        identifier.number = get_text(hash, "number");
        identifier.prefix = get_text(hash, "prefix");
        if let Some(Value::Array(parts)) = hash.get("parts") {
            identifier.parts = parts
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect();
        }
        identifier.separator = get_text(hash, "separator");
        identifier.project_marker =
            hash.get("project_marker").and_then(Value::as_bool) == Some(true);
        if let Some(Value::Array(publishers)) = hash.get("publishers") {
            identifier.publishers = Some(
                publishers
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect(),
            );
        }
        identifier.lead_party = get_text(hash, "lead_party");
        identifier.iso_stage = get_text(hash, "iso_stage");
        identifier.ieee_draft = get_text(hash, "ieee_draft");
        identifier.date_separator = get_text(hash, "date_separator");
        identifier.original_format = get_text(hash, "original_format");
        identifier.variant = get_text(hash, "variant");
        identifier.registered = hash.get("registered").and_then(Value::as_bool) == Some(true);
        identifier.abbr_suffix = hash.get("abbr_suffix").and_then(Value::as_bool) == Some(true);
        identifier.abbr_suffix_registered =
            hash.get("abbr_suffix_registered").and_then(Value::as_bool) == Some(true);
        if let Some(Value::Array(separators)) = hash.get("separators") {
            identifier.separators = separators
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect();
        }
        if let Some(year_sep) = get_text(hash, "year_sep") {
            identifier.year_sep = Some(year_sep);
        }
        identifier.draft_info = get_text(hash, "draft_info");
        identifier.iec_year = get_text(hash, "iec_year");
        identifier.date_info = get_text(hash, "date_info");
        if let Some(base) = hash.get("base") {
            identifier.base = Some(Box::new(Self::from_expanded(base)?));
        }
        if let Some(first) = hash.get("first_identifier") {
            identifier.first_identifier = Some(Box::new(Self::from_expanded(first)?));
        }
        if let Some(second) = hash.get("second_identifier") {
            identifier.second_identifier = Some(Box::new(Self::from_expanded(second)?));
        }
        if let Some(primary) = hash.get("primary_identifier") {
            identifier.primary_identifier = Some(Box::new(Self::from_expanded(primary)?));
        }
        if let Some(secondary) = hash.get("secondary_identifier") {
            identifier.secondary_identifier = Some(Box::new(Self::from_expanded(secondary)?));
        }
        if let Some(ieee) = hash.get("ieee_identifier") {
            identifier.ieee_identifier = Some(Box::new(Self::from_expanded(ieee)?));
        }
        if let Some(Value::Array(adopted)) = hash.get("adopted_identifiers") {
            for entry in adopted {
                identifier
                    .adopted_identifiers
                    .push(AdoptedIdentifier::from_hash(&expand_hash(entry))?);
            }
        }
        if let Some(parenthetical) = hash.get("parenthetical_identifier") {
            identifier.parenthetical_identifier =
                Some(Box::new(Self::from_expanded(parenthetical)?));
        }
        Ok(identifier)
    }
}

/// The joint-development `/E-N` edition face (the Ruby `edition_face?`):
/// an edition ordinal (`2` or `2.0`), no month, and no IEEE draft.
fn joint_edition_face(id: &IeeeIdentifier) -> Option<&str> {
    static EDITION_FACE: std::sync::LazyLock<regex::Regex> =
        std::sync::LazyLock::new(|| crate::regex_cache::cached_regex(r"^\d+(?:\.0)?$"));
    let edition = id.edition.as_deref()?;
    if !EDITION_FACE.is_match(edition) {
        return None;
    }
    if id.month.is_some() || !id.ieee_draft.as_deref().unwrap_or("").is_empty() {
        return None;
    }
    Some(edition)
}

/// The `/E-N[-YYYY[-MM]]` suffix of the joint edition face (the Ruby
/// `edition_suffix`: the trailing `.0` drops from the printed ordinal).
fn joint_edition_suffix(
    edition: &str,
    date_year: Option<&str>,
    edition_month: Option<&str>,
) -> String {
    let mut suffix = format!("/E-{}", edition.strip_suffix(".0").unwrap_or(edition));
    if let Some(year) = date_year {
        suffix.push_str(&format!("-{year}"));
        if let Some(month) = edition_month {
            suffix.push_str(&format!("-{month}"));
        }
    }
    suffix
}

/// The registered (®) IEEE series: 802, 8802 and 2030.
const REGISTERED_SERIES: [&str; 3] = ["802", "8802", "2030"];
/// The ISO/IEC adoption of IEEE 802: ® on its number alone.
const ISO_ADOPTED_SERIES: &str = "8802";

/// Whether the document number carries the registered mark (®) rather than
/// ™ (mirror of `Pubid::Ieee.trademark_symbol_for`): the bare number
/// (leading `P` stripped) is in the fixed list, the code has no letter
/// series (`prefix` nil/empty/`P`), and — except for 8802 — the printed
/// publishers include IEEE. `publishers: None` skips the gate.
pub fn registered_series(
    number: Option<&str>,
    prefix: Option<&str>,
    publishers: Option<&[String]>,
) -> bool {
    if let Some(prefix) = prefix {
        if !prefix.is_empty() && prefix != "P" {
            return false;
        }
    }
    let bare = number
        .unwrap_or("")
        .strip_prefix('P')
        .unwrap_or(number.unwrap_or(""));
    if !REGISTERED_SERIES.contains(&bare) {
        return false;
    }
    if bare == ISO_ADOPTED_SERIES {
        return true;
    }
    let Some(publishers) = publishers else {
        return true;
    };
    publishers
        .iter()
        .any(|publisher| publisher.split('/').any(|token| token == "IEEE"))
}

/// The mark the fixed list gives a document number.
pub fn trademark_symbol_for(
    number: Option<&str>,
    prefix: Option<&str>,
    publishers: Option<&[String]>,
) -> String {
    if registered_series(number, prefix, publishers) {
        "®".to_string()
    } else {
        "™".to_string()
    }
}

/// The mark spliced at the end of the printed code proper (mirror of
/// `IecIeeeCopublished#marked_code`): some copublished references carry an
/// edition, a colon year, a stage word or a `- Redline` tail inside
/// number/parts rather than in dedicated attributes.
fn iec_ieee_code_end_index(code: &str) -> usize {
    let bytes = code.as_bytes();
    // Skip a leading stage word ("FDIS 60079-30-2", "CD2 P62704-5 ED1"):
    // `[A-Z]+\d*\s+` followed by `P?\d`.
    let mut start = 0usize;
    let mut i = 0usize;
    while i < bytes.len() && bytes[i].is_ascii_uppercase() {
        i += 1;
    }
    if i > 0 {
        let mut j = i;
        while j < bytes.len() && bytes[j].is_ascii_digit() {
            j += 1;
        }
        if j < bytes.len() && bytes[j].is_ascii_whitespace() {
            let mut k = j;
            while k < bytes.len() && bytes[k].is_ascii_whitespace() {
                k += 1;
            }
            let mut m = k;
            if m < bytes.len() && bytes[m] == b'P' {
                m += 1;
            }
            if m < bytes.len() && bytes[m].is_ascii_digit() {
                start = k;
            }
        }
    }
    let token_end = code[start..]
        .find(' ')
        .map(|offset| start + offset)
        .unwrap_or(code.len());
    let section = &code[start..token_end];
    static CODE_END: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        crate::regex_cache::cached_regex(r":\d{4}|[-.](?:19|20)\d{2}$|\(")
    });
    if let Some(found) = CODE_END.find(section) {
        start + found.start()
    } else {
        token_end
    }
}

fn iec_ieee_marked_code(code: &str, mark: &str) -> String {
    if mark.is_empty() {
        return code.to_string();
    }
    let at = iec_ieee_code_end_index(code);
    format!("{}{}{}", &code[..at], mark, &code[at..])
}

/// The NESC mark: picked from the identifier's own code (the year-first
/// forms print no code, and the year is never a document number).
fn nesc_trademark_symbol(id: &IeeeIdentifier) -> String {
    let code = id.code_obj();
    trademark_symbol_for(
        code.as_ref().map(|code| code.number.as_str()),
        code.as_ref().and_then(|code| code.prefix.as_deref()),
        Some(std::slice::from_ref(&id.publisher)),
    )
}

/// The shared renderer core (`renderIeeeBase`).
fn render_ieee_base(id: &IeeeIdentifier) -> String {
    let mut parts: Vec<String> = Vec::new();
    if !id.copublisher.is_empty() {
        let mut names = vec![id.publisher.clone()];
        names.extend(id.copublisher.iter().cloned());
        parts.push(names.join("/"));
    } else {
        parts.push(id.publisher.clone());
    }
    if let Some(status) = &id.draft_status {
        parts.push(status.clone());
    }
    let is_project_draft = id.kind == ProjectDraftIdentifier;
    // A project draft carries the word Draft whatever the lead publisher.
    let should_render_type =
        id.publisher.starts_with("IEEE") || id.publisher.starts_with("AIEE") || is_project_draft;
    let stage_obj = id.typed_stage.as_ref();
    // An ISO/IEC stage-token draft is its own draft marker: the
    // designator face it renders never takes the word Draft.
    let stage_draft = id
        .draft_object()
        .is_some_and(|draft| draft.iso_stage.is_some());
    let type_value = id.type_word.clone();
    let type_prints = type_value
        .as_deref()
        .is_some_and(|type_word| !type_word.trim().is_empty() && type_word != "P");
    let unapproved = id
        .draft_status
        .as_deref()
        .is_some_and(|status| status.to_lowercase().contains("unapproved"));
    if should_render_type
        && !stage_draft
        && !stage_obj.is_some_and(IeeeTypedStage::is_project)
        && (type_prints || is_project_draft)
        && !unapproved
    {
        let mut type_str = type_value.unwrap_or_else(|| "Draft".to_string());
        if let Some(stripped) = type_str.strip_prefix('P') {
            type_str = stripped.to_string();
        }
        // A draft carries the word Draft alone in every face.
        if id.draft.is_some() && id.draft_status.is_none() {
            type_str = "Draft".to_string();
        }
        if !type_str.trim().is_empty() {
            parts.push(type_str);
        }
    }

    let code = id.code_obj();
    let draft = id.draft_object();
    let iec_ieee_only = id.publisher == "IEC" && id.copublisher == vec!["IEEE".to_string()];
    static GLUED_MONTH: std::sync::LazyLock<regex::Regex> =
        std::sync::LazyLock::new(|| crate::regex_cache::cached_regex(r"^\d{1,2}$"));
    let glued_month = id
        .month
        .as_deref()
        .is_some_and(|month| GLUED_MONTH.is_match(month));
    static DASH_DATE: std::sync::LazyLock<regex::Regex> =
        std::sync::LazyLock::new(|| crate::regex_cache::cached_regex(r"-\d{4}-\d{2}$"));
    static COMMA_DATE: std::sync::LazyLock<regex::Regex> =
        std::sync::LazyLock::new(|| crate::regex_cache::cached_regex(r", ([A-Z][a-z]+) (\d{4})$"));
    static SPACE_YEAR: std::sync::LazyLock<regex::Regex> =
        std::sync::LazyLock::new(|| crate::regex_cache::cached_regex(r"^(D\d+) (\d{4})$"));
    if let Some(code) = &code {
        let mut result = code.render();
        let project_prints = (stage_obj.is_some_and(IeeeTypedStage::is_project)
            && should_render_type)
            || (is_project_draft && id.project_marker);
        if project_prints && !result.starts_with('P') {
            result = format!("P{result}");
        }
        // Trademark mark — right after the number and its parts, before
        // the year, the revision, the draft and every other suffix.
        if id.trademark {
            let mut publishers = vec![id.publisher.clone()];
            publishers.extend(id.copublisher.iter().cloned());
            result.push_str(&trademark_symbol_for(
                Some(&code.number),
                code.prefix.as_deref(),
                Some(&publishers),
            ));
        }
        // A base year dash-attaches to the code when nothing else carries
        // it: no edition, no identity-month date — and either no draft at
        // all, or a draft that carries its OWN date.
        let year_on_code = id.year.is_some()
            && id.edition.is_none()
            && (id.month.is_none() || glued_month)
            && (draft.is_none()
                || draft.as_ref().is_some_and(|draft| draft.year.is_some())
                || draft
                    .as_ref()
                    .and_then(|draft| DASH_DATE.find(&draft.version))
                    .is_some());
        if let Some(year) = &id.year {
            if year_on_code {
                result.push('-');
                result.push_str(year);
            }
        }
        if glued_month {
            if let Some(month) = &id.month {
                result.push('-');
                result.push_str(month);
            }
        }
        // The lettered revision keeps its printed separator.
        if let Some(revision) = &id.revision {
            result.push_str(id.rev_sep.as_deref().unwrap_or(""));
            result.push_str("Rev");
            result.push_str(revision);
        }
        if id.rev_bare {
            result.push_str(id.rev_sep.as_deref().unwrap_or(""));
            result.push_str("Rev");
        }
        if let Some(draft) = &draft {
            let mut printed = draft.render();
            if id.publisher == "IEEE" && id.draft_status.as_deref().unwrap_or("").is_empty() {
                printed = COMMA_DATE.replace(&printed, ", $1, $2").into_owned();
            }
            printed = SPACE_YEAR.replace(&printed, "$1-$2").into_owned();
            if id.space_before_draft {
                result.push(' ');
            }
            result.push_str(&printed);
        }
        if id.interpretation {
            result.push_str("/INT");
        }
        if let Some(number) = &id.ashrae_number {
            result.push_str(&format!("/ASHRAE Guideline {number}"));
            if let Some(year) = &id.ashrae_year {
                result.push('-');
                result.push_str(year);
            }
        }
        if let Some(crossref) = &id.crossref {
            result.push_str(crossref);
        }
        parts.push(result);
    } else if should_render_type && stage_obj.is_some_and(IeeeTypedStage::is_project) {
        parts.push("P".to_string());
    }

    if let Some(edition) = &id.edition {
        let mut edition_str = format!("Edition {edition}");
        if let Some(year) = &id.year {
            edition_str.push(' ');
            edition_str.push_str(year);
            if let Some(edition_month) = &id.edition_month {
                edition_str.push('-');
                edition_str.push_str(edition_month);
            }
        }
        parts.push(edition_str);
    }

    let mut result = parts.join(" ");

    let month_prints = id.month.is_some() && !glued_month && !iec_ieee_only;
    if month_prints {
        let month = id.month.as_deref().unwrap_or_default();
        result.push_str(&format!(", {month}"));
        if let Some(day) = &id.day {
            result.push_str(&format!(" {day}"));
        }
        if let (Some(year), None) = (&id.year, &id.edition) {
            result.push_str(&format!(" {year}"));
        }
    } else if let (Some(year), Some(draft)) = (&id.year, &draft) {
        if id.edition.is_none()
            && draft.year.is_none()
            && DASH_DATE.find(&draft.version).is_none()
            && !iec_ieee_only
        {
            // A year-only date trailing the draft keeps its comma form.
            result.push_str(&format!(", {year}"));
        }
    }

    let mut parentheticals: Vec<String> = Vec::new();
    if let Some(reaffirmed) = &id.reaffirmed {
        if !reaffirmed.trim().is_empty() {
            parentheticals.push(format!("(R{reaffirmed})"));
        }
    }
    if let Some(content) = &id.parenthetical_content {
        parentheticals.push(format!("({content})"));
    }
    if !parentheticals.is_empty() {
        result.push(' ');
        result.push_str(&parentheticals.join(" "));
    }
    if let Some(nickname) = &id.nickname {
        if !nickname.trim().is_empty() {
            result.push_str(&format!(" [{nickname}]"));
        }
    }
    if id.redline {
        result.push_str(" - Redline");
    }
    result
}

/// The `stage` scalar → `typed_stage` sub-hash expansion the from-hash
/// path runs first (`expandIeeeHash`).
fn expand_hash(hash: &Value) -> Value {
    match hash {
        Value::Object(object) => {
            let mut out = Map::new();
            for (key, value) in object {
                let expanded = expand_hash(value);
                out.insert(key.clone(), expanded);
            }
            if let Some(Value::String(stage)) = out.get("stage") {
                if let Some(record) = TYPED_STAGES.iter().find(|record| record.abbr[0] == stage) {
                    out.remove("stage");
                    out.insert(
                        "typed_stage".to_string(),
                        IeeeTypedStage::from_record(record).to_wire(),
                    );
                }
            }
            Value::Object(out)
        }
        Value::Array(items) => Value::Array(items.iter().map(expand_hash).collect()),
        other => other.clone(),
    }
}

fn push(parts: &mut Vec<String>, value: Option<String>) {
    if let Some(value) = value {
        parts.push(value);
    }
}

fn set_text(object: &mut Map<String, Value>, key: &str, value: &Option<String>) {
    // The canonicalizer drops an empty value alongside an absent one.
    if let Some(value) = value.as_deref().filter(|value| !value.is_empty()) {
        object.insert(key.to_string(), value.to_string().into());
    }
}

fn set_strings(object: &mut Map<String, Value>, key: &str, values: &[String]) {
    if !values.is_empty() {
        object.insert(
            key.to_string(),
            Value::Array(values.iter().map(|v| Value::String(v.clone())).collect()),
        );
    }
}

fn get_text(hash: &Value, key: &str) -> Option<String> {
    hash.get(key).and_then(Value::as_str).map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_kind_tags_round_trip() {
        for kind in [
            Standard,
            ProjectDraftIdentifier,
            JointDevelopment,
            IecIeeeCopublished,
            NescPreprint,
        ] {
            assert_eq!(IeeeKind::from_type_tag(kind.type_tag()), Some(kind));
        }
        assert!(IeeeKind::from_type_tag("pubid:ieee:nope").is_none());
    }

    #[test]
    fn the_defaults_match_the_class_table() {
        let standard = IeeeIdentifier::new(Standard);
        assert_eq!(standard.publisher, "IEEE");
        assert_eq!(standard.type_word.as_deref(), Some("Std"));
        let aiee = IeeeIdentifier::new(Aiee);
        assert_eq!(aiee.publisher, "AIEE");
        assert_eq!(aiee.type_word, None);
        let ire = IeeeIdentifier::new(Ire);
        assert_eq!(ire.publisher, "IRE");
    }

    #[test]
    fn a_collapsed_stage_expands_on_from_hash() {
        let hash = serde_json::json!({
            "_type": "pubid:ieee:standard",
            "number": "802",
            "parts": ["3"],
            "separator": ".",
            "year": "2022",
            "stage": "Std",
        });
        let identifier = IeeeIdentifier::from_hash(&hash).expect("from_hash");
        assert_eq!(
            identifier
                .typed_stage
                .as_ref()
                .map(|s| s.canonical_abbr().to_string()),
            Some("Std".to_string())
        );
        assert_eq!(identifier.to_hash(), hash);
    }
}
