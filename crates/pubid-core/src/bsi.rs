//! The `bsi` flavor: the British Standards Institution designations
//! (`lib/pubid/bsi/`) — the 30-class catalogue surface the gem's
//! `Pubid::Bsi` carries.
//!
//! ```text
//! BS 5950-1:2000                       a British Standard with a part
//! BS 1374/K:1972                       the slash supplement code
//! BS 1000[64]:1984                     the bracketed iteration
//! BS 3A 212:1993                       the aerospace series prefix
//! BS 2A 241:2005+A2:2011               a consolidated edition
//! BSI Flex 1886 v2.0:2024-09           the Flex version / month form
//! DD 136-2:1986                        Draft Document (typed stage)
//! BS EN 1073-2:2002                    an adopted European norm
//! BS ISO 105-B06:2020                  an adopted international standard
//! NA to BS EN 1996-1-2:2005            the national annex
//! BS 1902-2.3:Addendum No. 1:1976      the addendum document
//! BS 1000:Aux 1e [71+73]:2001          the word-form supplement document
//! BS 1035-40, 1172-74, 1861, 1954:1964 a bundled identifier list
//! BS ISO 20400 + BS ISO 44001 + …      a cross-flavor set
//! ```
//!
//! The artifact is the contract: parse runs through the vendored
//! pubid-grammar envelope (`artifacts/bsi.json`, byte-copied at the pinned
//! `grammar_ref` — see `/pins.yaml`), whose single `identifier` entry binds
//! a flat capture wire. The builder is the gem's `builder.rb` cast over the
//! bound captures, with the pubid-ts delta (`src/flavors/bsi/`) as its
//! line-for-line template.
//!
//! The Ruby-side `preparse` folds are NOT in the grammar (pubid#912
//! Tranche A): the `BSI ` prefix strip (PAS/PD/DD/BIP/BS), the lower-case
//! `Bs ` series, the glued `BS ENISO`, the upper-case `NA TO`, the
//! typographic hyphens (U+2010–U+2013, U+2212) and the space-separated
//! year (`BS 236 1929` → `BS 236:1929`) — mirrored here in the gem's
//! order, anchored at the start, with the same character set.
//!
//! The adoption wrappers hold a foreign identifier on `base` (the ISO /
//! IEC / CEN-CENELEC document they adopt); it round-trips through the
//! shared [`crate::conformance::Identifier`] dispatch.
//!
//! The flavor's parse entry is [`parse_entry`], not a `BsiIdentifier`
//! constructor: the reference's `Pubid::Bsi::Identifier.parse` hands two
//! kinds of input to another flavor's parser and returns that flavor's
//! identifier — a bare IEC identifier carrying an IEC-only suffix (the
//! VAP suffixes, the `+AMD1:` consolidated supplements), and a bare
//! adopted string (`EN 50581:2012`, `ISO 9001:2015`), which the builder
//! returns as-is (`builder.rb#build_adopted_identifier`).

use serde_json::{Map, Value};

use crate::artifact::bsi_artifact;
use crate::conformance::Identifier;
use crate::error::Result;
use crate::relation::{EqualityIgnored, Relation};

/// The artifact entry the grammar exposes.
pub const ENTRY: &str = "identifier";

/// The polymorphic `_type` prefix every BSI class tags.
pub const KIND_PREFIX: &str = "pubid:bsi:";

/// The bsi flavor's parse entry (the reference's
/// `Pubid::Bsi::Identifier.parse`): the IEC delegation comes first — a
/// bare IEC identifier carrying an IEC-only suffix (`\bIEC\b` plus a VAP
/// suffix or a `+AMD1:` / `+COR1:` consolidated supplement) goes to the
/// `iec` flavor's parser — then the `preparse` folds, the baked artifact
/// and the builder, whose bare adopted strings come back as the adopted
/// identifier itself.
pub fn parse_entry(input: &str) -> Result<Identifier> {
    // `/\bIEC\b/ && (/\s+(CSV|CMV|RLV|SER|EXV|PAC|PRV)\b/ || /\+AMD\d+:/ || /\+COR\d+:/)`
    let iec_word = crate::regex_cache::cached_regex(r"\bIEC\b");
    let iec_only_suffix = crate::regex_cache::cached_regex(
        r"\s+(?:CSV|CMV|RLV|SER|EXV|PAC|PRV)\b|\+AMD[0-9]+:|\+COR[0-9]+:",
    );
    if iec_word.is_match(input) && iec_only_suffix.is_match(input) {
        return crate::conformance::flavor_impl("iec")
            .expect("the iec flavor is implemented")
            .parse(input);
    }
    let cleaned = build::preparse(input);
    let artifact = bsi_artifact()?;
    let bound = artifact.parse_and_bind(ENTRY, &cleaned)?;
    let tree = build::bound_tree(&bound);
    let identifier = match build::build_tree(&tree)? {
        build::BsiBuilt::Bsi(identifier) => Identifier::Bsi(identifier),
        build::BsiBuilt::Adopted(adopted) => adopted,
    };
    reject_base_less_national_annex(&identifier)?;
    Ok(identifier)
}

/// `NA0008` / `NA 0008` / `NA0001-NA0006` — the grammar's bare `na` type
/// token followed by a number — parses into a NationalAnnex with no base
/// document. That abbreviated face is NOT a BSI designation: a BSI
/// national annex is always "NA to BS …" / "NA to BS EN …", carrying
/// the standard it annotates in `base`. The bare `NA<n>` token is the
/// AIA metric-series National Aerospace Standard ("NA0008", "NA 0132",
/// "NA0001-NA0006", pubid#936), owned by the aia flavour.
///
/// Left building, a base-less annex rendered "NA to BS 0008", which
/// re-parses as a DIFFERENT identifier (an annex with base BS 0008) —
/// `parse(render(x)).to_hash != x.to_hash` (pubid#951). Rejected at
/// parse (the #727 shape ruling); the walk reaches a base-less annex
/// under the wrappers too ("NA0008 (all parts)", "NA 0008 Expert
/// Commentary", "NA0008+A1:2012"). from_hash stays open (stored-data
/// compatibility): no parse produces the shape, and no stored row
/// carries it.
const BASE_LESS_NATIONAL_ANNEX_MESSAGE: &str =
    "the bare NA token with a number (e.g. \"NA0008\", \"NA 0008\") is \
     not a BSI designation: a BSI national annex is always \"NA to \
     BS …\" (the standard it annotates), and the bare NA<n> spelling \
     is the AIA metric-series National Aerospace Standard";

/// Reject a base-less NationalAnnex anywhere in the built identifier
/// graph: the wrapper's `base` and the members of an `identifiers`
/// collection (ConsolidatedIdentifier, AllParts).
fn reject_base_less_national_annex(identifier: &Identifier) -> Result<()> {
    if let Identifier::Bsi(identifier) = identifier {
        walk_for_base_less_annex(identifier)?;
    }
    Ok(())
}

