//! The sae flavor: SAE International standards — the AMS / AS / J / ARP /
//! AIR / MA … families, the transferred military and industry series
//! that keep their hyphen (`AMS-QQ-A-250`, `GEIA-STD-0001`, `EIA-649`),
//! the Crossref DOI spellings (`10.4271/amsqqa250_4b` → `SAE AMS-QQ-A-250/4B`),
//! the revision letters, the slash parts, the `_A1` amendment tail, the
//! `_YYYYMM` edition dates, and the supplemental designations the index
//! prints (the `SUP1` supplements, the `-APPNDX1` appendices, the AMS
//! material parts, the sections, the certified-power programme codes, the
//! non-date underscore marks and the lettered legacy families).
//!
//! The artifact binds one flat map of string captures and **only segments
//! the code**: `type number [material_part] [appendix] [dash] [supplement]
//! [tail] [/part [part_tail]] [_A amendment] [mark] [date] [.dot_mark]`.
//! What each segment means depends on the family, and the flavor layer
//! decides it exactly as `Pubid::Sae::Builder` does: a one-letter tail is
//! the revision (`AMS4121J`) except the metric `M` of a J / JA report
//! (`J174M`, which stays in the number); a longer tail names another
//! document (`J1939DA`) and stays in the number; a dash number is a USCAR
//! revision (`USCAR2-6`) and part of the number everywhere else
//! (`J1939-71`, `EIA649-2`); and the 0.3.0 faces fold into the designation
//! the printed code carries, so every variant document keeps its own
//! bucket and the render is a fixed point.
//!
//! One class ([`SaeIdentifier`]). The type (`abbr` + its separator) and
//! the designation (`Identifier#designation`: the code after the type,
//! without the date) carry the identity; the date serializes in the
//! canonical flattening's dual shape — a year alone is the flat string
//! `year`, a year and month nest as `date: {year, month}` integers
//! (pubid#360, the ashrae ruling).

use serde_json::{Map, Value};

use crate::artifact::sae_artifact;
use crate::bound::{capture_str, hash_str, optional_hash_str};
use crate::error::{Error, Result};

/// The `_type` tag of the single SAE document class.
pub const TYPE: &str = "pubid:sae:identifier";

/// The `_type` prefix every sae tag carries (the conformance router's
/// dispatch arm matches on it).
pub const KIND_PREFIX: &str = "pubid:sae:";

/// The publisher every SAE document prints (the attribute's default).
pub const PUBLISHER: &str = "SAE";

/// The SAE document families (`Components::Type::TYPES`): the printed
/// form => the separator SAE prints between it and the number. The
/// SAE-native families glue the number (`AMS4121J`, `J3016`); a family
/// transferred from a military or industry series keeps that series'
/// hyphen (`AMS-QQ-A-250`, `GEIA-STD-0001`, `EIA-649`); the wave-4 joint
/// families keep their punctuation (`SS_V2X_001`).
const TYPES: &[(&str, &str)] = &[
    ("AMS", ""),
    ("AS", ""),
    ("J", ""),
    ("ARP", ""),
    ("AIR", ""),
    ("MA", ""),
    ("MAM", ""),
    ("MAP", ""),
    ("JA", ""),
    ("MS", ""),
    ("ARD", ""),
    ("TSB", ""),
    ("CMB", ""),
    ("SSB", ""),
    ("CRP", "-"),
    ("USCAR", "-"),
    ("EIA", "-"),
    ("EIA-IS", "-"),
    ("EIA-STD", "-"),
    ("GEIA", "-"),
    ("GEIA-STD", "-"),
    ("GEIA-HB", "-"),
    ("GEIA-OP", "-"),
    ("GEIA-TB", "-"),
    ("AMS-STD", "-"),
    ("AMS-DTL", "-"),
    ("AMS-WW-T", "-"),
    ("AMS-QQ-A", "-"),
    ("AMS-QQ-C", "-"),
    ("AMS-QQ-N", "-"),
    ("AMS-QQ-P", "-"),
    ("AMS-QQ-S", "-"),
    ("AMS-QQ-W", "-"),
    ("AMS-PRF", "-"),
    ("AMS-A", "-"),
    ("AMS-B", "-"),
    ("AMS-C", "-"),
    ("AMS-D", "-"),
    ("AMS-F", "-"),
    ("AMS-G", "-"),
    ("AMS-H", "-"),
    ("AMS-I", "-"),
    ("AMS-L", "-"),
    ("AMS-M", "-"),
    ("AMS-P", "-"),
    ("AMS-R", "-"),
    ("AMS-S", "-"),
    ("AMS-T", "-"),
    ("AMS-W", "-"),
    ("CRB", ""),
    ("CS", ""),
    ("CTI", ""),
    ("DMG", ""),
    ("EDIB", ""),
    ("EMCB", ""),
    ("EQB", ""),
    ("GEB", ""),
    ("HEB", ""),
    ("HRCS-PRP", ""),
    ("IA", ""),
    ("IAASS-SSI", "-"),
    ("ICS", ""),
    ("IEEE/SAEAS", ""),
    ("IEEEEIA", ""),
    ("I/S", ""),
    ("ISO/SAE", ""),
    ("RB", ""),
    ("RS", ""),
    ("SAE", ""),
    ("SMSOLUTIONS", ""),
    ("SS_V2X", "_"),
    ("STD", ""),
    ("SYSB", ""),
    ("TAHB", ""),
    ("TASTD", ""),
    ("TB", ""),
];

/// The lettered legacy families the grammar's `legacy_type` rule reads
/// (`Components::Type::LEGACY_TYPES`): outside the type table because
/// their number carries a decimal (`ANSIB92.2M`), each with the separator
/// it prints (`SAE B-92.1`, `SAE AE4L-78` against the glued
/// `AMSHHG101`).
const LEGACY_TYPES: &[(&str, &str)] = &[
    ("AE4L", "-"),
    ("B", "-"),
    ("ARIC", ""),
    ("ANSIB", ""),
    ("AMSHHG", ""),
    ("AMSLP", ""),
    ("Z", ""),
];

/// The families whose revision is a dash number (`USCAR2-6` is USCAR-2
/// Revision 6), not a letter.
const DASH_REVISION: &[&str] = &["USCAR"];

