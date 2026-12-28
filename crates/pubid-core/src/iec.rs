//! The iec flavor: the consolidated-form surface (`IEC 60601-1:2005+AMD1:2012+COR1:2012`,
//! the `+AMD+COR` composition chains the IEC catalogue emits), mirroring
//! pubid gem 2.0.56 at the consolidated-chains round (pubid#788, gem PR
//! #795) and the title-bearing publications round (pubid#830, grammar
//! #184 / pubid-ts #285).
//!
//! The scope is the chain composition plus the title-bearing face, not
//! the whole flavor: the base document faces the chains ride on (the
//! IS/TR/TS/PAS/SRD heads with their copublishers), the chain
//! supplements (Amendment / Corrigendum / Interpretation-Sheet members
//! with their ordinal and year), the VAP deliverable wrapper (`CSV`, the
//! consolidated edition), the attached supplement on top of a chain or a
//! single (`/AMD1:2012`, `CSV/COR1:2014`), and the algebra the gem round
//! landed — [`IecIdentifier::drop_supplements`], the structural excludes and
//! their [`IecIdentifier::matches`] forms, [`IecIdentifier::edition_of`],
//! and the wrapper MR slugs (`plus-`-marked chain members, the Vap
//! deliverable codes, the supplement head composed on the base's own
//! slug — the part-drop collision fix).
//!
//! The title-bearing publications (pubid#830) are base documents of the
//! same surface: `IEC White Paper AI:2018`, `IEC Trend Report Smart
//! Standards:2023`, `IEC White Paper IoT:WSN:2014` and `IEC Technology
//! and Market Outlook Paper MSWtE:2023` carry a free-text title where
//! every other form carries a number, and the title IS the designation's
//! number slot (the owner's ruling) — bound whole, never dash-split into
//! a part. The four type tokens are published heads (the gem's typed
//! stages: stage `published`, harmonized 60.00): the White Paper, the
//! Societal and Technology Trend Report, the Technology Report and the
//! Technology and Market Outlook Paper (`tmop`, IEC's own URN token).
//!
//! The working documents joined the surface with the benchmark-parity
//! round: the TC-scoped ballot documents (`1/2457/FDIS`,
//! `100/3601(F)/FDIS`, `CIS/A/1358/INF` — technical committee, number,
//! language and stage) and the work-programme registrations
//! (`PNW 1-1597 ED1`, `PWI TR 100-36 ED1` — stage-first, type,
//! number-part and edition), the gem's `WorkingDocument`
//! (`pubid:iec:working-document`). A work programme's official URN
//! carries its harmonized stage (`stage-10.20` for PNW, `stage-00.00`
//! for PWI) and its edition; a ballot document's URN carries the number
//! alone. The IECEE / IECEx test report forms joined with them — the
//! gem's `TestReportForm` (`pubid:iec:test-report-form`): the form's own
//! designation (`IECEE TRF 10079-1A:2020`) or the embedded CISPR
//! document it reports on (`IECEE TRF CISPR 11A:2008`, which the URN
//! names).
//!
//! Every other IEC surface (drafts, the on-base fragment notation
//! (`fragment_number`/`fragment_type`), the draft supplement stages
//! (`/FDAM 1`, `/PDAM 2`, `/DCOR 1`), the technical groups, all-parts,
//! language faces, dotted designations) is out of scope: the builder
//! rejects those shapes with [`Error::InvalidHash`] naming the capture,
//! so an unsupported face is a loud rejection, never a silent identity
//! loss. The trailing-edition reject (gem #788, the #727
//! ruling) is parse-only: a bare chain carrying an edition facet is
//! rejected at build (no IEC source prints one and the canonical render
//! cannot re-parse), while [`IecIdentifier::from_hash`] stays open — a
//! stored member-edition chain still deserializes.
//!
//! The artifact is the contract: parse runs through the vendored
//! pubid-grammar envelope (`artifacts/iec.json`, byte-copied from
//! pubid-grammar at the `grammar_ref` pin — the #188 flywheel gap
//! faces rebake, ad64d52), and the URN layout is the published
//! `urn:iec:std:` positional scheme the relaton-data-iec corpus pins:
//!
//! ```text
//! urn:iec:std:{authority}:{number}[-{part}[-{subpart}]]
//!     :{date}:{type}:{deliverable}:{language}{adjuncts}
//! ```
//!
//! where the adjuncts are `plus:amd:{n}:{y}` per chain member (the
//! `plus` relation marker the printed form spells `+`) and
//! `:{token}:{n}:{y}` per attached supplement. The bound
//! `number_with_part` capture splits on `-` into number/part/subpart
//! (the designation's segments); chains carry no dotted designations. A
//! title-bearing face binds `title` instead, and the title lands in the
//! number slot verbatim — a dash or a colon inside it is title text, not
//! a segment split.
//!
//! A title-bearing publication's URN is the one cased emission (the gem's
//! `TITLE_BEARING_TYPE_TOKENS`, pubid#850): the published rows print the
//! title verbatim in the number slot and the type's own token in the type
//! slot — the White Paper spells its token out, the other three carry their
//! type codes (`sttr`, `tec`, `tmop`) — and those two slots keep the
//! printed case while every other slot of such a URN lower-cases as before
//! (`urn:iec:std:iec:IoT:WSN:2014:White Paper::`, `urn:iec:std:iso-iec:63090::sttr::`).
//! The MR slug's type segment is a different table — the typed stage's
//! type code (the gem's `mr_type`), where `sttr` is a member too
//! (`iec.sttr.smart standards.2023`).
//!
//! The flywheel gap faces (grammar #188, the pubid#830-series round,
//! testsuite#134) ride the same surface: the committee/system publisher
//! tokens `IEC ACEE` / `IEC WT` join the sole publishers (the "IEC CA 01"
//! precedent — an issuing body, not a typed stage, so the publisher body
//! carries the token whole); the Webstore's database faces carry the `DB`
//! marker after the edition ("IEC 61355 ED0 DB" — the gem's `database`
//! boolean, printed after the edition like its render_single does after a
//! date); a sheet face ("IEC TS 60695-2-4/2:1994 ED1") wraps its
//! designation as the gem's `SheetIdentifier` does (`pubid:iec:sheet-
//! identifier`, the sheet number/year its own facets, the face's own
//! edition on the sheet layer) and its official URN is the base's, the
//! sheet facets staying off the positional scheme exactly as the
//! testsuite's sheet rows pin it; and a supplement's third part carries an
//! edition in the Webstore's colon face ("IEC 61788-7:2006/FRAGF: ED2" —
//! a `FRAG` supplement, the gem's `FragmentIdentifier` shape:
//! `pubid:iec:fragment-identifier` with `fragment_number` and its own
//! edition, which reaches the URN's deliverable slot the way the
//! testsuite's fragment rows pin `ed-4`). The gem's parse side cannot
//! produce these faces yet (its parslet grammar trails the parg), so the
//! renders here are the byte-exact prints of the attested inputs.
//!
//! Every typed head answers its gem `_type` tag: the `SRD` token is the
//! gem's Systems Reference Document (`pubid:iec:systems-reference-document`),
//! and the Trend Report is the Societal and Technology Trend Report
//! (`pubid:iec:societal-technology-trend-report`) — the two classes share
//! no slot.

use std::sync::OnceLock;

use regex::Regex;
use serde_json::Value;

use crate::artifact::iec_artifact;
use crate::bound::{capture_in, optional_at, optional_hash_str};
use crate::error::{Error, Result};

/// What concrete iec class an identifier belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IecKind {
    InternationalStandard,
    TechnicalReport,
    TechnicalSpecification,
    PubliclyAvailableSpecification,
    SystemsReferenceDocument,
    /// The Guide head (`IEC GUIDE 115:2021`) — the published guide class
    /// (`pubid:iec:guide`); the scoped surface gained it with the bsi
    /// port's adopted-norm corpus (a bsi catalogue face embeds it).
    Guide,
    // The title-bearing heads (pubid#830): each is a published deliverable
    // whose designation is a free-text title, bound whole into the number
    // slot. Their official URN prints the type's own token in the type
    // slot, ahead of the generic type-code lookup (the White Paper spells
    // its token out; the Trend Report's `sttr` is not a member of the
    // generic table).
    WhitePaper,
    TechnologyReport,
    SocietalTechnologyTrendReport,
    TechnologyAndMarketOutlookPaper,
    Amendment,
    Corrigendum,
    InterpretationSheet,
    /// The fragment supplement (grammar #188, the flywheel gap faces):
    /// a `FRAG` token rides the supplement slot (`/FRAGF: ED2`), the
    /// gem's `FragmentIdentifier` (`pubid:iec:fragment-identifier`) —
    /// the fragment number is the supplement's number and the face's
    /// own edition rides the supplement's edition.
    Fragment,
    /// The working document / work-programme class (`WorkingDocument`,
    /// `pubid:iec:working-document`): the TC-scoped ballot documents
    /// (`1/2457/FDIS`, `CIS/A/1362(F)/FDIS`) and the work-programme
    /// registrations (`PNW 1-1597 ED1`, `PWI TR 100-36 ED1`).
    WorkingDocument,
    /// The IECEE / IECEx test report form (`TestReportForm`,
    /// `pubid:iec:test-report-form`): the number/part/date designation
    /// (`IECEE TRF 10079-1A:2020`) or the embedded CISPR document it
    /// reports on (`IECEE TRF CISPR 11A:2008`).
    TestReportForm,
    /// The operational-document class (`OperationalDocument`,
    /// `pubid:iec:operational-document`): the IECEE `OD` series
    /// (`IECEE OD 2010`).
    OperationalDocument,
}

use IecKind::*;

/// A supplement typed-stage row (the gem's `Amendment`, `Corrigendum`
/// and `InterpretationSheet` TYPED_STAGES): the token the grammar bound
/// (matched case-insensitively), the concrete class, the serialized
/// stage code (`None` on the published stage, which never serializes)
/// and the printed abbreviation (`typed_stage.abbr.first`, upper-cased
/// at render).
struct SupplementStage {
    kind: IecKind,
    code: Option<&'static str>,
}

/// Every supplement typed-stage abbreviation the grammar's
/// `iec_typed_stages` table can bind on a supplement slot.
const SUPPLEMENT_STAGES: &[(&str, IecKind, Option<&str>, &str)] = &[
    ("PWI AMD", Amendment, Some("pwi_amd"), "PWI AMD"),
    ("NP AMD", Amendment, Some("np_amd"), "NP AMD"),
    ("ANW AMD", Amendment, Some("anw_amd"), "ANW AMD"),
    ("WD AMD", Amendment, Some("wd_amd"), "WD AMD"),
    ("CDAM", Amendment, Some("cdamd"), "CDAM"),
    ("PDAM", Amendment, Some("pdam"), "PDAM"),
    ("DAM", Amendment, Some("damd"), "DAM"),
    ("FDAM", Amendment, Some("fdamd"), "FDAM"),
    ("PRF AMD", Amendment, Some("fdamd"), "FDAM"),
    ("FPDAM", Amendment, Some("fpdam"), "FPDAM"),
    ("AMD", Amendment, None, "AMD"),
    ("PWI COR", Corrigendum, Some("pwi_cor"), "PWI COR"),
    ("NP COR", Corrigendum, Some("np_cor"), "NP COR"),
    ("ANW COR", Corrigendum, Some("anw_cor"), "ANW COR"),
    ("WDCOR", Corrigendum, Some("wdcor"), "WDCOR"),
    ("CDCOR", Corrigendum, Some("cdcor"), "CDCOR"),
    ("DCOR", Corrigendum, Some("dcor"), "DCOR"),
    ("FDCOR", Corrigendum, Some("fdcor"), "FDCOR"),
    ("PRF COR", Corrigendum, Some("fdcor"), "FDCOR"),
    ("COR", Corrigendum, None, "COR"),
    ("PWI ISH", InterpretationSheet, Some("pwi_ish"), "PWI ISH"),
    ("NP ISH", InterpretationSheet, Some("np_ish"), "NP ISH"),
    ("ANW ISH", InterpretationSheet, Some("anw_ish"), "ANW ISH"),
    ("WD ISH", InterpretationSheet, Some("wd_ish"), "WD ISH"),
    ("CDISH", InterpretationSheet, Some("cdish"), "CDISH"),
    ("DISH", InterpretationSheet, Some("dish"), "DISH"),
    ("ISH", InterpretationSheet, None, "ISH"),
    ("FRAG", Fragment, None, "FRAG"),
    ("FRAGC", Fragment, None, "FRAG"),
];

/// The supplement typed-stage row for a bound token.
fn supplement_stage(token: &str) -> Option<SupplementStage> {
    SUPPLEMENT_STAGES
        .iter()
        .find(|(key, ..)| key.eq_ignore_ascii_case(token))
        .map(|(_, kind, code, _)| SupplementStage {
            kind: *kind,
            code: *code,
        })
}

/// The printed abbreviation a serialized supplement stage code carries.
fn stage_abbr(code: &str) -> Option<&'static str> {
    SUPPLEMENT_STAGES
        .iter()
        .find(|(_, _, candidate, _)| *candidate == Some(code))
        .map(|(_, _, _, abbr)| *abbr)
}

impl IecKind {
    /// The polymorphic `_type` tag (the gem's IEC_TYPE_MAP spellings).
    pub fn type_tag(self) -> &'static str {
        match self {
            InternationalStandard => "pubid:iec:international-standard",
            TechnicalReport => "pubid:iec:technical-report",
            TechnicalSpecification => "pubid:iec:technical-specification",
            PubliclyAvailableSpecification => "pubid:iec:publicly-available-specification",
            SystemsReferenceDocument => "pubid:iec:systems-reference-document",
            Guide => "pubid:iec:guide",
            WhitePaper => "pubid:iec:white-paper",
            TechnologyReport => "pubid:iec:technology-report",
            SocietalTechnologyTrendReport => "pubid:iec:societal-technology-trend-report",
            TechnologyAndMarketOutlookPaper => "pubid:iec:technology-and-market-outlook-paper",
            Amendment => "pubid:iec:amendment",
            Corrigendum => "pubid:iec:corrigendum",
            InterpretationSheet => "pubid:iec:interpretation-sheet",
            Fragment => "pubid:iec:fragment-identifier",
            WorkingDocument => "pubid:iec:working-document",
            TestReportForm => "pubid:iec:test-report-form",
            OperationalDocument => "pubid:iec:operational-document",
        }
    }

    fn from_type_tag(tag: &str) -> Option<Self> {
        [
            InternationalStandard,
            TechnicalReport,
            TechnicalSpecification,
            PubliclyAvailableSpecification,
            SystemsReferenceDocument,
            Guide,
            WhitePaper,
            TechnologyReport,
            SocietalTechnologyTrendReport,
            TechnologyAndMarketOutlookPaper,
            Amendment,
            Corrigendum,
            InterpretationSheet,
            Fragment,
            WorkingDocument,
            TestReportForm,
            OperationalDocument,
        ]
        .into_iter()
        .find(|kind| kind.type_tag() == tag)
    }

    /// The head type token a bound `type_with_stage` carries (published
    /// heads only — the chain surface and the title-bearing face).
    /// `InternationalStandard` also answers the explicit `IS` token.
    fn from_head_token(token: &str) -> Option<Self> {
        match token.to_uppercase().as_str() {
            "TR" => Some(TechnicalReport),
            "TS" => Some(TechnicalSpecification),
            "PAS" => Some(PubliclyAvailableSpecification),
            "SRD" => Some(SystemsReferenceDocument),
            "GUIDE" => Some(Guide),
            "IS" => Some(InternationalStandard),
            // The title-bearing type tokens (the grammar's
            // `title_bearing_type`, verbatim).
            "WHITE PAPER" => Some(WhitePaper),
            "TECHNOLOGY REPORT" => Some(TechnologyReport),
            "TREND REPORT" => Some(SocietalTechnologyTrendReport),
            "TECHNOLOGY AND MARKET OUTLOOK PAPER" => Some(TechnologyAndMarketOutlookPaper),
            // The test report form's own head token (IECEE TRF).
            "TRF" => Some(TestReportForm),
            // The IECEE operational-document token.
            "OD" => Some(OperationalDocument),
            _ => None,
        }
    }

    /// The supplement token a bound `supplement_type` /
    /// `supp_type_with_stage` capture carries.
    fn from_supplement_token(token: &str) -> Option<Self> {
        supplement_stage(token).map(|stage| stage.kind)
    }

    /// A chain / attached supplement class.
    fn is_supplement(self) -> bool {
        matches!(
            self,
            Amendment | Corrigendum | InterpretationSheet | Fragment
        )
    }

    /// The printed head abbreviation (`IEC TR 60721-4-1`, `IEC White Paper
    /// AI:2018`); the IS head renders none.
    fn head_abbr(self) -> Option<&'static str> {
        match self {
            TechnicalReport => Some("TR"),
            TechnicalSpecification => Some("TS"),
            PubliclyAvailableSpecification => Some("PAS"),
            SystemsReferenceDocument => Some("SRD"),
            Guide => Some("GUIDE"),
            WhitePaper => Some("White Paper"),
            TechnologyReport => Some("Technology Report"),
            SocietalTechnologyTrendReport => Some("Trend Report"),
            TechnologyAndMarketOutlookPaper => Some("Technology and Market Outlook Paper"),
            OperationalDocument => Some("OD"),
            _ => None,
        }
    }

    /// The printed supplement abbreviation (`/AMD1:2012`, `+COR1:2012`).
    fn supplement_abbr(self) -> &'static str {
        match self {
            Amendment => "AMD",
            Corrigendum => "COR",
            InterpretationSheet => "ISH",
            Fragment => "FRAG",
            _ => "",
        }
    }

    /// The generic official-URN type slot token (the gem's
    /// `TYPE_SLOT_CODES` membership, the pubid-ts #285 set with `tmop`);
    /// the IS head, the supplements and the Trend Report (`sttr` is not
    /// a member) render the slot empty (`is` never occupies the slot). A
    /// title-bearing publication answers
    /// [`IecKind::title_bearing_urn_token`] first. A table apart from
    /// the MR slug's type segment ([`IecKind::mr_type_code`]).
    fn urn_type_slot(self) -> &'static str {
        match self {
            TechnicalReport => "tr",
            TechnicalSpecification => "ts",
            PubliclyAvailableSpecification => "pas",
            SystemsReferenceDocument => "srd",
            Guide => "guide",
            WhitePaper => "wp",
            TechnologyReport => "tec",
            TechnologyAndMarketOutlookPaper => "tmop",
            _ => "",
        }
    }

    /// The MR slug's type segment (the gem's `mr_type`: the typed
    /// stage's `type_code`), a table apart from the official URN's
    /// type-slot codes — the Trend Report's `sttr` is a member of this
    /// one and not of that one. The IS head (`is`) renders none. The
    /// supplement classes answer here too — they reach this table only
    /// through [`IecSupplement::mr_suffix`] (the fragment's `frag` and
    /// the amendment family's tokens mirror the gem's `mr_type` over
    /// each wrapper's own typed stage).
    fn mr_type_code(self) -> &'static str {
        match self {
            TechnicalReport => "tr",
            TechnicalSpecification => "ts",
            PubliclyAvailableSpecification => "pas",
            SystemsReferenceDocument => "srd",
            Guide => "guide",
            WhitePaper => "wp",
            TechnologyReport => "tec",
            SocietalTechnologyTrendReport => "sttr",
            TechnologyAndMarketOutlookPaper => "tmop",
            Amendment => "amd",
            Corrigendum => "cor",
            InterpretationSheet => "ish",
            Fragment => "frag",
            TestReportForm => "trf",
            OperationalDocument => "od",
            _ => "",
        }
    }

    /// The title-bearing publications' own official-URN type slot token
    /// (the gem's `TITLE_BEARING_TYPE_TOKENS`, keyed by class): the
    /// White Paper alone spells its token out, the other three carry
    /// their type codes. `None` for every other class, whose type slot
    /// is the generic [`IecKind::urn_type_slot`] lookup.
    fn title_bearing_urn_token(self) -> Option<&'static str> {
        match self {
            WhitePaper => Some("White Paper"),
            SocietalTechnologyTrendReport => Some("sttr"),
            TechnologyReport => Some("tec"),
            TechnologyAndMarketOutlookPaper => Some("tmop"),
            _ => None,
        }
    }

    /// The official-URN adjunct token (`ADJUNCT_TOKENS`).
    fn urn_adjunct_token(self) -> &'static str {
        match self {
            Amendment => "amd",
            Corrigendum => "cor",
            InterpretationSheet => "ish",
            _ => "",
        }
    }
}

