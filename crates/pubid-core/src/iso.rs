//! The iso flavor: the International Organization for Standardization's
//! designations — the 18-document-type surface the pubid gem's
//! `Pubid::Iso` carries (`lib/pubid/iso/`), from the published
//! International Standard through the draft ladder, the supplements,
//! the consolidated chains, the directive documents and the joint
//! copublished faces.
//!
//! ```text
//! ISO 9001:2015                       published International Standard
//! ISO/IEC 27001:2022                  copublished (IEC beside ISO)
//! ISO/IEC/IEEE 88002-3:2021           three-body copublication
//! IEC 80601-2-60:2019(en,fr)          another publisher's number, languages
//! ISO/CD 14065.2:2018                 committee draft with a stage iteration
//! ISO/ASTM AWI 52932                  approved work item (stage 10.99)
//! ISO/PRF 10140-4                     proof stage (the `Fpr` NSB prefix)
//! ISO/TR 16401-2                      technical report
//! ISO/TS 10303-1751:2014              technical specification
//! ISO/PAS 14018, ISO/TTA 1:1994(en)   PAS / technology trends assessment
//! ISO/DATA 1:1978                     the data series
//! ISO Guide 73:2009(fr)               guide (space separator, long face)
//! ISO/CEI Guide 37:1995               the French copublisher spelling
//! ISO/R 105-1:1959                    the legacy recommendation series
//! IWA 14-1:2013, AWI IWA 36           workshop agreements (no publisher)
//! ISO 9001:2015/Amd 1:2020            amendment over its base
//! ISO/IEC 10646-1:1993/Amd.1:1995/Cor.1:1996(fr)   a supplement chain
//! ISO 19110:2005/PDAM 1               ballot-stage amendment (the historic
//!                                     TYPE-first face decodes to this)
//! ISO/IEC DIR 1, ISO/IEC DIR 2 IEC:2022   the directives, their parts
//! ISO/IEC Directives, Part 1 -- Consolidated ISO Supplement
//!                                     the directives supplement (ISO SUP)
//! ISO/IEC DIR 1:2022 + IEC SUP:2022   the bundled `+` face
//! ISO/TC 184/SC 4/WG 3 N 123          committee documents
//! ISO 16634:--                        the undated reference
//! ISO 9001:2015 (all parts)           the all-parts wrapper
//! ```
//!
//! The typed stage is the single source of truth for the stage AND the
//! document type (the gem's `Pubid::Components::TypedStage`): the
//! registry is [`stages::ISO_TYPED_STAGES`], 129 rows over 17 type keys,
//! carrying the per-stage wire `code` (the hash's `stage` key), the
//! lifecycle phase, the harmonized stage codes (the URN's `stage-XX.XX`
//! slot) and the three human faces (`abbr` — the first is canonical —
//! plus the `short_abbr` / `long_abbr` overrides: `AMD` vs `Amd`). The
//! parsed spelling decides long vs short, exactly as the reference's
//! `detect_stage_format_long`.
//!
//! The artifact is the contract: parse runs through the vendored
//! pubid-grammar envelope (`artifacts/iso.json`, byte-copied at the
//! pinned `grammar_ref` — see `/pins.yaml`), whose flat capture wire
//! this module re-nests
//! into the builder's tree the way pubid-ts's iso delta does
//! (`src/flavors/iso/implementation.ts`, the engine mirror): the
//! position-scoped supplement layers (`supp_`, `supp2_`, `supp3_`, the
//! `isor_supp_` ISO/R face) peel into `base` wrappers — the LAST layer is
//! the outermost identifier, so `/Amd 1:2007/Cor 1:2008` builds Cor over
//! Amd over the base — the bundle stamps (`bs1_`..`bs3_`) into
//! `base_document` + `supplements`, and the directives supplement
//! (`dsupp_*`) into the layer over the DIR base. The input peels the
//! reference applies before the grammar (the Cyrillic head table, the
//! `DIS Amd` → `DAM` update-code table, the `/DAD n` addendum face) are
//! ported verbatim.
//!
//! The document graph (pubid#806) rides the additive `relations` key: an
//! amendment states an `amends` edge toward its base, a corrigendum
//! states none, and the edge is equality-ignored — the mirror
//! [`crate::relation`] carries the law.
//!
//! The URN is RFC 5141's `urn:iso:std:` positional scheme (plus the
//! `urn:iso:doc:` namespace the directives and committee documents
//! live under):
//!
//! ```text
//! urn:iso:std:{originator}[:{type}]:{number}[:-{part}[-{subpart}]]
//!     [:stage-XX.XX[.vN]][:ed-N][:{languages}][:ser]
//! urn:iso:std:{base}[:{supp-stage}]:{amd|cor|sup|add}:{n}[:{year}]:v{N}[.{iter}]
//! urn:iso:doc:{originators}[:{subgroup}]:dir[:{number}[:{part}][:{year}]]
//! urn:iso:doc:{originator}[:tc-{n}][:sc-{n}][:wg-{n}]:{number}
//! ```
//!
//! URN *ingestion* (the gem's `Pubid::Iso::UrnParser`) is not ported
//! yet: the printed faces are the corpus's parse inputs, and the URN
//! grammar stays with the reference until a round needs the lane (the
//! emitted URNs are the corpus-gated contract).

use serde_json::{Map, Value};

use crate::artifact::iso_artifact;
use crate::error::{Error, Result};
use crate::relation::Relation;

pub mod stages;

use stages::{IsoTypedStage, ISO_TYPED_STAGES};

/// The lookup: an abbreviation (any accepted spelling, case-insensitive)
/// -> its typed stage. First match in registry order, like the gem's
/// `Pubid::Iso.locate_stage`.
pub fn locate_stage(abbr: &str) -> Option<&'static IsoTypedStage> {
    let needle = abbr.trim().to_uppercase();
    ISO_TYPED_STAGES
        .iter()
        .find(|stage| stage.abbr.iter().any(|a| a.to_uppercase() == needle))
}

/// The lookup: a per-typed-stage `code` -> its typed stage, resolving
/// inside `type_key` first (the gem's `stage_from_kv` consults the
/// class's own `TYPED_STAGES` before the flavor-wide table — three codes
/// are shared across families: `published`, `pubguide`, `pwiis`).
fn locate_stage_by_code(code: &str, type_key: &str) -> Option<&'static IsoTypedStage> {
    ISO_TYPED_STAGES
        .iter()
        .find(|stage| stage.code == code && stage.type_key == type_key)
        .or_else(|| ISO_TYPED_STAGES.iter().find(|stage| stage.code == code))
}

/// The class's published typed stage (the default an omitted `stage`
/// key reconstructs), or `None` for the types with no stages.
fn published_stage(type_key: &str) -> Option<&'static IsoTypedStage> {
    ISO_TYPED_STAGES
        .iter()
        .find(|stage| stage.type_key == type_key && stage.stage_code == "published")
}

/// What concrete ISO class an identifier belongs to (`Pubid::Iso::
/// Identifiers::*` in the reference; the `_type` tags are the gem's
/// `ISO_TYPE_MAP` spellings).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IsoKind {
    /// International Standard (`ISO 9001:2015`).
    InternationalStandard,
    /// International Standardized Profile (`ISO/IEC ISP 10611-3:2003`).
    InternationalStandardizedProfile,
    /// International Workshop Agreement (`IWA 14-1:2013`).
    InternationalWorkshopAgreement,
    /// Technical Report (`ISO/TR 16401-2`).
    TechnicalReport,
    /// Technical Specification (`ISO/TS 10303-1751:2014`).
    TechnicalSpecification,
    /// Publicly Available Specification (`ISO/PAS 14018`).
    Pas,
    /// Guide (`ISO Guide 73:2009`).
    Guide,
    /// The legacy recommendation series (`ISO/R 105-1:1959`).
    Recommendation,
    /// Amendment (`/Amd 1:2020`).
    Amendment,
    /// Corrigendum (`/Cor 1:2018`).
    Corrigendum,
    /// Supplement (`/Suppl 1`).
    Supplement,
    /// Addendum (`/Add 1`; the `/DAD n` face decodes here).
    Addendum,
    /// Extract (`/Ext 1`).
    Extract,
    /// The data series (`ISO/DATA 1:1978`).
    Data,
    /// Technology Trends Assessment (`ISO/TTA 1:1994`).
    TechnologyTrendsAssessments,
    /// The ISO/IEC directives (`ISO/IEC DIR 1`, `... JTC 1 DIR`).
    Directives,
    /// A supplement to the directives (`ISO/IEC DIR 1 IEC SUP`).
    DirectivesSupplement,
    /// A committee document (`ISO/TC 184/SC 4 N 789`).
    TcDocument,
    /// The bundled `+` face (`ISO/IEC DIR 1:2022 + IEC SUP:2022`).
    BundledIdentifier,
    /// The consolidated amendment (`ISO 23233:2016+AMD1:2017`; the
    /// reseller prints `+A1:2017`), pubid#918: members in `identifiers`,
    /// the `consolidates` edge toward the base.
    ConsolidatedIdentifier,
}

use IsoKind::*;

impl IsoKind {
    /// The shared `_type` prefix every iso tag carries (the router's
    /// dispatch arm matches on it).
    pub const KIND_PREFIX: &'static str = "pubid:iso:";

    /// The polymorphic `_type` tag carried in the canonical hash.
    pub fn type_tag(self) -> &'static str {
        match self {
            InternationalStandard => "pubid:iso:international-standard",
            InternationalStandardizedProfile => "pubid:iso:international-standardized-profile",
            InternationalWorkshopAgreement => "pubid:iso:international-workshop-agreement",
            TechnicalReport => "pubid:iso:technical-report",
            TechnicalSpecification => "pubid:iso:technical-specification",
            Pas => "pubid:iso:pas",
            Guide => "pubid:iso:guide",
            Recommendation => "pubid:iso:recommendation",
            Amendment => "pubid:iso:amendment",
            Corrigendum => "pubid:iso:corrigendum",
            Supplement => "pubid:iso:supplement",
            Addendum => "pubid:iso:addendum",
            Extract => "pubid:iso:extract",
            Data => "pubid:iso:data",
            TechnologyTrendsAssessments => "pubid:iso:technology-trends-assessments",
            Directives => "pubid:iso:directives",
            DirectivesSupplement => "pubid:iso:directives-supplement",
            TcDocument => "pubid:iso:tc-document",
            BundledIdentifier => "pubid:iso:bundled-identifier",
            ConsolidatedIdentifier => "pubid:iso:consolidated-identifier",
        }
    }

    /// The tag -> kind dispatch (`from_hash`).
    fn from_type_tag(tag: &str) -> Option<Self> {
        [
            InternationalStandard,
            InternationalStandardizedProfile,
            InternationalWorkshopAgreement,
            TechnicalReport,
            TechnicalSpecification,
            Pas,
            Guide,
            Recommendation,
            Amendment,
            Corrigendum,
            Supplement,
            Addendum,
            Extract,
            Data,
            TechnologyTrendsAssessments,
            Directives,
            DirectivesSupplement,
            TcDocument,
            BundledIdentifier,
            ConsolidatedIdentifier,
        ]
        .into_iter()
        .find(|kind| kind.type_tag() == tag)
    }

    /// The class's type key — the URN's type component, the typed-stage
    /// family and the builder's dispatch key (`{ key: :is }` on the
    /// reference's `self.type`).
    pub fn type_key(self) -> &'static str {
        match self {
            InternationalStandard => "is",
            InternationalStandardizedProfile => "isp",
            InternationalWorkshopAgreement => "iwa",
            TechnicalReport => "tr",
            TechnicalSpecification => "ts",
            Pas => "pas",
            Guide => "guide",
            Recommendation => "rec",
            Amendment => "amd",
            Corrigendum => "cor",
            Supplement => "suppl",
            Addendum => "add",
            Extract => "ext",
            Data => "data",
            TechnologyTrendsAssessments => "tta",
            Directives => "dir",
            DirectivesSupplement => "dir-sup",
            TcDocument => "tc",
            BundledIdentifier => "bundled",
            ConsolidatedIdentifier => "consolidated",
        }
    }

    /// The type-key -> kind dispatch (the builder's `locate_type`).
    fn from_type_key(key: &str) -> Option<Self> {
        [
            InternationalStandard,
            InternationalStandardizedProfile,
            InternationalWorkshopAgreement,
            TechnicalReport,
            TechnicalSpecification,
            Pas,
            Guide,
            Recommendation,
            Amendment,
            Corrigendum,
            Supplement,
            Addendum,
            Extract,
            Data,
            TechnologyTrendsAssessments,
        ]
        .into_iter()
        .find(|kind| kind.type_key() == key)
    }

    /// The supplement classes: an amendment, corrigendum, supplement,
    /// addendum or extract layers over a `base` document and renders
    /// behind it (`BASE/Amd 1:2020`).
    fn is_supplement(self) -> bool {
        matches!(
            self,
            Amendment | Corrigendum | Supplement | Addendum | Extract
        )
    }
}

// ---------------------------------------------------------------------------
// The components
// ---------------------------------------------------------------------------

/// The runtime typed-stage state: the registry entry plus the spelling
/// the input carried (the human face's long/short discriminator). The
/// canonical abbreviation when the stage came off the wire.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypedStageState {
    /// The registry row.
    pub entry: &'static IsoTypedStage,
    /// The parsed spelling (`Amd` vs `AMD`, `Cor.` vs `COR`), or the
    /// canonical abbreviation when no surface form exists.
    pub original_abbr: Option<String>,
}

impl TypedStageState {
    /// The state a bound `type_with_stage` token resolves to.
    fn from_token(token: &str) -> Option<Self> {
        let entry = locate_stage(token)?;
        Some(Self {
            entry,
            original_abbr: Some(token.to_string()),
        })
    }

    /// `TypedStage#abbreviation`: the long or the short override when
    /// the format asks for one, else the canonical `abbr[0]`.
    fn abbr(&self, format_long: bool) -> &'static str {
        let entry = self.entry;
        if format_long {
            if let Some(long) = entry.long_abbr {
                return long;
            }
        } else if let Some(short) = entry.short_abbr {
            return short;
        }
        entry.abbr.first().copied().unwrap_or("")
    }

    /// The reference's `detect_stage_format_long`: the parsed spelling
    /// picks the long face (either direction of the prefix relation —
    /// `Am` is the ruled alias of `Amd` — and any `Directives` spelling).
    fn format_long(&self) -> bool {
        let Some(long) = self.entry.long_abbr else {
            return false;
        };
        let Some(original) = &self.original_abbr else {
            return false;
        };
        if original.starts_with(long) || long.starts_with(original.as_str()) {
            return true;
        }
        original.contains("Directives")
    }
}