/// The families whose trailing `M` marks the metric edition of a
/// document (`J174M`), not a revision.
const METRIC_SUFFIX: &[&str] = &["J", "JA"];

/// The SAE document family (`Components::Type`): `abbr` holds the
/// printed form (`AMS-QQ-A`); SAE's DOI suffixes drop the hyphens, so the
/// parser reads both spellings and the builder stores the printed one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaeType {
    /// The printed family (`AMS`, `AMS-QQ-A`, `GEIA-STD`, or the captured
    /// spelling of a legacy / certified-power family outside the table).
    pub abbr: String,
}

impl SaeType {
    /// The printed form for a spelling in either hyphenation (`AMSQQA`,
    /// `AMS-QQ-A`, `ams-qq-a`); the spelling itself for a family outside
    /// the table (`Components::Type.canonical` falling back to the
    /// captured spelling).
    pub fn canonical(spelling: &str) -> String {
        let key = spelling.to_uppercase().replace('-', "");
        TYPES
            .iter()
            .find(|(abbr, _)| abbr.replace('-', "") == key)
            .map(|(abbr, _)| (*abbr).to_string())
            .unwrap_or_else(|| spelling.to_string())
    }

    /// The separator printed between this family and its number.
    pub fn separator(&self) -> &'static str {
        TYPES
            .iter()
            .find(|(abbr, _)| *abbr == self.abbr)
            .or_else(|| LEGACY_TYPES.iter().find(|(abbr, _)| *abbr == self.abbr))
            .map(|(_, separator)| *separator)
            .unwrap_or("")
    }

    fn to_hash(&self) -> Value {
        Value::Object(Map::from_iter([("abbr".into(), self.abbr.clone().into())]))
    }

    fn from_hash(hash: &Value) -> Result<Self> {
        Ok(Self {
            abbr: hash_str(hash, "abbr")?.to_string(),
        })
    }
}

/// The edition date of an SAE document (`Sae::Components::Date`): a J
/// report is dated by year and month (`J3016_202104`, the April 2021
/// edition); a reference may state the year alone (`SAE J3016:2021`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SaeDate {
    /// The publication year.
    pub year: i64,
    /// The publication month, when the edition code carries it.
    pub month: Option<i64>,
}

impl SaeDate {
    /// `202104` with a month (SAE's edition code), `2021` without.
    fn render(&self) -> String {
        match self.month {
            Some(month) => format!("{year:04}{month:02}", year = self.year, month = month),
            None => self.year.to_string(),
        }
    }
}

/// An SAE identifier — the single `pubid:sae:identifier` class that IS
/// the document type (the family lives in `type.abbr`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaeIdentifier {
    /// The document family.
    pub type_: Option<SaeType>,
    /// The number without its revision letter (`4121` of `AMS4121J`,
    /// `1939-71` with its dash number, `1339SUP1` with its folded
    /// supplement, `03_28PT1` with its folded material part).
    pub number: String,
    /// The slash part (`4` of `AMS-QQ-A-250/4B`, `H1025` of
    /// `AMS5622/H1025`, `5SECT1` of `ARP4102/5SECT1`).
    pub part: Option<String>,
    /// The revision letter (`J` of `AMS4121J`), or USCAR's revision
    /// number (`6` of `USCAR2-6`).
    pub revision: Option<String>,
    /// The amendment of a revision (`1` of `AS5259/7A_A1`).
    pub amendment: Option<String>,
    /// The edition date.
    pub date: Option<SaeDate>,
    /// The reaffirmation year (`07` of `AIR1569A:1993 (R07)`, `2022` of
    /// `AMS5354G:2018 (R2023)`): another edition's date, so identity.
    pub reaffirmation: Option<String>,
    /// The supersession year (`2024` of `AS7222B:1998(S2024)`).
    pub supersession: Option<String>,
}

/// A normalized bound map: the span-wrapped capture leaves scalarized,
/// the null-valued members dropped, a top-level capture array folded.
type Tree = Map<String, Value>;

/// The spellings the baked 0.3.0 grammar cannot read, rewritten to the
/// canonical spelling it does (`lib/pubid/sae/identifiers/base.rb`
/// `self.preparse`, pubid#941). Every one is the same document printed
/// another way, so the identity is unchanged and the canonical spelling
/// is what `to_s` renders:
///
/// - The joint ANSI Z26.1 spelling of the J3097 glazing standard: SAE's
///   own product code is `SAEJ3097/ANSIZ26.1_202604`, where the code's
///   canonical form is J3097Z26_202604.
/// - The numeric series: `SAE1007A` (the MOBILUS product code) and the
///   storefront's `SAE 1007A:2024` print the number with no family
///   token; the canonical spelling carries the "SAE" family token.
/// - The welded publisher mark of the BSI storefront's alternate
///   designators (`SAEJ1349_202511:2025`, `SAEAS 1007M:2022`,
///   `SAEAMS C27725E:2025`): the grammar requires the space after the
///   SAE mark.
/// - The AS Amendment Record tail `AS12810AR-6`: the grammar's capture
///   order (number, dash, tail) cannot print a dash after a tail, so
///   the two segments are swapped (`AS12810-6AR`) and the builder puts
///   them back in printed order.
fn preparse(input: &str) -> String {
    use std::sync::LazyLock;
    static JOINT_J3097_ANSI: LazyLock<regex::Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"^SAE ?J3097/ANSIZ26\.1"));
    static AMENDMENT_RECORD: LazyLock<regex::Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"^(SAE )AS ?(\d+)AR-(\d+)([_:]|$)"));
    // relaton-data-bsi#2 / pubid-grammar#226 — the catalogue's residual
    // SAE spellings normalized to the canonical form.
    static GEIAS_STD: LazyLock<regex::Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"^SAE GEIAS E(\d{4})\b"));
    static AIR_TWO_DIGIT_YEAR: LazyLock<regex::Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"^(SAE AIR \d+[A-Z]*):(\d{2})\z"));
    static ANSI_SPACED: LazyLock<regex::Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"^SAE ANSI ([A-Z])"));
    let string = JOINT_J3097_ANSI.replace(input, "SAE J3097Z26");
    let string = glued_numeric(&string);
    let string = glued_mark(&string);
    let string = GEIAS_STD.replace(&string, "SAE GEIA-STD-${1}").into_owned();
    let string = if string == "SAE JSTD016_1995:2015" {
        "SAE STD016:2015".to_string()
    } else {
        string
    };
    let string = AIR_TWO_DIGIT_YEAR
        .replace(&string, "${1}:20${2}")
        .into_owned();
    let string = ANSI_SPACED.replace(&string, "SAE ANSI${1}").into_owned();
    AMENDMENT_RECORD
        .replace(&string, "${1}AS${2}-${3}AR${4}")
        .into_owned()
}