/// The base document a chain composes onto (`IEC 60601-1:2005`): the
/// publisher group, the designation segments, the date and — on a
/// single document, never on a chain member — the edition facet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IecDocument {
    /// The concrete class (drives `_type`, the head abbreviation and
    /// the URN type slot).
    pub kind: IecKind,
    /// The publisher body (`IEC`, `ISO`, `CISPR`).
    pub publisher: String,
    /// The copublishers (`IEC` in `ISO/IEC`, `IEEE` in `IEC/IEEE`).
    pub copublishers: Vec<String>,
    /// The document number (`60601`) — or, on a title-bearing
    /// publication, the whole title (`AI`, `RE-EES`, `IoT:WSN`): the
    /// title IS the designation's number slot (pubid#830).
    pub number: String,
    /// The dash part (`1` in `60601-1`).
    pub part: Option<String>,
    /// The dash subpart (`41` in `60034-18-41`).
    pub subpart: Option<String>,
    /// The publication date as captured (`2005`).
    pub date: Option<String>,
    /// The edition facet (`2` in `IEC 60068:2005 ED2`) — a single
    /// document's own face; the chain surfaces never set it.
    pub edition: Option<String>,
    /// The Webstore's database marker (`DB` in `IEC 61355 ED0 DB`, the
    /// flywheel gap faces) — the gem's `database` boolean, printed
    /// after the edition like its render_single prints it after a date.
    pub database: bool,
    /// The document languages (`IECEE 02:2025-06(en)`): the gem's
    /// `languages` collection printed after the date.
    pub languages: Vec<IecLanguage>,
    /// The dotted sub-number of the designation (`IEC 60038-2.3` — the
    /// `3`, the gem's `stage_iteration`).
    pub stage_iteration: Option<String>,
    /// The undated reference (`IEC 60050:--`): the gem's
    /// `Components::Date(undated: true)` — a `true` facet that
    /// serializes as `undated` and renders/URN-s a `--` date.
    pub undated: bool,
}

/// A document language (`Components::Language`): the parsed code and the
/// spelling the input used (`(E)` → code `en`, original `E`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IecLanguage {
    /// The language code (`en`, `fr`).
    pub code: String,
    /// The spelling the input used (`E`, `en`).
    pub original_code: String,
}

/// A chain / attached supplement: the class, the ordinal, the year and
/// — where the face carries one — the edition (`AMD1:2012`,
/// `/FRAGF: ED2`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IecSupplement {
    /// The concrete supplement class.
    pub kind: IecKind,
    /// The supplement ordinal (`1` in `AMD1:2012`) — or, on a fragment
    /// supplement, the fragment number (`F` in `/FRAGF: ED2`).
    pub number: String,
    /// The supplement year (`2012`).
    pub date: Option<String>,
    /// The supplement's own edition facet (`2` in `/FRAGF: ED2`, the
    /// Webstore's colon face): the gem's `FragmentIdentifier#edition`.
    pub edition: Option<String>,
    /// The draft stage the supplement is at (`damd`, `dcor`, `dish` —
    /// the gem's typed-stage code); `None` on the published stage,
    /// which never serializes.
    pub stage: Option<String>,
    /// The supplement's dotted sub-number (`IEC 60038-2/DAM 2.3:2022`
    /// — the `3`, the gem's `stage_iteration`).
    pub stage_iteration: Option<String>,
}

/// The iec identifier over the scoped surface.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IecIdentifier {
    /// A base document (`Identifiers::Base` in the gem).
    Document(IecDocument),
    /// An attached supplement (`SupplementIdentifier`): the class and
    /// ordinal, over the identifier it supplements.
    Supplement {
        /// The supplement's own faces.
        supplement: IecSupplement,
        /// The supplemented identifier (a document, a chain, or the VAP
        /// wrapper of either — `CSV/COR1:2014`).
        base: Box<IecIdentifier>,
    },
    /// The VAP deliverable wrapper (`VapIdentifier`): the codes (`CSV`,
    /// the consolidated edition) and the edition facet, over the
    /// composed chain or a single document.
    Vap {
        /// The deliverable codes (`CSV`; a multi-code face is
        /// `EXV-CMV`).
        codes: Vec<String>,
        /// The edition facet of the deliverable face (`CSV ED1`).
        edition: Option<String>,
        /// The wrapped identifier.
        base: Box<IecIdentifier>,
    },
    /// The sheet wrapper (`SheetIdentifier`, the flywheel gap faces):
    /// the sheet number and year its own facets over the designation it
    /// sheets (`IEC TS 60695-2-4/2:1994`), plus the face's own edition
    /// (grammar #188 — "…/2:1994 ED1"). The official URN is the base's:
    /// the sheet facets stay off the positional scheme, exactly as the
    /// testsuite's sheet rows pin it.
    Sheet {
        /// The sheet number (`2` in `…/2:1994`).
        sheet_number: String,
        /// The sheet year (`1994`).
        sheet_year: Option<String>,
        /// The sheet face's own edition (`1` in `…/2:1994 ED1`).
        edition: Option<String>,
        /// The sheeted identifier (a document on the parse path).
        base: Box<IecIdentifier>,
    },
    /// The consolidated chain (`ConsolidatedIdentifier`): the base
    /// member first, then the supplement members — the printed `+`
    /// composition.
    Consolidated {
        /// The base member (a document on the parse path).
        head: Box<IecIdentifier>,
        /// The supplement members (bare records — the composition is
        /// positional, the members carry no base of their own).
        supplements: Vec<IecSupplement>,
        /// The document-graph edges (the `ConsolidatedEdge`: one
        /// `consolidates` toward the first member, pubid#806).
        /// Derived at parse, restored verbatim off the wire, and
        /// equality-ignored — a stored row without the key stays the
        /// same document to a search.
        relations: crate::relation::EqualityIgnored<Vec<crate::relation::Relation>>,
    },
    /// The working document / work-programme class (`WorkingDocument`):
    /// the TC-scoped ballot form (`1/2457/FDIS` — technical committee,
    /// number, optional language and stage) and the work-programme form
    /// (`PNW 1-1597 ED1` — stage-first, optional type, number-part and
    /// edition).
    WorkingDocument {
        /// The technical committee (`1`, `JTC1-SC41`, `CIS/A`) — the
        /// ballot form only.
        technical_committee: Option<String>,
        /// The document number (`2457`, `1` of `PNW 1-1597`).
        number: String,
        /// The dash part (`1597` of `PNW 1-1597`).
        part: Option<String>,
        /// The dash subpart (`2` of `PNW 1-394-2`).
        subpart: Option<String>,
        /// The ballot language mark (`F` of `100/3601(F)/FDIS`).
        wd_language: Option<String>,
        /// The ballot stage token (`FDIS`, `INF`, `CD`).
        wd_stage: Option<String>,
        /// The work-programme stage token (`PNW`, `PWI`).
        wp_stage: Option<String>,
        /// The work-programme document type (`TR`, `TS`, `SRD`).
        wp_type: Option<String>,
        /// The edition facet (`1` of `PNW 1-1597 ED1`).
        edition: Option<String>,
    },
    /// The test report form (`TestReportForm`): the IECEE / IECEx form
    /// designation — its own number/part/date, or the embedded CISPR
    /// document it reports on (`IECEE TRF CISPR 11A:2008`).
    TestReportForm {
        /// The issuing body (`IECEE`, `IECEx`).
        publisher: String,
        /// The form number (`10079`), absent when a CISPR document is
        /// embedded.
        number: Option<String>,
        /// The dash part (`1A` of `10079-1A`).
        part: Option<String>,
        /// The dash subpart (`1A` of `60034-2-1A`).
        subpart: Option<String>,
        /// The form date (`2020`).
        date: Option<String>,
        /// The embedded CISPR document (`CISPR 11A`), when the form
        /// reports on one.
        cispr: Option<Box<IecDocument>>,
    },
}

/// The structural exclusion keys, mirroring the gem's `exclude` /
/// `matches?(ignore:)` vocabulary over the scoped surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ignore {
    /// Reduce a supplemented identifier to what it supplements
    /// (`drop_supplements`).
    Amendment,
    /// The same peel under the supplement spelling.
    Supplement,
    /// Drop the publication date(s), nested identifiers included.
    Date,
    /// Drop the edition facet(s), nested identifiers included.
    Edition,
}

/// The deliverable markers occupying the official-URN deliverable slot
/// (the gem's `DELIVERABLES`).
const DELIVERABLES: [&str; 6] = ["cmv", "csv", "exv", "prv", "rlv", "ser"];

/// The positional slots of the official URN that keep the printed case
/// for a title-bearing publication (the gem's `CASED_SLOTS`): the number
/// slot, which holds the title, and the type slot, which holds the White
/// Paper's spelled-out token. The slot order is
/// `urn:iec:std:{authority}:{number}:{date}:{type}:{deliverable}:{language}`,
/// so the two are addressed by index; every other slot of such a URN
/// lower-cases like any other's.
const URN_NUMBER_SLOT: usize = 4;
const URN_TYPE_SLOT: usize = 6;

/// The gem's consolidated-edition reject message (the #727 ruling
/// shape): the attestation record the rejection carries.
const CONSOLIDATED_EDITION_MESSAGE: &str =
    "the bare consolidated chain carries a trailing edition \
     (e.g. \"IEC 60068:2005+AMD1:2012 ED2\"): no IEC source prints one — 0 of the 33,070 primary \
     docidentifiers in relaton-data-iec carry an edition facet on a chain — and the canonical \
     render prints the edition onto the base designation (\"IEC 60068:2005 ED2+AMD1:2012\"), \
     which cannot be re-parsed. The consolidated edition is the CSV face \
     (\"IEC 60034-18-41:2014+AMD1:2019 CSV\", the OBP PDF named {ed1.1}); where the printed \
     edition appears it rides the CSV face (\"IEC 60068:2005+AMD1:2012 CSV ED1\"), which parses \
     and round-trips";

impl IecDocument {
    /// The designation segments the bound `number_with_part` splits
    /// into: number, part, subpart. A fourth dash segment glues back
    /// into the subpart (three segments is the deepest designation the
    /// flavor's numbers use).
    fn segments(number_with_part: &str) -> (String, Option<String>, Option<String>) {
        let mut parts = number_with_part.split('-');
        let number = parts.next().unwrap_or_default().to_string();
        let part = parts.next().map(str::to_string);
        let rest: Vec<&str> = parts.collect();
        let subpart = match rest.len() {
            0 => None,
            _ => Some(rest.join("-")),
        };
        (number, part, subpart)
    }

    /// The publisher portion: the publisher group joined `/`, then the
    /// head abbreviation with a space (`IEC TR`, `ISO/IEC`).
    fn publisher_portion(&self) -> String {
        let mut group = vec![self.publisher.clone()];
        group.extend(self.copublishers.iter().cloned());
        let mut portion = group.join("/");
        if let Some(abbr) = self.kind.head_abbr() {
            portion.push(' ');
            portion.push_str(abbr);
        }
        portion
    }

    /// The number portion: a leading space, the designation segments
    /// joined `-`, then `:{date}` (the gem's base `number_portion`
    /// prepends the publisher separator).
    fn number_portion(&self) -> String {
        let mut portion = format!(" {}", self.designation());
        if let Some(stage_iteration) = &self.stage_iteration {
            portion.push('.');
            portion.push_str(stage_iteration);
        }
        if let Some(date) = &self.date {
            portion.push(':');
            portion.push_str(date);
        } else if self.undated {
            portion.push_str(":--");
        }
        portion
    }

    /// The designation the document carries: number-part-subpart, the
    /// segments as captured.
    fn designation(&self) -> String {
        let mut designation = vec![self.number.clone()];
        if let Some(part) = &self.part {
            designation.push(part.clone());
        }
        if let Some(subpart) = &self.subpart {
            designation.push(subpart.clone());
        }
        designation.join("-")
    }

    /// The official-URN authority slot: the publisher group's last
    /// whitespace tokens joined `-` (`iso-iec`, `iec-ieee`, `cispr`).
    fn authority(&self) -> String {
        let mut group = vec![self.publisher.clone()];
        group.extend(self.copublishers.iter().cloned());
        group
            .iter()
            .filter_map(|body| body.split_whitespace().last())
            .collect::<Vec<_>>()
            .join("-")
    }

    /// The official-URN number segment: the designation with spaces
    /// folded to hyphens (the gem's multi-word rule) — unless the
    /// document is title-bearing, when the title prints verbatim, its
    /// spaces and inner colons included, as the published rows carry it
    /// (pubid#830).
    fn number_segment(&self) -> String {
        if self.kind.title_bearing_urn_token().is_some() {
            self.designation()
        } else {
            self.designation().replace([' ', '\t'], "-")
        }
    }

    /// The MR slug segments (the gem's SEGMENTS hooks over the scoped
    /// surface): publisher, type, designation, year, edition.
    fn mr_segments(&self) -> Vec<String> {
        let mut segments = vec![self.publisher.to_lowercase().replace('/', "-")];
        // mr_type: the typed stage's type code, omitted for the IS head
        // (`is` never occupies the segment).
        let type_code = self.kind.mr_type_code();
        if !type_code.is_empty() {
            segments.push(type_code.to_string());
        }
        segments.push(self.designation().to_lowercase());
        if let Some(date) = &self.date {
            segments.push(date.to_lowercase());
        }
        if let Some(edition) = &self.edition {
            segments.push(format!("ed{edition}"));
        }
        segments
    }
}

impl IecSupplement {
    /// The bare member hash a consolidated chain serializes (no
    /// `base` — the composition is positional).
    fn member_hash(&self) -> Value {
        let mut object = serde_json::Map::new();
        object.insert("_type".into(), self.kind.type_tag().into());
        object.insert("number".into(), self.number.clone().into());
        if let Some(date) = &self.date {
            insert_date(&mut object, date);
        }
        Value::Object(object)
    }

    /// The human member face on a chain: `+AMD1:2012` (the date rides
    /// only when present).
    fn chain_face(&self) -> String {
        let mut face = format!("+{}", self.kind.supplement_abbr());
        face.push_str(&self.number);
        if let Some(date) = &self.date {
            face.push(':');
            face.push_str(date);
        }
        face
    }

    /// The MR suffix (`amd.1.2012`). The segments ride lower-case (the
    /// slug is all-lowercase), the fragment's number included; the
    /// edition joins as `ed{N}` where the face carries one (the gem's
    /// fragment rows ride `mr_edition` — `cispr.frag.2.ed4`).
    fn mr_suffix(&self) -> String {
        let mut segments = vec![
            self.kind.mr_type_code().to_string(),
            self.number.to_lowercase(),
        ];
        if let Some(date) = &self.date {
            segments.push(date.to_lowercase());
        }
        if let Some(edition) = &self.edition {
            segments.push(format!("ed{edition}"));
        }
        segments.join(".")
    }
}

impl IecIdentifier {
    /// The artifact entry the grammar exposes.
    pub const ENTRY: &'static str = "identifier";

    /// Parse an input through the vendored artifact and run the
    /// builder cast over the bound captures.
    pub fn parse(input: &str) -> Result<Self> {
        // The reject fast-path: every scoped face prints one of the
        // three head publishers (the chains, wrappers and supplements
        // all compose onto such a head), or is a working document /
        // work programme (`1/2457/FDIS`, `PNW 1-1597 ED1` — no head
        // publisher token), so an input naming none of them cannot
        // parse — and the artifact parse is the costliest reject in the
        // fleet (the detection loop pays it per input).
        let uppercased = input.to_uppercase();
        let working_document = uppercased.contains('/')
            || uppercased.starts_with("PWI")
            || uppercased.starts_with("PNW");
        if !(uppercased.contains("IEC")
            || uppercased.contains("ISO")
            || uppercased.contains("CISPR")
            || working_document)
        {
            return Err(Error::MissingAttribute {
                capture: "publisher",
            });
        }
        let artifact = iec_artifact()?;
        let normalized = normalize_input(input);
        let bound = artifact.parse_and_bind(Self::ENTRY, &normalized)?;
        Self::build(&bound)
    }