/// The publication date (`Components::Date`): human `YYYY[-MM[-DD]]`,
/// `--` undated, the year in the URN.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IsoDate {
    /// The publication year.
    pub year: Option<String>,
    /// The month, when the face carries one.
    pub month: Option<String>,
    /// The day, when the face carries one.
    pub day: Option<String>,
    /// The undated reference (`ISO 16634:--`).
    pub undated: bool,
}

impl IsoDate {
    fn year(year: impl Into<String>) -> Self {
        Self {
            year: Some(year.into()),
            month: None,
            day: None,
            undated: false,
        }
    }

    fn undated() -> Self {
        Self {
            undated: true,
            ..Self::default()
        }
    }

    /// Whether the date says anything (an undated marker counts).
    fn present(&self) -> bool {
        if self.undated {
            return true;
        }
        self.year.as_deref().is_some_and(|year| !year.is_empty())
    }

    /// The human face: `--`, the year, or `year-MM[-DD]` (the month and
    /// the day zero-padded, as the reference's `pad2`).
    fn render(&self) -> String {
        if self.undated && self.year.as_deref().unwrap_or("").is_empty() {
            return "--".to_string();
        }
        if !self.present() {
            return String::new();
        }
        let Some(year) = &self.year else {
            return String::new();
        };
        let Some(month) = &self.month else {
            return year.clone();
        };
        let mut result = format!("{year}-{}", pad2(month));
        if let Some(day) = &self.day {
            result.push_str(&format!("-{}", pad2(day)));
        }
        result
    }

    /// The URN's year slot: the year only, absent on an undated date.
    fn urn_year(&self) -> Option<&str> {
        if !self.present() || self.undated {
            return None;
        }
        self.year.as_deref()
    }
}

fn pad2(value: &str) -> String {
    if value.len() == 1 {
        format!("0{value}")
    } else {
        value.to_string()
    }
}

/// A language of the document (`Components::Language`): the canonical
/// code plus the spelling the face carried (`(E)` is `en`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IsoLanguage {
    /// The ISO 639 code (`en`, `fr`, `ru`; `other` for the catch-all).
    pub code: String,
    /// The printed spelling (`E`, `F`, `R` for the single-letter faces).
    pub original_code: Option<String>,
}

impl IsoLanguage {
    /// The single-letter language codes (`Language::CHAR_MAP`).
    const CHAR_MAP: &'static [(&'static str, &'static str)] = &[
        ("R", "ru"),
        ("F", "fr"),
        ("E", "en"),
        ("A", "ar"),
        ("S", "es"),
        ("D", "de"),
    ];

    /// Build from a printed token: a single letter maps through the
    /// table (falling back to its lowercase), anything else is its own
    /// code.
    fn from_token(token: &str) -> Self {
        let code = if token.chars().count() == 1 {
            Self::CHAR_MAP
                .iter()
                .find(|(letter, _)| *letter == token)
                .map(|(_, code)| (*code).to_string())
                .unwrap_or_else(|| token.to_lowercase())
        } else {
            token.to_string()
        };
        Self {
            code,
            original_code: Some(token.to_string()),
        }
    }
}

/// The ISO edition: its number plus the spelling the face carried
/// (`Ed.2`, `Edition 13`) — the render is the spelling.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IsoEdition {
    /// The edition number.
    pub number: Option<String>,
    /// The printed spelling, rendered verbatim.
    pub original_text: Option<String>,
}

impl IsoEdition {
    /// Build from the bound `edition` capture: the number is the first
    /// digit run, the spelling the whole capture.
    fn from_capture(text: &str) -> Self {
        let number = digits_run(text);
        Self {
            number,
            original_text: Some(text.to_string()),
        }
    }
}

/// The first run of ASCII digits in `text`, if any.
fn digits_run(text: &str) -> Option<String> {
    let mut digits = String::new();
    for character in text.chars() {
        if character.is_ascii_digit() {
            digits.push(character);
        } else if !digits.is_empty() {
            break;
        }
    }
    if digits.is_empty() {
        None
    } else {
        Some(digits)
    }
}

/// The publishing bodies (`Pubid::Iso::Components::Publisher`): the
/// primary plus the copublishers, rendered `ISO/IEC/IEEE`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IsoPublisher {
    /// The primary body (`ISO` unless the face names another).
    pub publisher: String,
    /// The other bodies, in printed order.
    pub copublisher: Vec<String>,
}

impl IsoPublisher {
    /// The class default: ISO alone (the IWA leaf's default is `None`,
    /// so it never materializes one).
    fn default_publisher() -> Self {
        Self {
            publisher: "ISO".to_string(),
            copublisher: Vec::new(),
        }
    }

    /// The printed form (`ISO`, `ISO/IEC`, `ISO/IEC/IEEE`).
    fn render(&self) -> String {
        let mut result = self.publisher.clone();
        for copublisher in &self.copublisher {
            result.push('/');
            result.push_str(copublisher);
        }
        result
    }
}

// ---------------------------------------------------------------------------
// The identifier
// ---------------------------------------------------------------------------

/// An ISO identifier: one document of the 19-class surface, with its
/// typed stage, its designation, its date, and — on the supplement,
/// directives-supplement and bundled classes — the documents it layers
/// over.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IsoIdentifier {
    /// The concrete class (drives `_type`, the render, the URN layout).
    pub kind: IsoKind,
    /// The typed stage — the single source of truth for the stage and
    /// the document type; the class's published stage when the wire
    /// carries none.
    pub typed_stage: Option<TypedStageState>,
    /// The document number (`9001`; a directives part token `IEC` rides
    /// `part`).
    pub number: Option<String>,
    /// The part (`-1`).
    pub part: Option<String>,
    /// The subpart (`-60`).
    pub subpart: Option<String>,
    /// The stage iteration (`.2`).
    pub stage_iteration: Option<String>,
    /// The publication date (or the undated marker).
    pub date: Option<IsoDate>,
    /// The edition face.
    pub edition: Option<IsoEdition>,
    /// The languages the face carries.
    pub languages: Vec<IsoLanguage>,
    /// The all-parts wrapper (`ISO 9001:2015 (all parts)`).
    pub all_parts: bool,
    /// The publishing bodies; `None` on an unpublishered face (IWA).
    pub publisher: Option<IsoPublisher>,
    /// The document-graph edges: the amendment's `amends` toward its
    /// base, restored verbatim off the wire.
    pub relations: Vec<Relation>,
    /// The document this one supplements (the supplement classes and the
    /// directives supplement).
    pub base: Option<Box<IsoIdentifier>>,
    /// The RFC 5141 `<supplversion>` of a supplement.
    pub supplement_version: Option<String>,
    /// The directives' subgroup (`JTC 1`).
    pub subgroup: Option<String>,
    /// The directives supplement's own body (`IEC`, `ISO`, `JTC 1`).
    pub supplement_publisher: Option<String>,
    /// The committee type (`TC`, `JTC`, `SC`).
    pub tc_type: Option<String>,
    /// The committee number.
    pub tc_number: Option<String>,
    /// The subcommittee type (`SC`, `SC/QC`).
    pub sc_type: Option<String>,
    /// The subcommittee number.
    pub sc_number: Option<String>,
    /// The working-group type (`WG`).
    pub wg_type: Option<String>,
    /// The working-group number.
    pub wg_number: Option<String>,
    /// The bundled face's base document.
    pub base_document: Option<Box<IsoIdentifier>>,
    /// The bundled face's members.
    pub supplements: Vec<IsoIdentifier>,
    /// The printed reaffirmation marker `(Rnn)` (`ISO 1628-5:1998 (R07)`):
    /// the digits kept verbatim, rendered after the date and before the
    /// edition (pubid#918; the BSI precedence).
    pub reaffirmation_year: Option<String>,
    /// The consolidated face's members: the base document first, then the
    /// amendment / corrigendum layers (`ISO 23233:2016+AMD1:2017`).
    pub identifiers: Vec<IsoIdentifier>,
}

/// An empty identifier of the class — every attribute at its default.
impl IsoIdentifier {
    fn empty(kind: IsoKind) -> Self {
        Self {
            kind,
            typed_stage: None,
            number: None,
            part: None,
            subpart: None,
            stage_iteration: None,
            date: None,
            edition: None,
            languages: Vec::new(),
            all_parts: false,
            publisher: None,
            relations: Vec::new(),
            base: None,
            supplement_version: None,
            subgroup: None,
            supplement_publisher: None,
            tc_type: None,
            tc_number: None,
            sc_type: None,
            sc_number: None,
            wg_type: None,
            wg_number: None,
            base_document: None,
            supplements: Vec::new(),
            reaffirmation_year: None,
            identifiers: Vec::new(),
        }
    }

    /// The artifact entry the grammar exposes.
    pub const ENTRY: &'static str = "identifier";
}

// ---------------------------------------------------------------------------
// Parse
// ---------------------------------------------------------------------------

/// The input peels the reference applies before the grammar
/// (`lib/pubid/iso/normalizer.rb`): the spelled-out line table, then the
/// patterned update codes (the Ruby table keys the supplement-position
/// patterns with a `//` prefix marking "after the first /").
const UPDATE_CODE_LINES: &[(&str, &str)] = &[
    ("ISO/R 657/IV", "ISO/R 657-4:1969"),
    (
        "ISO/IEC/IEEE 8802-22.2:2015/Amd.2:2017(E)",
        "ISO/IEC/IEEE 8802-22:2015/Amd.2:2017(E)",
    ),
    ("ISO/TR 17716.2", "ISO/TR 17716"),
    ("ISO/TR 17716.2(E)", "ISO/TR 17716(E)"),
];

/// The patterned update codes: `(head pattern, head replacement, tail
/// pattern, tail replacement)`, applied to the head before the first
/// space-delimited stage token and to the rest of the line.
const UPDATE_CODE_PATTERNS: &[(&str, &str)] = &[
    ("DIS TR ", "DTR "),
    ("DIS TS ", "DTS "),
    ("DIS PAS ", "DPAS "),
    ("DIS ISP ", "DISP "),
    ("FDIS TR ", "FDTR "),
    ("FDIS TS ", "FDTS "),
    ("FDIS PAS ", "FDPAS "),
    ("FDIS ISP ", "FDISP "),
    ("DIS Amd ", "DAM "),
    ("FDIS Amd ", "FDAM "),
    ("DIS Cor ", "DCOR "),
    ("FDIS Cor ", "FDCOR "),
    ("DIS Suppl ", "DSuppl "),
    ("DIS Add ", "DAD "),
];

/// The Cyrillic head table (`ИСО` -> `ISO`, `Руководства` -> `GUIDE`),
/// longest first so `Руководства` wins over `Руководство`.
const CYRILLIC_MAP: &[(&str, &str)] = &[
    ("Руководства", "GUIDE"),
    ("Руководство", "GUIDE"),
    ("ИСО/МЭК", "ISO/IEC"),
    ("ИСО/ОПМС", "ISO/FDIS"),
    ("ИСО/ПМС", "ISO/DIS"),
    ("ИСО/ТО", "ISO/TR"),
    ("ИСО/ТС", "ISO/TS"),
    ("ИСО", "ISO"),
    ("МЭК", "IEC"),
    ("ТО", "TR"),
    ("ТС", "TS"),
    ("ОПМС", "FDIS"),
    ("ПМС", "DIS"),
];

/// Whether the input carries a Cyrillic letter (the table applies).
fn has_cyrillic(input: &str) -> bool {
    input
        .chars()
        .any(|character| ('\u{0410}'..='\u{044F}').contains(&character))
}

/// `Normalizer#normalize_cyrillic`: strip the trailing `# comment`, then
/// substitute the head table.
fn normalize_cyrillic(input: &str) -> String {
    if !has_cyrillic(input) {
        return input.to_string();
    }
    let stripped = match input.find('#') {
        Some(position) => input[..position].trim_end(),
        None => input,
    };
    let mut normalized = stripped.to_string();
    for (from, to) in CYRILLIC_MAP {
        normalized = normalized.replace(from, to);
    }
    normalized.trim().to_string()
}

/// `Normalizer#apply_update_codes`: the spelled-out lines, then the
/// patterned rewrites (`ISO DIS TR …` -> `ISO DTR …`).
fn apply_update_codes(input: &str) -> String {
    if let Some((_, line)) = UPDATE_CODE_LINES.iter().find(|(from, _)| *from == input) {
        return (*line).to_string();
    }
    let mut out = input.to_string();
    for (from, to) in UPDATE_CODE_PATTERNS {
        if out.contains(from) {
            out = out.replace(from, to);
        }
    }
    out
}

/// The parsed designation of a `number_with_part` capture.
struct ParsedNumber {
    number: Option<String>,
    part: Option<String>,
    subpart: Option<String>,
    /// A 4-digit `1900..=2099` segment in the part slot is a legacy
    /// year, not a part (`Builder#parse_number_with_part`).
    date: Option<IsoDate>,
}

/// `Builder#parse_number_with_part`: em/en dashes, slashes and spaces
/// normalize to `-`, then `number[-part[-subpart]]`.
fn parse_number_with_part(raw: Option<&str>) -> ParsedNumber {
    let Some(raw) = raw else {
        return ParsedNumber {
            number: None,
            part: None,
            subpart: None,
            date: None,
        };
    };
    let value: String = raw
        .chars()
        .map(|character| match character {
            '\u{2010}' | '\u{2011}' | '/' | ' ' => '-',
            other => other,
        })
        .collect();
    let segments: Vec<&str> = value.split('-').filter(|seg| !seg.is_empty()).collect();
    let mut segments = segments.into_iter();
    let number = segments.next().map(str::to_string);
    let mut part = segments.next().map(str::to_string);
    let rest: Vec<String> = segments.map(str::to_string).collect();
    let subpart = (!rest.is_empty()).then(|| rest.join("-"));
    let mut date = None;
    if let Some(candidate) = &part {
        if rest.is_empty()
            && candidate.len() == 4
            && candidate
                .chars()
                .all(|character| character.is_ascii_digit())
            && matches!(candidate.parse::<u16>(), Ok(1900..=2099))
        {
            date = Some(IsoDate::year(candidate.clone()));
            part = None;
        }
    }
    ParsedNumber {
        number,
        part,
        subpart,
        date,
    }
}