fn walk_for_base_less_annex(identifier: &BsiIdentifier) -> Result<()> {
    if identifier.kind == BsiKind::NationalAnnex && identifier.base.is_none() {
        return Err(crate::error::Error::InvalidHash {
            detail: BASE_LESS_NATIONAL_ANNEX_MESSAGE.to_string(),
        });
    }
    if let Some(base) = &identifier.base {
        if let BsiBase::Bsi(inner) = &**base {
            walk_for_base_less_annex(inner)?;
        }
    }
    for member in &identifier.identifiers {
        walk_for_base_less_annex(member)?;
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// The typed-stage registry
// ---------------------------------------------------------------------------

/// One row of the BSI typed-stage registry (the gem's
/// `TYPED_STAGES_REGISTRY`; the pubid-ts `TYPED_STAGES_REGISTRY`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BsiStage {
    /// The registry code (`pubbs`, `pubpd`, …).
    pub code: &'static str,
    /// The stage code (`published`, `draft`).
    pub stage_code: &'static str,
    /// The type code (`bs`, `pd`, `pas`, …).
    pub type_code: &'static str,
    /// The printed abbreviations the `type` token may carry.
    pub abbr: &'static [&'static str],
    /// The human name.
    pub name: &'static str,
    /// The harmonized stages.
    pub harmonized: &'static [&'static str],
}

/// The BSI typed-stage registry (18 rows, the published faces the
/// catalogue prints).
pub const TYPED_STAGES: &[BsiStage] = &[
    BsiStage {
        code: "pubbs",
        stage_code: "published",
        type_code: "bs",
        abbr: &["BS"],
        name: "British Standard",
        harmonized: &["60.00", "60.60"],
    },
    BsiStage {
        code: "drbs",
        stage_code: "draft",
        type_code: "bs",
        abbr: &["Draft BS", "DBS"],
        name: "Draft British Standard",
        harmonized: &["30.00", "30.20", "30.60", "40.00", "40.20", "40.60"],
    },
    BsiStage {
        code: "pubpd",
        stage_code: "published",
        type_code: "pd",
        abbr: &["PD"],
        name: "Published Document",
        harmonized: &["60.00", "60.60"],
    },
    BsiStage {
        code: "pubpas",
        stage_code: "published",
        type_code: "pas",
        abbr: &["PAS"],
        name: "Publicly Available Specification",
        harmonized: &["60.00", "60.60"],
    },
    BsiStage {
        code: "pubna",
        stage_code: "published",
        type_code: "na",
        abbr: &["NA"],
        name: "National Annex",
        harmonized: &["60.00", "60.60"],
    },
    BsiStage {
        code: "pubdd",
        stage_code: "published",
        type_code: "dd",
        abbr: &["DD"],
        name: "Draft Document",
        harmonized: &["60.00", "60.60"],
    },
    BsiStage {
        code: "pubflex",
        stage_code: "published",
        type_code: "flex",
        abbr: &["Flex", "BSI Flex"],
        name: "BSI Flex",
        harmonized: &["60.00", "60.60"],
    },
    BsiStage {
        code: "pubhandbook",
        stage_code: "published",
        type_code: "handbook",
        abbr: &["Handbook", "HB"],
        name: "BSI Handbook",
        harmonized: &["60.00", "60.60"],
    },
    BsiStage {
        code: "pubpp",
        stage_code: "published",
        type_code: "pp",
        abbr: &["PP"],
        name: "Published Practice",
        harmonized: &["60.00", "60.60"],
    },
    BsiStage {
        code: "pubbip",
        stage_code: "published",
        type_code: "bip",
        abbr: &["BIP"],
        name: "British Industrial Practice",
        harmonized: &["60.00", "60.60"],
    },
    BsiStage {
        code: "pubaerospace",
        stage_code: "published",
        type_code: "aerospace",
        abbr: &[
            "BS A", "BS AU", "BS C", "BS M", "BS S", "BS L", "BS TA", "BS MA", "BS PL", "BS QC",
            "BS G", "BS HC", "BS F", "BS X", "BS B",
        ],
        name: "Aerospace/Specialized British Standard",
        harmonized: &["60.00", "60.60"],
    },
    BsiStage {
        code: "pubindex",
        stage_code: "published",
        type_code: "index",
        abbr: &["Index"],
        name: "BSI Index",
        harmonized: &["60.00", "60.60"],
    },
    BsiStage {
        code: "pubmethod",
        stage_code: "published",
        type_code: "method",
        abbr: &["Method", "Methods"],
        name: "BSI Method",
        harmonized: &["60.00", "60.60"],
    },
    BsiStage {
        code: "pubsection",
        stage_code: "published",
        type_code: "section",
        abbr: &["Section"],
        name: "BSI Section",
        harmonized: &["60.00", "60.60"],
    },
    BsiStage {
        code: "pubdisc",
        stage_code: "published",
        type_code: "disc",
        abbr: &["DISC"],
        name: "DISC",
        harmonized: &["60.00", "60.60"],
    },
    BsiStage {
        code: "pubdetailed_spec",
        stage_code: "published",
        type_code: "detailed_specification",
        abbr: &["DETAILED SPEC"],
        name: "Detailed Specification",
        harmonized: &["60.00", "60.60"],
    },
    BsiStage {
        code: "standalone_amendment",
        stage_code: "published",
        type_code: "amendment",
        abbr: &["AMD"],
        name: "Amendment",
        harmonized: &["60.00", "60.60"],
    },
    // pubid#912 Tranche B — EP resolves to the ElectronicBook class.
    BsiStage {
        code: "pubep",
        stage_code: "published",
        type_code: "ep",
        abbr: &["EP"],
        name: "Electronic Publication",
        harmonized: &["60.00", "60.60"],
    },
    BsiStage {
        code: "pubts",
        stage_code: "published",
        type_code: "ts",
        abbr: &["TS"],
        name: "Technical Specification",
        harmonized: &["60.00", "60.60"],
    },
];

/// The default stage: a published British Standard.
pub fn default_stage() -> &'static BsiStage {
    &TYPED_STAGES[0]
}

/// `locateStage`: the registry row whose abbreviation list holds `abbr`
/// (case-insensitive).
fn locate_stage(abbr: &str) -> Option<&'static BsiStage> {
    let needle = abbr.trim().to_uppercase();
    TYPED_STAGES
        .iter()
        .find(|stage| stage.abbr.iter().any(|a| a.to_uppercase() == needle))
}

/// The registry row for a `typed_stage.code` wire value.
fn stage_by_code(code: &str) -> Option<&'static BsiStage> {
    TYPED_STAGES.iter().find(|stage| stage.code == code)
}

/// The registry row for a `type.type_code` wire value.
fn stage_by_type_code(type_code: &str) -> Option<&'static BsiStage> {
    TYPED_STAGES
        .iter()
        .find(|stage| stage.type_code == type_code)
}

// ---------------------------------------------------------------------------
// The concrete classes
// ---------------------------------------------------------------------------

/// What concrete BSI class an identifier belongs to (the polymorphic
/// `_type` tag drives the render shape and the wire block).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BsiKind {
    /// The generic base (`pubid:bsi:identifier`) — bundled members.
    Identifier,
    BritishStandard,
    DraftDocument,
    PublishedDocument,
    PubliclyAvailableSpecification,
    TechnicalSpecification,
    ElectronicBook,
    AerospaceStandard,
    Flex,
    Index,
    SupplementaryIndex,
    ExplanatorySupplement,
    Method,
    TestMethod,
    Section,
    DetailedSpecification,
    Disc,
    StandaloneAmendment,
    CommitteeDocument,
    SupplementDocument,
    AddendumDocument,
    BundledIdentifier,
    Set,
    Amendment,
    Corrigendum,
    ExpertCommentary,
    ValueAddedPublication,
    NationalAnnex,
    AdoptedEuropeanNorm,
    AdoptedInternationalStandard,
    ConsolidatedIdentifier,
}

use BsiKind::*;