/// `\ASAE ?(?=\d)` → `SAE SAE` (the lookahead written out).
fn glued_numeric(input: &str) -> String {
    let Some(rest) = input.strip_prefix("SAE") else {
        return input.to_string();
    };
    let after = rest.strip_prefix(' ').unwrap_or(rest);
    if after.starts_with(|c: char| c.is_ascii_digit()) {
        format!("SAE SAE{after}")
    } else {
        input.to_string()
    }
}

/// `\ASAE(?=[A-Z])` → `SAE ` (the lookahead written out).
fn glued_mark(input: &str) -> String {
    let Some(rest) = input.strip_prefix("SAE") else {
        return input.to_string();
    };
    if rest.starts_with(|c: char| c.is_ascii_uppercase()) {
        format!("SAE {rest}")
    } else {
        input.to_string()
    }
}

impl SaeIdentifier {
    /// The artifact entry the grammar exposes.
    pub const ENTRY: &'static str = "identifier";

    /// Parse an input through the vendored artifact.
    pub fn parse(input: &str) -> Result<Self> {
        let artifact = sae_artifact()?;
        let bound = artifact.parse_and_bind(Self::ENTRY, &preparse(input))?;
        Self::build(&bound)
    }

    /// Build the identifier off a bound hash (`Pubid::Sae::Builder#build`).
    pub fn build(bound: &Value) -> Result<Self> {
        Self::build_tree(&bound_tree(bound))
    }

    /// `Builder#attributes_for`: the family, the number, then the
    /// designation segments in the grammar's capture order — or, for a
    /// marked variant document, the whole printed designation folded into
    /// `number`.
    fn build_tree(tree: &Tree) -> Result<Self> {
        let text = |key: &str| tree.get(key).and_then(capture_str);

        let type_ = SaeType::canonical(text("type").unwrap_or_default());
        let mut id = Self {
            type_: Some(SaeType { abbr: type_ }),
            number: text("number").unwrap_or_default().to_string(),
            part: None,
            revision: None,
            amendment: None,
            date: None,
            reaffirmation: None,
            supersession: None,
        };

        if tree.contains_key("mark") || tree.contains_key("dot_mark") {
            id.number = marked_designation(tree);
        } else {
            let abbr = id
                .type_
                .as_ref()
                .map(|t| t.abbr.clone())
                .unwrap_or_default();
            id.apply_code(tree, &abbr)?;
        }

        id.amendment = text("amendment").map(str::to_string);
        if let Some(year) = text("year") {
            let month = match text("month") {
                Some(month) => {
                    let month: i64 = month
                        .parse()
                        .map_err(|_| refuse(format!("month {month}")))?;
                    if !(1..=12).contains(&month) {
                        return Err(refuse(format!("month {month:02}")));
                    }
                    Some(month)
                }
                None => None,
            };
            let year: i64 = year.parse().map_err(|_| Error::InvalidHash {
                detail: format!("sae year is not an integer: {year:?}"),
            })?;
            id.date = Some(SaeDate { year, month });
        }
        // A reaffirmation (`(R07)`) and a supersession (`(S2024)`) each name
        // another edition, so each is its own attribute.
        id.reaffirmation = text("reaffirmation").map(str::to_string);
        id.supersession = text("supersession").map(str::to_string);
        Ok(id)
    }

    /// `Builder#apply_code`: the unmarked code's segments fold in the
    /// grammar's capture order.
    fn apply_code(&mut self, tree: &Tree, abbr: &str) -> Result<()> {
        let text = |key: &str| tree.get(key).and_then(capture_str);

        // A certified-power programme code (`CPGM1_07LH6_LC9`): J1349
        // data, one record per certified product, so the underscored code
        // folds into `number`.
        if let Some(project_code) = text("project_code") {
            self.number.push_str(&format!("_{project_code}"));
        }

        // An AMS material part (`AMS03_28PT1` — material 28, part 1 of
        // AMS03, printed as one glued code).
        if let Some(material_number) = text("material_number") {
            let material_part = text("material_part").unwrap_or_default();
            self.number
                .push_str(&format!("_{material_number}PT{material_part}"));
            self.apply_folded_revision(tree, text("material_part_revision"), "material part")?;
        }

        // An appendix of the parent document (`AS9000-APPNDX1`).
        if let Some(appendix) = text("appendix") {
            self.number.push_str(&format!("-APPNDX{appendix}"));
            self.apply_folded_revision(tree, text("appendix_revision"), "appendix")?;
        }

        // An AS Amendment Record (`AS12810AR-6`, `AS12840AR-5`): the AR
        // suffix prints before the dash number, where the grammar's
        // capture order (number, dash, tail) cannot reach. The pre-parse
        // hands it over as `AS12810-6AR`; put the printed order back —
        // number `12810AR-6`, which the renderer prints verbatim, so the
        // designation is its own fixed point and every record keeps its
        // own index bucket (`Builder#amendment_record?`, pubid#941).
        let dash = text("dash");
        let tail = text("tail");
        let amendment_record = abbr == "AS" && tail == Some("AR") && dash.is_some();
        if amendment_record {
            self.number.push_str(&format!(
                "{}-{}",
                tail.unwrap_or_default(),
                dash.unwrap_or_default()
            ));
        } else if let Some(dash) = dash {
            // A dash number: a USCAR revision, elsewhere part of the number.
            if DASH_REVISION.contains(&abbr) {
                self.revision = Some(dash.to_string());
            } else {
                self.number.push_str(&format!("-{dash}"));
            }
        }

        // A supplement keyed on its parent (`AS1339SUP1A`): a separate
        // document, so SUP<n> folds into `number` and keeps its own
        // bucket the way a lettered tail naming another document does.
        if !amendment_record {
            if let Some(supplement) = text("supplement") {
                self.number.push_str(&format!("SUP{supplement}"));
                self.apply_folded_revision(tree, text("supplement_revision"), "supplement")?;
            }
        }

        // The letter tail: a revision letter, or another document's name.
        if !amendment_record {
            if let Some(tail) = tail {
                if !revision_letter(abbr, tail) {
                    self.number.push_str(tail);
                } else if tree.contains_key("part") || self.revision.is_some() {
                    // A revision letter before a part (`AMS4121J/2`) or after
                    // a dash revision (`USCAR2-6A`) has no place in the model:
                    // storing it in `number` would split the index bucket and
                    // print a string that does not parse back.
                    return Err(refuse(format!(
                        "a revision letter {tail} before a part or after a dash revision"
                    )));
                } else {
                    self.revision = Some(tail.to_string());
                }
            }
        }

        // The slash part, with its section and its own letter tail.
        if let Some(part) = text("part") {
            let mut part = part.to_string();
            if let Some(section) = text("section") {
                // `ARP4102/5SECT1` is Section 1 of part 5, printed glued;
                // the part rule reads `SECT` back, so the render round-trips.
                part.push_str(&format!("SECT{section}"));
            }
            match text("part_tail") {
                Some(part_tail) if part_tail.chars().count() == 1 => {
                    self.revision = Some(part_tail.to_string());
                }
                Some(part_tail) => part.push_str(part_tail),
                None => {}
            }
            self.part = Some(part);
        }
        Ok(())
    }