/// The builder tree: a nested object of capture values, the shape the
/// reference's builder reads after the flat-wire adapter re-nests it.
type Tree = Map<String, Value>;

/// The re-nested value of a wire node: a plain capture string, or the
/// joined text of an array.
fn tree_str(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => (!text.is_empty()).then(|| text.clone()),
        Value::Object(map) => map
            .get("value")
            .and_then(Value::as_str)
            .filter(|text| !text.is_empty())
            .map(str::to_string),
        Value::Array(items) => {
            let joined: String = items
                .iter()
                .filter_map(|item| item.as_str())
                .collect::<Vec<&str>>()
                .join("");
            (!joined.is_empty()).then_some(joined)
        }
        _ => None,
    }
}

/// An optional non-empty string member of a tree node.
fn node_str(node: &Tree, key: &str) -> Option<String> {
    node.get(key).and_then(tree_str)
}

/// Whether the tree node carries a non-empty member (the grammar matched
/// that branch).
fn node_has(node: &Tree, key: &str) -> bool {
    match node.get(key) {
        None | Some(Value::Null) => false,
        Some(Value::String(text)) => !text.is_empty(),
        Some(_) => true,
    }
}

/// The position-scoped layer prefixes the adapter peels into `base`
/// wrappers.
const LAYER_PREFIXES: &[&str] = &["supp3_", "supp2_", "supp_", "isor_supp_"];

/// One supplement layer's field pairs: the builder-tree name and its
/// position-scoped wire name.
const LAYER_FIELDS: &[(&str, &str)] = &[
    ("type_with_stage", "type_with_stage"),
    ("number_with_part", "number_with_part"),
    ("number", "number"),
    ("stage_iteration", "stage_iteration"),
    ("date", "date"),
    ("undated_marker", "undated_marker"),
    ("edition", "edition"),
    ("languages", "languages"),
    ("all_parts", "all_parts"),
];

/// The directives-supplement layer's field pairs.
const DSUPP_FIELDS: &[(&str, &str)] = &[
    ("type_with_stage", "dsupp_type_with_stage"),
    ("publisher", "dsupp_publisher"),
    ("date", "dsupp_date"),
    ("undated_marker", "dsupp_undated_marker"),
    ("edition", "dsupp_edition"),
    ("languages", "dsupp_languages"),
    ("all_parts", "dsupp_all_parts"),
];

/// Peel one supplement layer off the flat wire.
fn supplement_layer(wire: &Tree, prefix: &str) -> Option<Tree> {
    let mut layer = Tree::new();
    for (to, from) in LAYER_FIELDS {
        let key = format!("{prefix}{from}");
        if let Some(value) = node_str(wire, &key) {
            layer.insert((*to).to_string(), Value::String(value));
        }
    }
    (!layer.is_empty()).then_some(layer)
}

/// The flat-wire adapter (pubid-ts `artifactWireToTree`): re-nest the
/// artifact's position-scoped captures into the builder's tree. The
/// supplement layers peel into `base` wrappers — the LAST layer is the
/// outermost identifier, so `/Amd 1:2007/Cor 1:2008` builds Cor over Amd
/// over the base — the bundle stamps into `base_document` +
/// `supplements`, and the directives supplement into the layer over the
/// DIR base. Everything else passes through verbatim.
fn wire_to_tree(wire: &Tree) -> Tree {
    let mut bare = Tree::new();
    for (key, value) in wire {
        // `publisher_name` is the preprocess mirror (the lookup table
        // behind the publisher tokens); the builder never reads it.
        if key == "publisher_name" {
            continue;
        }
        if LAYER_PREFIXES.iter().any(|prefix| key.starts_with(prefix)) {
            continue;
        }
        if key.starts_with("dsupp_")
            || key.starts_with("bs1_")
            || key.starts_with("bs2_")
            || key.starts_with("bs3_")
            || key.starts_with("idf_")
        {
            continue;
        }
        bare.insert(key.clone(), value.clone());
    }

    // The flat copublisher span ("/IEC/IEEE") splits into the
    // {copublisher} entries the builder reads; an empty match drops.
    if let Some(copublishers) = bare.get("copublishers").cloned() {
        match tree_str(&copublishers) {
            Some(span) => {
                let entries: Vec<Value> = span
                    .split('/')
                    .filter(|token| !token.is_empty())
                    .map(|token| {
                        Value::Object(
                            [(
                                String::from("copublisher"),
                                Value::String(token.to_string()),
                            )]
                            .into_iter()
                            .collect(),
                        )
                    })
                    .collect();
                bare.insert("copublishers".to_string(), Value::Array(entries));
            }
            None => {
                bare.remove("copublishers");
            }
        }
    }

    // The bundled members (" + " faces) ride bs1_/bs2_/bs3_: the base
    // document keeps the plain names, each stamp builds its own
    // supplement tree.
    let mut stamps: Vec<Tree> = Vec::new();
    for index in 1..=3 {
        let Some(publisher) = node_str(wire, &format!("bs{index}_publisher")) else {
            break;
        };
        let mut stamp = Tree::new();
        stamp.insert("publisher".to_string(), Value::String(publisher));
        if let Some(token) = node_str(wire, &format!("bs{index}_type_with_stage")) {
            stamp.insert("type_with_stage".to_string(), Value::String(token));
        }
        if let Some(date) = node_str(wire, &format!("bs{index}_date")) {
            stamp.insert("date".to_string(), Value::String(date));
        }
        if node_has(wire, &format!("bs{index}_undated_marker")) {
            stamp.insert(
                "undated_marker".to_string(),
                Value::String("--".to_string()),
            );
        }
        stamps.push(stamp);
    }

    // The directives supplement layer (the non-bundled "DIR x IEC SUP"
    // face): the layer's fields ride the top of the wrapper tree, the
    // DIR document nests under base.
    if node_has(wire, "dsupp_publisher") || node_has(wire, "dsupp_type_with_stage") {
        let mut layer = Tree::new();
        for (to, from) in DSUPP_FIELDS {
            if let Some(value) = node_str(wire, from) {
                layer.insert((*to).to_string(), Value::String(value));
            }
        }
        let mut wrapper = layer;
        wrapper.insert("base".to_string(), Value::Object(bare));
        return wrapper;
    }

    if !stamps.is_empty() {
        let supplements: Vec<Value> = stamps
            .into_iter()
            .map(|stamp| {
                Value::Object(
                    [("supplement".to_string(), Value::Object(stamp))]
                        .into_iter()
                        .collect(),
                )
            })
            .collect();
        let mut wrapper = Tree::new();
        wrapper.insert("base_document".to_string(), Value::Object(bare));
        wrapper.insert("supplements".to_string(), Value::Array(supplements));
        return wrapper;
    }

    // The outermost layer's own third part rides the TOP-LEVEL names
    // (edition/languages/all_parts) when the outermost is the first
    // layer; deeper layers carry their own names.
    let mut top_third = Tree::new();
    for key in ["edition", "languages", "all_parts"] {
        if let Some(value) = bare.remove(key) {
            top_third.insert(key.to_string(), value);
        }
    }
    // The supplement base's own edition captures as base_edition.
    if let Some(edition) = bare.remove("base_edition") {
        bare.insert("edition".to_string(), edition);
    }

    let first = supplement_layer(wire, "supp_");
    let second = supplement_layer(wire, "supp2_");
    let third = supplement_layer(wire, "supp3_");
    let iso_r = supplement_layer(wire, "isor_supp_");

    if let Some(third) = third {
        let mut wrapper = third;
        wrapper.insert(
            "base".to_string(),
            Value::Object(nest(
                second.unwrap_or_default(),
                nest(first.unwrap_or_default(), bare),
            )),
        );
        return wrapper;
    }
    if let Some(second) = second {
        let mut wrapper = second;
        wrapper.insert(
            "base".to_string(),
            Value::Object(nest(first.unwrap_or_default(), bare)),
        );
        return wrapper;
    }
    if let Some(first) = first {
        let mut wrapper = first;
        wrapper.extend(top_third);
        wrapper.insert("base".to_string(), Value::Object(bare));
        return wrapper;
    }
    if let Some(iso_r) = iso_r {
        let mut wrapper = iso_r;
        wrapper.extend(top_third);
        wrapper.insert("base".to_string(), Value::Object(bare));
        return wrapper;
    }
    let mut wrapper = bare;
    wrapper.extend(top_third);
    wrapper
}

/// `inner` nested as the `base` of `outer`.
fn nest(mut inner: Tree, base: Tree) -> Tree {
    inner.insert("base".to_string(), Value::Object(base));
    inner
}

/// The builder over a re-nested tree (`Pubid::Iso::Builder`).
struct IsoBuilder;

impl IsoBuilder {
    /// The class dispatch: the bundled face, then a committee document,
    /// else the standard/supplement path.
    fn build(&self, tree: &Tree) -> Result<IsoIdentifier> {
        if tree.contains_key("supplements") {
            return self.build_bundled(tree);
        }
        // Bare TC reference (pubid-iso#285): tc_type is absent by
        // construction; sc_type is the route's required segment and
        // cannot appear on a standard identifier.
        if !tree.contains_key("tc_type")
            && tree.contains_key("sc_type")
            && tree.contains_key("tc_number")
        {
            let mut tree = tree.clone();
            tree.insert("tc_type".to_string(), Value::String("TC".to_string()));
            return self.build_tc(&tree);
        }
        if tree.contains_key("tc_type") {
            return self.build_tc(tree);
        }
        self.build_standard(tree)
    }

    /// The standard / supplement / directives construction.
    fn build_standard(&self, tree: &Tree) -> Result<IsoIdentifier> {
        // Historic TYPE-first ballot face ("ISO/IEC FDAM 1 14496-12:2004"):
        // one amendment layer over the whole base, assembled before the
        // supplement branch could read the ballot token as an outer
        // wrapper.
        if let Some(ballot) = node_str(tree, "ballot_type_with_stage") {
            return self.build_ballot_supplement(tree, &ballot);
        }
        let mut tree = tree.clone();
        // Legacy ISO/R: publisher ISO + type "R".
        if node_has(&tree, "iso_r_prefix") {
            tree.insert("publisher".to_string(), Value::String("ISO".to_string()));
            tree.insert(
                "type_with_stage".to_string(),
                Value::String("R".to_string()),
            );
        }
        // NSB stage prefixes map onto typed stages.
        if let Some(nsb) = node_str(&tree, "nsb_stage") {
            let token = if nsb == "Fpr" { "PRF" } else { "WD" };
            tree.insert(
                "type_with_stage".to_string(),
                Value::String(token.to_string()),
            );
        }
        // French Guide/GUIDE prefix.
        if let Some(french) = node_str(&tree, "type_with_stage_fr") {
            tree.insert("type_with_stage".to_string(), Value::String(french));
        }
        // Directive supplement without its own SUP keyword.
        if node_str(&tree, "type_with_stage").is_none() {
            if let Some(Value::Object(base)) = tree.get("base") {
                if let Some(token) = node_str(base, "type_with_stage") {
                    if DIR_TOKENS.contains(&token.as_str()) {
                        tree.insert(
                            "type_with_stage".to_string(),
                            Value::String("SUP".to_string()),
                        );
                    }
                }
            }
        }

        let state = node_str(&tree, "type_with_stage")
            .and_then(|token| TypedStageState::from_token(&token));
        // The explicit URN type token pins the class against a stage's
        // abbreviation overwriting `type_with_stage`.
        let type_key = node_str(&tree, "document_type")
            .map(|token| token.to_lowercase())
            .or_else(|| {
                state
                    .as_ref()
                    .map(|state| state.entry.type_code.to_string())
            })
            .unwrap_or_else(|| "is".to_string());

        if type_key == "dir-sup" {
            return self.build_directives_supplement(&tree, state);
        }
        if type_key == "dir" {
            return self.build_directives(&tree, state);
        }
        let kind = IsoKind::from_type_key(&type_key).ok_or_else(|| Error::InvalidHash {
            detail: format!("iso: unknown type key {type_key:?}"),
        })?;

        let mut identifier = self.base_attrs(kind, &tree)?;
        if let Some(publisher) = publisher_of(&tree) {
            identifier.publisher = Some(publisher);
        }
        identifier.typed_stage = state.clone();
        if let Some(Value::Object(base)) = tree.get("base") {
            identifier.base = Some(Box::new(self.build(base)?));
        }
        // The owner's no-number rule: a DAM-family ballot-stage
        // amendment token with no number anywhere names Amendment 1.
        if kind == Amendment && identifier.number.is_none() {
            if let Some(state) = &state {
                if BALLOT_STAGE_CODES.contains(&state.entry.code) {
                    identifier.number = Some("1".to_string());
                }
            }
        }
        // The document graph (pubid#806): an amendment states an
        // `amends` edge toward its base (the corrigendum states none).
        if kind == Amendment && identifier.relations.is_empty() {
            if let Some(base) = &identifier.base {
                identifier.relations = vec![Relation::amends(base.to_hash())];
            }
        }
        identifier.apply_defaults();
        Ok(identifier)
    }

    /// The historic TYPE-first ballot face (owner ruling 2026-11-12,
    /// decode-to-modern): "[P|F]?DAM [N] BASE [stamp]" decodes to ONE
    /// amendment over the WHOLE base. The stage comes from the ballot
    /// token; the number from the TYPE token, then the on-base stamp,
    /// then the no-number rule; the stamp's date is the amendment's.
    fn build_ballot_supplement(&self, tree: &Tree, ballot: &str) -> Result<IsoIdentifier> {
        let mut fields = Tree::new();
        fields.insert(
            "type_with_stage".to_string(),
            Value::String(ballot.to_string()),
        );
        let number = node_str(tree, "ballot_number")
            .or_else(|| node_str(tree, "ballot_stamp_number"))
            .or_else(|| node_str(tree, "ballot_stamp_dot_number"))
            .unwrap_or_else(|| "1".to_string());
        fields.insert("number_with_part".to_string(), Value::String(number));
        if let Some(stamp) = node_str(tree, "ballot_stamp_date") {
            let mut segments = stamp.split('-');
            let year = segments.next().unwrap_or("").to_string();
            let month = segments.next().map(str::to_string);
            let day = segments.next().map(str::to_string);
            fields.insert(
                "date".to_string(),
                serde_json::json!({ "year": year, "month": month, "day": day }),
            );
        } else if node_has(tree, "ballot_stamp_undated_marker") {
            fields.insert(
                "undated_marker".to_string(),
                Value::String("--".to_string()),
            );
        }
        let mut rest = Tree::new();
        for (key, value) in tree {
            if !key.starts_with("ballot_") {
                rest.insert(key.clone(), value.clone());
            }
        }
        let mut wrapper = fields;
        wrapper.insert("base".to_string(), Value::Object(rest));
        self.build_standard(&wrapper)
    }