impl BsiKind {
    /// The polymorphic `_type` tag.
    pub fn type_tag(self) -> &'static str {
        match self {
            Identifier => "pubid:bsi:identifier",
            BritishStandard => "pubid:bsi:british-standard",
            DraftDocument => "pubid:bsi:draft-document",
            PublishedDocument => "pubid:bsi:published-document",
            PubliclyAvailableSpecification => "pubid:bsi:publicly-available-specification",
            TechnicalSpecification => "pubid:bsi:technical-specification",
            ElectronicBook => "pubid:bsi:electronic-book",
            AerospaceStandard => "pubid:bsi:aerospace-standard",
            Flex => "pubid:bsi:flex",
            Index => "pubid:bsi:index",
            SupplementaryIndex => "pubid:bsi:supplementary-index",
            ExplanatorySupplement => "pubid:bsi:explanatory-supplement",
            Method => "pubid:bsi:method",
            TestMethod => "pubid:bsi:test-method",
            Section => "pubid:bsi:section",
            DetailedSpecification => "pubid:bsi:detailed-specification",
            Disc => "pubid:bsi:disc",
            StandaloneAmendment => "pubid:bsi:standalone-amendment",
            CommitteeDocument => "pubid:bsi:committee-document",
            SupplementDocument => "pubid:bsi:supplement-document",
            AddendumDocument => "pubid:bsi:addendum-document",
            BundledIdentifier => "pubid:bsi:bundled-identifier",
            Set => "pubid:bsi:set",
            Amendment => "pubid:bsi:amendment",
            Corrigendum => "pubid:bsi:corrigendum",
            ExpertCommentary => "pubid:bsi:expert-commentary",
            ValueAddedPublication => "pubid:bsi:value-added-publication",
            NationalAnnex => "pubid:bsi:national-annex",
            AdoptedEuropeanNorm => "pubid:bsi:adopted-european-norm",
            AdoptedInternationalStandard => "pubid:bsi:adopted-international-standard",
            ConsolidatedIdentifier => "pubid:bsi:consolidated-identifier",
        }
    }

    /// The class a bound `type` token selects (the `TYPE_CLASSES`
    /// table); `None` falls back to the British Standard default.
    fn from_type_code(type_code: &str) -> Option<Self> {
        match type_code {
            "bs" => Some(BritishStandard),
            "dd" => Some(DraftDocument),
            "pd" => Some(PublishedDocument),
            "pas" => Some(PubliclyAvailableSpecification),
            "ts" => Some(TechnicalSpecification),
            "ep" => Some(ElectronicBook),
            "aerospace" => Some(AerospaceStandard),
            "flex" => Some(Flex),
            "index" => Some(Index),
            "method" => Some(Method),
            "test_method" => Some(TestMethod),
            "section" => Some(Section),
            "detailed_specification" => Some(DetailedSpecification),
            "disc" => Some(Disc),
            "amendment" => Some(StandaloneAmendment),
            "committee_document" => Some(CommitteeDocument),
            "na" => Some(NationalAnnex),
            _ => None,
        }
    }

    /// The `_type` tag's class.
    pub fn from_type_tag(tag: &str) -> Option<Self> {
        let rest = tag.strip_prefix(KIND_PREFIX)?;
        let kind = match rest {
            "identifier" => Identifier,
            "british-standard" => BritishStandard,
            "draft-document" => DraftDocument,
            "published-document" => PublishedDocument,
            "publicly-available-specification" => PubliclyAvailableSpecification,
            "technical-specification" => TechnicalSpecification,
            "electronic-book" => ElectronicBook,
            "aerospace-standard" => AerospaceStandard,
            "flex" => Flex,
            "index" => Index,
            "supplementary-index" => SupplementaryIndex,
            "explanatory-supplement" => ExplanatorySupplement,
            "method" => Method,
            "test-method" => TestMethod,
            "section" => Section,
            "detailed-specification" => DetailedSpecification,
            "disc" => Disc,
            "standalone-amendment" => StandaloneAmendment,
            "committee-document" => CommitteeDocument,
            "supplement-document" => SupplementDocument,
            "addendum-document" => AddendumDocument,
            "bundled-identifier" => BundledIdentifier,
            "set" => Set,
            "amendment" => Amendment,
            "corrigendum" => Corrigendum,
            "expert-commentary" => ExpertCommentary,
            "value-added-publication" => ValueAddedPublication,
            "national-annex" => NationalAnnex,
            "adopted-european-norm" => AdoptedEuropeanNorm,
            "adopted-international-standard" => AdoptedInternationalStandard,
            "consolidated-identifier" => ConsolidatedIdentifier,
            _ => return None,
        };
        Some(kind)
    }
}

// ---------------------------------------------------------------------------
// The identifier
// ---------------------------------------------------------------------------

/// A BSI identifier (the single struct the 30 classes share; the kind
/// selects the `_type` tag and the render shape).
#[derive(Debug, Clone, PartialEq)]
pub struct BsiIdentifier {
    /// The concrete class.
    pub kind: BsiKind,
    /// The publisher body (`BS` when absent — the default never
    /// serializes; a `DD`/`PD`/`DISC` prefix does).
    pub publisher: Option<String>,
    pub prefix: Option<String>,
    pub flex_prefix: Option<String>,
    pub number: Option<String>,
    pub iteration: Option<String>,
    pub part: Option<String>,
    pub subpart: Option<String>,
    pub group_id: Option<String>,
    pub part_id: Option<String>,
    pub section_id: Option<String>,
    pub space_separated_section: bool,
    pub second_number: Option<String>,
    /// The publication year (`date.year`).
    pub date: Option<String>,
    pub edition: Option<String>,
    pub month: Option<u32>,
    pub translation_lang: Option<String>,
    pub translation_upper: Option<String>,
    pub explicit_prefix: bool,
    pub explicit_publisher: bool,
    pub space_separated_part: bool,
    pub supplement_code: Option<String>,
    pub print_code: Option<String>,
    pub print_code_sep: Option<String>,
    pub revision: Option<String>,
    pub revision_sep: Option<String>,
    pub dotted_part: bool,
    /// pubid#912 Tranche B — the slash sub-part face (`BS 1673-5/5.1:1963`).
    pub slash_subpart: Option<String>,
    pub reaffirmation_year: Option<String>,
    /// The selected typed stage (`None` = the default `pubbs`).
    pub stage: Option<&'static BsiStage>,
    // index
    pub issue_number: Option<String>,
    pub index_format: Option<String>,
    // method
    pub method_code: Option<String>,
    pub method_to: Option<String>,
    pub method_and: Option<String>,
    pub is_plural: bool,
    // test-method
    pub test_series: Option<String>,
    pub test_id: Option<String>,
    // section
    pub section_format: Option<String>,
    /// pubid#912 Tranche B — the Chapter suffix (`BS 1133 Section 7 Chapter 7.5:1981`).
    pub chapter_id: Option<String>,
    // detailed-specification
    pub spec_code: Option<String>,
    // standalone-amendment
    pub corrigendum: bool,
    pub parenthesized: bool,
    // supplement-document
    pub supplement_number: Option<String>,
    pub supplement_year: Option<i64>,
    pub supplement_type: Option<String>,
    pub reverse_format: bool,
    pub separator: Option<String>,
    pub supplement_word: Option<String>,
    // addendum-document
    pub addendum_number: Option<String>,
    pub addendum_year: Option<i64>,
    pub addendum_type: Option<String>,
    // bundled / set / consolidated
    pub bundle_type: Option<String>,
    pub common_year: Option<String>,
    pub identifiers: Vec<BsiIdentifier>,
    pub separators: Vec<String>,
    pub relations: EqualityIgnored<Vec<Relation>>,
    // wrappers
    pub base: Option<Box<BsiBase>>,
    // committee-document (pubid#912 Tranche B spelling facets)
    pub dc_tail: Option<String>,
    pub dc_prefix: Option<String>,
    pub format: Option<String>,
    pub topic: Option<String>,
    pub na_supplements: Vec<BsiIdentifier>,
    pub translation_suffix_type: Option<String>,
    pub expert_commentary: bool,
    pub expert_commentary_topic: Option<String>,
    // amendment
    pub amd_suffix_form: bool,
    /// A supplement's own year (the amendment / corrigendum `year`).
    pub year: Option<String>,
}