    /// The builder cast over a bound hash.
    pub fn build(bound: &Value) -> Result<Self> {
        // The working-document class (`Builder#locate_identifier_klass`:
        // a work-programme stage, or a technical committee with a
        // `wd_number`, selects WorkingDocument).
        if optional_at(bound, "wp_stage").is_some()
            || optional_at(bound, "wd_number").is_some()
            || optional_at(bound, "wd_stage").is_some()
        {
            return build_working_document(bound);
        }
        // The test report form: the `TRF` head token (or an embedded
        // reporting-body token, `trf_org`).
        if optional_at(bound, "trf_org").is_some()
            || optional_at(bound, "type_with_stage")
                .is_some_and(|token| token.eq_ignore_ascii_case("TRF"))
        {
            return build_test_report_form(bound);
        }
        // The legacy DAM-family prefix face (the JTC1 ballot spelling):
        // the stage token precedes the base designation (`IEC/FDAM
        // 60038-1`, `ISO/IEC PDAM 2 10646:2012`, `ISO/IEC FPDAM
        // 9075/1`). Decoded onto the modern identity: the designation
        // is the base's, kept whole, and the supplement's number is the
        // captured N, defaulting to 1 (the no-number rule).
        if let Some(legacy_stage) = optional_at(bound, "legacy_stage") {
            return build_legacy_supplement(bound, legacy_stage);
        }
        reject_out_of_scope(bound)?;
        // The standalone supplement face (`IEC/PAS 62717:2011`,
        // `CISPR/TR 16-3:2003`): the artifact binds the type token and
        // the number under the supplement capture names; the reference
        // promotes them onto the primary document shape
        // (`standalone_supplement_hash`). The bsi catalogue's adopted
        // aliases reach this path.
        let promoted;
        let bound = if optional_at(bound, "supp_type_with_stage").is_some()
            && optional_at(bound, "number_with_part").is_none()
        {
            promoted = standalone_supplement_bound(bound);
            &promoted
        } else {
            bound
        };
        // The standalone supplement face (`IEC/DCOR 60038-1`,
        // `IEC CDCor 60038-1`): a supplement stage token on the primary
        // type slot — the designation it carries is the BASE's, kept
        // whole, and the supplement itself is number 1 (the gem's
        // `ensure_base` / `settle_standalone_layout` ruling).
        if let Some(token) = optional_at(bound, "type_with_stage") {
            if let Some(stage) = supplement_stage(token) {
                if stage.kind != Fragment {
                    return build_standalone_supplement(bound, stage);
                }
            }
        }
        let head = build_document(bound)?;
        // The sheet face (the flywheel gap faces): the bound sheet
        // number wraps the designation, and the edition capture rides
        // the SHEET layer (the face's trailing third_part_edition),
        // never the base document. A sheet face carries no chain, Vap
        // or supplement of its own.
        if let Some(sheet_number) = optional_at(bound, "sheet_number") {
            let sheet = IecIdentifier::Sheet {
                sheet_number: sheet_number.to_string(),
                sheet_year: optional_at(bound, "sheet_year").map(str::to_string),
                edition: optional_at(bound, "edition").map(str::to_string),
                base: Box::new(IecIdentifier::Document(head)),
            };
            // Sheet + supplement (`…/1:1994/COR1:1995`): the sheet wraps
            // the base, the supplement wraps the sheet.
            if optional_at(bound, "supp_type_with_stage").is_some() {
                if let Some(supplement) = attached_supplement(bound)? {
                    return Ok(IecIdentifier::Supplement {
                        supplement,
                        base: Box::new(sheet),
                    });
                }
            }
            return Ok(sheet);
        }
        let chain = chain_members(bound)?;
        let vap = optional_at(bound, "vap_suffix").map(deliverable_codes);
        let edition = optional_at(bound, "edition").map(str::to_string);
        let attached = attached_supplement(bound)?;

        // The trailing-edition reject (gem #788): a BARE chain with an
        // edition facet. The edition-bearing CSV face keeps parsing —
        // there the edition rides the Vap layer, not a chain member.
        if !chain.is_empty() && vap.is_none() && edition.is_some() {
            return Err(Error::InvalidHash {
                detail: CONSOLIDATED_EDITION_MESSAGE.to_string(),
            });
        }

        let inner = if chain.is_empty() {
            let mut document = head;
            // The edition belongs to the layer whose face prints it: a
            // bare single document's own facet.
            if vap.is_none() {
                document.edition = edition.clone();
            }
            IecIdentifier::Document(document)
        } else {
            // The ConsolidatedEdge (pubid#806): the chain folds its
            // supplements into the first member, so the bundle
            // consolidates that document.
            let head = Box::new(IecIdentifier::Document(head));
            let relations =
                crate::relation::EqualityIgnored(vec![crate::relation::Relation::consolidated(
                    head.to_hash(),
                )]);
            IecIdentifier::Consolidated {
                head,
                supplements: chain,
                relations,
            }
        };
        let wrapped = match vap {
            Some(codes) => IecIdentifier::Vap {
                codes,
                edition,
                base: Box::new(inner),
            },
            None => inner,
        };
        let result = match attached {
            Some(supplement) => IecIdentifier::Supplement {
                supplement,
                base: Box::new(wrapped),
            },
            None => wrapped,
        };
        // The second supplement layer (`/AMD1:2018/COR1:2019`, and the
        // `/AMD1/FRAG1` chain face): the position-scoped `supp2_*`
        // captures wrap the first-supplement form.
        Ok(match optional_at(bound, "supp2_type_with_stage") {
            Some(token) => {
                let stage = supplement_stage(token).ok_or_else(|| Error::InvalidHash {
                    detail: format!("unsupported attached supplement token {token:?}"),
                })?;
                let number = optional_at(bound, "supp2_number_with_part").ok_or(
                    Error::MissingAttribute {
                        capture: "supp2_number_with_part",
                    },
                )?;
                IecIdentifier::Supplement {
                    supplement: IecSupplement {
                        kind: stage.kind,
                        number: number.to_string(),
                        date: optional_at(bound, "supp2_date").map(str::to_string),
                        edition: optional_at(bound, "supp2_edition").map(str::to_string),
                        stage: stage.code.map(str::to_string),
                        stage_iteration: optional_at(bound, "supp2_stage_iteration")
                            .map(str::to_string),
                    },
                    base: Box::new(result),
                }
            }
            None => result,
        })
    }

    /// Build from a canonical hash (`_type`-tagged attribute record).
    /// Deliberately open where [`IecIdentifier::parse`] rejects: a
    /// stored member-edition chain deserializes (the parse-only
    /// reject's stored-data compatibility).
    pub fn from_hash(hash: &Value) -> Result<Self> {
        match hash.get("_type").and_then(Value::as_str) {
            Some("pubid:iec:consolidated-identifier") => Self::consolidated_from_hash(hash),
            Some("pubid:iec:vap-identifier") => Self::vap_from_hash(hash),
            Some("pubid:iec:sheet-identifier") => Self::sheet_from_hash(hash),
            Some("pubid:iec:working-document") => Self::working_document_from_hash(hash),
            Some("pubid:iec:test-report-form") => Self::test_report_from_hash(hash),
            _ => Self::leaf_from_hash(hash),
        }
    }

    /// The working-document class off its canonical hash.
    fn working_document_from_hash(hash: &Value) -> Result<Self> {
        let read = |field: &'static str| optional_hash_str(hash, field).map(str::to_string);
        Ok(IecIdentifier::WorkingDocument {
            technical_committee: read("technical_committee"),
            number: read("number").ok_or(Error::MissingAttribute { capture: "number" })?,
            part: read("part"),
            subpart: read("subpart"),
            wd_language: read("wd_language"),
            wd_stage: read("wd_stage"),
            wp_stage: read("wp_stage"),
            wp_type: read("wp_type"),
            edition: read("edition"),
        })
    }

    /// The test report form off its canonical hash: the embedded CISPR
    /// document rides `cispr_identifier` (a nested InternationalStandard
    /// hash, the gem's polymorphic key_value).
    fn test_report_from_hash(hash: &Value) -> Result<Self> {
        let read = |field: &'static str| optional_hash_str(hash, field).map(str::to_string);
        let cispr = match hash.get("cispr_identifier").filter(|v| !v.is_null()) {
            Some(value) => match IecIdentifier::from_hash(value)? {
                IecIdentifier::Document(document) => Some(Box::new(document)),
                other => {
                    return Err(Error::InvalidHash {
                        detail: format!(
                            "iec test-report-form cispr_identifier is not a document: {:?}",
                            other.to_hash()
                        ),
                    })
                }
            },
            None => None,
        };
        Ok(IecIdentifier::TestReportForm {
            publisher: read("publisher").unwrap_or_else(|| "IEC".to_string()),
            number: read("number"),
            part: read("part"),
            subpart: read("subpart"),
            date: read_date(hash),
            cispr,
        })
    }

    /// The document / attached-supplement shapes off a canonical hash
    /// (the `_type` dispatch over [`IecKind`]).
    fn leaf_from_hash(hash: &Value) -> Result<Self> {
        let kind = hash
            .get("_type")
            .and_then(Value::as_str)
            .and_then(IecKind::from_type_tag)
            .ok_or_else(|| Error::InvalidHash {
                detail: format!("unknown iec _type {:?}", hash.get("_type")),
            })?;
        let read = |field: &'static str| optional_hash_str(hash, field).map(str::to_string);
        match kind {
            InternationalStandard
            | TechnicalReport
            | TechnicalSpecification
            | PubliclyAvailableSpecification
            | SystemsReferenceDocument
            | Guide
            | WhitePaper
            | TechnologyReport
            | SocietalTechnologyTrendReport
            | TechnologyAndMarketOutlookPaper
            | OperationalDocument => Ok(IecIdentifier::Document(IecDocument {
                kind,
                publisher: read("publisher").unwrap_or_else(|| "IEC".to_string()),
                copublishers: hash
                    .get("copublishers")
                    .and_then(Value::as_array)
                    .map(|items| {
                        items
                            .iter()
                            .filter_map(Value::as_str)
                            .map(str::to_string)
                            .collect()
                    })
                    .unwrap_or_default(),
                number: read("number").ok_or(Error::MissingAttribute { capture: "number" })?,
                part: read("part"),
                subpart: read("subpart"),
                date: read_date(hash),
                edition: read("edition"),
                // The gem's `database` boolean: the wire carries the
                // flag, never the marker text.
                database: hash
                    .get("database")
                    .is_some_and(|value| value == &Value::Bool(true)),
                languages: read_languages_hash(hash),
                stage_iteration: read("stage_iteration"),
                undated: hash
                    .get("undated")
                    .is_some_and(|value| value == &Value::Bool(true)),
            })),
            Amendment | Corrigendum | InterpretationSheet => {
                let base = hash
                    .get("base")
                    .cloned()
                    .filter(|base| !base.is_null())
                    .map(|base| IecIdentifier::from_hash(&base))
                    .transpose()?
                    .ok_or(Error::MissingAttribute { capture: "base" })?;
                Ok(IecIdentifier::Supplement {
                    supplement: IecSupplement {
                        kind,
                        number: read("number")
                            .ok_or(Error::MissingAttribute { capture: "number" })?,
                        date: read_date(hash),
                        edition: None,
                        stage: read("stage"),
                        stage_iteration: read("stage_iteration"),
                    },
                    base: Box::new(base),
                })
            }
            // The working-document and test-report-form classes are
            // dispatched by `from_hash` ahead of this leaf router.
            WorkingDocument | TestReportForm => Err(Error::InvalidHash {
                detail: format!("unexpected leaf _type {kind:?}"),
            }),
            // The fragment supplement (the flywheel gap faces): the
            // fragment number is its own wire key, the edition the
            // fragment's own facet (the gem's FragmentIdentifier key_value).
            Fragment => {
                let base = hash
                    .get("base")
                    .cloned()
                    .filter(|base| !base.is_null())
                    .map(|base| IecIdentifier::from_hash(&base))
                    .transpose()?
                    .ok_or(Error::MissingAttribute { capture: "base" })?;
                Ok(IecIdentifier::Supplement {
                    supplement: IecSupplement {
                        kind,
                        number: read("fragment_number").ok_or(Error::MissingAttribute {
                            capture: "fragment_number",
                        })?,
                        date: read_date(hash),
                        edition: read("edition"),
                        stage: None,
                        stage_iteration: None,
                    },
                    base: Box::new(base),
                })
            }
        }
    }

    /// The sheet wrapper off its canonical hash (the flywheel gap
    /// faces): the base reconstructs through [`Self::from_hash`], the
    /// sheet facets and the face's own edition ride the wrapper.
    fn sheet_from_hash(hash: &Value) -> Result<Self> {
        let base = hash
            .get("base")
            .filter(|base| !base.is_null())
            .ok_or(Error::MissingAttribute { capture: "base" })?;
        let base = Self::from_hash(base)?;
        Ok(IecIdentifier::Sheet {
            sheet_number: optional_hash_str(hash, "sheet_number")
                .map(str::to_string)
                .ok_or(Error::MissingAttribute {
                    capture: "sheet_number",
                })?,
            sheet_year: optional_hash_str(hash, "sheet_year").map(str::to_string),
            edition: optional_hash_str(hash, "edition").map(str::to_string),
            base: Box::new(base),
        })
    }

    /// The Vap wrapper off a canonical hash.
    fn vap_from_hash(hash: &Value) -> Result<Self> {
        let base = hash
            .get("base")
            .cloned()
            .filter(|base| !base.is_null())
            .map(|base| IecIdentifier::from_hash(&base))
            .transpose()?
            .ok_or(Error::MissingAttribute { capture: "base" })?;
        Ok(IecIdentifier::Vap {
            codes: hash
                .get("vap")
                .and_then(Value::as_array)
                .map(|items| {
                    items
                        .iter()
                        .filter_map(Value::as_str)
                        .map(str::to_string)
                        .collect()
                })
                .unwrap_or_default(),
            edition: optional_hash_str(hash, "edition").map(str::to_string),
            base: Box::new(base),
        })
    }

    /// The consolidated chain off a canonical hash: the base member
    /// first, then the bare supplement members (no `base` key — the
    /// composition is positional).
    fn consolidated_from_hash(hash: &Value) -> Result<Self> {
        let members =
            hash.get("identifiers")
                .and_then(Value::as_array)
                .ok_or(Error::MissingAttribute {
                    capture: "identifiers",
                })?;
        let mut members = members.iter();
        let head = members
            .next()
            .ok_or(Error::MissingAttribute {
                capture: "identifiers",
            })
            .and_then(IecIdentifier::from_hash)?;
        let mut supplements = Vec::new();
        for member in members {
            supplements.push(supplement_from_member_hash(member)?);
        }
        // The wire key restores verbatim; a row without it carries no
        // edges (from_hash never re-derives).
        let mut relations = Vec::new();
        if let Some(edges) = hash.get("relations").and_then(Value::as_array) {
            for edge in edges {
                relations.push(crate::relation::Relation::from_hash(edge)?);
            }
        }
        Ok(IecIdentifier::Consolidated {
            head: Box::new(head),
            supplements,
            relations: crate::relation::EqualityIgnored(relations),
        })
    }

    /// The canonical hash (`_type`-tagged attribute record). The
    /// "IEC" publisher and the empty copublisher list stay off the
    /// wire (the gem's attribute-default omission).
    pub fn to_hash(&self) -> Value {
        let mut object = serde_json::Map::new();
        match self {
            IecIdentifier::Document(document) => insert_document(&mut object, document),
            IecIdentifier::Supplement { supplement, base } => {
                object.insert("_type".into(), supplement.kind.type_tag().into());
                // The supplement carries the base's publisher group
                // (the gem's `assign_attributes` feeds the same
                // publisher/copublishers captures to the wrapper): an
                // `ISO/IEC …/AMD1:1999` amendment hashes publisher `ISO`
                // and copublishers `["IEC"]` at its own level, and the
                // default IEC publisher stays off the wire. The fragment
                // wrapper does not serialize the group (its own key_value
                // leaves publisher/copublishers off the wire).
                let root = base.root_document();
                if supplement.kind != IecKind::Fragment {
                    if root.publisher != "IEC" {
                        object.insert("publisher".into(), root.publisher.clone().into());
                    }
                    if !root.copublishers.is_empty() {
                        object.insert(
                            "copublishers".into(),
                            Value::Array(
                                root.copublishers
                                    .iter()
                                    .map(|body| body.clone().into())
                                    .collect(),
                            ),
                        );
                    }
                }
                // The fragment's designation is not a number (the gem's
                // FragmentIdentifier key_value): its own wire key.
                let number_key = if supplement.kind == IecKind::Fragment {
                    "fragment_number"
                } else {
                    "number"
                };
                object.insert(number_key.into(), supplement.number.clone().into());
                if let Some(date) = &supplement.date {
                    insert_date(&mut object, date);
                }
                if let Some(edition) = &supplement.edition {
                    object.insert("edition".into(), edition.clone().into());
                }
                if let Some(stage) = &supplement.stage {
                    object.insert("stage".into(), stage.clone().into());
                }
                if let Some(stage_iteration) = &supplement.stage_iteration {
                    object.insert("stage_iteration".into(), stage_iteration.clone().into());
                }
                object.insert("base".into(), base.to_hash());
            }
            IecIdentifier::Sheet {
                sheet_number,
                sheet_year,
                edition,
                base,
            } => {
                object.insert("_type".into(), "pubid:iec:sheet-identifier".into());
                if let Some(edition) = edition {
                    object.insert("edition".into(), edition.clone().into());
                }
                object.insert("base".into(), base.to_hash());
                object.insert("sheet_number".into(), sheet_number.clone().into());
                if let Some(sheet_year) = sheet_year {
                    object.insert("sheet_year".into(), sheet_year.clone().into());
                }
            }
            IecIdentifier::Vap {
                codes,
                edition,
                base,
            } => {
                object.insert("_type".into(), "pubid:iec:vap-identifier".into());
                object.insert(
                    "vap".into(),
                    Value::Array(codes.iter().map(|code| code.clone().into()).collect()),
                );
                if let Some(edition) = edition {
                    object.insert("edition".into(), edition.clone().into());
                }
                object.insert("base".into(), base.to_hash());
            }
            IecIdentifier::Consolidated {
                head,
                supplements,
                relations,
            } => {
                object.insert("_type".into(), "pubid:iec:consolidated-identifier".into());
                // The graph edges ride the additive wire key; an empty
                // set serializes nothing (the lutaml omit-empty rule).
                let relations = &relations.0;
                if !relations.is_empty() {
                    object.insert(
                        "relations".into(),
                        Value::Array(
                            relations
                                .iter()
                                .map(crate::relation::Relation::to_hash)
                                .collect(),
                        ),
                    );
                }
                let mut members = vec![head.to_hash()];
                members.extend(supplements.iter().map(IecSupplement::member_hash));
                object.insert("identifiers".into(), Value::Array(members));
            }
            IecIdentifier::WorkingDocument {
                technical_committee,
                number,
                part,
                subpart,
                wd_language,
                wd_stage,
                wp_stage,
                wp_type,
                edition,
            } => {
                object.insert("_type".into(), "pubid:iec:working-document".into());
                for (field, value) in [
                    ("technical_committee", technical_committee),
                    ("number", &Some(number.clone())),
                    ("part", part),
                    ("subpart", subpart),
                    ("wd_language", wd_language),
                    ("wd_stage", wd_stage),
                    ("wp_stage", wp_stage),
                    ("wp_type", wp_type),
                    ("edition", edition),
                ] {
                    if let Some(value) = value {
                        object.insert(field.into(), value.clone().into());
                    }
                }
            }
            IecIdentifier::TestReportForm {
                publisher,
                number,
                part,
                subpart,
                date,
                cispr,
            } => {
                object.insert("_type".into(), "pubid:iec:test-report-form".into());
                if publisher != "IEC" {
                    object.insert("publisher".into(), publisher.clone().into());
                }
                for (field, value) in [("number", number), ("part", part), ("subpart", subpart)] {
                    if let Some(value) = value {
                        object.insert(field.into(), value.clone().into());
                    }
                }
                if let Some(date) = date {
                    insert_date(&mut object, date);
                }
                if let Some(cispr) = cispr {
                    let mut nested = serde_json::Map::new();
                    insert_document(&mut nested, cispr);
                    object.insert("cispr_identifier".into(), Value::Object(nested));
                }
            }
        }
        Value::Object(object)
    }

    /// The human render (the gem's `:human` format over the scoped
    /// surface). Byte-exact on every attested chain face.
    pub fn to_human(&self) -> String {
        self.to_human_opts(true)
    }