    /// `Builder#apply_folded_revision`: the revision letter of a folded
    /// document (a supplement, an appendix, a material part) is the
    /// document's own revision and is refused before a part for the same
    /// reason a tail revision is.
    fn apply_folded_revision(
        &mut self,
        tree: &Tree,
        revision: Option<&str>,
        what: &str,
    ) -> Result<()> {
        let Some(revision) = revision else {
            return Ok(());
        };
        if tree.contains_key("part") {
            return Err(refuse(format!(
                "a {what} revision {revision} before a part"
            )));
        }
        self.revision = Some(revision.to_string());
        Ok(())
    }

    /// Build from a canonical hash (`_type`-tagged attribute record).
    pub fn from_hash(hash: &Value) -> Result<Self> {
        crate::bound::check_type(hash, TYPE)?;
        let type_ = match hash.get("type") {
            None | Some(Value::Null) => None,
            Some(type_) => Some(SaeType::from_hash(type_)?),
        };
        // The canonical flattening's dual date shape (pubid#360): a date
        // carrying only its year serializes as the flat string `year`;
        // one carrying a month nests as `date: {year, month}`.
        let date = match (
            optional_hash_str(hash, "year"),
            hash.get("date").filter(|date| !date.is_null()),
        ) {
            (Some(year), _) => Some(SaeDate {
                year: year.parse().map_err(|_| Error::InvalidHash {
                    detail: format!("sae year is not an integer: {year:?}"),
                })?,
                month: None,
            }),
            (None, Some(date)) => Some(SaeDate {
                year: integer(date, "year")?,
                month: match date.get("month") {
                    None | Some(Value::Null) => None,
                    Some(_) => Some(integer(date, "month")?),
                },
            }),
            (None, None) => None,
        };
        Ok(Self {
            type_,
            number: hash_str(hash, "number")?.to_string(),
            part: optional_hash_str(hash, "part").map(str::to_string),
            revision: optional_hash_str(hash, "revision").map(str::to_string),
            amendment: optional_hash_str(hash, "amendment").map(str::to_string),
            date,
            reaffirmation: optional_hash_str(hash, "reaffirmation").map(str::to_string),
            supersession: optional_hash_str(hash, "supersession").map(str::to_string),
        })
    }

    /// The canonical hash: `_type` first, then the mapped attributes. The
    /// publisher default never serializes; the date takes the
    /// flattening's shape per instance.
    pub fn to_hash(&self) -> Value {
        let mut object = Map::new();
        object.insert("_type".into(), TYPE.into());
        object.insert("number".into(), self.number.clone().into());
        if let Some(part) = &self.part {
            object.insert("part".into(), part.clone().into());
        }
        if let Some(type_) = &self.type_ {
            object.insert("type".into(), type_.to_hash());
        }
        if let Some(revision) = &self.revision {
            object.insert("revision".into(), revision.clone().into());
        }
        if let Some(amendment) = &self.amendment {
            object.insert("amendment".into(), amendment.clone().into());
        }
        if let Some(date) = &self.date {
            match date.month {
                None => {
                    object.insert("year".into(), date.year.to_string().into());
                }
                Some(month) => {
                    object.insert(
                        "date".into(),
                        Value::Object(Map::from_iter([
                            ("year".into(), date.year.into()),
                            ("month".into(), month.into()),
                        ])),
                    );
                }
            }
        }
        if let Some(reaffirmation) = &self.reaffirmation {
            object.insert("reaffirmation".into(), reaffirmation.clone().into());
        }
        if let Some(supersession) = &self.supersession {
            object.insert("supersession".into(), supersession.clone().into());
        }
        Value::Object(object)
    }

    /// The code after the type and its separator, without the date
    /// (`Identifier#designation`): `4121J`, `22520/45A`, `5259/7A_A1`,
    /// `2-6` (USCAR-2 Revision 6). The renderer prints it after the type;
    /// the URN carries it as one segment.
    pub fn designation(&self) -> String {
        let dash = self.dash_revision();
        let mut code = self.number.clone();
        if let (true, Some(revision)) = (dash, &self.revision) {
            code.push_str(&format!("-{revision}"));
        }
        if let Some(part) = &self.part {
            code.push_str(&format!("/{part}"));
        }
        if let (false, Some(revision)) = (dash, &self.revision) {
            code.push_str(revision);
        }
        if let Some(amendment) = &self.amendment {
            code.push_str(&format!("_A{amendment}"));
        }
        code
    }

    /// A numbered revision of a USCAR family (`USCAR-2-6`). A letter
    /// revision (`USCAR3A`) prints glued, as in every other family.
    pub fn dash_revision(&self) -> bool {
        self.type_
            .as_ref()
            .is_some_and(|t| DASH_REVISION.contains(&t.abbr.as_str()))
            && self.revision.as_deref().is_some_and(|revision| {
                !revision.is_empty() && revision.bytes().all(|b| b.is_ascii_digit())
            })
    }