/// A wrapper's base: a BSI identifier or a foreign (ISO / IEC /
/// CEN-CENELEC) document the adoption wraps.
#[derive(Debug, Clone, PartialEq)]
pub enum BsiBase {
    /// A nested BSI identifier (amendment, expert commentary, addendum…).
    Bsi(Box<BsiIdentifier>),
    /// The foreign adopted document (ISO / IEC / CEN-CENELEC).
    Foreign(Box<crate::conformance::Identifier>),
}

impl BsiBase {
    /// The canonical hash of the wrapped document.
    pub fn to_hash(&self) -> Value {
        match self {
            BsiBase::Bsi(id) => id.to_hash(),
            BsiBase::Foreign(id) => id.to_hash(),
        }
    }

    /// The human face of the wrapped document.
    pub fn to_human(&self) -> String {
        match self {
            BsiBase::Bsi(id) => id.to_human(),
            BsiBase::Foreign(id) => id.to_human(),
        }
    }
}

impl BsiIdentifier {
    /// An empty identifier of the given kind.
    ///
    /// `pub(crate)`: the compiled `bsi_pfs` twin builds the same identity
    /// over its own bound map and starts from the same empty shape (one
    /// scheme, one column set).
    pub(crate) fn empty(kind: BsiKind) -> Self {
        BsiIdentifier {
            kind,
            publisher: None,
            prefix: None,
            flex_prefix: None,
            number: None,
            iteration: None,
            part: None,
            subpart: None,
            group_id: None,
            part_id: None,
            section_id: None,
            space_separated_section: false,
            second_number: None,
            date: None,
            edition: None,
            month: None,
            translation_lang: None,
            translation_upper: None,
            explicit_prefix: false,
            explicit_publisher: false,
            space_separated_part: false,
            supplement_code: None,
            print_code: None,
            print_code_sep: None,
            revision: None,
            revision_sep: None,
            dotted_part: false,
            slash_subpart: None,
            reaffirmation_year: None,
            stage: None,
            issue_number: None,
            index_format: None,
            method_code: None,
            method_to: None,
            method_and: None,
            is_plural: false,
            test_series: None,
            test_id: None,
            section_format: None,
            chapter_id: None,
            spec_code: None,
            corrigendum: false,
            parenthesized: false,
            supplement_number: None,
            supplement_year: None,
            supplement_type: None,
            reverse_format: false,
            separator: None,
            supplement_word: None,
            addendum_number: None,
            addendum_year: None,
            addendum_type: None,
            bundle_type: None,
            common_year: None,
            identifiers: Vec::new(),
            separators: Vec::new(),
            relations: EqualityIgnored(Vec::new()),
            base: None,
            dc_tail: None,
            dc_prefix: None,
            format: None,
            topic: None,
            na_supplements: Vec::new(),
            translation_suffix_type: None,
            expert_commentary: false,
            expert_commentary_topic: None,
            amd_suffix_form: false,
            year: None,
        }
    }

    /// The publisher body, with the `BS` default applied.
    fn publisher_body(&self) -> &str {
        self.publisher.as_deref().unwrap_or("BS")
    }

    /// The canonical hash (`_type`-tagged attribute record).
    pub fn to_hash(&self) -> Value {
        let mut object = Map::new();
        object.insert("_type".into(), self.kind.type_tag().into());

        // Special wire blocks.
        match self.kind {
            Amendment | Corrigendum => {
                self.emit_amendment(&mut object);
                return Value::Object(object);
            }
            ConsolidatedIdentifier => {
                self.emit_consolidated(&mut object);
                return Value::Object(object);
            }
            _ => {}
        }

        self.emit_common(&mut object);

        match self.kind {
            Index => {
                if let Some(issue_number) = &self.issue_number {
                    object.insert("issue_number".into(), issue_number.clone().into());
                }
                if let Some(format) = &self.index_format {
                    object.insert("index_format".into(), format.clone().into());
                }
            }
            Method => {
                for (key, value) in [
                    ("method_code", &self.method_code),
                    ("method_to", &self.method_to),
                    ("method_and", &self.method_and),
                ] {
                    if let Some(value) = value {
                        object.insert(key.into(), value.clone().into());
                    }
                }
                object.insert("is_plural".into(), Value::Bool(self.is_plural));
            }
            TestMethod => {
                for (key, value) in [
                    ("test_series", &self.test_series),
                    ("test_id", &self.test_id),
                ] {
                    if let Some(value) = value {
                        object.insert(key.into(), value.clone().into());
                    }
                }
            }
            Section => {
                if let Some(format) = &self.section_format {
                    object.insert("section_format".into(), format.clone().into());
                }
                if let Some(chapter_id) = &self.chapter_id {
                    object.insert("chapter_id".into(), chapter_id.clone().into());
                }
            }
            CommitteeDocument => {
                for (key, value) in [("dc_tail", &self.dc_tail), ("dc_prefix", &self.dc_prefix)] {
                    if let Some(value) = value {
                        object.insert(key.into(), value.clone().into());
                    }
                }
            }
            DetailedSpecification => {
                if let Some(code) = &self.spec_code {
                    object.insert("spec_code".into(), serde_json::json!({ "value": code }));
                }
            }
            StandaloneAmendment => {
                if self.corrigendum {
                    object.insert("corrigendum".into(), Value::Bool(true));
                }
                if self.parenthesized {
                    object.insert("parenthesized".into(), Value::Bool(true));
                }
            }
            SupplementDocument => {
                self.emit_supplement_document(&mut object);
            }
            AddendumDocument => {
                self.emit_addendum_document(&mut object);
            }
            BundledIdentifier => {
                object.insert(
                    "identifiers".into(),
                    Value::Array(
                        self.identifiers
                            .iter()
                            .map(BsiIdentifier::to_hash)
                            .collect(),
                    ),
                );
                if !self.separators.is_empty() {
                    object.insert(
                        "separators".into(),
                        Value::Array(
                            self.separators
                                .iter()
                                .map(|s| Value::String(s.clone()))
                                .collect(),
                        ),
                    );
                }
                if let Some(year) = &self.common_year {
                    object.insert("common_year".into(), serde_json::json!({ "year": year }));
                }
                if let Some(bundle_type) = &self.bundle_type {
                    object.insert("bundle_type".into(), bundle_type.clone().into());
                }
            }
            Set => {
                object.insert(
                    "identifiers".into(),
                    Value::Array(
                        self.identifiers
                            .iter()
                            .map(BsiIdentifier::to_hash)
                            .collect(),
                    ),
                );
                if !self.separators.is_empty() {
                    object.insert(
                        "separators".into(),
                        Value::Array(
                            self.separators
                                .iter()
                                .map(|s| Value::String(s.clone()))
                                .collect(),
                        ),
                    );
                }
            }
            ExpertCommentary => {
                self.emit_base(&mut object);
                if let Some(format) = &self.format {
                    object.insert("format".into(), format.clone().into());
                }
                if let Some(topic) = &self.topic {
                    object.insert("topic".into(), topic.clone().into());
                }
            }
            ValueAddedPublication => {
                self.emit_base(&mut object);
                if let Some(format) = &self.format {
                    object.insert("format".into(), format.clone().into());
                }
                // #number/#year delegate to base (value_added_publication.rb).
                if let Some(base) = &self.base {
                    if let BsiBase::Bsi(base) = base.as_ref() {
                        if let Some(number) = &base.number {
                            object.insert("number".into(), number.clone().into());
                        }
                        if let Some(year) = &base.date {
                            object.insert("year".into(), year.clone().into());
                        }
                    }
                }
            }
            NationalAnnex => {
                self.emit_base(&mut object);
                if !self.na_supplements.is_empty() {
                    object.insert(
                        "na_supplements".into(),
                        Value::Array(
                            self.na_supplements
                                .iter()
                                .map(BsiIdentifier::to_hash)
                                .collect(),
                        ),
                    );
                }
            }
            AdoptedEuropeanNorm | AdoptedInternationalStandard => {
                self.emit_base(&mut object);
                for (key, value) in [
                    ("translation_lang", &self.translation_lang),
                    ("translation_upper", &self.translation_upper),
                    ("translation_suffix_type", &self.translation_suffix_type),
                ] {
                    if let Some(value) = value {
                        object.insert(key.into(), value.clone().into());
                    }
                }
                if self.expert_commentary {
                    object.insert("expert_commentary".into(), Value::Bool(true));
                }
                if let Some(topic) = &self.expert_commentary_topic {
                    object.insert("expert_commentary_topic".into(), topic.clone().into());
                }
            }
            _ => {}
        }

        // The typed-stage blocks: emitted for every non-default stage
        // on the classes that carry the full trio.
        self.emit_typed_stage_blocks(&mut object);

        Value::Object(object)
    }