    /// The directives document (`ISO/IEC DIR 1`, `... JTC 1 DIR`).
    fn build_directives(
        &self,
        tree: &Tree,
        state: Option<TypedStageState>,
    ) -> Result<IsoIdentifier> {
        let mut identifier = self.base_attrs(Directives, tree)?;
        identifier.publisher = publisher_of(tree);
        identifier.typed_stage = state.or_else(|| {
            Some(TypedStageState {
                entry: locate_stage("DIR")?,
                original_abbr: Some("DIR".to_string()),
            })
        });
        identifier.subgroup = node_str(tree, "subgroup");
        identifier.apply_defaults();
        Ok(identifier)
    }

    /// The directives supplement (`ISO/IEC DIR 1 IEC SUP`): the layer
    /// over its DIR base, its own body in `supplement_publisher`.
    fn build_directives_supplement(
        &self,
        tree: &Tree,
        state: Option<TypedStageState>,
    ) -> Result<IsoIdentifier> {
        let mut identifier = self.base_attrs(DirectivesSupplement, tree)?;
        identifier.typed_stage = state;
        identifier.supplement_publisher = node_str(tree, "publisher");
        if let Some(Value::Object(base)) = tree.get("base") {
            identifier.base = Some(Box::new(self.build(base)?));
        }
        identifier.apply_defaults();
        Ok(identifier)
    }

    /// A committee document (`ISO/TC 184/SC 4/WG 3 N 123`).
    fn build_tc(&self, tree: &Tree) -> Result<IsoIdentifier> {
        let mut identifier = IsoIdentifier::empty(TcDocument);
        identifier.publisher = publisher_of(tree);
        for field in [
            "tc_type",
            "tc_number",
            "sc_type",
            "sc_number",
            "wg_type",
            "wg_number",
            "number",
        ] {
            if let Some(value) = node_str(tree, field) {
                set_text_field(&mut identifier, field, value);
            }
        }
        if let Some(year) = node_str(tree, "year") {
            identifier.date = Some(IsoDate::year(year));
        }
        identifier.apply_defaults();
        Ok(identifier)
    }

    /// The bundled `+` face: the base document plus its members.
    fn build_bundled(&self, tree: &Tree) -> Result<IsoIdentifier> {
        let mut identifier = IsoIdentifier::empty(BundledIdentifier);
        if let Some(Value::Object(base)) = tree.get("base_document") {
            identifier.base_document = Some(Box::new(self.build(base)?));
        }
        if let Some(Value::Array(supplements)) = tree.get("supplements") {
            for entry in supplements {
                if let Some(Value::Object(supplement)) = entry.get("supplement") {
                    identifier.supplements.push(self.build(supplement)?);
                }
            }
        }
        identifier.apply_defaults();
        Ok(identifier)
    }

    /// The shared designation attributes (`Builder#base_attrs`).
    fn base_attrs(&self, kind: IsoKind, tree: &Tree) -> Result<IsoIdentifier> {
        let mut identifier = IsoIdentifier::empty(kind);
        let raw = node_str(tree, "number_with_part").or_else(|| node_str(tree, "number"));
        let parsed = parse_number_with_part(raw.as_deref());
        identifier.number = parsed.number;
        identifier.part = parsed.part;
        identifier.subpart = parsed.subpart;
        identifier.date = parsed.date;
        match tree.get("date") {
            Some(Value::Object(flat)) => {
                if let Some(year) = node_str(flat, "year") {
                    identifier.date = Some(IsoDate {
                        year: Some(year),
                        month: node_str(flat, "month"),
                        day: node_str(flat, "day"),
                        undated: false,
                    });
                }
            }
            Some(other) => {
                if let Some(text) = tree_str(other) {
                    let mut segments = text.split('-');
                    let year = segments.next().unwrap_or("").to_string();
                    let month = segments.next().map(str::to_string);
                    let day = segments.next().map(str::to_string);
                    if !year.is_empty() {
                        identifier.date = Some(IsoDate {
                            year: Some(year),
                            month,
                            day,
                            undated: false,
                        });
                    }
                }
            }
            None => {}
        }
        if node_has(tree, "undated_marker") {
            identifier.date = Some(IsoDate::undated());
        }
        if let Some(text) = node_str(tree, "edition") {
            identifier.edition = Some(IsoEdition::from_capture(&text));
        }
        if let Some(text) = node_str(tree, "languages") {
            identifier.languages = parse_languages(&text);
        }
        if node_has(tree, "all_parts") {
            identifier.all_parts = true;
        }
        if let Some(iteration) = node_str(tree, "stage_iteration") {
            identifier.stage_iteration = Some(iteration);
        }
        Ok(identifier)
    }
}

/// Assign a named text field of an identifier (the builder's
/// field-by-field committee-document construction).
fn set_text_field(identifier: &mut IsoIdentifier, field: &str, value: String) {
    match field {
        "tc_type" => identifier.tc_type = Some(value),
        "tc_number" => identifier.tc_number = Some(value),
        "sc_type" => identifier.sc_type = Some(value),
        "sc_number" => identifier.sc_number = Some(value),
        "wg_type" => identifier.wg_type = Some(value),
        "wg_number" => identifier.wg_number = Some(value),
        "number" => identifier.number = Some(value),
        other => unreachable!("unexpected committee field {other:?}"),
    }
}

/// The directives type tokens a base may carry when the supplement face
/// spells no `SUP` keyword of its own.
const DIR_TOKENS: &[&str] = &[
    "DIR",
    "Directives Part",
    "Directives, Part",
    "Directives,",
    "Directives",
];

/// The ballot-family stage codes: an amendment carrying one of these and
/// no number anywhere names Amendment 1.
const BALLOT_STAGE_CODES: &[&str] = &["pdam", "damd", "fdamd", "fpdam"];

/// The publishing bodies of a tree (`Builder#publisher_of`): `None`
/// when the face names none at all.
fn publisher_of(tree: &Tree) -> Option<IsoPublisher> {
    let primary = node_str(tree, "publisher");
    let mut copublishers: Vec<String> = Vec::new();
    match tree.get("copublishers") {
        Some(Value::Array(entries)) => {
            for entry in entries {
                if let Some(copublisher) = entry.get("copublisher").and_then(tree_str) {
                    copublishers.push(copublisher);
                }
            }
        }
        Some(Value::Object(map)) => {
            if let Some(copublisher) = node_str(map, "copublisher") {
                copublishers.push(copublisher);
            }
        }
        _ => {}
    }
    if primary.is_none() && copublishers.is_empty() {
        return None;
    }
    Some(IsoPublisher {
        publisher: primary.unwrap_or_else(|| "ISO".to_string()),
        copublisher: copublishers,
    })
}

/// `Builder#parse_languages`: comma- and slash-separated tokens, each a
/// language with its printed spelling.
fn parse_languages(text: &str) -> Vec<IsoLanguage> {
    text.split(',')
        .flat_map(|chunk| chunk.split('/'))
        .map(str::trim)
        .filter(|token| !token.is_empty())
        .map(IsoLanguage::from_token)
        .collect()
}

/// The `/DAD n[:year]` addendum face — the grammar treats `/` as a
/// copublisher separator, so the reference parses it by hand.
fn parse_dad(input: &str) -> Option<IsoIdentifier> {
    let mut base: Option<(&str, &str, &str, Option<&str>)> = None;
    for (index, _) in input
        .char_indices()
        .filter(|(_, character)| *character == '/')
    {
        let (head, tail) = input.split_at(index);
        let tail = &tail[1..];
        let Some((token, rest)) = tail
            .strip_prefix("FDAD")
            .map(|rest| ("FDAD", rest))
            .or_else(|| tail.strip_prefix("DAD").map(|rest| ("DAD", rest)))
        else {
            continue;
        };
        let rest = rest.trim_start();
        let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
        if digits.is_empty() {
            continue;
        }
        let after = &rest[digits.len()..];
        let year = if let Some(year) = after.strip_prefix(':') {
            if year.len() == 4 && year.chars().all(|c| c.is_ascii_digit()) {
                Some(year)
            } else {
                continue;
            }
        } else if after.is_empty() {
            None
        } else {
            continue;
        };
        base = Some((head, token, &rest[..digits.len()], year));
        break;
    }
    let (head, token, number, year) = base?;
    let base = IsoIdentifier::parse_human(head).ok()?;
    let mut identifier = IsoIdentifier::empty(Addendum);
    identifier.base = Some(Box::new(base));
    identifier.number = Some(number.to_string());
    identifier.typed_stage = TypedStageState::from_token(token);
    identifier.date = year.map(IsoDate::year);
    identifier.apply_defaults();
    Some(identifier)
}

/// A two-digit year in the reseller's "(MM/YY)" print: 00-30 are the
/// 2000s (the current catalogue's span), 31-99 the 1900s.
fn expand_two_digit_year(year: &str) -> i32 {
    let yy: i32 = year.parse().unwrap_or(0);
    (if yy <= 30 { 2000 } else { 1900 }) + yy
}

/// One supplement member's consolidated suffix: `+AMD1:2017` for an
/// amendment, `+COR1:2018` for a corrigendum, `+{human}` for anything
/// else (the gem's `ConsolidatedIdentifier#consolidated_suffix`).
fn consolidated_suffix(member: &IsoIdentifier) -> String {
    let token = match member.kind {
        Amendment => Some("AMD"),
        Corrigendum => Some("COR"),
        _ => None,
    };
    let Some(token) = token else {
        return format!("+{}", member.to_human());
    };
    let mut suffix = format!("+{token}{}", member.number.clone().unwrap_or_default());
    if let Some(date) = &member.date {
        if date.present() {
            suffix.push_str(&format!(":{}", date.render()));
        }
    }
    suffix
}

/// The catalogue product/form spellings (relaton-data-bsi#2,
/// pubid-grammar#226): curated enumerated exceptions mirroring
/// `CATALOGUE_FOLDS` in `lib/pubid/iso/normalizer.rb`.
const CATALOGUE_FOLDS: &[(&str, &str)] = &[
    ("ISO/IEC 55002 Advanced Access", "ISO/IEC 55002"),
    ("ISO/IEC 55001 Advanced Access", "ISO/IEC 55001"),
    ("Advanced Access ISO/IEC 20000-1", "ISO/IEC 20000-1"),
    ("ISO 10303-108:2005 CD-ROM Ed 1", "ISO 10303-108:2005"),
    ("ISO/IEC 27001:2022 - SME", "ISO/IEC 27001:2022"),
    ("ISO/IEC T0-4:2010 Ed 1", "ISO/IEC TR 0-4:2010"),
    ("ISO/IEC T2:2012 ED1", "ISO/IEC TR 2:2012"),
    ("ISO 22301 Features and benefits-2016", "ISO 22301"),
    ("ISO 9001:2000 Insight Guidance CD", "ISO 9001:2000"),
];

impl IsoIdentifier {
    /// Parse an input spelling into an identifier.
    pub fn parse(input: &str) -> Result<Self> {
        let input = CATALOGUE_FOLDS
            .iter()
            .find(|(from, _)| *from == input)
            .map(|(_, to)| *to)
            .unwrap_or(input);
        if let Some(identifier) = parse_dad(input) {
            return Ok(identifier);
        }
        Self::parse_with_tail_patterns(input)
    }

    /// The reseller print tails (pubid#918) ahead of the ordinary route:
    /// the `(Rnn)` reaffirmation marker, the `+An:year` consolidated
    /// amendment and the space-attached `AMD/CORR/SUPP` chain with a
    /// parenthesised `(MM/YY)` half-date.
    fn parse_with_tail_patterns(input: &str) -> Result<Self> {
        use std::sync::LazyLock;
        static REAFFIRMATION: LazyLock<regex::Regex> = LazyLock::new(|| {
            crate::regex_cache::cached_regex(
                r"^(?P<base>.+?)\s*\(R(?P<year>\d{2}|\d{4})\)\s*(?P<tail>(?:Ed\.?|ED|Edition)\s*\d+)?\s*$",
            )
        });
        static CONSOLIDATED: LazyLock<regex::Regex> = LazyLock::new(|| {
            crate::regex_cache::cached_regex(
                r"^(?P<base>.+?)(?P<tail>(?:\+[AC](?:MD|OR)?\s*\d+(?::\d{4})?)+)$",
            )
        });
        static HALF_DATE_CHAIN: LazyLock<regex::Regex> = LazyLock::new(|| {
            crate::regex_cache::cached_regex(
                r"(?i)^(?P<base>.+?)\s+(?P<chain>(?:(?:AMD|CORR|COR|SUPP|SUP|ADD)\s*\d+\s*)+)\((?P<month>0[1-9]|1[0-2])/(?P<year>\d{2})\)\s*$",
            )
        });
        if let Some(caps) = REAFFIRMATION.captures(input) {
            return Self::parse_reaffirmed(&caps);
        }
        if let Some(caps) = CONSOLIDATED.captures(input) {
            return Self::parse_consolidated(&caps);
        }
        if let Some(caps) = HALF_DATE_CHAIN.captures(input) {
            return Self::parse_half_date_chain(&caps);
        }
        Self::parse_human(input)
    }