    /// The human render under the `with_edition` flag: a Vap hides the
    /// wrapped edition (the deliverable face prints its own after the
    /// codes).
    fn to_human_opts(&self, with_edition: bool) -> String {
        match self {
            IecIdentifier::Document(document) => {
                let mut result = format!(
                    "{}{}",
                    document.publisher_portion(),
                    document.number_portion()
                );
                if with_edition {
                    if let Some(edition) = &document.edition {
                        result.push_str(" ED");
                        result.push_str(edition);
                    }
                }
                if document.database {
                    result.push_str(" DB");
                }
                if !document.languages.is_empty() {
                    result.push('(');
                    result.push_str(
                        &document
                            .languages
                            .iter()
                            .map(|language| language.code.clone())
                            .collect::<Vec<_>>()
                            .join("-"),
                    );
                    result.push(')');
                }
                result
            }
            IecIdentifier::Consolidated {
                head, supplements, ..
            } => {
                let mut result = head.to_human_opts(with_edition);
                for supplement in supplements {
                    result.push_str(&supplement.chain_face());
                }
                result
            }
            IecIdentifier::Vap {
                codes,
                edition,
                base,
            } => {
                let mut result = base.to_human_opts(false);
                result.push(' ');
                result.push_str(&codes.join("-"));
                if let Some(edition) = edition {
                    result.push_str(" ED");
                    result.push_str(edition);
                }
                result
            }
            IecIdentifier::Supplement { supplement, base } => {
                let mut result = base.to_human_opts(with_edition);
                result.push('/');
                // The corrigendum-fragment face prints "FRAGC" only for
                // the numbered fragment of a corrigendum (the gem's
                // `fragment_notation`): a letter-coded designation is the
                // FRAG face its token declares.
                let numbered_corrigendum_fragment = supplement.kind == Fragment
                    && matches!(
                        base.as_ref(),
                        IecIdentifier::Supplement { supplement: inner, .. }
                            if inner.kind == Corrigendum
                    )
                    && supplement
                        .number
                        .chars()
                        .next()
                        .is_some_and(|first| first.is_ascii_digit());
                if numbered_corrigendum_fragment {
                    result.push_str("FRAGC");
                } else {
                    result.push_str(supplement.abbr());
                }
                // The draft-stage ballot face is spaced (`/FDAM 1`,
                // `/DCOR 1.3`); the published stage keeps the glued
                // corpus-dominant face (`/AMD1:2011`).
                if supplement.stage.is_some() && !supplement.number.is_empty() {
                    result.push(' ');
                }
                result.push_str(&supplement.number);
                if let Some(stage_iteration) = &supplement.stage_iteration {
                    result.push('.');
                    result.push_str(stage_iteration);
                }
                if let Some(date) = &supplement.date {
                    result.push(':');
                    result.push_str(date);
                }
                if let Some(edition) = &supplement.edition {
                    result.push_str(" ED");
                    result.push_str(edition);
                }
                result
            }
            IecIdentifier::Sheet {
                sheet_number,
                sheet_year,
                edition,
                base,
            } => {
                let mut result = base.to_human_opts(false);
                result.push('/');
                result.push_str(sheet_number);
                if let Some(sheet_year) = sheet_year {
                    result.push(':');
                    result.push_str(sheet_year);
                }
                if let Some(edition) = edition {
                    result.push_str(" ED");
                    result.push_str(edition);
                }
                result
            }
            IecIdentifier::WorkingDocument {
                technical_committee,
                number,
                part,
                subpart,
                wd_language,
                wd_stage,
                wp_stage,
                wp_type,
                edition,
            } => {
                if let Some(wp_stage) = wp_stage {
                    // The work-programme registration renders bare
                    // (`PNW 65-915 ED1`): stage, type, number-part and
                    // edition joined with spaces.
                    let mut result = wp_stage.clone();
                    if let Some(wp_type) = wp_type {
                        result.push(' ');
                        result.push_str(wp_type);
                    }
                    let mut num = number.clone();
                    if let Some(part) = part {
                        num.push('-');
                        num.push_str(part);
                    }
                    if let Some(subpart) = subpart {
                        num.push('-');
                        num.push_str(subpart);
                    }
                    result.push(' ');
                    result.push_str(&num);
                    if let Some(edition) = edition {
                        result.push_str(" ED");
                        result.push_str(edition);
                    }
                    return result;
                }
                // The ballot form: committee/number(language)/stage.
                let mut parts: Vec<String> = Vec::new();
                if let Some(committee) = technical_committee {
                    parts.push(committee.clone());
                }
                let mut num = number.clone();
                if let Some(language) = wd_language {
                    num.push('(');
                    num.push_str(language);
                    num.push(')');
                }
                parts.push(num);
                if let Some(stage) = wd_stage {
                    parts.push(stage.clone());
                }
                parts.join("/")
            }
            IecIdentifier::TestReportForm {
                publisher,
                number,
                part,
                subpart,
                date,
                cispr,
            } => {
                let mut result = format!("{publisher} TRF");
                match cispr {
                    Some(cispr) => {
                        result.push(' ');
                        result.push_str(&cispr.publisher);
                        result.push(' ');
                        result.push_str(&cispr.designation());
                        if let Some(date) = date {
                            result.push(':');
                            result.push_str(date);
                        }
                    }
                    None => {
                        let mut num = number.clone().unwrap_or_default();
                        if let Some(part) = part {
                            num.push('-');
                            num.push_str(part);
                        }
                        if let Some(subpart) = subpart {
                            num.push('-');
                            num.push_str(subpart);
                        }
                        result.push(' ');
                        result.push_str(&num);
                        if let Some(date) = date {
                            result.push(':');
                            result.push_str(date);
                        }
                    }
                }
                result
            }
        }
    }

    /// The official `urn:iec:std:` URN: the positional scheme the
    /// relaton-data-iec corpus pins, byte-for-byte over the attested
    /// chain rows. A title-bearing publication (pubid#830) is the one
    /// cased emission: its title (the number slot) and its type token
    /// (the type slot) keep the printed case, every other slot of such a
    /// URN lower-cases as before.
    pub fn to_urn(&self) -> String {
        match self {
            IecIdentifier::WorkingDocument {
                number,
                part,
                subpart,
                wp_stage,
                edition,
                ..
            } => {
                // The positional scheme with the working document's own
                // fields: authority `iec` (the class's default
                // publisher), the designation joined `-`, no date, the
                // work-programme stage's harmonized slot
                // (`stage-10.20` for PNW, `stage-00.00` for PWI), the
                // edition as `ed-{n}`, an empty language slot.
                let mut designation = vec![number.clone()];
                if let Some(part) = part {
                    designation.push(part.clone());
                }
                if let Some(subpart) = subpart {
                    designation.push(subpart.clone());
                }
                let number_slot = designation.join("-").replace([' ', '\t'], "-");
                let stage_slot = wp_stage
                    .as_deref()
                    .and_then(working_programme_harmonized)
                    .map(|harmonized| format!("stage-{harmonized}"))
                    .unwrap_or_default();
                let deliverable = edition
                    .as_ref()
                    .map(|edition| format!("ed-{edition}"))
                    .unwrap_or_default();
                let slots = [
                    "urn".to_string(),
                    "iec".to_string(),
                    "std".to_string(),
                    "iec".to_string(),
                    number_slot,
                    String::new(),
                    stage_slot,
                    deliverable,
                    String::new(),
                ];
                return Self::join_urn(&slots, false);
            }
            IecIdentifier::TestReportForm {
                publisher,
                number,
                part,
                subpart,
                date,
                cispr,
            } => {
                // A CISPR test report form names the document it reports
                // on (the embedded document's own authority and number);
                // a plain form names its own designation under the
                // issuing body's authority.
                let (authority, number_slot, date_slot) = match cispr {
                    Some(cispr) => (
                        cispr.authority(),
                        cispr.number_segment(),
                        cispr.date.clone().unwrap_or_default(),
                    ),
                    None => {
                        let authority = publisher
                            .split_whitespace()
                            .last()
                            .unwrap_or_default()
                            .to_string();
                        let mut designation = vec![number.clone().unwrap_or_default()];
                        if let Some(part) = part {
                            designation.push(part.clone());
                        }
                        if let Some(subpart) = subpart {
                            designation.push(subpart.clone());
                        }
                        let number_slot = designation.join("-").replace([' ', '\t'], "-");
                        (authority, number_slot, date.clone().unwrap_or_default())
                    }
                };
                let slots = [
                    "urn".to_string(),
                    "iec".to_string(),
                    "std".to_string(),
                    authority,
                    number_slot,
                    date_slot,
                    String::new(),
                    String::new(),
                    String::new(),
                ];
                return Self::join_urn(&slots, false);
            }
            _ => {}
        }
        let document = self.root_document();
        // The type slot: a title-bearing document prints its own token
        // ahead of the generic type-code lookup (the gem's `type_token`).
        let title_token = document.kind.title_bearing_urn_token();
        let type_slot = match title_token {
            Some(token) => token.to_string(),
            None => document.kind.urn_type_slot().to_string(),
        };
        let date_slot = document.date.clone().unwrap_or_else(|| {
            // The undated reference (`IEC 60050:--`): the date slot
            // prints the explicit `--` marker.
            if document.undated {
                "--".to_string()
            } else {
                String::new()
            }
        });
        let slots = [
            "urn".to_string(),
            "iec".to_string(),
            "std".to_string(),
            document.authority(),
            document.number_segment(),
            date_slot,
            type_slot,
            self.deliverable_slot(),
            self.language_slot(),
        ];
        let mut segments = slots.to_vec();
        segments.extend(self.adjunct_fields());
        Self::join_urn(&segments, title_token.is_some())
    }

    /// The joined URN: every field lower-cased (the published corpus is
    /// lower-case throughout), with one exception — a title-bearing
    /// publication's number slot (its title) and type slot (the White
    /// Paper's spelled-out token) keep the printed case. The fields are
    /// positional: the slots first, then the adjuncts, which lower-case
    /// like every other field.
    fn join_urn(fields: &[String], title_bearing: bool) -> String {
        fields
            .iter()
            .enumerate()
            .map(|(index, field)| {
                if title_bearing && (index == URN_NUMBER_SLOT || index == URN_TYPE_SLOT) {
                    field.clone()
                } else {
                    field.to_lowercase()
                }
            })
            .collect::<Vec<_>>()
            .join(":")
    }

    /// The MR slug (the gem's `to_mr_string` over the wrapper
    /// compositions): the base member's own slug, each chain member
    /// behind a `plus-` marker, the Vap codes appended, and an
    /// attached supplement's suffix composed on the base's own slug —
    /// the part-drop collision fix.
    pub fn to_mr_string(&self) -> String {
        match self {
            IecIdentifier::Document(document) => document.mr_segments().join("."),
            IecIdentifier::Consolidated {
                head, supplements, ..
            } => {
                let mut segments = vec![head.to_mr_string()];
                for supplement in supplements {
                    segments.push(format!("plus-{}", supplement.mr_suffix()));
                }
                segments.join("_")
            }
            IecIdentifier::Vap { codes, base, .. } => {
                let head = base.to_mr_string();
                let joined = codes.join("-").to_lowercase();
                if head.is_empty() {
                    joined
                } else {
                    format!("{head}_{joined}")
                }
            }
            IecIdentifier::Sheet { edition, base, .. } => {
                // The sheet's slug drops its facets and the base's part
                // with them (the gem's sheet rows ride the bare number).
                let head = match &**base {
                    IecIdentifier::Document(document) => {
                        let mut segments = vec![document.publisher.to_lowercase()];
                        let type_code = document.kind.mr_type_code();
                        if !type_code.is_empty() {
                            segments.push(type_code.to_string());
                        }
                        segments.push(document.number.to_lowercase());
                        segments.join(".")
                    }
                    _ => base.to_mr_string(),
                };
                match edition {
                    Some(edition) => format!("{head}.ed{edition}"),
                    None => head,
                }
            }
            IecIdentifier::Supplement { supplement, base } => {
                // The fragment rides the type slot of the base's slug
                // (the gem's fragment rows: iec.frag.61788.2006.ed2 —
                // the part drops with the facets); the amendment family
                // keeps its underscore suffix.
                if supplement.kind == IecKind::Fragment {
                    if let IecIdentifier::Document(document) = &**base {
                        let mut segments = vec![
                            document.publisher.to_lowercase(),
                            "frag".to_string(),
                            document.number.to_lowercase(),
                        ];
                        if let Some(date) = &document.date {
                            segments.push(date.to_lowercase());
                        }
                        if let Some(edition) = &supplement.edition {
                            segments.push(format!("ed{edition}"));
                        }
                        return segments.join(".");
                    }
                }
                let head = base.to_mr_string();
                let suffix = supplement.mr_suffix();
                if head.is_empty() {
                    suffix
                } else {
                    format!("{head}_{suffix}")
                }
            }
            IecIdentifier::WorkingDocument {
                number,
                part,
                subpart,
                edition,
                ..
            } => {
                // The default MR template (publisher, number-part, edition).
                let mut segments = vec!["iec".to_string()];
                let mut num = number.to_lowercase();
                if let Some(part) = part {
                    num.push('-');
                    num.push_str(&part.to_lowercase());
                }
                if let Some(subpart) = subpart {
                    num.push('-');
                    num.push_str(&subpart.to_lowercase());
                }
                segments.push(num);
                if let Some(edition) = edition {
                    segments.push(format!("ed{}", edition.to_lowercase()));
                }
                segments.join(".")
            }
            IecIdentifier::TestReportForm {
                publisher,
                number,
                part,
                subpart,
                date,
                ..
            } => {
                let mut segments = vec![
                    publisher.to_lowercase().replace('/', "-"),
                    "trf".to_string(),
                ];
                if let Some(number) = number {
                    let mut num = number.to_lowercase();
                    if let Some(part) = part {
                        num.push('-');
                        num.push_str(&part.to_lowercase());
                    }
                    if let Some(subpart) = subpart {
                        num.push('-');
                        num.push_str(&subpart.to_lowercase());
                    }
                    segments.push(num);
                }
                if let Some(date) = date {
                    segments.push(date.to_lowercase());
                }
                segments.join(".")
            }
        }
    }

    /// The identifier this one supplements, with its own supplement
    /// layer dropped: a chain peels to its base member, an attached
    /// supplement to its base; a document and a Vap supplement
    /// nothing.
    pub fn drop_supplements(&self) -> Self {
        match self {
            IecIdentifier::Document(_)
            | IecIdentifier::Vap { .. }
            | IecIdentifier::Sheet { .. }
            | IecIdentifier::WorkingDocument { .. }
            | IecIdentifier::TestReportForm { .. } => self.clone(),
            IecIdentifier::Supplement { base, .. } => (**base).clone(),
            IecIdentifier::Consolidated { head, .. } => (**head).clone(),
        }
    }

    /// A copy without the ignored aspects (the gem's `exclude` over the
    /// scoped surface): the structural keys peel through
    /// [`IecIdentifier::drop_supplements`]; `Date` / `Edition` nil the
    /// facet at every level, nested identifiers included.
    pub fn exclude(&self, ignore: &[Ignore]) -> Self {
        let structural: Vec<Ignore> = ignore
            .iter()
            .copied()
            .filter(|key| matches!(key, Ignore::Amendment | Ignore::Supplement))
            .collect();
        if !structural.is_empty() {
            let rest: Vec<Ignore> = ignore
                .iter()
                .copied()
                .filter(|key| !structural.contains(key))
                .collect();
            return self.drop_supplements().exclude(&rest);
        }
        let drop_date = ignore.contains(&Ignore::Date);
        let drop_edition = ignore.contains(&Ignore::Edition);
        if !drop_date && !drop_edition {
            return self.clone();
        }
        match self {
            IecIdentifier::Document(document) => {
                let mut document = document.clone();
                if drop_date {
                    document.date = None;
                }
                if drop_edition {
                    document.edition = None;
                }
                IecIdentifier::Document(document)
            }
            IecIdentifier::Supplement { supplement, base } => {
                let mut supplement = supplement.clone();
                if drop_date {
                    supplement.date = None;
                }
                IecIdentifier::Supplement {
                    supplement,
                    base: Box::new(base.exclude(ignore)),
                }
            }
            IecIdentifier::Vap {
                codes,
                edition,
                base,
            } => IecIdentifier::Vap {
                codes: codes.clone(),
                edition: if drop_edition { None } else { edition.clone() },
                base: Box::new(base.exclude(ignore)),
            },
            IecIdentifier::Sheet {
                sheet_number,
                sheet_year,
                edition,
                base,
            } => IecIdentifier::Sheet {
                sheet_number: sheet_number.clone(),
                sheet_year: if drop_date { None } else { sheet_year.clone() },
                edition: if drop_edition { None } else { edition.clone() },
                base: Box::new(base.exclude(ignore)),
            },
            IecIdentifier::Consolidated {
                head, supplements, ..
            } => {
                // A rebuilt (excluded) chain re-derives its edge
                // against the excluded member — the gem's edges are
                // derived at every construction.
                let head = Box::new(head.exclude(ignore));
                let relations = crate::relation::EqualityIgnored(vec![
                    crate::relation::Relation::consolidated(head.to_hash()),
                ]);
                IecIdentifier::Consolidated {
                    head,
                    supplements: supplements
                        .iter()
                        .map(|supplement| {
                            let mut supplement = supplement.clone();
                            if drop_date {
                                supplement.date = None;
                            }
                            supplement
                        })
                        .collect(),
                    relations,
                }
            }
            IecIdentifier::WorkingDocument { .. } => {
                let mut id = self.clone();
                if let IecIdentifier::WorkingDocument { edition, .. } = &mut id {
                    if drop_edition {
                        *edition = None;
                    }
                }
                id
            }
            IecIdentifier::TestReportForm { .. } => {
                let mut id = self.clone();
                if let IecIdentifier::TestReportForm { date, .. } = &mut id {
                    if drop_date {
                        *date = None;
                    }
                }
                id
            }
        }
    }

    /// Whether two identifiers match after excluding `ignore` (the
    /// gem's `matches?(other, ignore:)` — the primitive a catalogue
    /// lookup uses at varying strictness).
    pub fn matches(&self, other: &IecIdentifier, ignore: &[Ignore]) -> bool {
        self.exclude(ignore) == other.exclude(ignore)
    }

    /// The `[publisher, number, part]` tuple naming the document this
    /// identifier belongs to, resolved through wrappers.
    pub fn document_identity(&self) -> (String, String, Option<String>) {
        match self {
            IecIdentifier::Document(document) => (
                document.publisher.clone(),
                document.number.clone(),
                document.part.clone(),
            ),
            IecIdentifier::Supplement { base, .. }
            | IecIdentifier::Vap { base, .. }
            | IecIdentifier::Sheet { base, .. } => base.document_identity(),
            IecIdentifier::Consolidated { head, .. } => head.document_identity(),
            IecIdentifier::WorkingDocument { number, part, .. } => {
                ("IEC".to_string(), number.clone(), part.clone())
            }
            IecIdentifier::TestReportForm {
                publisher,
                number,
                part,
                cispr,
                ..
            } => match cispr {
                Some(cispr) => (
                    cispr.publisher.clone(),
                    cispr.number.clone(),
                    cispr.part.clone(),
                ),
                None => (
                    publisher.clone(),
                    number.clone().unwrap_or_default(),
                    part.clone(),
                ),
            },
        }
    }

    /// Whether self and other are editions of the same document — two
    /// consolidated states of one base resolve through their wrapped
    /// documents (`IEC 60601-1:2005+AMD1:2015` is an edition of
    /// `…+AMD1:2012+COR1:2012`).
    pub fn edition_of(&self, other: &IecIdentifier) -> bool {
        if self == other {
            return false;
        }
        self.document_identity() == other.document_identity()
    }

    /// The document a wrapper stands in front of, peeled recursively:
    /// an attached supplement's base, a Vap's base, a chain's base
    /// member (itself a supplement layer, so the peel continues — the
    /// corrigendum-over-CSV peel reaches the bare standard).
    pub fn base_document(&self) -> Self {
        match self {
            IecIdentifier::Supplement { base, .. } => base.base_document(),
            IecIdentifier::Vap { base, .. } => base.base_document(),
            IecIdentifier::Sheet { base, .. } => base.base_document(),
            IecIdentifier::Consolidated { head, .. } => head.base_document(),
            IecIdentifier::Document(_)
            | IecIdentifier::WorkingDocument { .. }
            | IecIdentifier::TestReportForm { .. } => self.clone(),
        }
    }

    /// The origin document, with every supplement, VAP and chain layer
    /// peeled (the gem's `root` — what the official URN names).
    fn root_document(&self) -> IecDocument {
        match self {
            IecIdentifier::Document(document) => document.clone(),
            IecIdentifier::Supplement { base, .. } | IecIdentifier::Vap { base, .. } => {
                base.root_document()
            }
            IecIdentifier::Sheet { base, .. } => base.root_document(),
            IecIdentifier::Consolidated { head, .. } => head.root_document(),
            // The working document and the test report form run their
            // own URN paths ([`IecIdentifier::to_urn`]); this shape only
            // keeps the document view total.
            IecIdentifier::WorkingDocument {
                number,
                part,
                subpart,
                ..
            } => IecDocument {
                kind: InternationalStandard,
                publisher: "IEC".to_string(),
                copublishers: Vec::new(),
                number: number.clone(),
                part: part.clone(),
                subpart: subpart.clone(),
                date: None,
                edition: None,
                database: false,
                languages: Vec::new(),
                stage_iteration: None,
                undated: false,
            },
            IecIdentifier::TestReportForm {
                publisher,
                number,
                part,
                subpart,
                date,
                cispr,
            } => match cispr {
                Some(cispr) => (**cispr).clone(),
                None => IecDocument {
                    kind: InternationalStandard,
                    publisher: publisher.clone(),
                    copublishers: Vec::new(),
                    number: number.clone().unwrap_or_default(),
                    part: part.clone(),
                    subpart: subpart.clone(),
                    date: date.clone(),
                    edition: None,
                    database: false,
                    languages: Vec::new(),
                    stage_iteration: None,
                    undated: false,
                },
            },
        }
    }