    /// The common attribute block (the shared `BsiIdentifier` columns).
    fn emit_common(&self, object: &mut Map<String, Value>) {
        if let Some(publisher) = &self.publisher {
            if publisher != "BS" {
                object.insert("publisher".into(), serde_json::json!({ "body": publisher }));
            }
        }
        for (key, value) in [
            ("prefix", &self.prefix),
            ("flex_prefix", &self.flex_prefix),
            ("number", &self.number),
            ("iteration", &self.iteration),
            ("part", &self.part),
            ("subpart", &self.subpart),
            ("group_id", &self.group_id),
            ("part_id", &self.part_id),
            ("section_id", &self.section_id),
        ] {
            if let Some(value) = value {
                object.insert(key.into(), value.clone().into());
            }
        }
        if self.space_separated_section {
            object.insert("space_separated_section".into(), Value::Bool(true));
        }
        if let Some(second) = &self.second_number {
            object.insert(
                "second_number".into(),
                serde_json::json!({ "value": second }),
            );
        }
        if let Some(year) = &self.date {
            object.insert("year".into(), year.clone().into());
        }
        if let Some(edition) = &self.edition {
            object.insert("edition".into(), edition.clone().into());
        }
        if let Some(month) = self.month {
            object.insert("month".into(), Value::from(month));
        }
        if let Some(lang) = &self.translation_lang {
            object.insert("translation_lang".into(), lang.clone().into());
        }
        if let Some(upper) = &self.translation_upper {
            object.insert("translation_upper".into(), upper.clone().into());
        }
        if self.explicit_prefix {
            object.insert("explicit_prefix".into(), Value::Bool(true));
        }
        if self.explicit_publisher {
            object.insert("explicit_publisher".into(), Value::Bool(true));
        }
        if self.space_separated_part {
            object.insert("space_separated_part".into(), Value::Bool(true));
        }
        for (key, value) in [
            ("supplement_code", &self.supplement_code),
            ("print_code", &self.print_code),
            ("print_code_sep", &self.print_code_sep),
            ("revision", &self.revision),
            ("revision_sep", &self.revision_sep),
        ] {
            if let Some(value) = value {
                object.insert(key.into(), value.clone().into());
            }
        }
        if self.dotted_part {
            object.insert("dotted_part".into(), Value::Bool(true));
        }
        if let Some(slash_subpart) = &self.slash_subpart {
            object.insert("slash_subpart".into(), slash_subpart.clone().into());
        }
        if let Some(year) = &self.reaffirmation_year {
            object.insert("reaffirmation_year".into(), year.clone().into());
        }
    }

    /// The `type` / `stage` / `typed_stage` blocks for a non-default
    /// typed stage (the gem's `compactHash`).
    fn emit_typed_stage_blocks(&self, object: &mut Map<String, Value>) {
        let Some(stage) = self.stage else {
            return;
        };
        if stage.code == "pubbs" {
            return;
        }
        if self.kind == ConsolidatedIdentifier {
            object.insert(
                "type".into(),
                serde_json::json!({
                    "name": stage.name,
                    "abbr": stage.abbr[0],
                    "type_code": stage.type_code,
                }),
            );
            return;
        }
        object.insert(
            "type".into(),
            serde_json::json!({
                "name": stage.name,
                "abbr": stage.abbr[0],
                "type_code": stage.type_code,
            }),
        );
        object.insert(
            "stage".into(),
            serde_json::json!({
                "name": stage.name,
                "stage_code": stage.stage_code,
                "harmonized_stages": stage.harmonized,
                "abbr": stage.abbr[0],
            }),
        );
        object.insert(
            "typed_stage".into(),
            serde_json::json!({
                "name": stage.name,
                "code": stage.code,
                "type_code": stage.type_code,
                "stage_code": stage.stage_code,
                "abbr": stage.abbr,
                "harmonized_stages": stage.harmonized,
            }),
        );
    }

    /// The `base` wire key.
    fn emit_base(&self, object: &mut Map<String, Value>) {
        if let Some(base) = &self.base {
            object.insert("base".into(), base.to_hash());
        }
    }

    /// The amendment / corrigendum wire block.
    fn emit_amendment(&self, object: &mut Map<String, Value>) {
        if let Some(number) = &self.number {
            object.insert("number".into(), number.clone().into());
        }
        if let Some(year) = &self.year {
            object.insert("year".into(), year.clone().into());
        }
        self.emit_base(object);
        if let Some(separator) = &self.separator {
            if separator != "+" {
                object.insert("separator".into(), separator.clone().into());
            }
        }
        if self.amd_suffix_form {
            object.insert("amd_suffix_form".into(), Value::Bool(true));
        }
    }

    /// The consolidated bundle wire block.
    fn emit_consolidated(&self, object: &mut Map<String, Value>) {
        let relations = &self.relations.0;
        if !relations.is_empty() {
            object.insert(
                "relations".into(),
                Value::Array(relations.iter().map(Relation::to_hash).collect()),
            );
        }
        object.insert(
            "identifiers".into(),
            Value::Array(
                self.identifiers
                    .iter()
                    .map(BsiIdentifier::to_hash)
                    .collect(),
            ),
        );
        // The consolidated wrapper carries only the `type` block (the
        // members carry their own full typed-stage trio).
        self.emit_typed_stage_blocks(object);
    }