    /// `(R07)`: parse the designation without the marker, then carry the
    /// printed digits on the `reaffirmation_year` attribute.
    fn parse_reaffirmed(caps: &regex::Captures) -> Result<Self> {
        let base = caps.name("base").map(|m| m.as_str()).unwrap_or("").trim();
        let tail = caps.name("tail").map(|m| m.as_str()).unwrap_or("").trim();
        let string = if tail.is_empty() {
            base.to_string()
        } else {
            format!("{base} {tail}")
        };
        let mut identifier = Self::parse_human(&string)?;
        identifier.reaffirmation_year = caps.name("year").map(|m| m.as_str().to_string());
        Ok(identifier)
    }

    /// `+A1:2017`: parse the base designation, then build the consolidated
    /// identifier from the base member and the amendment / corrigendum
    /// members the tail names.
    fn parse_consolidated(caps: &regex::Captures) -> Result<Self> {
        use std::sync::LazyLock;
        static MEMBER: LazyLock<regex::Regex> = LazyLock::new(|| {
            crate::regex_cache::cached_regex(r"\+([AC])(?:MD|OR)?\s*(\d+)(?::(\d{4}))?")
        });
        let base = Self::parse_human(caps.name("base").map(|m| m.as_str()).unwrap_or("").trim())?;
        let tail = caps.name("tail").map(|m| m.as_str()).unwrap_or("");
        let mut members: Vec<IsoIdentifier> = Vec::new();
        for member in MEMBER.captures_iter(tail) {
            let kind = if &member[1] == "A" {
                Amendment
            } else {
                Corrigendum
            };
            let mut layer = IsoIdentifier::empty(kind);
            layer.number = Some(member[2].to_string());
            if let Some(year) = member.get(3) {
                layer.date = Some(IsoDate::year(year.as_str()));
            }
            layer.apply_defaults();
            members.push(layer);
        }
        let relation = Relation::consolidated(base.to_hash());
        let mut wrapper = IsoIdentifier::empty(ConsolidatedIdentifier);
        wrapper.relations = vec![relation];
        wrapper.identifiers.push(base);
        wrapper.identifiers.extend(members);
        Ok(wrapper)
    }

    /// `ISO/IEC 14443-2 AMD 1 CORR 1 (11/07)`: rewrite the space-attached
    /// chain as the grammar's slash chain and the half-date as the
    /// grammar's month+year date, then parse the canonical form.
    fn parse_half_date_chain(caps: &regex::Captures) -> Result<Self> {
        use std::sync::LazyLock;
        static TOKEN: LazyLock<regex::Regex> = LazyLock::new(|| {
            crate::regex_cache::cached_regex(r"(?i)(AMD|CORR|COR|SUPP|SUP|ADD)\s*(\d+)")
        });
        const CHAIN_TOKENS: &[(&str, &str)] = &[
            ("AMD", "Amd"),
            ("CORR", "Cor"),
            ("COR", "Cor"),
            ("SUPP", "Suppl"),
            ("SUP", "Suppl"),
            ("ADD", "Add"),
        ];
        let chain = caps.name("chain").map(|m| m.as_str()).unwrap_or("");
        let chain: Vec<String> = TOKEN
            .captures_iter(chain)
            .map(|token| {
                let word = token[1].to_uppercase();
                let mapped = CHAIN_TOKENS
                    .iter()
                    .find(|(key, _)| *key == word)
                    .map(|(_, value)| *value)
                    .unwrap_or(word.as_str());
                format!("{mapped} {}", &token[2])
            })
            .collect();
        let chain = chain.join("/");
        let year = expand_two_digit_year(caps.name("year").map(|m| m.as_str()).unwrap_or(""));
        let month = caps.name("month").map(|m| m.as_str()).unwrap_or("");
        let base = caps.name("base").map(|m| m.as_str()).unwrap_or("").trim();
        let normalized = format!("{base}/{chain}:{year}-{month}");
        Self::parse_human(&normalized)
    }

    /// The printed-face parse lane: the normalizer's peels, then the
    /// artifact, then the re-nesting adapter and the builder.
    fn parse_human(input: &str) -> Result<Self> {
        let normalized = apply_update_codes(&normalize_cyrillic(input));
        let artifact = iso_artifact()?;
        let bound = artifact.parse_and_bind(Self::ENTRY, &normalized)?;
        let Some(wire) = bound.as_object() else {
            return Err(Error::InvalidHash {
                detail: format!("iso: {input:?} bound to no capture map"),
            });
        };
        IsoBuilder.build(&wire_to_tree(wire))
    }

    /// Materialize the class defaults the way the reference's attribute
    /// table does: the published typed stage when the wire carries none,
    /// and the ISO publisher on every class but the workshop agreement
    /// (whose default publisher is `None`, so `IWA 1` never prints one).
    fn apply_defaults(&mut self) {
        if self.typed_stage.is_none() {
            if let Some(published) = published_stage(self.kind.type_key()) {
                self.typed_stage = Some(TypedStageState {
                    entry: published,
                    original_abbr: published.abbr.first().map(|abbr| (*abbr).to_string()),
                });
            }
        }
        if self.publisher.is_none() && self.kind != InternationalWorkshopAgreement {
            self.publisher = Some(IsoPublisher::default_publisher());
        }
    }

    /// The root of a supplement chain: the base document the whole chain
    /// layers over (`Identifier#root`).
    fn root(&self) -> &IsoIdentifier {
        match &self.base {
            Some(base) => base.root(),
            None => self,
        }
    }

    /// The publisher the wire serializes: the root's on a supplement
    /// with a base, the identifier's own otherwise.
    fn wire_publisher(&self) -> Option<&IsoPublisher> {
        if self.kind.is_supplement() && self.base.is_some() {
            self.root().publisher.as_ref()
        } else {
            self.publisher.as_ref()
        }
    }

    // -----------------------------------------------------------------------
    // Render
    // -----------------------------------------------------------------------

    /// The canonical human representation.
    pub fn to_human(&self) -> String {
        match self.kind {
            BundledIdentifier => {
                let mut parts: Vec<String> = Vec::new();
                if let Some(base) = &self.base_document {
                    parts.push(base.to_human());
                }
                for supplement in &self.supplements {
                    parts.push(format!("+ {}", supplement.to_human()));
                }
                parts.join(" ")
            }
            ConsolidatedIdentifier => self.render_consolidated(),
            TcDocument => self.render_tc(),
            Directives => self.render_directives(),
            DirectivesSupplement => self.render_directives_supplement(),
            kind if kind.is_supplement() => {
                let long = self
                    .typed_stage
                    .as_ref()
                    .is_some_and(TypedStageState::format_long);
                self.render_supplement(long, false)
            }
            _ => {
                let long = self
                    .typed_stage
                    .as_ref()
                    .is_some_and(TypedStageState::format_long);
                self.render_single(long, true)
            }
        }
    }

    /// "ISO 23233:2016+AMD1:2017": the base member, then each supplement
    /// member behind the glued IEC/ISO canonical tail (`+AMD1:2017`,
    /// `+COR1:2018`; pubid#918).
    fn render_consolidated(&self) -> String {
        let mut result = String::new();
        if let Some(base) = self.identifiers.first() {
            result.push_str(&base.to_human());
        }
        for member in self.identifiers.iter().skip(1) {
            result.push_str(&consolidated_suffix(member));
        }
        result
    }

    /// A single document's face (`IsoSingleIdentifier#render`), with an
    /// explicit long-format flag — the supplement renderer propagates its
    /// own context down the chain — and a language flag (only the
    /// outermost identifier of a chain renders its language portion).
    fn render_single(&self, format_long: bool, with_languages: bool) -> String {
        let mut result = String::new();
        if self.kind == InternationalWorkshopAgreement {
            // IWA prints no publisher: the stage token carries the type
            // ("AWI IWA 36").
            if let Some(stage) = self.stage_string(format_long) {
                result.push_str(&stage);
            }
        } else if let Some(publisher) = &self.publisher {
            result.push_str(&publisher.render());
            if let Some(stage) = self.stage_string(format_long) {
                // A guide prints its type behind a space; so does any
                // copublished face ("ISO/IEC TR 24485").
                let spaced = self.kind == Guide || !publisher.copublisher.is_empty();
                result.push(if spaced { ' ' } else { '/' });
                result.push_str(&stage);
            }
        }
        let number = self.number_portion();
        if !number.is_empty() {
            if !result.is_empty() {
                result.push(' ');
            }
            result.push_str(&number);
        }
        // The printed reaffirmation marker after the date and before the
        // edition ("ISO 10086-1:2000 (R05) Ed 1", pubid#918).
        if let Some(reaffirmation) = &self.reaffirmation_year {
            if !reaffirmation.is_empty() {
                if !result.is_empty() {
                    result.push(' ');
                }
                result.push_str(&format!("(R{reaffirmation})"));
            }
        }
        if with_languages {
            result.push_str(&self.language_portion());
        }
        if self.all_parts {
            result.push_str(" (all parts)");
        }
        result
    }

    /// A supplement's face (`SupplementRenderer`): the base, the slash,
    /// the stage, the designation. `as_base` renders a nested base from
    /// the rebuilt context the reference uses (no language portion).
    fn render_supplement(&self, format_long: bool, as_base: bool) -> String {
        let base = match &self.base {
            Some(base) => base.render_as_supplement_base(format_long),
            None => String::new(),
        };
        let stage = self
            .typed_stage
            .as_ref()
            .map(|state| state.abbr(format_long))
            .unwrap_or("");
        let mut result = format!("{base}/{stage}");
        let number = self.number_portion();
        if !number.is_empty() {
            // "BASE/Amd 1:2020" spaces its designation; a stage that
            // ends in a period ("Amd.") does not.
            if !number.starts_with(':') && !stage.ends_with('.') {
                result.push(' ');
            }
            result.push_str(&number);
        }
        if !as_base {
            result.push_str(&self.language_portion());
        }
        result
    }

    /// Render this document as the base of a supplement chain: a nested
    /// supplement keeps the supplement face, a single document renders
    /// without its language portion (only the outermost identifier
    /// prints the languages).
    fn render_as_supplement_base(&self, format_long: bool) -> String {
        if self.kind.is_supplement() {
            self.render_supplement(format_long, true)
        } else {
            self.render_single(format_long, false)
        }
    }

    /// The directives face (`DirectivesRenderer`): the publisher, the
    /// subgroup, the SHORT type token, then the designation with its
    /// part behind a space.
    fn render_directives(&self) -> String {
        let mut head = self
            .publisher
            .as_ref()
            .map(IsoPublisher::render)
            .unwrap_or_default();
        if let Some(subgroup) = &self.subgroup {
            head.push(' ');
            head.push_str(subgroup);
        }
        if let Some(state) = &self.typed_stage {
            let abbr = state.abbr(false);
            if !abbr.is_empty() {
                head.push(' ');
                head.push_str(abbr);
            }
        }
        let mut number = self.number.clone().unwrap_or_default();
        if let Some(part) = &self.part {
            number.push(' ');
            number.push_str(part);
        }
        if let Some(subpart) = &self.subpart {
            number.push('-');
            number.push_str(subpart);
        }
        if let Some(iteration) = &self.stage_iteration {
            number.push('.');
            number.push_str(iteration);
        }
        self.push_date(&mut number);
        if number.is_empty() {
            return head;
        }
        if number.starts_with(':') {
            return format!("{head}{number}");
        }
        format!("{head} {number}")
    }

    /// The directives supplement face: the base's face, the body, `SUP`.
    fn render_directives_supplement(&self) -> String {
        let mut result = match &self.base {
            Some(base) => base.to_human(),
            None => String::new(),
        };
        if self.base.is_some() {
            result.push(' ');
        }
        result.push_str(self.supplement_publisher.as_deref().unwrap_or(""));
        result.push_str(" SUP");
        if let Some(date) = &self.date {
            if date.present() {
                result.push(':');
                result.push_str(&date.render());
            }
        }
        if let Some(edition) = &self.edition {
            if let Some(number) = &edition.number {
                result.push_str(&format!(" Edition {number}"));
            }
        }
        result
    }

    /// A committee document's face: `ISO/TC 184/SC 4/WG 3 N 123`.
    fn render_tc(&self) -> String {
        let mut result = self
            .publisher
            .as_ref()
            .map(IsoPublisher::render)
            .unwrap_or_default();
        if let Some(tc_type) = &self.tc_type {
            if !tc_type.is_empty() {
                result.push_str(&format!("/{tc_type} "));
            }
        }
        if let Some(tc_number) = &self.tc_number {
            result.push_str(tc_number);
        }
        if let (Some(sc_type), Some(sc_number)) = (&self.sc_type, &self.sc_number) {
            result.push_str(&format!("/{sc_type} {sc_number}"));
        }
        if let (Some(wg_type), Some(wg_number)) = (&self.wg_type, &self.wg_number) {
            result.push_str(&format!("/{wg_type} {wg_number}"));
        }
        if let Some(number) = &self.number {
            if !number.is_empty() {
                result.push_str(&format!(" N {number}"));
            }
        }
        if let Some(date) = &self.date {
            if date.year.is_some() {
                result.push(':');
                result.push_str(&date.render());
            }
        }
        result
    }

    /// The stage token of the human face, empty when the stage prints
    /// nothing (the published International Standard).
    fn stage_string(&self, format_long: bool) -> Option<String> {
        let state = self.typed_stage.as_ref()?;
        let abbr = state.abbr(format_long);
        (!abbr.is_empty()).then(|| abbr.to_string())
    }

    /// The designation: `number[-part[-subpart]][.iteration][:date]`.
    fn number_portion(&self) -> String {
        let mut result = self.number.clone().unwrap_or_default();
        if let Some(part) = &self.part {
            result.push('-');
            result.push_str(part);
        }
        if let Some(subpart) = &self.subpart {
            result.push('-');
            result.push_str(subpart);
        }
        if let Some(iteration) = &self.stage_iteration {
            result.push('.');
            result.push_str(iteration);
        }
        self.push_date(&mut result);
        result
    }

    /// Append `:YYYY[-MM[-DD]]` when the date is present.
    fn push_date(&self, text: &mut String) {
        if let Some(date) = &self.date {
            if date.present() {
                text.push(':');
                text.push_str(&date.render());
            }
        }
    }