    /// The canonical human representation (`Pubid::Sae::Renderer`): no
    /// space after the type, a hyphen after a family that kept its series
    /// hyphen, `_YYYYMM` when the month is known and `:YYYY` otherwise,
    /// then the affirmation marks.
    pub fn to_human(&self) -> String {
        let code = match &self.type_ {
            Some(type_) => format!("{}{}", type_.abbr, type_.separator()),
            None => String::new(),
        };
        let mut result = format!("{PUBLISHER} {}{}", code, self.designation());
        if let Some(date) = &self.date {
            let separator = if date.month.is_some() { "_" } else { ":" };
            result.push_str(&format!("{separator}{}", date.render()));
        }
        // `Renderer#affirmation_suffix`: a reaffirmation and a supersession
        // each name another edition, so they print in the marks SAE itself
        // uses — " (R07)" with its space, "(S2024)" without one.
        if let Some(reaffirmation) = &self.reaffirmation {
            result.push_str(&format!(" (R{reaffirmation})"));
        }
        if let Some(supersession) = &self.supersession {
            result.push_str(&format!("(S{supersession})"));
        }
        result
    }

    /// The `urn:sae:…` URN (`Pubid::Sae::UrnGenerator`):
    /// `urn:sae:{type|std}:{designation}[:{yyyy|yyyymm}]` — the type
    /// letter rides the URN so `SAE J300` and `SAE AS300` never collide.
    pub fn to_urn(&self) -> String {
        let mut parts = vec![
            "urn".to_string(),
            "sae".to_string(),
            self.type_
                .as_ref()
                .map(|t| t.abbr.to_lowercase())
                .unwrap_or_else(|| "std".to_string()),
            self.designation(),
        ];
        if let Some(date) = &self.date {
            parts.push(date.render());
        }
        parts.join(":")
    }
}

/// `Builder#marked_designation`: the printed designation of a marked
/// variant document, reconstructed in the grammar's capture order —
/// number [material_part] [appendix] [dash] [supplement] [tail] [part]
/// [amendment] `_` mark. The mark prints after the revision letter, where
/// the designation's own print order cannot reach, so the whole code
/// rides `number` and no revision / part / amendment slot is set.
fn marked_designation(tree: &Tree) -> String {
    let text = |key: &str| tree.get(key).and_then(capture_str);
    let mut code = text("number").unwrap_or_default().to_string();
    if let Some(material_number) = text("material_number") {
        code.push_str(&format!(
            "_{material_number}PT{}",
            text("material_part").unwrap_or_default()
        ));
    }
    if let Some(appendix) = text("appendix") {
        code.push_str(&format!("-APPNDX{appendix}"));
    }
    if let Some(dash) = text("dash") {
        code.push_str(&format!("-{dash}"));
    }
    if let Some(supplement) = text("supplement") {
        code.push_str(&format!("SUP{supplement}"));
    }
    if let Some(tail) = text("tail") {
        code.push_str(tail);
    }
    if let Some(part) = text("part") {
        code.push_str(&format!("/{part}"));
    }
    if let Some(amendment) = text("amendment") {
        code.push_str(&format!("_A{amendment}"));
    }
    if let Some(mark) = text("mark") {
        code.push_str(&format!("_{mark}"));
    }
    if let Some(dot_mark) = text("dot_mark") {
        code.push_str(&format!(".{dot_mark}"));
    }
    code
}

/// `Builder#revision_letter?`: a one-letter tail is the revision, except
/// the `M` of a J / JA report, which marks the metric document.
fn revision_letter(abbr: &str, tail: &str) -> bool {
    tail.chars().count() == 1 && !(tail == "M" && METRIC_SUFFIX.contains(&abbr))
}

/// `Builder#refuse`: an input the model has no place for.
fn refuse(what: String) -> Error {
    Error::InvalidHash {
        detail: format!("SAE identifier with {what} is not supported"),
    }
}

/// An integer member of a nested date record.
fn integer(node: &Value, key: &str) -> Result<i64> {
    match node.get(key) {
        Some(Value::Number(number)) => number.as_i64().ok_or_else(|| Error::InvalidHash {
            detail: format!("sae {key} is not an integer"),
        }),
        Some(Value::String(text)) => text.parse().map_err(|_| Error::InvalidHash {
            detail: format!("sae {key} is not an integer: {text:?}"),
        }),
        _ => Err(Error::InvalidHash {
            detail: format!("sae date has no {key}"),
        }),
    }
}