    /// The supplement-document wire block.
    fn emit_supplement_document(&self, object: &mut Map<String, Value>) {
        self.emit_base(object);
        if let Some(number) = &self.supplement_number {
            object.insert("supplement_number".into(), number.clone().into());
        }
        if let Some(year) = self.supplement_year {
            object.insert("supplement_year".into(), Value::from(year));
        }
        if let Some(supp_type) = &self.supplement_type {
            if supp_type != "No." && !supp_type.is_empty() {
                object.insert("supplement_type".into(), supp_type.clone().into());
            }
        }
        if self.reverse_format {
            object.insert("reverse_format".into(), Value::Bool(true));
        }
        if let Some(separator) = &self.separator {
            if separator != ":" {
                object.insert("separator".into(), separator.clone().into());
            }
        }
        if let Some(word) = &self.supplement_word {
            object.insert("supplement_word".into(), word.clone().into());
        }
    }

    /// The addendum-document wire block.
    fn emit_addendum_document(&self, object: &mut Map<String, Value>) {
        self.emit_base(object);
        if let Some(number) = &self.addendum_number {
            object.insert("addendum_number".into(), number.clone().into());
        }
        if let Some(year) = self.addendum_year {
            object.insert("addendum_year".into(), Value::from(year));
        }
        if let Some(add_type) = &self.addendum_type {
            if add_type != "No." && !add_type.is_empty() {
                object.insert("addendum_type".into(), add_type.clone().into());
            }
        }
        if let Some(separator) = &self.separator {
            if separator != ":" {
                object.insert("separator".into(), separator.clone().into());
            }
        }
    }
}

// The builder (bound wire → identifier, the preparse folds) and the
// renderers / URN / from_hash live in their own module files.
pub(crate) mod build;
mod render;

#[cfg(test)]
mod tests {
    use super::*;

    /// Parse through the flavor entry, expecting a BSI identifier (the
    /// inputs the reference delegates to another flavor come back as that
    /// flavor's identifier instead — see
    /// `the_reference_delegations_come_back_as_the_other_flavor`).
    fn parse_bsi(input: &str) -> BsiIdentifier {
        match parse_entry(input).unwrap_or_else(|err| panic!("{input} raised {err}")) {
            Identifier::Bsi(identifier) => identifier,
            other => panic!("{input} came back as another flavor: {other:?}"),
        }
    }

    /// The pinned testsuite rows behind the module's own gate: one row per
    /// class, plus the faces a class is named for.
    const CASES: &[(&str, &str, &str)] = &[
        (
            "BS 1902-2.3:Addendum No. 1:1976",
            "pubid:bsi:addendum-document",
            "urn:bsi:bs:1902:-2.3",
        ),
        (
            "BS EN 1073-2:2002",
            "pubid:bsi:adopted-european-norm",
            "urn:bsi:bs:1073:-2:2002",
        ),
        (
            "BS IEC 50-481:1996",
            "pubid:bsi:adopted-international-standard",
            "urn:bsi:bs:50:-481:1996",
        ),
        (
            "BS 2A 241:2005",
            "pubid:bsi:aerospace-standard",
            "urn:bsi:bs:2a:241:2005",
        ),
        (
            "BS 10005:1995",
            "pubid:bsi:british-standard",
            "urn:bsi:bs:10005:1995",
        ),
        (
            "BS 1035-40, 1172-74, 1861, 1954:1964",
            "pubid:bsi:bundled-identifier",
            "urn:bsi:bs:1035:-40",
        ),
        (
            "14/30300822 DC",
            "pubid:bsi:committee-document",
            "urn:bsi:bs:30300822:2014",
        ),
        (
            "BS 10125:2014+A1:2016",
            "pubid:bsi:consolidated-identifier",
            "urn:bsi:bs:10125:2014:amd:1:2016",
        ),
        (
            "BS 9074 N002:1974",
            "pubid:bsi:detailed-specification",
            "urn:bsi:bs:9074:1974",
        ),
        (
            "DISC PD 0005:1995",
            "pubid:bsi:disc",
            "urn:bsi:disc:0005:1995",
        ),
        (
            "DD 136-2:1986",
            "pubid:bsi:draft-document",
            "urn:bsi:bs:136:-2:1986:dd:stage.published",
        ),
        (
            "BS 31100:2021 ExComm",
            "pubid:bsi:expert-commentary",
            "urn:bsi:bs:31100:2021",
        ),
        (
            "BS 5655-1:Explanatory Supplement:1981",
            "pubid:bsi:explanatory-supplement",
            "urn:bsi:bs:5655:-1:1981",
        ),
        (
            "BSI Flex 1886 v2.0:2024-09",
            "pubid:bsi:flex",
            "urn:bsi:bs:1886:2024:09:v2.0",
        ),
        (
            "BS 185 Index:1962",
            "pubid:bsi:index",
            "urn:bsi:bs:185:1962",
        ),
        (
            "BS 2782-10:Method 1006:1978",
            "pubid:bsi:method",
            "urn:bsi:bs:2782:-10:1978",
        ),
        (
            "NA to BS EN 1996-1-2:2005",
            "pubid:bsi:national-annex",
            "urn:bsi:bs:1996:-1-2:2005",
        ),
        (
            "PAS 003:1994",
            "pubid:bsi:publicly-available-specification",
            "urn:bsi:bs:003:1994:pas:stage.published",
        ),
        (
            "PD 0017:2001",
            "pubid:bsi:published-document",
            "urn:bsi:bs:0017:2001:pd:stage.published",
        ),
        (
            "BS 3224 Section B2:1970",
            "pubid:bsi:section",
            "urn:bsi:bs:3224:1970",
        ),
        (
            "BS ISO 20400 + BS ISO 44001 + BS ISO 44002",
            "pubid:bsi:set",
            "urn:bsi:bs:20400",
        ),
        (
            "AMD 11015",
            "pubid:bsi:standalone-amendment",
            "urn:bsi:bs:11015",
        ),
        (
            "BS 1000 Auxiliaries I(e)-1:1980",
            "pubid:bsi:supplement-document",
            "urn:bsi:bs:1000",
        ),
        (
            "BS 185 Supplementary Index:1965",
            "pubid:bsi:supplementary-index",
            "urn:bsi:bs:185:1965",
        ),
        (
            "TS 1:1995",
            "pubid:bsi:technical-specification",
            "urn:bsi:bs:1:1995:ts:stage.published",
        ),
        (
            "BS 1006:B01C:LFS1:1982",
            "pubid:bsi:test-method",
            "urn:bsi:bs:1006:1982",
        ),
        (
            "BS 7722:2006 BOOK",
            "pubid:bsi:value-added-publication",
            "urn:bsi:bs:7722:2006",
        ),
    ];

    #[test]
    fn one_row_per_class_parses_renders_and_round_trips() {
        for (input, tag, urn) in CASES {
            let identifier = parse_bsi(input);
            assert_eq!(identifier.kind.type_tag(), *tag, "{input} class");
            assert_eq!(identifier.to_human(), *input, "{input} human");
            assert_eq!(identifier.to_urn(), *urn, "{input} urn");
            let hash = identifier.to_hash();
            let rebuilt = BsiIdentifier::from_hash(&hash).unwrap_or_else(|err| {
                panic!("{input} deserialize raised {err}");
            });
            assert_eq!(rebuilt.to_hash(), hash, "{input} round trip");
            // The reference drops an empty addendum_type on the wire
            // (`Addendum No. 1` rebuilds as `Addendum 1`) — a documented
            // reference quirk, so the re-render is not asserted to
            // equal the input for every class.
        }
    }