    /// The language portion: `(en,fr)` in the ISO codes, `(E/F/R)` when
    /// the face spelled single letters (`detect_language_code_format`).
    fn language_portion(&self) -> String {
        if self.languages.is_empty() {
            return String::new();
        }
        let single = self
            .languages
            .first()
            .and_then(|language| language.original_code.as_deref())
            .is_some_and(|original| original.chars().count() == 1);
        let rendered: Vec<String> = self
            .languages
            .iter()
            .map(|language| {
                if single {
                    language
                        .original_code
                        .clone()
                        .unwrap_or_else(|| language.code.clone())
                } else {
                    language.code.clone()
                }
            })
            .collect();
        format!("({})", rendered.join(if single { "/" } else { "," }))
    }

    // -----------------------------------------------------------------------
    // URN
    // -----------------------------------------------------------------------

    /// The RFC 5141 URN of the identifier.
    pub fn to_urn(&self) -> String {
        match self.kind {
            DirectivesSupplement => self.directives_supplement_urn(),
            TcDocument => self.tc_urn(),
            Directives => self.directives_urn(),
            BundledIdentifier => self.bundled_urn(),
            ConsolidatedIdentifier => self.consolidated_urn(),
            kind if kind.is_supplement() => self.supplement_urn(),
            _ => self.base_urn(),
        }
    }

    /// "ISO 23233:2016+A1:2017": the official `urn:iso:std:` form carries
    /// the supplement chain the way the slash form does
    /// ("…:23233:amd:1:2017:v1") — ISO publishes one record for the
    /// publication, and RFC 5141 has no separate consolidated spelling.
    /// Rebuild the chain the members state (base document first, then the
    /// amendment / corrigendum layers) and let the supplement generator
    /// emit it.
    fn consolidated_urn(&self) -> String {
        let Some(base) = self.identifiers.first() else {
            return "urn:iso:std:iso".to_string();
        };
        let mut chain = base.clone();
        for member in self.identifiers.iter().skip(1) {
            let mut layer = IsoIdentifier::empty(member.kind);
            layer.base = Some(Box::new(chain));
            layer.number = member.number.clone();
            layer.date = member.date.clone();
            layer.apply_defaults();
            chain = layer;
        }
        chain.to_urn()
    }

    /// The originator segment: the publishing bodies, lowercased and
    /// dash-joined (`iso-iec-ieee`).
    fn urn_originator(&self) -> String {
        let Some(publisher) = &self.publisher else {
            return "iso".to_string();
        };
        std::iter::once(publisher.publisher.as_str())
            .chain(publisher.copublisher.iter().map(String::as_str))
            .map(|body| body.to_lowercase())
            .collect::<Vec<String>>()
            .join("-")
    }

    /// The URN's type component: absent on the International Standard,
    /// else the type's own token (`tr`, `guide`, the directives' `dir`,
    /// the recommendation's `r`).
    fn urn_type_component(&self) -> Option<String> {
        self.typed_stage.as_ref()?;
        let type_key = self.kind.type_key();
        if type_key == "is" {
            return None;
        }
        for (key, token) in TYPE_CODE_MAP {
            if *key == type_key {
                return Some((*token).to_string());
            }
        }
        if type_key == "rec" {
            return Some("r".to_string());
        }
        Some(type_key.to_string())
    }

    /// The URN's stage component: the harmonized code (`stage-30.00`),
    /// with the stage iteration (`.v2`) on a single document. A
    /// published stage prints nothing, and neither does a 60.00-family
    /// proof stage (except the PRF, which prints `stage-draft`).
    fn urn_stage_component(&self) -> Option<String> {
        let state = self.typed_stage.as_ref()?;
        let entry = state.entry;
        if entry.stage_code == "published" {
            return None;
        }
        let first = entry.harmonized.first()?;
        if first.starts_with("60.") && entry.stage_code != "prf" {
            return None;
        }
        let mut stage = if entry.stage_code == "prf" && self.stage_iteration.is_some() {
            "stage-draft".to_string()
        } else {
            format!("stage-{first}")
        };
        if let Some(iteration) = &self.stage_iteration {
            if !self.kind.is_supplement() {
                stage.push_str(&format!(".v{iteration}"));
            }
        }
        Some(stage)
    }

    /// The single-document URN (`urn:iso:std:iso:9001:2015`).
    fn base_urn(&self) -> String {
        let mut parts: Vec<String> = vec![
            "urn".to_string(),
            "iso".to_string(),
            "std".to_string(),
            self.urn_originator(),
        ];
        if let Some(type_component) = self.urn_type_component() {
            parts.push(type_component);
        }
        if let Some(number) = &self.number {
            parts.push(number.clone());
        }
        if self.part.is_some() {
            parts.push(self.part_component());
        }
        if let Some(stage) = self.urn_stage_component() {
            if !self.all_parts {
                parts.push(stage);
            }
        }
        if let Some(edition) = &self.edition {
            if let Some(number) = &edition.number {
                parts.push(format!("ed-{number}"));
            }
        }
        if !self.languages.is_empty() {
            parts.push(self.language_component());
        }
        if self.all_parts {
            parts.push("ser".to_string());
        }
        parts.join(":")
    }

    /// The `-{part}[-{subpart}]` component.
    fn part_component(&self) -> String {
        let mut component = format!("-{}", self.part.clone().unwrap_or_default());
        if let Some(subpart) = &self.subpart {
            component.push('-');
            component.push_str(subpart);
        }
        component
    }

    /// The comma-joined language codes (`en,fr,ru`).
    fn language_component(&self) -> String {
        self.languages
            .iter()
            .map(|language| language.code.clone())
            .collect::<Vec<String>>()
            .join(",")
    }

    /// The URN's year slot of this document.
    fn urn_date(&self) -> Option<String> {
        self.date
            .as_ref()
            .and_then(IsoDate::urn_year)
            .map(str::to_string)
    }

    /// A supplement chain's URN: the base document's slots, then each
    /// layer's stage, type token, number, year and version.
    fn supplement_urn(&self) -> String {
        // The chain, innermost layer first; the loop stops at the base
        // document.
        let mut chain: Vec<&IsoIdentifier> = Vec::new();
        let mut current = Some(self);
        let mut base: Option<&IsoIdentifier> = None;
        while let Some(identifier) = current {
            if identifier.kind.is_supplement() {
                chain.insert(0, identifier);
                current = identifier.base.as_deref();
            } else {
                base = Some(identifier);
                break;
            }
        }

        let mut parts: Vec<String> = vec!["urn".to_string(), "iso".to_string(), "std".to_string()];
        if let Some(base) = base {
            parts.push(base.urn_originator());
            if let Some(type_component) = base.urn_type_component() {
                parts.push(type_component);
            }
            if let Some(number) = &base.number {
                parts.push(number.clone());
            }
            if base.part.is_some() {
                parts.push(base.part_component());
            }
            let mut editions: Vec<String> = Vec::new();
            if let Some(number) = base.edition.as_ref().and_then(|e| e.number.clone()) {
                editions.push(format!("ed-{number}"));
            }
            for supplement in &chain {
                if let Some(number) = supplement.edition.as_ref().and_then(|e| e.number.clone()) {
                    editions.push(format!("ed-{number}"));
                }
            }
            parts.extend(editions);
            if let Some(base_stage) = base.urn_stage_component() {
                let supplement_stages: Vec<String> = chain
                    .iter()
                    .filter_map(|supplement| supplement.urn_stage_component())
                    .collect();
                // The base's stage rides alone when the chain states
                // none, and an AWI-family base keeps it even then.
                if supplement_stages.is_empty()
                    || (base_stage.starts_with("stage-10.")
                        && !supplement_stages.contains(&base_stage))
                {
                    parts.push(base_stage);
                }
            }
            if !base.languages.is_empty() {
                parts.push(base.language_component());
            }
        }
        for supplement in chain {
            if let Some(stage) = supplement.urn_stage_component() {
                parts.push(stage);
            }
            parts.push(if matches!(supplement.kind, Supplement | Addendum) {
                "sup".to_string()
            } else {
                supplement.kind.type_key().to_string()
            });
            // The iteration rides the version slot (`v1.2`); the generic
            // Supplement prints its version alone.
            let iteration = if supplement.kind == Supplement {
                None
            } else {
                supplement.stage_iteration.clone()
            };
            if let Some(number) = &supplement.number {
                parts.push(number.clone());
            }
            if let Some(date) = supplement.urn_date() {
                parts.push(date);
            }
            let version = supplement
                .supplement_version
                .clone()
                .unwrap_or_else(|| "1".to_string());
            parts.push(match iteration {
                Some(iteration) => format!("v{version}.{iteration}"),
                None => format!("v{version}"),
            });
            if !supplement.languages.is_empty() {
                parts.push(supplement.language_component());
            }
        }
        if self.all_parts {
            parts.push("ser".to_string());
        }
        parts.join(":")
    }

    /// The directives supplement's URN: the base's URN plus `sup`, the
    /// body and the optional edition.
    fn directives_supplement_urn(&self) -> String {
        let Some(base) = &self.base else {
            let mut parts: Vec<String> =
                vec!["urn".to_string(), "iso".to_string(), "doc".to_string()];
            if let Some(publisher) = &self.supplement_publisher {
                parts.push(publisher.to_lowercase());
            }
            parts.push("sup".to_string());
            if let Some(date) = self.urn_date() {
                parts.push(date);
            }
            return parts.join(":");
        };
        let mut parts: Vec<String> = base.to_urn().split(':').map(String::from).collect();
        let publisher = self.supplement_publisher.clone().unwrap_or_default();
        match jct_tail(&publisher) {
            Some(tail) => {
                parts.extend(tail);
                parts.push("sup".to_string());
            }
            None => {
                parts.push("sup".to_string());
                if !publisher.is_empty() {
                    parts.push(publisher.to_lowercase());
                }
            }
        }
        if let Some(date) = self.urn_date() {
            parts.push(date);
        }
        if let Some(number) = self.edition.as_ref().and_then(|e| e.number.clone()) {
            parts.push(format!("ed-{number}"));
        }
        parts.join(":")
    }

    /// The directives document's URN
    /// (`urn:iso:doc:iso-iec:jtc:1:dir[:number][:part][:year]`).
    fn directives_urn(&self) -> String {
        let mut parts: Vec<String> = vec!["urn".to_string(), "iso".to_string(), "doc".to_string()];
        let bodies: Vec<String> = match &self.publisher {
            Some(publisher) => std::iter::once(publisher.publisher.as_str())
                .chain(publisher.copublisher.iter().map(String::as_str))
                .map(|body| body.to_lowercase())
                .collect(),
            None => vec!["iso".to_string()],
        };
        parts.push(bodies.join("-"));
        if let Some(subgroup) = &self.subgroup {
            let mut words = subgroup.split_whitespace();
            if let Some(first) = words.next() {
                parts.push(first.to_lowercase());
            }
            if let Some(second) = words.next() {
                parts.push(second.to_string());
            }
        }
        parts.push("dir".to_string());
        if let Some(number) = &self.number {
            parts.push(number.clone());
        }
        if let Some(part) = &self.part {
            parts.push(part.to_lowercase());
        }
        if let Some(year) = self.date.as_ref().and_then(|date| date.year.clone()) {
            parts.push(year);
        }
        parts.join(":")
    }

    /// A committee document's URN
    /// (`urn:iso:doc:iso:tc:184:sc-4:wg-3:123`).
    fn tc_urn(&self) -> String {
        let mut parts: Vec<String> = vec!["urn:iso:doc".to_string()];
        if let Some(publisher) = &self.publisher {
            parts.push(publisher.publisher.to_lowercase());
        }
        if let Some(tc_number) = &self.tc_number {
            parts.push(format!("tc:{tc_number}"));
        }
        if let Some(sc_number) = &self.sc_number {
            parts.push(format!("sc-{sc_number}"));
        }
        if let Some(wg_number) = &self.wg_number {
            parts.push(format!("wg-{wg_number}"));
        }
        if let Some(number) = &self.number {
            parts.push(number.clone());
        }
        parts.join(":")
    }

    /// The bundled face's URN: the base document's, then each member's
    /// tail.
    fn bundled_urn(&self) -> String {
        let base = self
            .base_document
            .as_ref()
            .map(|base| base.to_urn())
            .unwrap_or_else(|| "urn:iso:std:iso".to_string());
        let mut parts: Vec<String> = vec!["urn".to_string()];
        parts.extend(base.split(':').skip(1).map(String::from));
        for supplement in &self.supplements {
            parts.extend(supplement.to_urn().split(':').skip(3).map(String::from));
        }
        parts.join(":")
    }

    // -----------------------------------------------------------------------
    // The canonical hash
    // -----------------------------------------------------------------------