    /// The official-URN language slot: the document's own languages
    /// joined `-` (the gem reads `identifier.languages` off the
    /// top-level identifier — a wrapper states none).
    fn language_slot(&self) -> String {
        match self {
            IecIdentifier::Document(document) => document
                .languages
                .iter()
                .map(|language| language.code.clone())
                .collect::<Vec<_>>()
                .join("-"),
            _ => String::new(),
        }
    }

    /// The official-URN deliverable slot: the Vap codes when a Vap
    /// layer exists (looked for down the chain, the gem's `find_down`),
    /// else the outermost layer's own edition as `ed-{n}`, else empty.
    fn deliverable_slot(&self) -> String {
        let codes = self.vap_codes();
        if !codes.is_empty() {
            return codes;
        }
        match self.outermost_edition() {
            Some(edition) => format!("ed-{edition}"),
            None => String::new(),
        }
    }

    /// The Vap codes found down the wrapper chain, filtered to the
    /// deliverable markers and joined `-`.
    fn vap_codes(&self) -> String {
        match self {
            IecIdentifier::Vap { codes, base, .. } => {
                let deliverables: Vec<String> = codes
                    .iter()
                    .map(|code| code.to_lowercase())
                    .filter(|code| DELIVERABLES.contains(&code.as_str()))
                    .collect();
                if deliverables.is_empty() {
                    base.vap_codes()
                } else {
                    deliverables.join("-")
                }
            }
            IecIdentifier::Supplement { base, .. } => base.vap_codes(),
            IecIdentifier::Sheet { base, .. } => base.vap_codes(),
            IecIdentifier::Consolidated { head, .. } => head.vap_codes(),
            IecIdentifier::Document(_)
            | IecIdentifier::WorkingDocument { .. }
            | IecIdentifier::TestReportForm { .. } => String::new(),
        }
    }

    /// The outermost layer's own edition facet (the gem reads
    /// `identifier.edition`, not a walk — the deliverable fallback).
    fn outermost_edition(&self) -> Option<String> {
        match self {
            IecIdentifier::Document(document) => document.edition.clone(),
            IecIdentifier::Vap { edition, .. } => edition.clone(),
            IecIdentifier::Sheet { edition, .. } => edition.clone(),
            IecIdentifier::Supplement { supplement, .. } => supplement.edition.clone(),
            IecIdentifier::WorkingDocument { edition, .. } => edition.clone(),
            IecIdentifier::TestReportForm { .. } => None,
            IecIdentifier::Consolidated { .. } => None,
        }
    }

    /// The official-URN adjunct fields, innermost first: a chain's
    /// base-member adjuncts (none) then one `plus`-marked field group
    /// per member; an attached supplement composes on its base's
    /// fields with the bare token form.
    fn adjunct_fields(&self) -> Vec<String> {
        match self {
            IecIdentifier::Document(_)
            | IecIdentifier::WorkingDocument { .. }
            | IecIdentifier::TestReportForm { .. } => Vec::new(),
            IecIdentifier::Consolidated {
                head, supplements, ..
            } => {
                let mut fields = head.adjunct_fields();
                for supplement in supplements {
                    fields.extend(supplement.adjunct_fields(true));
                }
                fields
            }
            IecIdentifier::Supplement { supplement, base } => {
                let mut fields = base.adjunct_fields();
                fields.extend(supplement.adjunct_fields(false));
                fields
            }
            IecIdentifier::Vap { base, .. } => base.adjunct_fields(),
            IecIdentifier::Sheet { base, .. } => base.adjunct_fields(),
        }
    }
}

impl IecSupplement {
    /// The printed abbreviation: the stage's own (`DAM`, `CDCOR`,
    /// `DISH`) or the published class token (`AMD`, `COR`, `ISH`).
    fn abbr(&self) -> &'static str {
        if let Some(abbr) = self.stage.as_deref().and_then(stage_abbr) {
            return abbr;
        }
        self.kind.supplement_abbr()
    }

    /// The official-URN adjunct field group: `plus` rides when the
    /// member is a chain composition (the printed `+` relation), the
    /// attached form leaves the marker slot empty.
    fn adjunct_fields(&self, plus: bool) -> Vec<String> {
        // A fragment is the layer itself, not an adjunct of the base —
        // the gem's fragment rows carry no adjunct group.
        if self.kind == IecKind::Fragment {
            return Vec::new();
        }
        // The supplement's dotted sub-number rides its number slot
        // (`amd:2.3:2022`): the scheme has no version slot.
        let number = match &self.stage_iteration {
            Some(iteration) => format!("{}.{iteration}", self.number),
            None => self.number.clone(),
        };
        vec![
            if plus {
                "plus".to_string()
            } else {
                String::new()
            },
            self.kind.urn_adjunct_token().to_string(),
            number,
            self.date.clone().unwrap_or_default(),
        ]
    }
}

/// The bare supplement member off a consolidated hash (no `base` key
/// — the composition is positional).
fn supplement_from_member_hash(hash: &Value) -> Result<IecSupplement> {
    let kind = hash
        .get("_type")
        .and_then(Value::as_str)
        .and_then(IecKind::from_type_tag)
        .filter(|kind| kind.is_supplement())
        .ok_or_else(|| Error::InvalidHash {
            detail: format!(
                "a consolidated member is not a supplement: {:?}",
                hash.get("_type")
            ),
        })?;
    if hash.get("base").is_some_and(|base| !base.is_null()) {
        return Err(Error::InvalidHash {
            detail: "a consolidated member carries no base of its own".to_string(),
        });
    }
    Ok(IecSupplement {
        kind,
        number: optional_hash_str(hash, "number")
            .map(str::to_string)
            .ok_or(Error::MissingAttribute { capture: "number" })?,
        date: read_date(hash),
        edition: optional_hash_str(hash, "edition").map(str::to_string),
        stage: optional_hash_str(hash, "stage").map(str::to_string),
        stage_iteration: optional_hash_str(hash, "stage_iteration").map(str::to_string),
    })
}

/// Serialize a date under its wire keys: a `YYYY-MM` date rides `year`
/// plus `month` (the gem's `Components::Date`), anything else rides
/// `year` alone.
/// The document leaf's canonical hash into `object` (the Document arm,
/// shared with the nested `cispr_identifier` of a test report form):
/// `_type` first, the non-default publisher, the copublishers, the
/// designation segments, the date, the edition and the database marker.
fn insert_document(object: &mut serde_json::Map<String, Value>, document: &IecDocument) {
    object.insert("_type".into(), document.kind.type_tag().into());
    if document.publisher != "IEC" {
        object.insert("publisher".into(), document.publisher.clone().into());
    }
    if !document.copublishers.is_empty() {
        object.insert(
            "copublishers".into(),
            Value::Array(
                document
                    .copublishers
                    .iter()
                    .map(|body| body.clone().into())
                    .collect(),
            ),
        );
    }
    object.insert("number".into(), document.number.clone().into());
    for (field, value) in [
        ("part", &document.part),
        ("subpart", &document.subpart),
        ("edition", &document.edition),
        ("stage_iteration", &document.stage_iteration),
    ] {
        if let Some(value) = value {
            object.insert(field.into(), value.clone().into());
        }
    }
    if let Some(date) = &document.date {
        insert_date(object, date);
    }
    // The Gem's `languages` collection: code + original_code pairs.
    if !document.languages.is_empty() {
        object.insert(
            "languages".into(),
            Value::Array(
                document
                    .languages
                    .iter()
                    .map(|language| {
                        let mut entry = serde_json::Map::new();
                        entry.insert("code".into(), language.code.clone().into());
                        entry.insert(
                            "original_code".into(),
                            language.original_code.clone().into(),
                        );
                        Value::Object(entry)
                    })
                    .collect(),
            ),
        );
    }
    // The undated reference (`IEC 60050:--`): a boolean facet.
    if document.undated {
        object.insert("undated".into(), Value::Bool(true));
    }
    // The Webstore's database marker: a boolean facet (the gem's
    // `database` attribute).
    if document.database {
        object.insert("database".into(), Value::Bool(true));
    }
}

fn insert_date(object: &mut serde_json::Map<String, Value>, date: &str) {
    if let Some((year, month)) = date.split_once('-') {
        if year.len() == 4
            && month.len() == 2
            && year.bytes().all(|byte| byte.is_ascii_digit())
            && month.bytes().all(|byte| byte.is_ascii_digit())
        {
            object.insert("year".into(), year.into());
            object.insert("month".into(), month.into());
            return;
        }
    }
    object.insert("year".into(), date.into());
}

/// The date off a wire hash: `year` plus its `-month` when the row
/// carries one.
fn read_date(hash: &Value) -> Option<String> {
    let year = hash.get("year").and_then(Value::as_str)?;
    match hash.get("month").and_then(Value::as_str) {
        Some(month) => Some(format!("{year}-{month}")),
        None => Some(year.to_string()),
    }
}

/// `Pubid::Iec::Parser.normalize_input`: the pre-parse ingestion
/// normalizations every parse path runs — tabs to spaces (`IECEE
/// AD-001\tED1.6`), the comma-separated edition (`IEC CAB-G01:2025-02,
/// Ed. 2.1` → `… Ed. 2.1`), and the IEV shorthand at the head (`IEV` →
/// `IEC 60050`).
fn normalize_input(input: &str) -> String {
    if !input.contains('\t') && !input.contains(',') && !input.starts_with("IEV") {
        return input.to_string();
    }
    let normalized = input.replace('\t', " ");
    static COMMA_ED: OnceLock<Regex> = OnceLock::new();
    let normalized = COMMA_ED
        .get_or_init(|| Regex::new(r",\s+Ed\.").expect("a valid pattern"))
        .replace_all(&normalized, " Ed.")
        .to_string();
    if let Some(rest) = normalized.strip_prefix("IEV") {
        let boundary = rest
            .chars()
            .next()
            .is_none_or(|next| next.is_whitespace() || next == '-');
        if boundary {
            return format!("IEC 60050{rest}");
        }
    }
    normalized
}

/// The legacy DAM-family prefix face: `build_supplement` over the
/// captured stage token (the number defaults to 1), over the base
/// document the designation names.
fn build_legacy_supplement(bound: &Value, legacy_stage: &str) -> Result<IecIdentifier> {
    let stage = supplement_stage(legacy_stage).ok_or_else(|| Error::InvalidHash {
        detail: format!("unsupported legacy stage token {legacy_stage:?}"),
    })?;
    let supplement_number = optional_at(bound, "legacy_supplement_number").unwrap_or("1");
    // The designation is the base's: the slash-part spelling kept number
    // and part apart (`9075/1` → 9075 part 1), the dash one is whole.
    let (number, part, subpart) = match optional_at(bound, "legacy_base_number_with_part") {
        Some(number_with_part) => IecDocument::segments(number_with_part),
        None => (
            optional_at(bound, "legacy_base_number")
                .ok_or(Error::MissingAttribute {
                    capture: "legacy_base_number",
                })?
                .to_string(),
            optional_at(bound, "legacy_base_part").map(str::to_string),
            None,
        ),
    };
    let document = IecDocument {
        kind: InternationalStandard,
        publisher: optional_at(bound, "publisher").unwrap_or("IEC").to_string(),
        copublishers: optional_at(bound, "legacy_copublisher")
            .map(|copublisher| vec![copublisher.to_string()])
            .unwrap_or_default(),
        number,
        part,
        subpart,
        date: optional_at(bound, "date").map(str::to_string),
        edition: optional_at(bound, "edition").map(str::to_string),
        database: false,
        languages: optional_at(bound, "languages")
            .map(parse_languages)
            .unwrap_or_default(),
        stage_iteration: optional_at(bound, "stage_iteration").map(str::to_string),
        undated: optional_at(bound, "undated_marker").is_some(),
    };
    Ok(IecIdentifier::Supplement {
        supplement: IecSupplement {
            kind: stage.kind,
            number: supplement_number.to_string(),
            date: None,
            edition: None,
            stage: stage.code.map(str::to_string),
            stage_iteration: None,
        },
        base: Box::new(IecIdentifier::Document(document)),
    })
}

/// The standalone supplement face: a supplement stage token on the
/// primary type slot (`IEC/DCOR 60038-1`, `IEC CDCor 60038-1`). The
/// designation-shaped layout (`60038-1`) moves whole onto the base
/// document (publisher, copublishers, date and the dotted sub-number go
/// with it) and the supplement keeps number 1 — the gem's `ensure_base`
/// legacy-standalone ruling.
fn build_standalone_supplement(bound: &Value, stage: SupplementStage) -> Result<IecIdentifier> {
    let number_with_part =
        optional_at(bound, "number_with_part").ok_or(Error::MissingAttribute {
            capture: "number_with_part",
        })?;
    let (number, part, subpart) = IecDocument::segments(number_with_part);
    let Some(part) = part else {
        // A true standalone (no part: `IEC/AMD 1:2017`) carries its own
        // number over a synthetic base — outside the scoped surface.
        return Err(Error::InvalidHash {
            detail: "a standalone supplement without a base designation".to_string(),
        });
    };
    let document = IecDocument {
        kind: InternationalStandard,
        publisher: optional_at(bound, "publisher").unwrap_or("IEC").to_string(),
        copublishers: bound
            .get("copublishers")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(|item| capture_in(item, "copublisher").map(str::to_string))
                    .collect()
            })
            .unwrap_or_default(),
        number,
        part: Some(part),
        subpart,
        date: optional_at(bound, "date").map(str::to_string),
        edition: None,
        database: false,
        languages: Vec::new(),
        stage_iteration: optional_at(bound, "stage_iteration").map(str::to_string),
        undated: false,
    };
    Ok(IecIdentifier::Supplement {
        supplement: IecSupplement {
            kind: stage.kind,
            number: "1".to_string(),
            date: None,
            edition: None,
            stage: stage.code.map(str::to_string),
            stage_iteration: None,
        },
        base: Box::new(IecIdentifier::Document(document)),
    })
}

/// The bound-hash reads: shapes outside the consolidated-chain scope
/// are rejected by name, never silently dropped.
fn reject_out_of_scope(bound: &Value) -> Result<()> {
    // The database, sheet and supplement-edition facets joined the model
    // with the flywheel gap faces (grammar #188); the working-document
    // and test-report-form classes carry their own captures
    // (`wd_*`, `wp_*`, `trf_org`); the rest stay outside.
    const OUT_OF_SCOPE: [&str; 3] = ["all_parts", "fragment_number", "fragment_type"];
    for capture in OUT_OF_SCOPE {
        if bound.get(capture).is_some_and(|value| !value.is_null()) {
            return Err(Error::InvalidHash {
                detail: format!("the {capture:?} facet is outside the consolidated-chain surface"),
            });
        }
    }
    Ok(())
}

/// The base document off the bound captures.
fn build_document(bound: &Value) -> Result<IecDocument> {
    // A published head token maps to its class; a token the scoped
    // surface does not carry (a draft stage, a Guide form) is a loud
    // rejection, never a silent default to the IS head.
    let kind = match optional_at(bound, "type_with_stage") {
        Some(token) => IecKind::from_head_token(token).ok_or_else(|| Error::InvalidHash {
            detail: format!("unsupported head type token {token:?}"),
        })?,
        None => InternationalStandard,
    };
    // The designation's number slot: the bound `number_with_part` splits
    // into its segments, while a title-bearing face (pubid#830) binds
    // `title` instead and the title IS the number — whole, never split
    // (a dash or a colon inside it is title text: "RE-EES", "IoT:WSN").
    let (number, part, subpart) = match optional_at(bound, "number_with_part") {
        Some(number_with_part) => IecDocument::segments(number_with_part),
        None => {
            let title = optional_at(bound, "title").ok_or(Error::MissingAttribute {
                capture: "number_with_part",
            })?;
            (title.to_string(), None, None)
        }
    };
    Ok(IecDocument {
        kind,
        publisher: optional_at(bound, "publisher")
            .map(str::to_string)
            .unwrap_or_else(|| "IEC".to_string()),
        copublishers: bound
            .get("copublishers")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(|item| capture_in(item, "copublisher").map(str::to_string))
                    .collect()
            })
            .unwrap_or_default(),
        number,
        part,
        subpart,
        date: optional_at(bound, "date").map(str::to_string),
        edition: None,
        database: optional_at(bound, "database").is_some(),
        languages: optional_at(bound, "languages")
            .map(parse_languages)
            .unwrap_or_default(),
        stage_iteration: optional_at(bound, "stage_iteration").map(str::to_string),
        // The undated reference (`IEC 60050:--`): the marker capture
        // says the date is the explicitly-undated one.
        undated: optional_at(bound, "undated_marker").is_some(),
    })
}

/// `Builder::Base#parse_languages`: the bound `languages` capture (the
/// house style joins codes with `-`, the ISO one with `,`) splits on
/// `/` and `,` into `Components::Language` pairs; a single-letter code
/// maps through the gem's `LANG_CHAR_MAP`.
fn parse_languages(value: &str) -> Vec<IecLanguage> {
    value
        .replace('/', ",")
        .split(',')
        .map(|lang| {
            let lang = lang.trim();
            let original = lang.to_string();
            let code = if lang.chars().count() == 1 {
                match lang {
                    "R" => "ru",
                    "F" => "fr",
                    "E" => "en",
                    "A" => "ar",
                    "S" => "es",
                    "D" => "de",
                    _ => lang,
                }
            } else {
                lang
            };
            IecLanguage {
                code: code.to_string(),
                original_code: original,
            }
        })
        .collect()
}