    #[test]
    fn the_catalogue_faces_round_trip() {
        // The pubid#912 Tranche A faces: the slash supplement code, the
        // bracketed iteration, the dotted part, the revision, the print
        // code, the reaffirmation, the CECC space form, the space
        // separated year and the listed supplements.
        for input in [
            "BS 1374/K:1972",
            "BS 1000[62/62-9]:1980",
            "BS 6002.2:2007",
            "BS 1048-(1R):1942",
            "BS 1006:B02:1985",
            "BS 4114 CI:1967",
            "BS 499-2C:1999 (R12)",
            "BS CECC 30201 001:1981",
            "BS 2SP 68 to BS 2SP 71:1973+A3:2015",
            "BS EN ISO 10993-1:2009-06",
            "BS EN IEC 61535/AMD1/FRAG1",
            "BS 1000[9]:Supplement No. 1:1972",
            "BS 3A 117:1962+A2:2016",
            "BS 1133:Sections 1 to 3:1989",
        ] {
            let identifier = parse_bsi(input);
            assert_eq!(identifier.to_human(), input, "{input} human");
            let hash = identifier.to_hash();
            let rebuilt = BsiIdentifier::from_hash(&hash).expect("deserialize");
            assert_eq!(rebuilt.to_hash(), hash, "{input} round trip");
        }
    }

    #[test]
    fn the_preparse_folds_mirror_the_reference() {
        // The Ruby-side folds the grammar does not model (pubid#912
        // Tranche A): the `BSI ` prefix strip, the lower-case `Bs`, the
        // glued `ENISO`, the upper-case `NA TO`, the typographic hyphens
        // (U+2010–U+2013, U+2212) and the space-separated year.
        assert_eq!(build::preparse("BSI PAS 2031:2019"), "PAS 2031:2019");
        assert_eq!(build::preparse("BSI BS 5950"), "BS 5950");
        assert_eq!(build::preparse("Bs 434:1931"), "BS 434:1931");
        assert_eq!(
            build::preparse("BS ENISO 14951-10:1999"),
            "BS EN ISO 14951-10:1999"
        );
        assert_eq!(
            build::preparse("NA TO BS EN 1990-2:2026"),
            "NA to BS EN 1990-2:2026"
        );
        assert_eq!(
            build::preparse("BS EN 13445\u{2010}3:2021"),
            "BS EN 13445-3:2021"
        );
        assert_eq!(build::preparse("BS 100\u{2011}1:2000"), "BS 100-1:2000");
        assert_eq!(build::preparse("BS 100\u{2012}1:2000"), "BS 100-1:2000");
        assert_eq!(build::preparse("BS 100\u{2013}1:2000"), "BS 100-1:2000");
        assert_eq!(build::preparse("BS 100\u{2212}1:2000"), "BS 100-1:2000");
        assert_eq!(build::preparse("BS 236 1929"), "BS 236:1929");
        // The adopted-body chains the catalogue prints with spaces
        // (pubid#934): the builder folds them on the captured adopted
        // string, and the baked grammar only reads the slashed chain, so
        // the fold runs before the artifact sees the input.
        assert_eq!(
            build::preparse("BS ISO IEC 80079-34:2020"),
            "BS ISO/IEC 80079-34:2020"
        );
        assert_eq!(
            build::preparse("BS EN IEC IEEE 60534-1:2016"),
            "BS EN IEC/IEEE 60534-1:2016"
        );
        assert_eq!(
            build::preparse("BS ISO IEC IEEE 8802-22:2022"),
            "BS ISO/IEC/IEEE 8802-22:2022"
        );
        assert_eq!(
            build::preparse("BS ISO/IEC IEEE 24765:2010"),
            "BS ISO/IEC/IEEE 24765:2010"
        );
        assert_eq!(
            build::preparse("BS EN ISP 10611-4:1996"),
            "BS EN ISO/IEC ISP 10611-4:1996"
        );
        // Only the adopted body folds; the `BS` number forms stay put.
        assert_eq!(build::preparse("BS 5950-1:2000"), "BS 5950-1:2000");
        // The government-section Section face is the grammar's own: only
        // the BS AU spelling folds.
        assert_eq!(
            build::preparse("BS 142:Part 1:Section 1.4:1983"),
            "BS 142:Part 1:Section 1.4:1983"
        );
        // pubid#912 Tranche C catalogue spellings.
        assert_eq!(
            build::preparse("BS AU 50:Part 3:Section 1:1977"),
            "BS AU 50-3-1:1977"
        );
        assert_eq!(
            build::preparse("CP 327-404/402-50 (1951)"),
            "CP 327-404, 402-50:1951"
        );
        assert_eq!(
            build::preparse("BS ISO/IEC 29500 PARTS 1-4:2011"),
            "BS ISO/IEC 29500-1-4:2011"
        );
        assert_eq!(
            build::preparse("BS ISO/IEC 9075 1-4, 9-11, 13-14:2011"),
            "BS ISO/IEC 9075-1-4-9-11-13-14:2011"
        );
        assert_eq!(
            build::preparse("BS ISO/IEC 9075 1-4,9-11,13-14:2003"),
            "BS ISO/IEC 9075-1-4-9-11-13-14:2003"
        );
        assert_eq!(
            build::preparse("BS 866 (2R) parts 1 and 2:1940"),
            "BS 866-(2R)-1 and 2:1940"
        );
        assert_eq!(
            build::preparse("BS EN 60684-3-116 and 117:2003"),
            "BS EN 60684-3-116 to 117:2003"
        );
        assert_eq!(
            build::preparse("BS EN 100114-1/Issue 1:1994"),
            "BS EN 100114-1/1:1994"
        );
        assert_eq!(
            build::preparse("BS EN 100114-1/Issue 2:1994"),
            "BS EN 100114-1/2:1994"
        );
        assert_eq!(
            build::preparse("BS EN 17988:2024 Series Part 1-6"),
            "BS EN 17988-1 to 6:2024"
        );
        assert_eq!(
            build::preparse("PAS 1192-2 Corr 1 (03/13)"),
            "PAS 1192-2:2013+C1:2013"
        );
    }