    /// The canonical hash (`_type`-tagged attribute record, the gem's
    /// `key_value` block): the designation, the flat date, the edition,
    /// the languages, the publishing bodies (the ISO default omitted),
    /// the typed stage's `code` (the published default omitted), the
    /// document-graph edges and the base document.
    pub fn to_hash(&self) -> Value {
        let mut object = Map::new();
        object.insert("_type".to_string(), self.kind.type_tag().into());
        if self.kind == ConsolidatedIdentifier {
            // The wrapper serializes only its own `identifiers` and
            // `relations`: the delegated base fields stay on the members
            // (the gem's delegated-field suppression, pubid#918).
            if !self.relations.is_empty() {
                object.insert(
                    "relations".to_string(),
                    Value::Array(self.relations.iter().map(Relation::to_hash).collect()),
                );
            }
            if !self.identifiers.is_empty() {
                object.insert(
                    "identifiers".to_string(),
                    Value::Array(
                        self.identifiers
                            .iter()
                            .map(IsoIdentifier::to_hash)
                            .collect(),
                    ),
                );
            }
            return Value::Object(object);
        }
        if self.kind == BundledIdentifier {
            if let Some(base) = &self.base_document {
                object.insert("base".to_string(), base.to_hash());
            }
            if !self.supplements.is_empty() {
                object.insert(
                    "supplements".to_string(),
                    Value::Array(
                        self.supplements
                            .iter()
                            .map(IsoIdentifier::to_hash)
                            .collect(),
                    ),
                );
            }
            return Value::Object(object);
        }
        if self.kind == TcDocument {
            for field in [
                "tc_type",
                "tc_number",
                "sc_type",
                "sc_number",
                "wg_type",
                "wg_number",
            ] {
                if let Some(value) = text_field(self, field) {
                    object.insert(field.to_string(), value.into());
                }
            }
        }
        if let Some(number) = &self.number {
            object.insert("number".to_string(), number.clone().into());
        }
        if let Some(part) = &self.part {
            object.insert("part".to_string(), part.clone().into());
        }
        if let Some(subpart) = &self.subpart {
            object.insert("subpart".to_string(), subpart.clone().into());
        }
        if let Some(iteration) = &self.stage_iteration {
            object.insert("stage_iteration".to_string(), iteration.clone().into());
        }
        if let Some(date) = &self.date {
            if let Some(year) = &date.year {
                object.insert("year".to_string(), year.clone().into());
            }
            if let Some(month) = &date.month {
                object.insert("month".to_string(), month.clone().into());
            }
            if let Some(day) = &date.day {
                object.insert("day".to_string(), day.clone().into());
            }
            if date.undated {
                object.insert("undated".to_string(), true.into());
            }
        }
        if let Some(edition) = &self.edition {
            object.insert("edition".to_string(), edition.to_wire());
        }
        if !self.languages.is_empty() {
            object.insert(
                "languages".to_string(),
                Value::Array(self.languages.iter().map(IsoLanguage::to_wire).collect()),
            );
        }
        match self.kind {
            DirectivesSupplement => {
                // The directives supplement's body rides "publisher"
                // (the `supplement_publisher` attribute).
                if let Some(publisher) = &self.supplement_publisher {
                    object.insert("publisher".to_string(), publisher.clone().into());
                }
            }
            BundledIdentifier => {}
            _ => {
                if let Some(publisher) = self.wire_publisher() {
                    // The workshop agreement's default publisher is
                    // `None`, so a parsed one always serializes; every
                    // other class drops the ISO default.
                    if self.kind == InternationalWorkshopAgreement || publisher.publisher != "ISO" {
                        object.insert("publisher".to_string(), publisher.publisher.clone().into());
                    }
                    if !publisher.copublisher.is_empty() {
                        object.insert(
                            "copublishers".to_string(),
                            Value::Array(
                                publisher
                                    .copublisher
                                    .iter()
                                    .map(|body| Value::String(body.clone()))
                                    .collect(),
                            ),
                        );
                    }
                }
            }
        }
        if let Some(state) = &self.typed_stage {
            if state.entry.stage_code != "published" {
                object.insert("stage".to_string(), state.entry.code.into());
            }
        }
        if !self.relations.is_empty() {
            object.insert(
                "relations".to_string(),
                Value::Array(self.relations.iter().map(Relation::to_hash).collect()),
            );
        }
        if let Some(base) = &self.base {
            object.insert("base".to_string(), base.to_hash());
        }
        if let Some(version) = &self.supplement_version {
            object.insert("supplement_version".to_string(), version.clone().into());
        }
        if self.all_parts {
            object.insert("all_parts".to_string(), true.into());
        }
        if let Some(subgroup) = &self.subgroup {
            object.insert("subgroup".to_string(), subgroup.clone().into());
        }
        // The printed reaffirmation digits ("(R07)" of "ISO 1628-5:1998
        // (R07)"), omitted when absent (pubid#918).
        if let Some(reaffirmation) = &self.reaffirmation_year {
            object.insert(
                "reaffirmation_year".to_string(),
                reaffirmation.clone().into(),
            );
        }
        Value::Object(object)
    }

    /// Build from a canonical hash (the polymorphic `_type` dispatch).
    pub fn from_hash(hash: &Value) -> Result<Self> {
        let tag = hash
            .get("_type")
            .and_then(Value::as_str)
            .ok_or_else(|| Error::InvalidHash {
                detail: "missing _type".to_string(),
            })?;
        let kind = IsoKind::from_type_tag(tag).ok_or_else(|| Error::InvalidHash {
            detail: format!("_type is not an iso tag: {tag}"),
        })?;
        let mut identifier = IsoIdentifier::empty(kind);
        if kind == BundledIdentifier {
            if let Some(base) = hash.get("base") {
                identifier.base_document = Some(Box::new(Self::from_hash(base)?));
            }
            if let Some(Value::Array(supplements)) = hash.get("supplements") {
                for supplement in supplements {
                    identifier.supplements.push(Self::from_hash(supplement)?);
                }
            }
            identifier.apply_defaults();
            return Ok(identifier);
        }
        for field in [
            "tc_type",
            "tc_number",
            "sc_type",
            "sc_number",
            "wg_type",
            "wg_number",
        ] {
            if let Some(value) = hash.get(field).and_then(Value::as_str) {
                set_text_field(&mut identifier, field, value.to_string());
            }
        }
        identifier.number = hash
            .get("number")
            .and_then(Value::as_str)
            .map(str::to_string);
        identifier.part = hash.get("part").and_then(Value::as_str).map(str::to_string);
        identifier.subpart = hash
            .get("subpart")
            .and_then(Value::as_str)
            .map(str::to_string);
        identifier.reaffirmation_year = hash
            .get("reaffirmation_year")
            .and_then(Value::as_str)
            .map(str::to_string);
        identifier.stage_iteration = hash
            .get("stage_iteration")
            .and_then(Value::as_str)
            .map(str::to_string);
        let year = hash.get("year").and_then(Value::as_str);
        let month = hash.get("month").and_then(Value::as_str);
        let day = hash.get("day").and_then(Value::as_str);
        let undated = hash.get("undated").and_then(Value::as_bool) == Some(true);
        if year.is_some() || month.is_some() || day.is_some() || undated {
            identifier.date = Some(IsoDate {
                year: year.map(str::to_string),
                month: month.map(str::to_string),
                day: day.map(str::to_string),
                undated,
            });
        }
        if let Some(edition) = hash.get("edition").and_then(Value::as_object) {
            identifier.edition = Some(IsoEdition {
                number: edition
                    .get("number")
                    .and_then(Value::as_str)
                    .map(str::to_string),
                original_text: edition
                    .get("original_text")
                    .and_then(Value::as_str)
                    .map(str::to_string),
            });
        }
        if let Some(Value::Array(languages)) = hash.get("languages") {
            for language in languages {
                let code = language
                    .get("code")
                    .and_then(Value::as_str)
                    .ok_or_else(|| Error::InvalidHash {
                        detail: "a language carries no code".to_string(),
                    })?;
                identifier.languages.push(IsoLanguage {
                    code: code.to_string(),
                    original_code: language
                        .get("original_code")
                        .and_then(Value::as_str)
                        .map(str::to_string),
                });
            }
        }
        // The publishing bodies: the ISO default rebuilds when the wire
        // carries any publisher key (the reference's
        // `copublishers_from_kv` mirrors `Builder#parse`).
        if kind != DirectivesSupplement {
            let publisher = hash.get("publisher").and_then(Value::as_str);
            let copublishers = hash.get("copublishers").and_then(Value::as_array);
            if publisher.is_some() || copublishers.is_some() {
                identifier.publisher = Some(IsoPublisher {
                    publisher: publisher.unwrap_or("ISO").to_string(),
                    copublisher: copublishers
                        .map(|bodies| {
                            bodies
                                .iter()
                                .filter_map(Value::as_str)
                                .map(str::to_string)
                                .collect()
                        })
                        .unwrap_or_default(),
                });
            }
        } else {
            identifier.supplement_publisher = hash
                .get("publisher")
                .and_then(Value::as_str)
                .map(str::to_string);
        }
        if let Some(code) = hash.get("stage").and_then(Value::as_str) {
            if !code.is_empty() {
                if let Some(entry) = locate_stage_by_code(code, kind.type_key()) {
                    identifier.typed_stage = Some(TypedStageState {
                        entry,
                        original_abbr: entry.abbr.first().map(|abbr| (*abbr).to_string()),
                    });
                }
            }
        }
        if let Some(Value::Array(relations)) = hash.get("relations") {
            for relation in relations {
                identifier.relations.push(Relation::from_hash(relation)?);
            }
        }
        if kind == BundledIdentifier {
            identifier.apply_defaults();
            return Ok(identifier);
        }
        if let Some(base) = hash.get("base") {
            identifier.base = Some(Box::new(Self::from_hash(base)?));
        }
        identifier.supplement_version = hash
            .get("supplement_version")
            .and_then(Value::as_str)
            .map(str::to_string);
        identifier.all_parts = hash.get("all_parts").and_then(Value::as_bool) == Some(true);
        identifier.subgroup = hash
            .get("subgroup")
            .and_then(Value::as_str)
            .map(str::to_string);
        if kind == ConsolidatedIdentifier {
            if let Some(Value::Array(identifiers)) = hash.get("identifiers") {
                for member in identifiers {
                    identifier.identifiers.push(Self::from_hash(member)?);
                }
            }
        }
        identifier.apply_defaults();
        Ok(identifier)
    }
}

/// The URN type tokens that differ from the type key.
const TYPE_CODE_MAP: &[(&str, &str)] = &[
    ("dir", "dir"),
    ("dir-sup", "dir-sup"),
    ("iwa-sup", "iwa-sup"),
];

/// The `JTC 1` directives-supplement body splits into its own two
/// segments (`...:dir:jtc:1:sup`).
fn jct_tail(body: &str) -> Option<Vec<String>> {
    let mut words = body.splitn(2, ' ');
    let first = words.next()?;
    if !first.eq_ignore_ascii_case("JTC") {
        return None;
    }
    let second = words.next()?;
    if second.is_empty() || !second.chars().all(|character| character.is_ascii_digit()) {
        return None;
    }
    Some(vec![first.to_lowercase(), second.to_string()])
}

impl IsoLanguage {
    /// The wire form: `{code, original_code}`, the printed spelling only
    /// when the face carried one.
    fn to_wire(&self) -> Value {
        let mut object = Map::new();
        object.insert("code".to_string(), self.code.clone().into());
        if let Some(original) = &self.original_code {
            object.insert("original_code".to_string(), original.clone().into());
        }
        Value::Object(object)
    }
}

impl IsoEdition {
    /// The wire form: `{number, original_text}`.
    fn to_wire(&self) -> Value {
        let mut object = Map::new();
        if let Some(number) = &self.number {
            object.insert("number".to_string(), number.clone().into());
        }
        if let Some(text) = &self.original_text {
            object.insert("original_text".to_string(), text.clone().into());
        }
        Value::Object(object)
    }
}

/// Read a named text field of an identifier (the wire serializer's
/// committee-document fields).
fn text_field(identifier: &IsoIdentifier, field: &str) -> Option<String> {
    match field {
        "tc_type" => identifier.tc_type.clone(),
        "tc_number" => identifier.tc_number.clone(),
        "sc_type" => identifier.sc_type.clone(),
        "sc_number" => identifier.sc_number.clone(),
        "wg_type" => identifier.wg_type.clone(),
        "wg_number" => identifier.wg_number.clone(),
        other => unreachable!("unexpected committee field {other:?}"),
    }
}

#[cfg(test)]
mod tests {
    use super::{IsoIdentifier, IsoKind};
    use serde_json::json;

    #[test]
    fn international_standard_parses_and_renders() {
        let id = IsoIdentifier::parse("ISO 9001:2015").expect("parse");
        assert_eq!(id.kind, IsoKind::InternationalStandard);
        assert_eq!(id.number.as_deref(), Some("9001"));
        assert_eq!(
            id.date.as_ref().and_then(|d| d.year.as_deref()),
            Some("2015")
        );
        assert_eq!(id.to_human(), "ISO 9001:2015");
        assert_eq!(id.to_urn(), "urn:iso:std:iso:9001");
        // The ISO default publisher stays off the wire.
        assert_eq!(id.to_hash()["publisher"], serde_json::Value::Null);
    }

    #[test]
    fn copublishers_and_languages_ride_the_face() {
        let id = IsoIdentifier::parse("IEC 80601-2-60:2019(en,fr)").expect("parse");
        assert_eq!(id.subpart.as_deref(), Some("60"));
        assert_eq!(id.to_human(), "IEC 80601-2-60:2019(en,fr)");
        assert_eq!(id.to_urn(), "urn:iso:std:iec:80601:-2-60:en,fr");
        assert_eq!(id.to_hash()["publisher"], json!("IEC"));

        // The single-letter face (`E/F/R`) keeps its printed spelling in
        // the human and canonicalizes to the codes in the URN.
        let id = IsoIdentifier::parse("ISO/IEC GUIDE 2:2004(E/F/R)").expect("parse");
        assert_eq!(id.to_human(), "ISO/IEC Guide 2:2004(E/F/R)");
        assert_eq!(id.to_urn(), "urn:iso:std:iso-iec:guide:2:en,fr,ru");
    }

    #[test]
    fn typed_stage_picks_the_long_or_short_face_from_the_spelling() {
        let long = IsoIdentifier::parse("ISO 10231:2003/Amd 1:2015").expect("parse");
        assert_eq!(long.to_human(), "ISO 10231:2003/Amd 1:2015");
        assert_eq!(long.to_urn(), "urn:iso:std:iso:10231:amd:1:2015:v1");

        let short = IsoIdentifier::parse("ISO 105-B01:1994/AMD 1:1998").expect("parse");
        assert_eq!(short.to_human(), "ISO 105-B01:1994/AMD 1:1998");
        assert_eq!(short.to_urn(), "urn:iso:std:iso:105:-B01:amd:1:1998:v1");

        let staged = IsoIdentifier::parse("ISO/CD 14065.2:2018").expect("parse");
        assert_eq!(staged.to_human(), "ISO/CD 14065.2:2018");
        assert_eq!(staged.to_urn(), "urn:iso:std:iso:14065:stage-30.00.v2");
        assert_eq!(
            staged.to_hash()["stage"],
            json!("cdis"),
            "the wire carries the typed-stage code"
        );
    }

    #[test]
    fn amendment_carries_the_amends_edge_and_its_base() {
        let id = IsoIdentifier::parse("ISO 10231:2003/Amd 1:2015").expect("parse");
        assert_eq!(id.kind, IsoKind::Amendment);
        let hash = id.to_hash();
        assert_eq!(hash["relations"][0]["type"], json!("amends"));
        assert_eq!(hash["relations"][0]["targets"][0]["number"], json!("10231"));
        assert_eq!(
            hash["base"]["_type"],
            json!("pubid:iso:international-standard")
        );
        // The corrigendum states no edge.
        let cor = IsoIdentifier::parse("ISO 10360-1:2000/Cor 1:2002").expect("parse");
        assert!(cor.to_hash().get("relations").is_none());
        assert_eq!(cor.to_urn(), "urn:iso:std:iso:10360:-1:cor:1:2002:v1");
    }