/// The artifact's bound map → the builder tree (the span-wrapped capture
/// leaves scalarized, a top-level capture array folded, the null-valued
/// members dropped).
fn bound_tree(bound: &Value) -> Tree {
    let normalized = normalize_shape(bound);
    let folded = match normalized {
        Value::Array(items) => {
            let mut merged = Tree::new();
            for item in items {
                if let Value::Object(object) = item {
                    for (key, value) in object {
                        merged.insert(key, value);
                    }
                }
            }
            Value::Object(merged)
        }
        other => other,
    };
    drop_nulls(&folded).as_object().cloned().unwrap_or_default()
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
            let mut out = Tree::new();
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
            let mut out = Tree::new();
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

#[cfg(test)]
mod tests {
    use super::{SaeDate, SaeIdentifier, SaeType};
    use serde_json::json;

    fn parse(input: &str) -> SaeIdentifier {
        SaeIdentifier::parse(input).unwrap_or_else(|err| panic!("{input}: {err}"))
    }

    #[test]
    fn the_family_keeps_its_printed_separator_and_the_doi_spelling_folds() {
        for (input, abbr) in [
            ("SAE AMS2430", "AMS"),
            ("SAE J1939", "J"),
            ("SAE AMS-STD-595", "AMS-STD"),
            ("SAE GEIA-STD-0001", "GEIA-STD"),
            ("SAE AMS-QQ-A-250/4B", "AMS-QQ-A"),
            ("SAE AMSQQA250/4B", "AMS-QQ-A"),
            ("SAE AMSSTD595", "AMS-STD"),
            ("SAE EIA649_1A", "EIA"),
            ("SAE J 3016", "J"),
        ] {
            let id = parse(input);
            assert_eq!(
                id.type_.as_ref().map(|t| t.abbr.as_str()),
                Some(abbr),
                "{input}"
            );
        }
        // The renders normalize to the printed form.
        assert_eq!(parse("SAE AMSQQA250/4B").to_human(), "SAE AMS-QQ-A-250/4B");
        assert_eq!(parse("SAE AMSSTD595").to_human(), "SAE AMS-STD-595");
        assert_eq!(parse("SAE EIA649_1A").to_human(), "SAE EIA-649-1A");
        assert_eq!(parse("SAE J 3016").to_human(), "SAE J3016");
        assert_eq!(SaeType::canonical("ams-qq-a"), "AMS-QQ-A");
    }

    #[test]
    fn a_one_letter_tail_is_the_revision_and_the_m_of_a_j_report_is_metric() {
        let ams = parse("SAE AMS4121J");
        assert_eq!(ams.number, "4121");
        assert_eq!(ams.revision.as_deref(), Some("J"));
        assert_eq!(
            ams.to_hash(),
            json!({"_type": "pubid:sae:identifier", "number": "4121", "type": {"abbr": "AMS"}, "revision": "J"})
        );
        assert_eq!(ams.to_human(), "SAE AMS4121J");
        assert_eq!(ams.to_urn(), "urn:sae:ams:4121J");

        // The metric M of a J report stays in the number.
        let metric = parse("SAE J174M");
        assert_eq!(metric.number, "174M");
        assert!(metric.revision.is_none());
        // ... but an AMS revision does reach M.
        let ams_m = parse("SAE AMS2400M");
        assert_eq!(ams_m.number, "2400");
        assert_eq!(ams_m.revision.as_deref(), Some("M"));

        // A longer tail names another document.
        let da = parse("SAE J1939DA");
        assert_eq!(da.number, "1939DA");
        assert!(da.revision.is_none());
        // A dash number is part of the number outside USCAR.
        let dashed = parse("SAE J1939-71");
        assert_eq!(dashed.number, "1939-71");
        // USCAR's dash is its revision.
        let uscar = parse("SAE USCAR2-6");
        assert_eq!(uscar.number, "2");
        assert_eq!(uscar.revision.as_deref(), Some("6"));
        assert_eq!(uscar.to_human(), "SAE USCAR-2-6");
        assert_eq!(uscar.to_urn(), "urn:sae:uscar:2-6");
        let uscar_letter = parse("SAE USCAR3A");
        assert_eq!(uscar_letter.revision.as_deref(), Some("A"));
        assert_eq!(uscar_letter.to_human(), "SAE USCAR-3A");
    }

    #[test]
    fn the_parts_their_revisions_and_the_amendments() {
        let part = parse("SAE AMS-QQ-A-250/4B");
        assert_eq!(part.number, "250");
        assert_eq!(part.part.as_deref(), Some("4"));
        assert_eq!(part.revision.as_deref(), Some("B"));
        assert_eq!(part.to_urn(), "urn:sae:ams-qq-a:250/4B");

        let named = parse("SAE AMS5622/H1025");
        assert_eq!(named.part.as_deref(), Some("H1025"));
        assert!(named.revision.is_none());
        assert_eq!(named.to_human(), "SAE AMS5622/H1025");

        let letters = parse("SAE J2945/AS");
        assert_eq!(letters.part.as_deref(), Some("AS"));

        let amd = parse("SAE AS5259/7A_A1");
        assert_eq!(amd.part.as_deref(), Some("7"));
        assert_eq!(amd.revision.as_deref(), Some("A"));
        assert_eq!(amd.amendment.as_deref(), Some("1"));
        assert_eq!(amd.to_hash()["amendment"], "1");
        assert_eq!(amd.to_human(), "SAE AS5259/7A_A1");
        assert_eq!(amd.to_urn(), "urn:sae:as:5259/7A_A1");
    }

    #[test]
    fn the_dates_take_the_flattening_s_dual_shape() {
        let year = parse("SAE ARP4754A:2010");
        assert_eq!(
            year.date,
            Some(SaeDate {
                year: 2010,
                month: None
            })
        );
        assert_eq!(year.to_hash()["year"], "2010");
        assert!(year.to_hash().get("date").is_none());
        assert_eq!(year.to_human(), "SAE ARP4754A:2010");
        assert_eq!(year.to_urn(), "urn:sae:arp:4754A:2010");

        let month = parse("SAE J3016_202104");
        assert_eq!(
            month.date,
            Some(SaeDate {
                year: 2021,
                month: Some(4)
            })
        );
        assert_eq!(month.to_hash()["date"], json!({"year": 2021, "month": 4}));
        assert!(month.to_hash().get("year").is_none());
        assert_eq!(month.to_human(), "SAE J3016_202104");
        assert_eq!(month.to_urn(), "urn:sae:j:3016:202104");

        // The MMYYYY form the DOI writes reads month-first (the grammar's
        // second date alternative); the J2012DA row the 0.2.0 notes
        // listed as refused parses the same way on the 0.3.0 grammar.
        let j = parse("SAE J2012DA_012013");
        assert_eq!(j.number, "2012DA");
        assert_eq!(
            j.date,
            Some(SaeDate {
                year: 2013,
                month: Some(1)
            })
        );
        let mmyyyy = parse("SAE CS1939_042012");
        assert_eq!(
            mmyyyy.date,
            Some(SaeDate {
                year: 2012,
                month: Some(4)
            })
        );
    }

    #[test]
    fn the_supplemental_designations_fold_into_the_designation() {
        // A supplement keyed on its parent: SUP<n> folds into number, its
        // letter is the revision.
        let sup = parse("SAE AS1339SUP1A");
        assert_eq!(sup.number, "1339SUP1");
        assert_eq!(sup.revision.as_deref(), Some("A"));
        assert_eq!(sup.to_human(), "SAE AS1339SUP1A");
        assert_eq!(sup.to_urn(), "urn:sae:as:1339SUP1A");
        let bare = parse("SAE ARP4737SUP1");
        assert_eq!(bare.number, "4737SUP1");
        assert!(bare.revision.is_none());

        // An appendix of the parent.
        let appx = parse("SAE AS9000-APPNDX1A");
        assert_eq!(appx.number, "9000-APPNDX1");
        assert_eq!(appx.revision.as_deref(), Some("A"));

        // An AMS material part.
        let material = parse("SAE AMS03_28PT1A");
        assert_eq!(material.number, "03_28PT1");
        assert_eq!(material.revision.as_deref(), Some("A"));
        assert_eq!(material.to_human(), "SAE AMS03_28PT1A");

        // A section of a slash part.
        let section = parse("SAE ARP4102/5SECT1");
        assert_eq!(section.part.as_deref(), Some("5SECT1"));
        assert_eq!(section.to_human(), "SAE ARP4102/5SECT1");

        // A certified-power programme code.
        let cp = parse("SAE CPGM2_15LFXCOCA");
        assert_eq!(cp.type_.as_ref().map(|t| t.abbr.as_str()), Some("CPGM"));
        assert_eq!(cp.number, "2_15LFXCOCA");
        assert_eq!(cp.to_human(), "SAE CPGM2_15LFXCOCA");
        assert_eq!(cp.to_urn(), "urn:sae:cpgm:2_15LFXCOCA");
        let cp_two = parse("SAE CPGM1_07LH6_LC9");
        assert_eq!(cp_two.number, "1_07LH6_LC9");

        // A non-date underscore mark: the whole printed designation folds
        // into number, no revision slot.
        let mark = parse("SAE AS6500A_CKLST");
        assert_eq!(mark.number, "6500A_CKLST");
        assert!(mark.revision.is_none());
        assert_eq!(mark.to_human(), "SAE AS6500A_CKLST");
        let pl = parse("SAE ARP4754A_PL_009");
        assert_eq!(pl.number, "4754A_PL_009");
        let sect_mark = parse("SAE ARP4754A/2_CKLST");
        assert_eq!(sect_mark.number, "4754A/2_CKLST");
        let dot = parse("SAE J3016.A1");
        assert_eq!(dot.number, "3016.A1");
        assert_eq!(dot.to_human(), "SAE J3016.A1");

        // A lettered legacy family keeps its captured spelling.
        let legacy = parse("SAE AE4L-78");
        assert_eq!(legacy.type_.as_ref().map(|t| t.abbr.as_str()), Some("AE4L"));
        assert_eq!(legacy.number, "78");
        assert_eq!(legacy.to_human(), "SAE AE4L-78");
        let ansi = parse("SAE ANSIB92.2M");
        // The legacy number may carry one decimal; its letter tail is the
        // revision (ANSIB is not a metric-suffix family).
        assert_eq!(ansi.number, "92.2");
        assert_eq!(ansi.revision.as_deref(), Some("M"));
        assert_eq!(ansi.to_human(), "SAE ANSIB92.2M");
        let b = parse("SAE B-92.1/96");
        assert_eq!(b.part.as_deref(), Some("96"));
        assert_eq!(b.to_human(), "SAE B-92.1/96");
        let aric = parse("SAE ARIC758-2");
        assert_eq!(aric.number, "758-2");
        // The old EIA/GEIA alphanumeric designations.
        let alpha = parse("SAE EIAAB3D");
        assert_eq!(alpha.type_.as_ref().map(|t| t.abbr.as_str()), Some("EIA"));
        assert_eq!(alpha.number, "AB3D");
        assert_eq!(alpha.to_human(), "SAE EIA-AB3D");
        // The wave-4 joint families keep their punctuation.
        let joint = parse("SAE ISO/SAE21434");
        assert_eq!(joint.to_human(), "SAE ISO/SAE21434");
        let v2x = parse("SAE SS_V2X_001");
        assert_eq!(v2x.to_human(), "SAE SS_V2X_001");
    }

    #[test]
    fn the_urn_type_segment_is_the_family_or_std() {
        let plain = parse("SAE AIR500");
        assert_eq!(plain.to_urn(), "urn:sae:air:500");
        let untyped = SaeIdentifier::from_hash(&json!({
            "_type": "pubid:sae:identifier", "number": "6857"
        }))
        .expect("untyped");
        assert!(untyped.type_.is_none());
        assert_eq!(untyped.to_urn(), "urn:sae:std:6857");
        assert_eq!(untyped.to_human(), "SAE 6857");
    }

    #[test]
    fn round_trips_through_the_hash() {
        for input in [
            "SAE AMS-QQ-A-250/4B",
            "SAE AMS-STD-595",
            "SAE AMS4121J",
            "SAE AMS5622/H1025",
            "SAE ARP4754A:2010",
            "SAE AS5259/7A_A1",
            "SAE EIA-649-1A",
            "SAE J1939-71:2020",
            "SAE J3016_202104",
            "SAE USCAR-2-6",
            "SAE AS1339SUP1A",
            "SAE AS6500A_CKLST",
        ] {
            let id = parse(input);
            let rebuilt = SaeIdentifier::from_hash(&id.to_hash()).expect(input);
            assert_eq!(rebuilt, id, "{input}");
            assert_eq!(rebuilt.to_hash(), id.to_hash(), "{input}");
            assert_eq!(rebuilt.to_human(), id.to_human(), "{input}");
            assert_eq!(rebuilt.to_urn(), id.to_urn(), "{input}");
        }
    }

    #[test]
    fn refuses_what_the_builder_refuses() {
        // A revision letter before a part, after a dash revision, or on a
        // folded document before a part; a month out of range on the
        // year-then-month date form.
        for input in [
            "SAE AMS4121J/2",
            "SAE USCAR2-6A",
            "SAE AS1339SUP1A/2",
            "SAE AS9000-APPNDX1A/2",
            "SAE J3016_201313",
        ] {
            assert!(
                SaeIdentifier::parse(input).is_err(),
                "{input} unexpectedly parsed"
            );
        }
    }

    #[test]
    fn a_reaffirmation_and_a_supersession_name_another_edition() {
        // The sae corpus round (pubid#915): " (R07)" and "(S2024)" each
        // name another edition, so each is identity; the renders keep
        // SAE's own marks.
        let reaffirmed = parse("SAE AIR1569A:1993 (R07)");
        assert_eq!(reaffirmed.reaffirmation.as_deref(), Some("07"));
        assert_eq!(reaffirmed.to_human(), "SAE AIR1569A:1993 (R07)");
        assert_eq!(
            reaffirmed.to_hash(),
            json!({"_type": "pubid:sae:identifier", "number": "1569",
                    "type": {"abbr": "AIR"}, "revision": "A", "year": "1993",
                    "reaffirmation": "07"})
        );

        let superseded = parse("SAE AS7222B:1998(S2024)");
        assert_eq!(superseded.supersession.as_deref(), Some("2024"));
        assert_eq!(superseded.to_human(), "SAE AS7222B:1998(S2024)");
        assert_eq!(superseded.to_hash()["supersession"], "2024");

        // A four-digit reaffirmation ("AMS5354G:2018 (R2023)") is the
        // same attribute.
        let full = parse("SAE AMS5354G:2018 (R2023)");
        assert_eq!(full.reaffirmation.as_deref(), Some("2023"));
        assert_eq!(full.to_human(), "SAE AMS5354G:2018 (R2023)");

        // from_hash round-trips both attributes.
        for id in [&reaffirmed, &superseded] {
            let rebuilt = SaeIdentifier::from_hash(&id.to_hash()).expect("from_hash");
            assert_eq!(rebuilt.to_hash(), id.to_hash());
            assert_eq!(rebuilt.to_human(), id.to_human());
        }
    }

    #[test]
    fn rejects_what_the_grammar_rejects() {
        for input in [
            "nonsense",
            "SAE J3016_2021",
            "SAE XYZ1",
            "SAE CPGM2016",
            "ISO 9001:2015",
        ] {
            assert!(
                SaeIdentifier::parse(input).is_err(),
                "{input} unexpectedly parsed"
            );
        }
    }

    #[test]
    fn the_reaffirmation_and_supersession_marks_are_identity() {
        // The catalogue's affirmation marks: the reaffirmation prints
        // spaced (`(R07)`, `(R2022)`), the supersession glued onto the
        // date (`(S2024)`); neither reaches the URN.
        for (input, reaffirmation) in [
            ("SAE AIR1569A:1993 (R07)", "07"),
            ("SAE AMS-C-9084:1999 (R2022)", "2022"),
        ] {
            let id = parse(input);
            assert_eq!(id.reaffirmation.as_deref(), Some(reaffirmation), "{input}");
            assert_eq!(id.supersession, None, "{input}");
            assert_eq!(id.to_human(), input, "{input}");
            assert_eq!(
                id.to_hash()["reaffirmation"],
                serde_json::Value::String(reaffirmation.to_string()),
                "{input}"
            );
        }
        let superseded = parse("SAE AS7222B:1998(S2024)");
        assert_eq!(superseded.supersession.as_deref(), Some("2024"));
        assert_eq!(superseded.to_human(), "SAE AS7222B:1998(S2024)");
        assert_eq!(superseded.to_urn(), "urn:sae:as:7222B:1998");
        let rebuilt = SaeIdentifier::from_hash(&superseded.to_hash()).expect("from_hash");
        assert_eq!(rebuilt, superseded);
    }

    #[test]
    fn the_as_amendment_record_keeps_the_printed_ar_dash_number_order() {
        assert_eq!(super::preparse("SAE AS12810AR-6"), "SAE AS12810-6AR");
        // `AS12810AR-6`: the AR suffix prints before the dash number; the
        // pre-parse swaps the segments and the builder restores the printed
        // order (pubid#941).
        for (input, number, urn) in [
            ("SAE AS12810AR-6", "12810AR-6", "urn:sae:as:12810AR-6"),
            ("SAE AS12840AR-5", "12840AR-5", "urn:sae:as:12840AR-5"),
        ] {
            let id = parse(input);
            assert_eq!(id.number, number, "{input}");
            assert_eq!(id.revision, None, "{input}");
            assert_eq!(id.type_.as_ref().map(|t| t.abbr.as_str()), Some("AS"));
            assert_eq!(id.to_human(), input, "{input}");
            assert_eq!(id.to_urn(), urn, "{input}");
            let rebuilt = SaeIdentifier::from_hash(&id.to_hash()).expect("from_hash");
            assert_eq!(rebuilt, id, "{input}");
        }
        // The AR tail only swaps on the AS family; another family keeps the
        // ordinary tail/revision rules.
        assert_eq!(parse("SAE AS12810-6").number, "12810-6");
    }

    #[test]
    fn the_residual_glued_and_joint_spellings_normalize() {
        // The numeric series without a family token, the joint ANSI Z26.1
        // spelling and the welded publisher mark all fold to the canonical
        // spelling the grammar reads (pubid#941).
        for (input, human, urn) in [
            ("SAE1007A", "SAE SAE1007A", "urn:sae:sae:1007A"),
            (
                "SAE 1007A:2024",
                "SAE SAE1007A:2024",
                "urn:sae:sae:1007A:2024",
            ),
            (
                "SAEJ3097/ANSIZ26.1_202604",
                "SAE J3097Z26_202604",
                "urn:sae:j:3097Z26:202604",
            ),
            (
                "SAEAS 1007M:2022",
                "SAE AS1007M:2022",
                "urn:sae:as:1007M:2022",
            ),
        ] {
            let id = parse(input);
            assert_eq!(id.to_human(), human, "{input}");
            assert_eq!(id.to_urn(), urn, "{input}");
        }
        // The welded mark of the storefront's alternate designators is the
        // spaced spelling it rewrites to.
        assert_eq!(
            parse("SAEJ1349_202511:2025"),
            parse("SAE J1349_202511:2025")
        );
        assert_eq!(parse("SAEAMS C27725E:2025"), parse("SAE AMS C27725E:2025"));
    }

    #[test]
    fn the_catalogue_tranche_d_spellings_parse() {
        for (input, human) in [
            ("SAE GEIAS E0001:2014", "SAE GEIA-STD-0001:2014"),
            ("SAE AIR 869B:08", "SAE AIR869B:2008"),
            ("SAE JSTD016_1995:2015", "SAE STD016:2015"),
            ("SAE ANSI B92.2M:1989", "SAE ANSIB92.2M:1989"),
        ] {
            let id = crate::sae::SaeIdentifier::parse(input)
                .unwrap_or_else(|err| panic!("{input}: {err}"));
            assert_eq!(id.to_human(), human, "{input}");
            let reparsed = crate::sae::SaeIdentifier::parse(human).expect("re-parse");
            assert_eq!(reparsed.to_hash(), id.to_hash(), "{input}");
        }
    }
}