    #[test]
    fn the_preparse_folds_parse_to_the_canonical_human() {
        for (input, human) in [
            ("Bs 434:1931", "BS 434:1931"),
            ("BS 236 1929", "BS 236:1929"),
            ("BSI BS 5950", "BS 5950"),
            ("BS EN 13445\u{2010}3:2021", "BS EN 13445-3:2021"),
            ("NA TO BS EN 1990-2:2026", "NA to BS EN 1990-2:2026"),
            ("BSI PAS 2031:2019", "PAS 2031:2019"),
            ("BS ENISO 14951-10:1999", "BS EN ISO 14951-10:1999"),
            ("BS ISO IEC 80079-34:2020", "BS ISO/IEC 80079-34:2020"),
            ("BS EN IEC IEEE 60534-1:2016", "BS EN IEC/IEEE 60534-1:2016"),
            ("BS AU 50:Part 3:Section 1:1977", "BS AU 50-3-1:1977"),
            ("CP 327-404/402-50 (1951)", "CP 327-404, 402-50:1951"),
            (
                "BS ISO/IEC 29500 PARTS 1-4:2011",
                "BS ISO/IEC 29500-1-4:2011",
            ),
            (
                "BS ISO/IEC 9075 1-4, 9-11, 13-14:2011",
                "BS ISO/IEC 9075-1-4-9-11-13-14:2011",
            ),
            ("BS 866 (2R) parts 1 and 2:1940", "BS 866-(2R)-1 and 2:1940"),
            (
                "BS EN 60684-3-116 and 117:2003",
                "BS EN 60684-3-116 to 117:2003",
            ),
            ("BS EN 100114-1/Issue 1:1994", "BS EN 100114-1/1:1994"),
            (
                "BS EN 17988:2024 Series Part 1-6",
                "BS EN 17988-1 to 6:2024",
            ),
            ("PAS 1192-2 Corr 1 (03/13)", "PAS 1192-2:2013+C1:2013"),
            // Tranche D folds
            ("BS ISO/IEC 9945 (Pts 1-4):2003", "BS ISO/IEC 9945-1-4:2003"),
            ("BS EN 50341 Parts 1-3:2001", "BS EN 50341-1-3:2001"),
            (
                "BS ISO 26000:2010 + IWA 26:2017",
                "BS ISO 26000:2010 + BS IWA 26:2017",
            ),
            (
                "BS 2782-1:Methods 120A; 120B [...]:1990",
                "BS 2782-1:Methods 120A and 120B:1990",
            ),
            ("BS A 266; A 267 [...]:1977", "BS A 266; A 267:1977"),
            ("PAS 2030:2012 Edition 2", "PAS 2030:2012 v2"),
            // pubid#1009 glued EN prints
            (
                "NA+A1:2014 to BS EN1991-1-7:2006+A1:2014",
                "NA+A1:2014 to BS EN 1991-1-7:2006+A1:2014",
            ),
            (
                "NA+A1:2014 to BSEN1991-1-7:2006+A1:2014",
                "NA+A1:2014 to BS EN 1991-1-7:2006+A1:2014",
            ),
            ("BS EN1991-1-7:2006+A1:2014", "BS EN 1991-1-7:2006+A1:2014"),
            ("BSEN1991-1-7:2006+A1:2014", "BS EN 1991-1-7:2006+A1:2014"),
        ] {
            let identifier = parse_bsi(input);
            assert_eq!(identifier.to_human(), human, "{input} human");
        }
    }

    /// The reference's two delegations (`single_identifier.rb#parse`,
    /// `builder.rb#build_adopted_identifier`): a bare adopted string comes
    /// back as the adopted identifier itself — never behind a `BS ` prefix
    /// the input never printed — and a bare IEC identifier carrying an
    /// IEC-only suffix goes to the `iec` flavor's parser (which also owns
    /// the rejection of a `BS IEC …` spelling carrying one).
    #[test]
    fn the_reference_delegations_come_back_as_the_other_flavor() {
        for (input, kind, human) in [
            ("EN 50581:2012", "pubid:cencenelec:", "EN 50581:2012"),
            ("ISO 9001:2015", "pubid:iso:", "ISO 9001:2015"),
            (
                "ISO/IEC 80079-41:2024",
                "pubid:iso:",
                "ISO/IEC 80079-41:2024",
            ),
            ("IEC 60335-1:2001", "pubid:iec:", "IEC 60335-1:2001"),
            ("CEN TS 71:2020", "pubid:cencenelec:", "CEN/TS 71:2020"),
            (
                "IEC 60335-1:2001+AMD1:2004",
                "pubid:iec:",
                "IEC 60335-1:2001+AMD1:2004",
            ),
            // pubid#934: the catalogue adopts an AAMI standard with the
            // slash joiner; the bare string is the AAMI flavour's own
            // designation.
            ("AAMI RT3:2020", "pubid:aami:", "AAMI RT3:2020"),
            ("BS/AAMI ST79:2017", "pubid:bsi:", "BS AAMI ST79:2017"),
        ] {
            let parsed = parse_entry(input).unwrap_or_else(|err| panic!("{input} raised {err}"));
            let hash = parsed.to_hash();
            assert!(
                hash["_type"].as_str().is_some_and(|t| t.starts_with(kind)),
                "{input} came back as {hash}"
            );
            assert_eq!(parsed.to_human(), human, "{input} human");
        }
        for input in ["BS IEC 60335-1:2001+AMD1:2004", "BS IEC 60335-1:2001 CSV"] {
            assert!(parse_entry(input).is_err(), "{input} must reject");
        }
    }

    #[test]
    fn the_negative_faces_reject() {
        for input in [
            "PD CEN ISO/TS 19166:2025 - TC",
            "BS EN 55011 Fragments 2-7",
            "BS EN 60601-1/FRAG10 ED4",
            "BS HD 60364-8-82 (AS BS 7671)",
            "nonsense",
        ] {
            assert!(parse_entry(input).is_err(), "{input} must reject");
        }
    }

    #[test]
    fn the_bare_na_token_rejects_while_the_na_to_bs_forms_parse() {
        // The bare NA<n> token is the AIA metric-series designation, not a
        // BSI national annex — a base-less NationalAnnex rejects at parse
        // (pubid#951). The walk reaches the wrapped forms too.
        for input in [
            "NA0008",
            "NA 0008",
            "NA0001-NA0006",
            "NA 0132",
            "NA0132",
            "NA0008 (all parts)",
            "NA 0008 Expert Commentary",
            "NA0008+A1:2012",
        ] {
            assert!(parse_entry(input).is_err(), "{input} must reject");
        }
        // A BSI national annex always carries the standard it annotates.
        let annex = parse_bsi("NA to BS EN 1996-1-2:2005");
        assert_eq!(annex.kind, BsiKind::NationalAnnex);
        assert!(annex.base.is_some());
        assert_eq!(annex.to_human(), "NA to BS EN 1996-1-2:2005");
    }

    #[test]
    fn the_catalogue_exception_table_renders_its_base_designation() {
        for (input, mapped) in crate::bsi::build::CATALOGUE_EXCEPTIONS {
            let parsed = parse_entry(input).unwrap_or_else(|err| panic!("{input} raised {err}"));
            assert!(!parsed.to_human().is_empty(), "{input} human");
            let reparsed =
                parse_entry(mapped).unwrap_or_else(|err| panic!("{mapped} raised {err}"));
            assert_eq!(reparsed.to_hash(), parsed.to_hash(), "{input} hash");
            assert_eq!(
                reparsed.to_human(),
                parsed.to_human(),
                "{input} human vs mapped"
            );
        }
    }

    #[test]
    fn the_bare_adopted_reaffirmation_keeps_its_marker() {
        for (input, human) in [
            ("ISO 5963:1985 (R07)", "ISO 5963:1985 (R07)"),
            ("ISO 15605:2000 Ed 1 (R10)", "ISO 15605:2000 (R10)"),
            ("ISO GUIDE 27:1983 (R10)", "ISO Guide 27:1983 (R10)"),
            ("ISO/IEC GUIDE 23:1982 (R10)", "ISO/IEC Guide 23:1982 (R10)"),
            ("ISO 5815-2:2003 (R08) Ed 1", "ISO 5815-2:2003 (R08)"),
            (
                "ISO/IEC GUIDE28:2004 (R10)Ed 2",
                "ISO/IEC Guide 28:2004 (R10)",
            ),
        ] {
            let parsed = parse_entry(input).unwrap_or_else(|err| panic!("{input} raised {err}"));
            assert_eq!(parsed.to_human(), human, "{input} human");
            let reparsed = parse_entry(human).unwrap_or_else(|err| panic!("{human} raised {err}"));
            assert_eq!(reparsed.to_human(), human, "{input} reparse");
        }
    }
}