    #[test]
    fn supplement_chains_nest_innermost_first() {
        let id =
            IsoIdentifier::parse("ISO/CEI 10164-5:1993/Amd 1:1995/Cor 1:1996(fr)").expect("parse");
        assert_eq!(id.kind, IsoKind::Corrigendum);
        assert_eq!(
            id.to_human(),
            "ISO/CEI 10164-5:1993/Amd 1:1995/Cor 1:1996(fr)"
        );
        assert_eq!(
            id.to_urn(),
            "urn:iso:std:iso-cei:10164:-5:amd:1:1995:v1:cor:1:1996:v1:fr"
        );
        let base = id.base.as_ref().expect("base");
        assert_eq!(base.kind, IsoKind::Amendment);
        assert_eq!(base.to_hash()["relations"][0]["type"], json!("amends"));
    }

    #[test]
    fn the_historic_ballot_face_decodes_to_the_canonical_slash_face() {
        assert_eq!(
            IsoIdentifier::parse("ISO/IEC PDAM 12207")
                .expect("parse")
                .to_human(),
            "ISO/IEC 12207/PDAM 1"
        );
        assert_eq!(
            IsoIdentifier::parse("ISO/IEC FDAM 1 14496-12:2004")
                .expect("parse")
                .to_human(),
            "ISO/IEC 14496-12:2004/FDAM 1"
        );
    }

    #[test]
    fn directives_supplement_and_bundled_faces() {
        let dir = IsoIdentifier::parse("ISO/IEC JTC 1 DIR").expect("parse");
        assert_eq!(dir.kind, IsoKind::Directives);
        assert_eq!(dir.to_human(), "ISO/IEC JTC 1 DIR");
        assert_eq!(dir.to_urn(), "urn:iso:doc:iso-iec:jtc:1:dir");

        let supp =
            IsoIdentifier::parse("ISO/IEC Directives, Part 1 -- Consolidated ISO Supplement")
                .expect("parse");
        assert_eq!(supp.kind, IsoKind::DirectivesSupplement);
        assert_eq!(supp.to_human(), "ISO/IEC DIR 1 ISO SUP");
        assert_eq!(supp.to_urn(), "urn:iso:doc:iso-iec:dir:1:sup:iso");
        assert_eq!(supp.to_hash()["publisher"], json!("ISO"));

        let bundled = IsoIdentifier::parse("ISO/IEC Directives, Part 1:2022 + IEC Supplement:2022")
            .expect("parse");
        assert_eq!(bundled.kind, IsoKind::BundledIdentifier);
        assert_eq!(bundled.to_human(), "ISO/IEC DIR 1:2022 + IEC SUP:2022");
        assert_eq!(
            bundled.to_urn(),
            "urn:iso:doc:iso-iec:dir:1:2022:iec:sup:2022"
        );
    }

    #[test]
    fn committee_documents_and_the_undated_face() {
        let tc = IsoIdentifier::parse("ISO/TC 184/SC 4/WG 3 N 123").expect("parse");
        assert_eq!(tc.kind, IsoKind::TcDocument);
        assert_eq!(tc.to_human(), "ISO/TC 184/SC 4/WG 3 N 123");
        assert_eq!(tc.to_urn(), "urn:iso:doc:iso:tc:184:sc-4:wg-3:123");

        let undated = IsoIdentifier::parse("ISO 16634:--").expect("parse");
        assert_eq!(undated.to_human(), "ISO 16634:--");
        assert_eq!(undated.to_urn(), "urn:iso:std:iso:16634");
        assert_eq!(undated.to_hash()["undated"], json!(true));
    }

    #[test]
    fn the_normalizer_peels_the_cyrillic_head() {
        let id = IsoIdentifier::parse("ИСО/МЭК 76:2008").expect("parse");
        assert_eq!(id.to_human(), "ISO/IEC 76:2008");
        let id = IsoIdentifier::parse("ИСО/ПМС 1956/2 # ПМС is DIS").expect("parse");
        assert_eq!(id.to_human(), "ISO/DIS 1956-2");
    }

    #[test]
    fn workshop_agreements_print_no_publisher() {
        let id = IsoIdentifier::parse("IWA 14-1:2013").expect("parse");
        assert_eq!(id.kind, IsoKind::InternationalWorkshopAgreement);
        assert_eq!(id.to_human(), "IWA 14-1:2013");
        assert!(id.publisher.is_none());
        assert_eq!(id.to_urn(), "urn:iso:std:iso:iwa:14:-1");
        let staged = IsoIdentifier::parse("AWI IWA 36").expect("parse");
        assert_eq!(staged.to_human(), "AWI IWA 36");
        assert_eq!(staged.to_urn(), "urn:iso:std:iso:iwa:36:stage-10.99");
    }

    #[test]
    fn round_trips_through_the_hash() {
        for spelling in [
            "ISO 9001:2015",
            "ISO/IEC 27001:2022",
            "ISO/IEC 10646-1:1993/Amd 1:1995/Cor 1:1996(fr)",
            "ISO/IEC DIR 1 IEC SUP Edition 13",
            "ISO/IEC DIR 1:2022 + IEC SUP:2022",
            "ISO/TC 184/SC 4 N 789",
            "ISO/DATA 1:1978",
            "ISO/R 105-1:1959",
            "ISO 16634:--",
            "ISO/CD 14065.2:2018",
            "ISO 1628-5:1998 (R07)",
            "ISO 10086-1:2000 (R05)",
            "ISO 23233:2016+AMD1:2017",
        ] {
            let id = IsoIdentifier::parse(spelling).expect(spelling);
            let hash = id.to_hash();
            let rebuilt = IsoIdentifier::from_hash(&hash).expect("from_hash");
            assert_eq!(rebuilt.to_hash(), hash, "hash round-trip: {spelling}");
            assert_eq!(rebuilt.to_human(), id.to_human(), "human: {spelling}");
            assert_eq!(rebuilt.to_urn(), id.to_urn(), "urn: {spelling}");
        }
    }

    #[test]
    fn the_reaffirmation_marker_is_identity_and_renders_after_the_date() {
        // "(R07)" / "(R10)": the printed digits stay verbatim on
        // `reaffirmation_year` and render after the date (pubid#918). The
        // edition marker either side of it does not survive the canonical
        // render.
        for (input, human, year) in [
            ("ISO 1628-5:1998 (R07)", "ISO 1628-5:1998 (R07)", "07"),
            ("ISO 10086-1:2000 (R05)", "ISO 10086-1:2000 (R05)", "05"),
            (
                "ISO 10086-1:2000 (R05) Ed 1",
                "ISO 10086-1:2000 (R05)",
                "05",
            ),
            (
                "ISO 10303-44:2000 (R05) Ed 2",
                "ISO 10303-44:2000 (R05)",
                "05",
            ),
            ("ISO 15605:2000 Ed 1 (R10)", "ISO 15605:2000 (R10)", "10"),
            ("ISO Guide 27:1983 (R10)", "ISO Guide 27:1983 (R10)", "10"),
            ("ISO GUIDE 27:1983 (R10)", "ISO Guide 27:1983 (R10)", "10"),
            (
                "ISO/IEC Guide 23:1982 (R10)",
                "ISO/IEC Guide 23:1982 (R10)",
                "10",
            ),
            (
                "ISO/IEC GUIDE 23:1982 (R10)",
                "ISO/IEC Guide 23:1982 (R10)",
                "10",
            ),
            (
                "ISO/IEC GUIDE28:2004 (R10)Ed 2",
                "ISO/IEC Guide 28:2004 (R10)",
                "10",
            ),
            ("ISO 5667-7:1993 (R04)", "ISO 5667-7:1993 (R04)", "04"),
            ("ISO 7704:1985 (R15)", "ISO 7704:1985 (R15)", "15"),
        ] {
            let id = IsoIdentifier::parse(input).expect(input);
            assert_eq!(id.reaffirmation_year.as_deref(), Some(year), "{input}");
            assert_eq!(id.to_hash()["reaffirmation_year"], json!(year), "{input}");
            assert_eq!(id.to_human(), human, "{input}");
        }
        // The reaffirmation does not move the RFC 5141 URN.
        assert_eq!(
            IsoIdentifier::parse("ISO 1628-5:1998 (R07)")
                .expect("parse")
                .to_urn(),
            "urn:iso:std:iso:1628:-5"
        );
        assert_eq!(
            IsoIdentifier::parse("ISO 10086-1:2000 (R05)")
                .expect("parse")
                .to_urn(),
            "urn:iso:std:iso:10086:-1"
        );
    }

    #[test]
    fn the_half_date_chain_rewrites_onto_the_slash_chain() {
        // The space-attached AMD/CORR/SUPP chain with a parenthesised
        // (MM/YY) half-date normalizes onto the grammar's slash chain with
        // a month+year date (pubid#918).
        let cor = IsoIdentifier::parse("ISO/IEC 14443-2 AMD 1 CORR 1 (11/07)").expect("parse");
        assert_eq!(cor.kind, IsoKind::Corrigendum);
        assert_eq!(cor.to_human(), "ISO/IEC 14443-2/Amd 1/Cor 1:2007-11");
        assert_eq!(
            cor.to_urn(),
            "urn:iso:std:iso-iec:14443:-2:amd:1:v1:cor:1:2007:v1"
        );
        let hash = cor.to_hash();
        assert_eq!(hash["year"], json!("2007"));
        assert_eq!(hash["month"], json!("11"));
        assert_eq!(hash["base"]["_type"], json!("pubid:iso:amendment"));
        assert_eq!(hash["base"]["relations"][0]["type"], json!("amends"));
        let rebuilt = IsoIdentifier::from_hash(&hash).expect("from_hash");
        assert_eq!(rebuilt.to_hash(), hash);

        let supp = IsoIdentifier::parse("ISO/IEC Guide 98-3 SUPP1 (11/08)").expect("parse");
        assert_eq!(supp.kind, IsoKind::Supplement);
        assert_eq!(supp.to_human(), "ISO/IEC Guide 98-3/Suppl 1:2008-11");
        assert_eq!(
            supp.to_urn(),
            "urn:iso:std:iso-iec:guide:98:-3:sup:1:2008:v1"
        );
        assert_eq!(supp.to_hash()["year"], json!("2008"));
        assert_eq!(supp.to_hash()["month"], json!("11"));
    }

    #[test]
    fn the_consolidated_amendment_bundles_its_members() {
        // "ISO 23233:2016+A1:2017" -> the IEC/ISO glued "+AMD1:2017"
        // canonical form: a consolidated identifier whose `identifiers`
        // hold the base and the amendment layer (pubid#918).
        for (input, human, urn, amendment_year) in [
            (
                "ISO 23233:2016+A1:2017",
                "ISO 23233:2016+AMD1:2017",
                "urn:iso:std:iso:23233:amd:1:2017:v1",
                "2017",
            ),
            (
                "ISO 23233:2016+AMD1:2017",
                "ISO 23233:2016+AMD1:2017",
                "urn:iso:std:iso:23233:amd:1:2017:v1",
                "2017",
            ),
            (
                "ISO 10033-1:2011+A1:2024",
                "ISO 10033-1:2011+AMD1:2024",
                "urn:iso:std:iso:10033:-1:amd:1:2024:v1",
                "2024",
            ),
            (
                "ISO 30134-2:2016+A1:2018",
                "ISO 30134-2:2016+AMD1:2018",
                "urn:iso:std:iso:30134:-2:amd:1:2018:v1",
                "2018",
            ),
        ] {
            let id = IsoIdentifier::parse(input).expect(input);
            assert_eq!(id.kind, IsoKind::ConsolidatedIdentifier, "{input}");
            assert_eq!(id.to_human(), human, "{input}");
            assert_eq!(id.to_urn(), urn, "{input}");
            let hash = id.to_hash();
            assert_eq!(
                hash["_type"],
                json!("pubid:iso:consolidated-identifier"),
                "{input}"
            );
            assert_eq!(
                hash["relations"][0]["type"],
                json!("consolidates"),
                "{input}"
            );
            assert_eq!(
                hash["relations"][0]["targets"][0]["_type"],
                json!("pubid:iso:international-standard"),
                "{input}"
            );
            assert_eq!(
                hash["identifiers"].as_array().map(Vec::len),
                Some(2),
                "{input}"
            );
            assert_eq!(
                hash["identifiers"][1]["_type"],
                json!("pubid:iso:amendment"),
                "{input}"
            );
            assert_eq!(hash["identifiers"][1]["number"], json!("1"), "{input}");
            assert_eq!(
                hash["identifiers"][1]["year"],
                json!(amendment_year),
                "{input}"
            );
            let rebuilt = IsoIdentifier::from_hash(&hash).expect("from_hash");
            assert_eq!(rebuilt.to_hash(), hash, "{input}");
            assert_eq!(rebuilt.to_human(), human, "{input}");
            assert_eq!(rebuilt.to_urn(), urn, "{input}");
        }
    }

    #[test]
    fn the_catalogue_tranche_d_folds_parse() {
        for (input, human) in [
            ("ISO/IEC 55002 Advanced Access", "ISO/IEC 55002"),
            ("ISO/IEC 55001 Advanced Access", "ISO/IEC 55001"),
            ("Advanced Access ISO/IEC 20000-1", "ISO/IEC 20000-1"),
            ("ISO 10303-108:2005 CD-ROM Ed 1", "ISO 10303-108:2005"),
            ("ISO/IEC 27001:2022 - SME", "ISO/IEC 27001:2022"),
            ("ISO/IEC T0-4:2010 Ed 1", "ISO/IEC TR 0-4:2010"),
            ("ISO/IEC T2:2012 ED1", "ISO/IEC TR 2:2012"),
            ("ISO 22301 Features and benefits-2016", "ISO 22301"),
            ("ISO 9001:2000 Insight Guidance CD", "ISO 9001:2000"),
        ] {
            let id = crate::iso::IsoIdentifier::parse(input)
                .unwrap_or_else(|err| panic!("{input}: {err}"));
            assert_eq!(id.to_human(), human, "{input}");
            let reparsed = crate::iso::IsoIdentifier::parse(human).expect("re-parse");
            assert_eq!(reparsed.to_hash(), id.to_hash(), "{input}");
        }
    }
}