/// The `languages` array off a canonical hash (`from_hash` side).
fn read_languages_hash(hash: &Value) -> Vec<IecLanguage> {
    hash.get("languages")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| {
                    let code = item.get("code").and_then(Value::as_str)?;
                    let original = item
                        .get("original_code")
                        .and_then(Value::as_str)
                        .unwrap_or(code);
                    Some(IecLanguage {
                        code: code.to_string(),
                        original_code: original.to_string(),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// The working-document class off the bound captures
/// (`Builder#locate_identifier_klass`): the work-programme form when
/// `wp_stage` is bound (`PNW 1-1597 ED1`), else the TC-scoped ballot
/// form (`1/2457/FDIS`, `100/3601(F)/FDIS`).
fn build_working_document(bound: &Value) -> Result<IecIdentifier> {
    if let Some(wp_stage) = optional_at(bound, "wp_stage") {
        let number_with_part =
            optional_at(bound, "number_with_part").ok_or(Error::MissingAttribute {
                capture: "number_with_part",
            })?;
        let (number, part, subpart) = IecDocument::segments(number_with_part);
        // `Builder#cast(:wp_type)` strips the grammar's trailing space
        // ("PWI TR 100-36" → "TR "); an all-space value drops out.
        let wp_type = optional_at(bound, "wp_type")
            .map(|token| token.trim().to_string())
            .filter(|token| !token.is_empty());
        return Ok(IecIdentifier::WorkingDocument {
            technical_committee: None,
            number,
            part,
            subpart,
            wd_language: None,
            wd_stage: None,
            wp_stage: Some(wp_stage.to_string()),
            wp_type,
            edition: optional_at(bound, "edition").map(str::to_string),
        });
    }
    // The ballot form: the working document's own number IS the
    // inherited `number` (the gem's `cast(:wd_number)` → `{number: ...}`).
    let number =
        optional_at(bound, "wd_number")
            .map(str::to_string)
            .ok_or(Error::MissingAttribute {
                capture: "wd_number",
            })?;
    Ok(IecIdentifier::WorkingDocument {
        technical_committee: optional_at(bound, "technical_committee").map(str::to_string),
        number,
        part: None,
        subpart: None,
        wd_language: optional_at(bound, "wd_language").map(str::to_string),
        wd_stage: optional_at(bound, "wd_stage").map(str::to_string),
        wp_stage: None,
        wp_type: None,
        edition: None,
    })
}

/// The test report form off the bound captures: the form designation
/// (`IECEE TRF 10079-1A:2020`) or the embedded CISPR document it
/// reports on (`IECEE TRF CISPR 11A:2008` — the CISPR side is an
/// `InternationalStandard` with the fixed `CISPR` publisher, the way the
/// gem's builder constructs it).
fn build_test_report_form(bound: &Value) -> Result<IecIdentifier> {
    let publisher = optional_at(bound, "publisher").unwrap_or("IEC").to_string();
    let date = optional_at(bound, "date").map(str::to_string);
    let number_with_part =
        optional_at(bound, "number_with_part").ok_or(Error::MissingAttribute {
            capture: "number_with_part",
        })?;
    let (number, part, subpart) = IecDocument::segments(number_with_part);
    if let Some(org) = optional_at(bound, "trf_org") {
        // The embedded report body is always built as a `CISPR`
        // InternationalStandard (the gem's builder pins the body).
        let body = {
            let trimmed = org.trim();
            if trimmed.is_empty() {
                "CISPR".to_string()
            } else {
                trimmed.to_string()
            }
        };
        let cispr = IecDocument {
            kind: InternationalStandard,
            publisher: body,
            copublishers: Vec::new(),
            number,
            part,
            subpart,
            date: None,
            edition: None,
            database: false,
            languages: Vec::new(),
            stage_iteration: None,
            undated: false,
        };
        return Ok(IecIdentifier::TestReportForm {
            publisher,
            number: None,
            part: None,
            subpart: None,
            date,
            cispr: Some(Box::new(cispr)),
        });
    }
    Ok(IecIdentifier::TestReportForm {
        publisher,
        number: Some(number),
        part,
        subpart,
        date,
        cispr: None,
    })
}

/// The work-programme stage token's harmonized stage code (the gem's
/// `locate_stage(wp_stage)&.to_stage`: PWI carries 00.00, PNW 10.20 —
/// read by the official URN's stage slot).
fn working_programme_harmonized(stage: &str) -> Option<&'static str> {
    match stage.to_ascii_uppercase().as_str() {
        "PWI" => Some("00.00"),
        "PNW" => Some("10.20"),
        _ => None,
    }
}

/// `standalone_supplement_hash`: a standalone supplement's captures
/// become the primary document's (`IEC/PAS 62717:2011` → the PAS
/// document 62717:2011).
fn standalone_supplement_bound(bound: &Value) -> Value {
    let mut out = serde_json::Map::new();
    for key in [
        "publisher",
        "copublishers",
        "type_with_stage_fr",
        "languages",
        "all_parts",
    ] {
        if let Some(value) = bound.get(key) {
            out.insert(key.to_string(), value.clone());
        }
    }
    for (wire, primary) in [
        ("supp_type_with_stage", "type_with_stage"),
        ("supp_number_with_part", "number_with_part"),
        ("supp_stage_iteration", "stage_iteration"),
        ("supp_date", "date"),
        ("supp_undated_marker", "undated_marker"),
        ("supp_edition", "edition"),
    ] {
        if let Some(value) = bound.get(wire) {
            out.insert(primary.to_string(), value.clone());
        }
    }
    Value::Object(out)
}

/// The chain members off the `consolidated_supplements` captures.
fn chain_members(bound: &Value) -> Result<Vec<IecSupplement>> {
    let mut members = Vec::new();
    let Some(items) = bound
        .get("consolidated_supplements")
        .and_then(Value::as_array)
    else {
        return Ok(members);
    };
    for item in items {
        let token = optional_at(item, "supplement_type").unwrap_or("");
        // The consolidated tail prints the type in full (`+AMD1:2009`) or
        // abbreviated (`+A1:2009`, the webstore's spelling): both build an
        // Amendment (pubid#933).
        let kind = IecKind::from_supplement_token(token)
            .or_else(|| token.eq_ignore_ascii_case("A").then_some(Amendment))
            .ok_or_else(|| Error::InvalidHash {
                detail: format!("unsupported consolidated supplement token {token:?}"),
            })?;
        members.push(IecSupplement {
            kind,
            number: optional_at(item, "supplement_number")
                .map(str::to_string)
                .ok_or(Error::MissingAttribute {
                    capture: "supplement_number",
                })?,
            date: optional_at(item, "supplement_year").map(str::to_string),
            edition: None,
            stage: None,
            stage_iteration: None,
        });
    }
    Ok(members)
}

/// The attached supplement off the `supp_*` captures (the `/AMD1:2012`
/// and `CSV/COR1:2014` faces).
fn attached_supplement(bound: &Value) -> Result<Option<IecSupplement>> {
    let Some(token) = optional_at(bound, "supp_type_with_stage") else {
        return Ok(None);
    };
    let stage = supplement_stage(token).ok_or_else(|| Error::InvalidHash {
        detail: format!("unsupported attached supplement token {token:?}"),
    })?;
    Ok(Some(IecSupplement {
        kind: stage.kind,
        number: optional_at(bound, "supp_number_with_part")
            .map(str::to_string)
            .ok_or(Error::MissingAttribute {
                capture: "supp_number_with_part",
            })?,
        date: optional_at(bound, "supp_date").map(str::to_string),
        edition: optional_at(bound, "supp_edition").map(str::to_string),
        stage: stage.code.map(str::to_string),
        stage_iteration: optional_at(bound, "supp_stage_iteration").map(str::to_string),
    }))
}

/// The deliverable codes off the `vap_suffix` capture (`CSV`; a
/// multi-code face is `EXV-CMV`).
fn deliverable_codes(suffix: &str) -> Vec<String> {
    suffix.split('-').map(str::to_string).collect()
}

#[cfg(test)]
mod tests {
    use super::{IecDocument, IecIdentifier, IecKind, IecSupplement};
    use crate::iec::IecKind::*;
    use crate::iec::Ignore;

    /// One real row per attested shape family (the gem's harvest off
    /// the relaton-data-iec records — the strings are copied from the
    /// data, not invented): the input, its PUBLISHED official URN, and
    /// the MR slug where the gem spec pins one.
    const ATTESTED_ROWS: [(&str, &str); 14] = [
        (
            "IEC 60034-18-41:2014+AMD1:2019 CSV",
            "urn:iec:std:iec:60034-18-41:2014::csv::plus:amd:1:2019",
        ),
        (
            "IEC 60038:2009+AMD1:2021 CSV",
            "urn:iec:std:iec:60038:2009::csv::plus:amd:1:2021",
        ),
        (
            "IEC 60068-2-6:1982+AMD1:1983+AMD2:1985 CSV",
            "urn:iec:std:iec:60068-2-6:1982::csv::plus:amd:1:1983:plus:amd:2:1985",
        ),
        (
            "IEC 60034-1:1969+AMD1:1977+AMD2:1979+AMD3:1980 CSV",
            "urn:iec:std:iec:60034-1:1969::csv::plus:amd:1:1977:plus:amd:2:1979:plus:amd:3:1980",
        ),
        (
            "IEC 60335-1:2010+AMD1:2013 CSV/COR1:2014",
            "urn:iec:std:iec:60335-1:2010::csv::plus:amd:1:2013::cor:1:2014",
        ),
        (
            "IEC 60287-1-1:1994+AMD1:1995+AMD2:2001 CSV/COR1:2006",
            "urn:iec:std:iec:60287-1-1:1994::csv::plus:amd:1:1995:plus:amd:2:2001::cor:1:2006",
        ),
        (
            "CISPR 11:1975+AMD1:1976 CSV",
            "urn:iec:std:cispr:11:1975::csv::plus:amd:1:1976",
        ),
        (
            "CISPR 16-1-1:2006+AMD1:2006+AMD2:2007 CSV",
            "urn:iec:std:cispr:16-1-1:2006::csv::plus:amd:1:2006:plus:amd:2:2007",
        ),
        (
            "IEC TR 60721-4-1:2001+AMD1:2003 CSV",
            "urn:iec:std:iec:60721-4-1:2001:tr:csv::plus:amd:1:2003",
        ),
        (
            "IEC TS 60479-1:2005+AMD1:2016 CSV",
            "urn:iec:std:iec:60479-1:2005:ts:csv::plus:amd:1:2016",
        ),
        (
            "ISO/IEC 11801-1:2017+AMD1:2025 CSV",
            "urn:iec:std:iso-iec:11801-1:2017::csv::plus:amd:1:2025",
        ),
        (
            "IEC/IEEE 62209-1528:2020+AMD1:2026 CSV",
            "urn:iec:std:iec-ieee:62209-1528:2020::csv::plus:amd:1:2026",
        ),
        (
            "IEC/ASTM 62885-7:2020+AMD1:2022 CSV",
            "urn:iec:std:iec-astm:62885-7:2020::csv::plus:amd:1:2022",
        ),
        (
            "ISO/IEC TR 29106:2007+AMD1:2012+AMD2:2019 CSV",
            "urn:iec:std:iso-iec:29106:2007:tr:csv::plus:amd:1:2012:plus:amd:2:2019",
        ),
    ];

    #[test]
    fn the_attested_catalogue_rows_round_trip() {
        for (input, urn) in ATTESTED_ROWS {
            let id = IecIdentifier::parse(input).unwrap_or_else(|error| panic!("{input}: {error}"));
            assert_eq!(
                id.to_human(),
                input,
                "{input}: the render is not byte-exact"
            );
            // The render is a fixed point: it re-parses to the same
            // identifier.
            let reparsed = IecIdentifier::parse(&id.to_human())
                .unwrap_or_else(|error| panic!("{input}: the render does not re-parse: {error}"));
            assert_eq!(reparsed, id, "{input}: the render does not re-parse");
            // The canonical hash round-trips through from_hash.
            let rebuilt = IecIdentifier::from_hash(&id.to_hash())
                .unwrap_or_else(|error| panic!("{input}: from_hash failed: {error}"));
            assert_eq!(rebuilt, id, "{input}: from_hash(to_hash) != parse");
            // The published official URN, byte-for-byte.
            assert_eq!(id.to_urn(), urn, "{input}: the official URN moved");
        }
    }

    #[test]
    fn the_chain_composes_typed_members_onto_the_base() {
        let id = IecIdentifier::parse("IEC 60601-1:2005+AMD1:2012+COR1:2012").expect("parse");
        let IecIdentifier::Consolidated {
            head, supplements, ..
        } = &id
        else {
            panic!("the chain face builds a Consolidated");
        };
        let IecIdentifier::Document(head_document) = &**head else {
            panic!("the chain head is a document");
        };
        assert_eq!(head_document.kind, IecKind::InternationalStandard);
        assert_eq!(head.to_human(), "IEC 60601-1:2005");
        assert_eq!(supplements.len(), 2);
        assert_eq!(supplements[0].kind, IecKind::Amendment);
        assert_eq!(supplements[0].number, "1");
        assert_eq!(supplements[0].date.as_deref(), Some("2012"));
        assert_eq!(supplements[1].kind, IecKind::Corrigendum);
        assert_eq!(supplements[1].number, "1");
        assert_eq!(supplements[1].date.as_deref(), Some("2012"));
    }

    #[test]
    fn the_bare_chain_face_emits_the_published_urn() {
        let id = IecIdentifier::parse("IEC 60601-1:2005+AMD1:2012+COR1:2012").expect("parse");
        assert_eq!(
            id.to_urn(),
            "urn:iec:std:iec:60601-1:2005::::plus:amd:1:2012:plus:cor:1:2012"
        );
    }

    #[test]
    fn a_hand_built_chain_equals_the_parsed_one() {
        let built = IecIdentifier::Consolidated {
            head: Box::new(IecIdentifier::Document(IecDocument {
                kind: IecKind::InternationalStandard,
                publisher: "IEC".to_string(),
                copublishers: Vec::new(),
                number: "60601".to_string(),
                part: Some("1".to_string()),
                subpart: None,
                date: Some("2005".to_string()),
                edition: None,
                database: false,
                languages: Vec::new(),
                stage_iteration: None,
                undated: false,
            })),
            supplements: vec![
                IecSupplement {
                    kind: IecKind::Amendment,
                    number: "1".to_string(),
                    date: Some("2012".to_string()),
                    edition: None,
                    stage: None,
                    stage_iteration: None,
                },
                IecSupplement {
                    kind: IecKind::Corrigendum,
                    number: "1".to_string(),
                    date: Some("2012".to_string()),
                    edition: None,
                    stage: None,
                    stage_iteration: None,
                },
            ],
            // The hand-built chain states no edges and still equals
            // the parsed one: the graph rides equality-ignored.
            relations: crate::relation::EqualityIgnored(Vec::new()),
        };
        assert_eq!(built.to_human(), "IEC 60601-1:2005+AMD1:2012+COR1:2012");
        assert_eq!(
            built,
            IecIdentifier::parse("IEC 60601-1:2005+AMD1:2012+COR1:2012").expect("parse")
        );
    }

    #[test]
    fn the_chain_members_carry_their_own_years_and_ordinals() {
        let id = IecIdentifier::parse("IEC 60068-2-6:1982+AMD1:1983+AMD2:1985 CSV").expect("parse");
        let IecIdentifier::Vap { base, .. } = &id else {
            panic!("the CSV face builds a Vap");
        };
        let IecIdentifier::Consolidated { supplements, .. } = &**base else {
            panic!("the Vap wraps the chain");
        };
        assert_eq!(supplements[0].number, "1");
        assert_eq!(supplements[0].date.as_deref(), Some("1983"));
        assert_eq!(supplements[1].number, "2");
        assert_eq!(supplements[1].date.as_deref(), Some("1985"));
    }

    // -- the structural algebra (drop_supplements) ---------------------

    #[test]
    fn the_chain_drops_to_the_base_standard_alone() {
        let base = IecIdentifier::parse("IEC 60601-1:2005").expect("parse");
        let cons = IecIdentifier::parse("IEC 60601-1:2005+AMD1:2012+COR1:2012").expect("parse");
        assert_eq!(cons.drop_supplements().to_human(), "IEC 60601-1:2005");
        assert_eq!(cons.drop_supplements(), base);
    }

    #[test]
    fn the_structural_exclusions_peel_the_chain() {
        let base = IecIdentifier::parse("IEC 60601-1:2005").expect("parse");
        let cons = IecIdentifier::parse("IEC 60601-1:2005+AMD1:2012+COR1:2012").expect("parse");
        assert_eq!(cons.exclude(&[Ignore::Amendment]), base);
        assert_eq!(cons.exclude(&[Ignore::Supplement]), base);
    }

    #[test]
    fn the_base_record_matches_under_the_structural_ignores() {
        let base = IecIdentifier::parse("IEC 60601-1:2005").expect("parse");
        let cons = IecIdentifier::parse("IEC 60601-1:2005+AMD1:2012+COR1:2012").expect("parse");
        assert!(base.matches(&cons, &[Ignore::Amendment]));
        assert!(base.matches(&cons, &[Ignore::Supplement]));
        assert!(cons.matches(&base, &[Ignore::Amendment]));
    }

    #[test]
    fn the_chain_stays_distinct_without_the_ignores() {
        let base = IecIdentifier::parse("IEC 60601-1:2005").expect("parse");
        let cons = IecIdentifier::parse("IEC 60601-1:2005+AMD1:2012+COR1:2012").expect("parse");
        assert!(!base.matches(&cons, &[]));
        assert_ne!(base, cons);
    }

    #[test]
    fn two_consolidated_states_of_one_base_are_editions() {
        let cons = IecIdentifier::parse("IEC 60601-1:2005+AMD1:2012+COR1:2012").expect("parse");
        let later = IecIdentifier::parse("IEC 60601-1:2005+AMD1:2015").expect("parse");
        assert!(later.edition_of(&cons));
    }

    #[test]
    fn the_corrigendum_over_csv_peels_at_the_wrapped_document() {
        // The supplements keep themselves in base_document; the peel
        // reaches through the chain behind the Vap.
        let csv_cor =
            IecIdentifier::parse("IEC 60335-1:2010+AMD1:2013 CSV/COR1:2014").expect("parse");
        let IecIdentifier::Supplement { base, .. } = &csv_cor else {
            panic!("the CSV/COR face builds an attached supplement");
        };
        assert_eq!(base.base_document().to_human(), "IEC 60335-1:2010");
    }

    // -- the MR slug (the wrapper slugs and the part-drop fix) ---------

    #[test]
    fn the_mr_slugs_compose() {
        let cases = [
            ("IEC 60601-1:2005", "iec.60601-1.2005"),
            (
                "IEC 60601-1:2005+AMD1:2012+COR1:2012",
                "iec.60601-1.2005_plus-amd.1.2012_plus-cor.1.2012",
            ),
            (
                "IEC 60601-1:2005+AMD1:2012 CSV",
                "iec.60601-1.2005_plus-amd.1.2012_csv",
            ),
            (
                "IEC 60601-1:2005+AMD1:2013 CSV/COR1:2014",
                "iec.60601-1.2005_plus-amd.1.2013_csv_cor.1.2014",
            ),
            ("IEC 60038:2009 CSV", "iec.60038.2009_csv"),
            (
                "IEC 60034-1:1969+AMD1:1977+AMD2:1979 CSV",
                "iec.60034-1.1969_plus-amd.1.1977_plus-amd.2.1979_csv",
            ),
            // The standalone chain keeps its own, un-`plus`-ed slug.
            ("IEC 60601-1:2005/Amd 1:2012", "iec.60601-1.2005_amd.1.2012"),
        ];
        for (input, mr) in cases {
            let id = IecIdentifier::parse(input).unwrap_or_else(|error| panic!("{input}: {error}"));
            assert_eq!(id.to_mr_string(), mr, "{input}: the slug moved");
        }
    }

    #[test]
    fn distinct_identifiers_key_distinct_slugs() {
        let parse = |input| IecIdentifier::parse(input).expect("parse");
        // The part-drop collision: two DIFFERENT documents never share
        // one slug.
        assert_ne!(
            parse("IEC 60601-1:2005+AMD1:2012 CSV").to_mr_string(),
            parse("IEC 60601-2:2005+AMD1:2012 CSV").to_mr_string()
        );
        // The bare base and its consolidated edition never share one.
        assert_ne!(
            parse("IEC 60601-1:2005").to_mr_string(),
            parse("IEC 60601-1:2005+AMD1:2012 CSV").to_mr_string()
        );
        // The consolidated chain and the standalone chain never share
        // one.
        assert_ne!(
            parse("IEC 60601-1:2005+AMD1:2012 CSV").to_mr_string(),
            parse("IEC 60601-1:2005/AMD1:2012").to_mr_string()
        );
    }

    // -- the un-renderable trailing-edition chain (the #727 ruling) ----

    #[test]
    fn the_bare_chain_with_a_trailing_edition_is_rejected() {
        let error = IecIdentifier::parse("IEC 60068:2005+AMD1:2012 ED2").expect_err("rejected");
        assert!(error.to_string().contains("trailing edition"), "{error}");
    }

    #[test]
    fn the_reject_covers_a_longer_chain_too() {
        let error =
            IecIdentifier::parse("IEC 60068:2005+AMD1:2012+COR1:2012 ED2").expect_err("rejected");
        assert!(error.to_string().contains("trailing edition"), "{error}");
    }

    #[test]
    fn the_edition_bearing_csv_face_keeps_parsing() {
        let id = IecIdentifier::parse("IEC 60068:2005+AMD1:2012 CSV ED1").expect("parse");
        assert_eq!(id.to_human(), "IEC 60068:2005+AMD1:2012 CSV ED1");
        assert_eq!(IecIdentifier::parse(&id.to_human()).expect("re-parse"), id);
        assert_eq!(
            id.to_urn(),
            "urn:iec:std:iec:60068:2005::csv::plus:amd:1:2012"
        );
    }

    #[test]
    fn a_member_edition_less_chain_parses() {
        let id = IecIdentifier::parse("IEC 60068:2005+AMD1:2012").expect("parse");
        assert!(matches!(id, IecIdentifier::Consolidated { .. }));
    }

    #[test]
    fn a_stored_member_edition_chain_still_deserializes() {
        // The reject is parse-only (the #727 stored-data compatibility):
        // parse can no longer produce the shape, from_hash stays open.
        let hash = serde_json::json!({
            "_type": "pubid:iec:consolidated-identifier",
            "identifiers": [
                {
                    "_type": "pubid:iec:international-standard",
                    "number": "60068",
                    "year": "2005",
                    "edition": "2"
                },
                { "_type": "pubid:iec:amendment", "number": "1", "year": "2012" },
            ],
        });
        let id = IecIdentifier::from_hash(&hash).expect("from_hash stays open");
        let IecIdentifier::Consolidated { head, .. } = &id else {
            panic!("the stored chain deserializes to a Consolidated");
        };
        let IecIdentifier::Document(document) = &**head else {
            panic!("the stored head is a document");
        };
        assert_eq!(document.edition.as_deref(), Some("2"));
    }

    // -- the malformed chains (the grammar admits no weaker face) ------

    #[test]
    fn the_malformed_chains_are_rejected() {
        for input in [
            "IEC 60068:2005+AMD",
            "IEC 60068:2005+COR",
            "IEC 60068:2005+",
            "IEC 60068:2005+AMD1:20",
            "IEC 60068:2005+AMD1:2012 CSV/",
            "IEC 60068:2005+AMD1:2012 CSV CSV",
        ] {
            assert!(
                IecIdentifier::parse(input).is_err(),
                "{input}: every attested chain supplement carries an ordinal and a year"
            );
        }
    }

    // -- the scoped surface: out-of-scope faces are loud rejections -----

    /// The working-document rows (the relaton-data-iec ballot documents
    /// and work programmes): the input, its canonical hash, its
    /// published URN and its MR slug, all as the gem pins them.
    #[test]
    fn the_working_document_faces_match_the_gem() {
        for (input, hash, urn, mr) in [
            (
                "1/2457/FDIS",
                serde_json::json!({
                    "_type": "pubid:iec:working-document",
                    "number": "2457",
                    "technical_committee": "1",
                    "wd_stage": "FDIS",
                }),
                "urn:iec:std:iec:2457::::",
                "iec.2457",
            ),
            (
                "100/3601(F)/FDIS",
                serde_json::json!({
                    "_type": "pubid:iec:working-document",
                    "number": "3601",
                    "technical_committee": "100",
                    "wd_language": "F",
                    "wd_stage": "FDIS",
                }),
                "urn:iec:std:iec:3601::::",
                "iec.3601",
            ),
            (
                "CIS/A/1358/INF",
                serde_json::json!({
                    "_type": "pubid:iec:working-document",
                    "number": "1358",
                    "technical_committee": "CIS/A",
                    "wd_stage": "INF",
                }),
                "urn:iec:std:iec:1358::::",
                "iec.1358",
            ),
            (
                "100/3644",
                serde_json::json!({
                    "_type": "pubid:iec:working-document",
                    "number": "3644",
                    "technical_committee": "100",
                }),
                "urn:iec:std:iec:3644::::",
                "iec.3644",
            ),
            (
                "PNW 1-1597 ED1",
                serde_json::json!({
                    "_type": "pubid:iec:working-document",
                    "edition": "1",
                    "number": "1",
                    "part": "1597",
                    "wp_stage": "PNW",
                }),
                "urn:iec:std:iec:1-1597::stage-10.20:ed-1:",
                "iec.1-1597.ed1",
            ),
            (
                "PWI TR 100-36 ED1",
                serde_json::json!({
                    "_type": "pubid:iec:working-document",
                    "edition": "1",
                    "number": "100",
                    "part": "36",
                    "wp_stage": "PWI",
                    "wp_type": "TR",
                }),
                "urn:iec:std:iec:100-36::stage-00.00:ed-1:",
                "iec.100-36.ed1",
            ),
            (
                "PWI 60895 ED2",
                serde_json::json!({
                    "_type": "pubid:iec:working-document",
                    "edition": "2",
                    "number": "60895",
                    "wp_stage": "PWI",
                }),
                "urn:iec:std:iec:60895::stage-00.00:ed-2:",
                "iec.60895.ed2",
            ),
        ] {
            let id = IecIdentifier::parse(input).unwrap_or_else(|err| panic!("{input}: {err}"));
            assert_eq!(id.to_human(), input, "{input} human");
            assert_eq!(id.to_hash(), hash, "{input} hash");
            assert_eq!(id.to_urn(), urn, "{input} urn");
            assert_eq!(id.to_mr_string(), mr, "{input} mr");
            let rebuilt =
                IecIdentifier::from_hash(&hash).unwrap_or_else(|err| panic!("{input}: {err}"));
            assert_eq!(rebuilt, id, "{input} deserialize");
        }
    }

    /// The test-report-form rows: the IECEE form designation and the
    /// embedded CISPR document the form reports on.
    #[test]
    fn the_test_report_form_faces_match_the_gem() {
        for (input, hash, urn, mr) in [
            (
                "IECEE TRF 10079-1A:2020",
                serde_json::json!({
                    "_type": "pubid:iec:test-report-form",
                    "publisher": "IECEE",
                    "number": "10079",
                    "part": "1A",
                    "year": "2020",
                }),
                "urn:iec:std:iecee:10079-1a:2020:::",
                "iecee.trf.10079-1a.2020",
            ),
            (
                "IECEE TRF 60034-2-1A:2016",
                serde_json::json!({
                    "_type": "pubid:iec:test-report-form",
                    "publisher": "IECEE",
                    "number": "60034",
                    "part": "2",
                    "subpart": "1A",
                    "year": "2016",
                }),
                "urn:iec:std:iecee:60034-2-1a:2016:::",
                "iecee.trf.60034-2-1a.2016",
            ),
            (
                "IECEE TRF CISPR 11A:2008",
                serde_json::json!({
                    "_type": "pubid:iec:test-report-form",
                    "publisher": "IECEE",
                    "year": "2008",
                    "cispr_identifier": {
                        "_type": "pubid:iec:international-standard",
                        "publisher": "CISPR",
                        "number": "11A",
                    },
                }),
                "urn:iec:std:cispr:11a::::",
                "iecee.trf.2008",
            ),
        ] {
            let id = IecIdentifier::parse(input).unwrap_or_else(|err| panic!("{input}: {err}"));
            assert_eq!(id.to_human(), input, "{input} human");
            assert_eq!(id.to_hash(), hash, "{input} hash");
            assert_eq!(id.to_urn(), urn, "{input} urn");
            assert_eq!(id.to_mr_string(), mr, "{input} mr");
            let rebuilt =
                IecIdentifier::from_hash(&hash).unwrap_or_else(|err| panic!("{input}: {err}"));
            assert_eq!(rebuilt, id, "{input} deserialize");
        }
    }

    /// An attached supplement hashes the base's publisher group at its
    /// own level (the gem's `assign_attributes` feeds the wrapper the
    /// same publisher/copublishers captures); the fragment wrapper does
    /// not.
    #[test]
    fn an_attached_supplement_carries_the_publisher_group() {
        let amendment = IecIdentifier::parse("ISO/IEC 10918-3:1997/AMD1:1999").expect("parse");
        assert_eq!(amendment.to_hash()["publisher"], serde_json::json!("ISO"));
        assert_eq!(
            amendment.to_hash()["copublishers"],
            serde_json::json!(["IEC"])
        );
        assert_eq!(
            amendment.to_urn(),
            "urn:iec:std:iso-iec:10918-3:1997:::::amd:1:1999"
        );
        let fragment = IecIdentifier::parse("CISPR 10/AMD2/FRAG1 ED4").expect("parse");
        let hash = fragment.to_hash();
        assert!(hash.get("publisher").is_none(), "{hash}");
        assert_eq!(hash["base"]["publisher"], serde_json::json!("CISPR"));
    }

    #[test]
    fn out_of_scope_faces_are_rejected_by_name() {
        // The draft head token is not a chain-surface face.
        let error = IecIdentifier::parse("IEC CD 60038").expect_err("rejected");
        assert!(error.to_string().contains("token"), "{error}");
    }

    #[test]
    fn the_attached_amendment_face_round_trips() {
        let id = IecIdentifier::parse("IEC 60601-1:2005/AMD1:2012").expect("parse");
        assert_eq!(id.to_human(), "IEC 60601-1:2005/AMD1:2012");
        // The long spelling collapses onto the uniform glued face (the
        // gem's rendering rule).
        assert_eq!(
            IecIdentifier::parse("IEC 60601-1:2005/Amd 1:2012")
                .expect("parse")
                .to_human(),
            "IEC 60601-1:2005/AMD1:2012"
        );
        assert_eq!(id.to_urn(), "urn:iec:std:iec:60601-1:2005:::::amd:1:2012");
    }

    #[test]
    fn a_single_document_edition_takes_the_deliverable_slot() {
        let id = IecIdentifier::parse("IEC 60068:2005 ED2").expect("parse");
        assert_eq!(id.to_human(), "IEC 60068:2005 ED2");
        assert_eq!(id.to_urn(), "urn:iec:std:iec:60068:2005::ed-2:");
    }

    // -- the title-bearing publications (pubid#830) ----------------------

    /// One real row per title-bearing family plus the dash and colon
    /// titles (the relaton-data-iec rows the grammar's #184 round
    /// attests — the strings are copied from the data): the input, the
    /// class it builds, the title it keys on, and the official URN the
    /// gem emits off the printed designation (pubid#850: the title
    /// verbatim in the number slot, the type's own token in the type
    /// slot; the corpus rows carry the record's `year-mm` date, which is
    /// not in the printed form).
    const TITLE_BEARING_ROWS: [(&str, IecKind, &str, &str); 6] = [
        (
            "IEC White Paper AI:2018",
            WhitePaper,
            "AI",
            "urn:iec:std:iec:AI:2018:White Paper::",
        ),
        // A dash inside the title is title text, not a part split.
        (
            "IEC White Paper RE-EES:2012",
            WhitePaper,
            "RE-EES",
            "urn:iec:std:iec:RE-EES:2012:White Paper::",
        ),
        // A colon inside the title survives the split, and the URN
        // carries it verbatim (the published row is the same shape).
        (
            "IEC White Paper IoT:WSN:2014",
            WhitePaper,
            "IoT:WSN",
            "urn:iec:std:iec:IoT:WSN:2014:White Paper::",
        ),
        // The Trend Report prints its own `sttr` token, which the
        // generic type-code table does not know; the spaces in the title
        // stay spaces.
        (
            "IEC Trend Report Smart Standards:2023",
            SocietalTechnologyTrendReport,
            "Smart Standards",
            "urn:iec:std:iec:Smart Standards:2023:sttr::",
        ),
        (
            "IEC Technology Report LVDC:2017",
            TechnologyReport,
            "LVDC",
            "urn:iec:std:iec:LVDC:2017:tec::",
        ),
        (
            "IEC Technology and Market Outlook Paper MSWtE:2023",
            TechnologyAndMarketOutlookPaper,
            "MSWtE",
            "urn:iec:std:iec:MSWtE:2023:tmop::",
        ),
    ];

    /// The gem's reference emission (pubid#850), probed off the gem at
    /// a68909ba: the title VERBATIM in the number slot (case, spaces and
    /// inner colon kept), the type's own token in the type slot (the
    /// White Paper spelled out; `sttr`, `tec`, `tmop` for the other
    /// three), and every other slot of such a URN lower-cased as before.
    /// Each value is the gem's byte-exact output.
    const TITLE_BEARING_URN_ROWS: [(&str, &str); 12] = [
        ("IEC White Paper AAL", "urn:iec:std:iec:AAL::White Paper::"),
        (
            "IEC White Paper AI:2018",
            "urn:iec:std:iec:AI:2018:White Paper::",
        ),
        (
            "IEC White Paper RE-EES:2012",
            "urn:iec:std:iec:RE-EES:2012:White Paper::",
        ),
        (
            "IEC White Paper IoT:WSN:2014",
            "urn:iec:std:iec:IoT:WSN:2014:White Paper::",
        ),
        (
            "IEC White Paper AAL:2018/AMD1:2019",
            "urn:iec:std:iec:AAL:2018:White Paper::::amd:1:2019",
        ),
        (
            "IEC Trend Report 63090:2023",
            "urn:iec:std:iec:63090:2023:sttr::",
        ),
        ("IEC Trend Report 63090", "urn:iec:std:iec:63090::sttr::"),
        (
            "IEC Trend Report DC power distribution:2022",
            "urn:iec:std:iec:DC power distribution:2022:sttr::",
        ),
        (
            "IEC Technology Report 62674:2019",
            "urn:iec:std:iec:62674:2019:tec::",
        ),
        (
            "IEC Technology and Market Outlook Paper MSWtE:2023",
            "urn:iec:std:iec:MSWtE:2023:tmop::",
        ),
        // The authority slot lower-cases like every other slot.
        (
            "ISO/IEC Trend Report 63090",
            "urn:iec:std:iso-iec:63090::sttr::",
        ),
        // So does the edition in the deliverable slot.
        (
            "IEC Technology Report 62674 Edition 2",
            "urn:iec:std:iec:62674::tec:ed-2:",
        ),
    ];

    #[test]
    fn the_title_bearing_urns_match_the_gem() {
        for (input, urn) in TITLE_BEARING_URN_ROWS {
            let id = IecIdentifier::parse(input).unwrap_or_else(|error| panic!("{input}: {error}"));
            assert_eq!(id.to_urn(), urn, "{input}: the official URN moved");
            // The render is a fixed point for every row but the spelled-
            // out edition, which collapses onto the glued face.
            let reparsed = IecIdentifier::parse(&id.to_human())
                .unwrap_or_else(|error| panic!("{input}: the render does not re-parse: {error}"));
            assert_eq!(reparsed, id, "{input}: the render does not re-parse");
            assert_eq!(reparsed.to_urn(), urn, "{input}: the URN moved on re-parse");
        }
    }

    #[test]
    fn the_title_bearing_rows_round_trip() {
        for (input, kind, title, urn) in TITLE_BEARING_ROWS {
            let id = IecIdentifier::parse(input).unwrap_or_else(|error| panic!("{input}: {error}"));
            assert_eq!(
                id.to_human(),
                input,
                "{input}: the render is not byte-exact"
            );
            // The render is a fixed point.
            let reparsed = IecIdentifier::parse(&id.to_human())
                .unwrap_or_else(|error| panic!("{input}: the render does not re-parse: {error}"));
            assert_eq!(reparsed, id, "{input}: the render does not re-parse");
            // The canonical hash round-trips through from_hash.
            let rebuilt = IecIdentifier::from_hash(&id.to_hash())
                .unwrap_or_else(|error| panic!("{input}: from_hash failed: {error}"));
            assert_eq!(rebuilt, id, "{input}: from_hash(to_hash) != parse");
            // The title is the number slot, whole.
            assert_eq!(
                id.document_identity(),
                ("IEC".to_string(), title.to_string(), None)
            );
            assert_eq!(id.to_urn(), urn, "{input}: the official URN moved");
            let IecIdentifier::Document(document) = &id else {
                panic!("{input}: a title-bearing face builds a base document");
            };
            assert_eq!(document.kind, kind, "{input}: the class moved");
            assert_eq!(document.date.as_deref(), Some(&input[input.len() - 4..]));
        }
    }

    #[test]
    fn the_title_is_the_designation_number_slot() {
        // The gem's hash shape (pubid-ts #285 pins the same): the `_type`
        // tag, the title as `number`, the year — no part, no subpart.
        let id = IecIdentifier::parse("IEC White Paper AI:2018").expect("parse");
        assert_eq!(
            id.to_hash(),
            serde_json::json!({
                "_type": "pubid:iec:white-paper",
                "number": "AI",
                "year": "2018",
            })
        );
        let IecIdentifier::Document(document) = &id else {
            panic!("a title-bearing face builds a base document");
        };
        assert_eq!(document.number, "AI");
        assert_eq!(document.part, None);
        assert_eq!(document.subpart, None);
        // The MR slug keys on the typed stage's type code (the gem's
        // `mr_type`) and the lower-cased title — the title-bearing URN's
        // cased slots never reach it.
        assert_eq!(id.to_mr_string(), "iec.wp.ai.2018");
        // The date exclusion peels the year off the title face.
        assert_eq!(id.exclude(&[Ignore::Date]).to_human(), "IEC White Paper AI");
    }

    /// The MR slug's type segment is the typed stage's type code (the
    /// gem's `mr_type`), a table apart from the official URN's type-slot
    /// codes: the Trend Report's `sttr` is a member of the former and not
    /// of the latter. The values are the gem's, probed at a68909ba.
    const TITLE_BEARING_MR_ROWS: [(&str, &str); 4] = [
        (
            "IEC Trend Report Smart Standards:2023",
            "iec.sttr.smart standards.2023",
        ),
        ("IEC White Paper AAL:2018", "iec.wp.aal.2018"),
        ("IEC Technology Report 62674:2019", "iec.tec.62674.2019"),
        (
            "IEC Technology and Market Outlook Paper MSWtE:2023",
            "iec.tmop.mswte.2023",
        ),
    ];

    #[test]
    fn the_title_bearing_mr_slugs_match_the_gem() {
        for (input, mr) in TITLE_BEARING_MR_ROWS {
            let id = IecIdentifier::parse(input).unwrap_or_else(|error| panic!("{input}: {error}"));
            assert_eq!(id.to_mr_string(), mr, "{input}: the slug moved");
        }
    }

    /// The other heads' slugs over the same segment: the typed stage's
    /// type code where the head has one, and none for the IS head (`is`
    /// never occupies the segment).
    const MR_TYPE_CODE_ROWS: [(&str, &str); 4] = [
        ("IEC 62674-1:2019", "iec.62674-1.2019"),
        ("IEC TR 62674-1:2019", "iec.tr.62674-1.2019"),
        ("IEC TS 60479-1:2005", "iec.ts.60479-1.2005"),
        ("IEC SRD 62559-4:2020", "iec.srd.62559-4.2020"),
    ];

    #[test]
    fn the_other_heads_mr_slugs_are_unchanged() {
        for (input, mr) in MR_TYPE_CODE_ROWS {
            let id = IecIdentifier::parse(input).unwrap_or_else(|error| panic!("{input}: {error}"));
            assert_eq!(id.to_mr_string(), mr, "{input}: the slug moved");
        }
    }

    #[test]
    fn a_bare_title_bearing_type_token_is_rejected() {
        // A type token alone is not a designation (the grammar's rejects).
        for input in ["IEC White Paper", "IEC Trend Report"] {
            assert!(
                IecIdentifier::parse(input).is_err(),
                "{input}: a bare type token carries no title"
            );
        }
    }

    #[test]
    fn the_srd_head_carries_the_systems_reference_document_tag() {
        // The SRD token is the gem's Systems Reference Document, a class
        // apart from the Trend Report (the two share no slot).
        let id = IecIdentifier::parse("IEC SRD 62559-4:2020").expect("parse");
        assert_eq!(id.to_human(), "IEC SRD 62559-4:2020");
        let IecIdentifier::Document(document) = &id else {
            panic!("the SRD head builds a base document");
        };
        assert_eq!(document.kind, SystemsReferenceDocument);
        assert_eq!(
            id.to_hash(),
            serde_json::json!({
                "_type": "pubid:iec:systems-reference-document",
                "number": "62559",
                "part": "4",
                "year": "2020",
            })
        );
        assert_eq!(id.to_urn(), "urn:iec:std:iec:62559-4:2020:srd::");
    }

    // --- the flywheel gap faces (grammar #188, testsuite#134 round
    // 2026-12-13) -------------------------------------------------------

    #[test]
    fn the_flywheel_gap_faces_match_the_gem() {
        // The committee/system publisher tokens ride the sole-publisher
        // prefix (the "IEC CA 01" precedent): an issuing body, class IS.
        let acee = IecIdentifier::parse("IEC ACEE 01:2018").expect("parse");
        assert_eq!(acee.to_human(), "IEC ACEE 01:2018");
        assert_eq!(
            acee.to_hash(),
            serde_json::json!({
                "_type": "pubid:iec:international-standard",
                "publisher": "IEC ACEE",
                "number": "01",
                "year": "2018",
            })
        );
        assert_eq!(acee.to_urn(), "urn:iec:std:acee:01:2018:::");
        assert_eq!(acee.to_mr_string(), "iec acee.01.2018");

        let wt = IecIdentifier::parse("IEC WT 01:2001 ED1").expect("parse");
        assert_eq!(wt.to_human(), "IEC WT 01:2001 ED1");
        assert_eq!(wt.to_urn(), "urn:iec:std:wt:01:2001::ed-1:");

        // The database marker after the edition (the Webstore's database
        // faces): a boolean facet, off the URN.
        let db = IecIdentifier::parse("IEC 61360-4 ED3 DB").expect("parse");
        assert_eq!(db.to_human(), "IEC 61360-4 ED3 DB");
        assert_eq!(
            db.to_hash(),
            serde_json::json!({
                "_type": "pubid:iec:international-standard",
                "edition": "3",
                "number": "61360",
                "part": "4",
                "database": true,
            })
        );
        assert_eq!(db.to_urn(), "urn:iec:std:iec:61360-4:::ed-3:");
        assert_eq!(db.to_mr_string(), "iec.61360-4.ed3");

        // The sheet face: the facets ride the wrapper, the URN the base
        // document with the sheet's edition in the deliverable slot.
        let sheet = IecIdentifier::parse("IEC TS 60695-2-4/2:1994 ED1").expect("parse");
        assert_eq!(sheet.to_human(), "IEC TS 60695-2-4/2:1994 ED1");
        assert_eq!(
            sheet.to_hash(),
            serde_json::json!({
                "_type": "pubid:iec:sheet-identifier",
                "edition": "1",
                "base": {
                    "_type": "pubid:iec:technical-specification",
                    "number": "60695",
                    "part": "2",
                    "subpart": "4",
                },
                "sheet_number": "2",
                "sheet_year": "1994",
            })
        );
        assert_eq!(sheet.to_urn(), "urn:iec:std:iec:60695-2-4::ts:ed-1:");
        assert_eq!(sheet.to_mr_string(), "iec.ts.60695.ed1");

        // The Webstore's colon spelling before a fragment edition: the
        // parse accepts it, the render normalizes to the space form
        // (the gem's).
        let frag = IecIdentifier::parse("IEC 61788-7:2006/FRAGF: ED2").expect("parse");
        assert_eq!(frag.to_human(), "IEC 61788-7:2006/FRAGF ED2");
        assert_eq!(
            frag.to_hash(),
            serde_json::json!({
                "_type": "pubid:iec:fragment-identifier",
                "edition": "2",
                "base": {
                    "_type": "pubid:iec:international-standard",
                    "number": "61788",
                    "part": "7",
                    "year": "2006",
                },
                "fragment_number": "F",
            })
        );
        assert_eq!(frag.to_urn(), "urn:iec:std:iec:61788-7:2006::ed-2:");
        assert_eq!(frag.to_mr_string(), "iec.frag.61788.2006.ed2");
    }

    #[test]
    fn the_flywheel_gap_rows_round_trip() {
        for input in [
            "IEC ACEE 01:2018",
            "IEC ACEE 02:2018",
            "IEC ACEE 03:2020",
            "IEC WT 01:2001",
            "IEC WT 01:2001 ED1",
            "IEC 61355 ED0 DB",
            "IEC 61360-4 ED3 DB",
            "IEC 62474 ED0 DB",
            "IEC TS 60695-2-4/2:1994 ED1",
        ] {
            let id = IecIdentifier::parse(input).expect(input);
            assert_eq!(id.to_human(), input, "render of {input}");
            let rebuilt = IecIdentifier::from_hash(&id.to_hash()).expect(input);
            assert_eq!(rebuilt, id, "from_hash round trip of {input}");
        }
        // The colon face re-parses to the normalized render.
        let id = IecIdentifier::parse("IEC 61788-7:2006/FRAGF: ED2").expect("parse");
        let rebuilt = IecIdentifier::from_hash(&id.to_hash()).expect("from_hash");
        assert_eq!(rebuilt, id);
    }

    #[test]
    fn the_doubled_copublisher_slash_reads_as_the_joint_face() {
        // The IEC webstore project pages print a doubled copublisher slash
        // (owner ruling 2026-12-18): read it as the single-slash joint face.
        for (input, human) in [
            ("ISO//IEC// 14763-6 ED1", "ISO/IEC 14763-6 ED1"),
            ("ISO//IEC// 30153 ED1", "ISO/IEC 30153 ED1"),
            ("ISO//IEC// 30208 ED1", "ISO/IEC 30208 ED1"),
            ("ISO//IEC// 40173 ED1", "ISO/IEC 40173 ED1"),
            ("IEC//IEEE// 63195-2 ED2", "IEC/IEEE 63195-2 ED2"),
            ("IEC//IEEE// 63195-3 ED1", "IEC/IEEE 63195-3 ED1"),
            ("IEC//IEEE// 63195-4 ED1", "IEC/IEEE 63195-4 ED1"),
            ("IEC//IEEE// 63480 ED1", "IEC/IEEE 63480 ED1"),
            ("IEC//IEEE/// PAS 62209-5 ED1", "IEC/IEEE PAS 62209-5 ED1"),
            (
                "IEC//// 62920:2017+AMD1:2021 CSV",
                "IEC 62920:2017+AMD1:2021 CSV",
            ),
        ] {
            let id = IecIdentifier::parse(input).unwrap_or_else(|e| panic!("{input}: {e}"));
            assert_eq!(id.to_human(), human, "human of {input}");
            let rebuilt = IecIdentifier::from_hash(&id.to_hash()).expect("from_hash");
            assert_eq!(rebuilt, id, "round trip of {input}");
        }
        let id = IecIdentifier::parse("IEC//IEEE// 63195-2 ED2").expect("parse");
        assert_eq!(id.to_urn(), "urn:iec:std:iec-ieee:63195-2:::ed-2:");
    }

    // --- the draft-supplement and facet faces (the 0.1.3 benchmark
    // residual: the JTC1 ballot prefixes, the slash stage spellings, the
    // consolidated `+A1` shorthand, the language / stage-iteration /
    // undated facets and the sheet-plus-corrigendum composition) ---------

    /// The benchmark rows the 0.1.3 engine rejected or rendered off the
    /// gem: input, canonical render, official URN.
    const DRAFT_SUPPLEMENT_ROWS: [(&str, &str, &str); 38] = [
        (
            "ISO/IEC PDAM 2 10646:2012",
            "ISO/IEC 10646:2012/PDAM 2",
            "urn:iec:std:iso-iec:10646:2012:::::amd:2:",
        ),
        (
            "ISO/IEC PDAM 12207",
            "ISO/IEC 12207/PDAM 1",
            "urn:iec:std:iso-iec:12207::::::amd:1:",
        ),
        (
            "ISO/IEC FDAM 1 14496-12:2004",
            "ISO/IEC 14496-12:2004/FDAM 1",
            "urn:iec:std:iso-iec:14496-12:2004:::::amd:1:",
        ),
        (
            "ISO/IEC FPDAM 9075/1",
            "ISO/IEC 9075-1/FPDAM 1",
            "urn:iec:std:iso-iec:9075-1::::::amd:1:",
        ),
        (
            "IEC/FDAM 60038-1-2:2020",
            "IEC 60038-1-2:2020/FDAM 1",
            "urn:iec:std:iec:60038-1-2:2020:::::amd:1:",
        ),
        (
            "IEC/FDAM 60038-2.3",
            "IEC 60038-2.3/FDAM 1",
            "urn:iec:std:iec:60038-2::::::amd:1:",
        ),
        (
            "IEC FDAM 60038-1",
            "IEC 60038-1/FDAM 1",
            "urn:iec:std:iec:60038-1::::::amd:1:",
        ),
        (
            "IEC DAM 60038-1",
            "IEC 60038-1/DAM 1",
            "urn:iec:std:iec:60038-1::::::amd:1:",
        ),
        (
            "IEC CDCor 60038-1",
            "IEC 60038-1/CDCOR 1",
            "urn:iec:std:iec:60038-1::::::cor:1:",
        ),
        (
            "IEC DCOR 60038-1:2019",
            "IEC 60038-1:2019/DCOR 1",
            "urn:iec:std:iec:60038-1:2019:::::cor:1:",
        ),
        (
            "IEC FDCOR 60038-1",
            "IEC 60038-1/FDCOR 1",
            "urn:iec:std:iec:60038-1::::::cor:1:",
        ),
        (
            "IEC/DCOR 60038-1",
            "IEC 60038-1/DCOR 1",
            "urn:iec:std:iec:60038-1::::::cor:1:",
        ),
        (
            "IEC FDAM 60038",
            "IEC 60038/FDAM 1",
            "urn:iec:std:iec:60038::::::amd:1:",
        ),
        (
            "ISO/IEC 10646:2012/PDAM 2",
            "ISO/IEC 10646:2012/PDAM 2",
            "urn:iec:std:iso-iec:10646:2012:::::amd:2:",
        ),
        (
            "ISO/IEC 12207/PDAM 1",
            "ISO/IEC 12207/PDAM 1",
            "urn:iec:std:iso-iec:12207::::::amd:1:",
        ),
        (
            "ISO/IEC 14496-12:2004/FDAM 1",
            "ISO/IEC 14496-12:2004/FDAM 1",
            "urn:iec:std:iso-iec:14496-12:2004:::::amd:1:",
        ),
        (
            "ISO/IEC 9075-1/FPDAM 1",
            "ISO/IEC 9075-1/FPDAM 1",
            "urn:iec:std:iso-iec:9075-1::::::amd:1:",
        ),
        (
            "IEC 60038-1-2:2020/FDAM 1",
            "IEC 60038-1-2:2020/FDAM 1",
            "urn:iec:std:iec:60038-1-2:2020:::::amd:1:",
        ),
        (
            "IEC 60038-1/DAM 1",
            "IEC 60038-1/DAM 1",
            "urn:iec:std:iec:60038-1::::::amd:1:",
        ),
        (
            "IEC 60038-1/FDAM 1",
            "IEC 60038-1/FDAM 1",
            "urn:iec:std:iec:60038-1::::::amd:1:",
        ),
        (
            "IEC 60038-1:2019/FDAM 1",
            "IEC 60038-1:2019/FDAM 1",
            "urn:iec:std:iec:60038-1:2019:::::amd:1:",
        ),
        (
            "IEC 60038-2/DAM 2.3:2022",
            "IEC 60038-2/DAM 2.3:2022",
            "urn:iec:std:iec:60038-2::::::amd:2.3:2022",
        ),
        (
            "IEC 60038-2.3/FDAM 1",
            "IEC 60038-2.3/FDAM 1",
            "urn:iec:std:iec:60038-2::::::amd:1:",
        ),
        (
            "IEC 60038/FDAM 1",
            "IEC 60038/FDAM 1",
            "urn:iec:std:iec:60038::::::amd:1:",
        ),
        (
            "IEC 60038-1/DCOR 1",
            "IEC 60038-1/DCOR 1",
            "urn:iec:std:iec:60038-1::::::cor:1:",
        ),
        (
            "IEC 60038-1/CDCOR 1",
            "IEC 60038-1/CDCOR 1",
            "urn:iec:std:iec:60038-1::::::cor:1:",
        ),
        (
            "IEC 60038-1:2019/DCOR 1",
            "IEC 60038-1:2019/DCOR 1",
            "urn:iec:std:iec:60038-1:2019:::::cor:1:",
        ),
        (
            "IEC 60038-1/FDCOR 1",
            "IEC 60038-1/FDCOR 1",
            "urn:iec:std:iec:60038-1::::::cor:1:",
        ),
        (
            "IEC 60038-2/DCOR 1.3",
            "IEC 60038-2/DCOR 1.3",
            "urn:iec:std:iec:60038-2::::::cor:1.3:",
        ),
        (
            "CISPR 10:2009+A1:2010",
            "CISPR 10:2009+AMD1:2010",
            "urn:iec:std:cispr:10:2009::::plus:amd:1:2010",
        ),
        (
            "IEC 61000-4-2:2004+A1:2009",
            "IEC 61000-4-2:2004+AMD1:2009",
            "urn:iec:std:iec:61000-4-2:2004::::plus:amd:1:2009",
        ),
        (
            "CISPR 14-1:2020+A1:2021",
            "CISPR 14-1:2020+AMD1:2021",
            "urn:iec:std:cispr:14-1:2020::::plus:amd:1:2021",
        ),
        (
            "ISO/IEC 19772:2009/DAM 1:2019(E)",
            "ISO/IEC 19772:2009(en)/DAM 1:2019",
            "urn:iec:std:iso-iec:19772:2009:::::amd:1:2019",
        ),
        (
            "ISO/IEC 19772:2009(en)/DAM 1:2019",
            "ISO/IEC 19772:2009(en)/DAM 1:2019",
            "urn:iec:std:iso-iec:19772:2009:::::amd:1:2019",
        ),
        (
            "IEC 60050-802/COR1/FRAGC1 ED1",
            "IEC 60050-802/COR1/FRAGC1 ED1",
            "urn:iec:std:iec:60050-802:::ed-1:::cor:1:",
        ),
        (
            "IEC Guide 115\tED3",
            "IEC GUIDE 115 ED3",
            "urn:iec:std:iec:115::guide:ed-3:",
        ),
        (
            "IECEE 01-S:2025-03, Ed. 5.1",
            "IECEE 01-S:2025-03 ED5.1",
            "urn:iec:std:iecee:01-s:2025-03::ed-5.1:",
        ),
        (
            "IEC 60695-2-1/1:1994/COR1:1995",
            "IEC 60695-2-1/1:1994/COR1:1995",
            "urn:iec:std:iec:60695-2-1::::::cor:1:1995",
        ),
    ];

    #[test]
    fn the_draft_supplement_faces_match_the_gem() {
        for (input, human, urn) in DRAFT_SUPPLEMENT_ROWS {
            let id = IecIdentifier::parse(input).unwrap_or_else(|e| panic!("{input}: {e}"));
            assert_eq!(id.to_human(), human, "render of {input}");
            assert_eq!(id.to_urn(), urn, "urn of {input}");
            // The render is a fixed point; a row whose input already is
            // the render re-parses to the same identifier.
            let reparsed = IecIdentifier::parse(human)
                .unwrap_or_else(|e| panic!("{input}: the render {human:?} does not re-parse: {e}"));
            assert_eq!(
                reparsed.to_human(),
                human,
                "{input}: the render is not a fixed point"
            );
            assert_eq!(
                reparsed.to_urn(),
                urn,
                "{input}: the re-parse moved the urn"
            );
            if input == human {
                assert_eq!(reparsed, id, "{input}: the render does not re-parse");
            }
            let rebuilt = IecIdentifier::from_hash(&id.to_hash())
                .unwrap_or_else(|e| panic!("{input}: from_hash: {e}"));
            assert_eq!(rebuilt, id, "{input}: from_hash(to_hash) != parse");
        }
    }

    #[test]
    fn the_draft_stage_facets_carry_their_typed_slots() {
        // The draft stage rides the supplement's `stage` slot and the
        // dotted sub-number its `stage_iteration`.
        let dam = IecIdentifier::parse("IEC 60038-2/DAM 2.3:2022").expect("parse");
        assert_eq!(
            dam.to_hash(),
            serde_json::json!({
                "_type": "pubid:iec:amendment",
                "number": "2",
                "year": "2022",
                "stage": "damd",
                "stage_iteration": "3",
                "base": {
                    "_type": "pubid:iec:international-standard",
                    "number": "60038",
                    "part": "2",
                },
            })
        );
        // The ballot prefix carries its number in front of the base
        // designation; the base keeps the publisher group.
        let pdam = IecIdentifier::parse("ISO/IEC PDAM 2 10646:2012").expect("parse");
        assert_eq!(
            pdam.to_hash(),
            serde_json::json!({
                "_type": "pubid:iec:amendment",
                "publisher": "ISO",
                "copublishers": ["IEC"],
                "number": "2",
                "stage": "pdam",
                "base": {
                    "_type": "pubid:iec:international-standard",
                    "publisher": "ISO",
                    "copublishers": ["IEC"],
                    "number": "10646",
                    "year": "2012",
                },
            })
        );
        // The language facet renders the code (the parenthesized
        // spelling normalizes to it) and hashes both spellings: the raw
        // parse keeps the input's `E` in `original_code`, the canonical
        // re-parse (the identity the flavor resolves to) carries `en`.
        let language = IecIdentifier::parse("ISO/IEC 19772:2009/DAM 1:2019(E)").expect("parse");
        assert_eq!(language.to_human(), "ISO/IEC 19772:2009(en)/DAM 1:2019");
        assert_eq!(
            language.to_hash()["base"]["languages"],
            serde_json::json!([{ "code": "en", "original_code": "E" }])
        );
        let canonical = IecIdentifier::parse(&language.to_human()).expect("parse");
        assert_eq!(
            canonical.to_hash()["base"]["languages"],
            serde_json::json!([{ "code": "en", "original_code": "en" }])
        );
        // The comma-separated edition and the tabbed separator normalize
        // before the grammar runs.
        let comma = IecIdentifier::parse("IECEE 01-S:2025-03, Ed. 5.1").expect("parse");
        assert_eq!(comma.to_human(), "IECEE 01-S:2025-03 ED5.1");
        assert_eq!(
            comma.to_hash(),
            serde_json::json!({
                "_type": "pubid:iec:international-standard",
                "publisher": "IECEE",
                "number": "01",
                "part": "S",
                "year": "2025",
                "month": "03",
                "edition": "5.1",
            })
        );
        let tab = IecIdentifier::parse("IEC Guide 115\tED3").expect("parse");
        assert_eq!(tab.to_human(), "IEC GUIDE 115 ED3");
        assert_eq!(
            tab.to_hash(),
            serde_json::json!({
                "_type": "pubid:iec:guide",
                "number": "115",
                "edition": "3",
            })
        );
        // The undated reference (the em-dash alias included).
        for input in ["IEC 60050:--", "IEC 60050:\u{2014}"] {
            let undated = IecIdentifier::parse(input).expect("parse");
            assert_eq!(undated.to_human(), "IEC 60050:--");
            assert_eq!(undated.to_urn(), "urn:iec:std:iec:60050:--:::");
            assert_eq!(
                undated.to_hash(),
                serde_json::json!({
                    "_type": "pubid:iec:international-standard",
                    "number": "60050",
                    "undated": true,
                })
            );
        }
    }
}
