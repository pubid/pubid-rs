//! The asme flavor: ASME standards, the Boiler and Pressure Vessel Code
//! family, the PTC/TR space-separated numbers, the reaffirmation and
//! parenthetical-revision faces, and the CSA / API / ISO / ANSI joint
//! publications.
//!
//! The artifact binds one flat map of string captures (`designator`,
//! `number`, `ptc_suffix`, `year`, `draft_year`, `csa_number`,
//! `ref_standard`, `revision_note`, `language`, `handbook`,
//! `first_publisher`, `first_code`, `second_publisher`,
//! `joint_publisher`) plus two `(raw)` bindings the builder walks as
//! trees: `designator_code` (the BPVC composite) and `reaffirmation`
//! (`{year}`). The flavor layer mirrors `Pubid::Asme::Builder`: the joint
//! publisher decides the `publisher` column, and **`number` holds the
//! WHOLE printed code** (`"B18.3"`, `"BPVC-CC-BPV"`) rather than a
//! designator/number split — 152 of the 727 corpus ids are Boiler and
//! Pressure Vessel Code documents whose entire identity IS the designator
//! (`BPVC COMPLETE CODE BIND`, `BPVC.CC.BPV`), so a split would key every
//! one of them `""`.
//!
//! Two spellings that look like one document are not: the ASME catalogue
//! lists `BPVC.CC.BPV` (the code-case book) and `BPVC-CC-BPV` (the
//! designation of each 2019 code-case supplement) as separate documents,
//! so the code keeps whichever the input printed.

use serde_json::{Map, Value};

use crate::artifact::asme_artifact;
use crate::bound::{capture_str, check_type, hash_str, optional_hash_str};
use crate::error::{Error, Result};

/// The `_type` tag of the single ASME document class.
pub const TYPE: &str = "pubid:asme:standard";

/// The `_type` prefix every asme tag carries (the conformance router's
/// dispatch arm matches on it).
pub const KIND_PREFIX: &str = "pubid:asme:";

/// An ASME identifier — the `Pubid::Asme::Identifiers::Standard` leaf (the
/// flavor carries no other concrete class).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AsmeIdentifier {
    /// The publisher column: `ASME`, or the joint publisher (`ISO/ASME`,
    /// `ASME/ANS`), or `first_publisher/second_publisher`.
    pub publisher: String,
    /// The WHOLE printed code (`"B18.3"`, `"BPVC.CC.BPV"`,
    /// `"BPVC COMPLETE CODE BIND"`) — the index key.
    pub number: String,
    /// The publication year.
    pub year: Option<String>,
    /// The reaffirmation marker, `R` + the year (`R2020`).
    pub reaffirmation: Option<String>,
    /// The translation marker (`SPANISH`).
    pub language: Option<String>,
    /// The CSA dual-published number.
    pub csa_number: Option<String>,
    /// The draft year (`20XX` / `202X` / `2ddX`).
    pub draft_year: Option<String>,
    /// The bracketed revision note (brackets included).
    pub revision_note: Option<String>,
    /// The parenthesised revision (parentheses included).
    pub parenthetical_revision: Option<String>,
    /// The `Handbook` flag (identity-bearing: it serializes and reaches
    /// the URN as the `handbook` type segment).
    pub handbook: bool,
    /// The PTC suffix (`TW`, `PM`).
    pub ptc_suffix: Option<String>,
    /// The storefront's product qualifier (`Digital`, `Hardcopy`, `KIT`).
    pub qualifier: Option<String>,
    /// A supplemental edition tail (`Addenda (06/08)`, `Supp2`, `INTERPS`,
    /// `REPORT`).
    pub addendum: Option<String>,
    /// An errata tail (`Errata (07/94)`, `w/Errata1`, `Notice (93)`).
    pub errata: Option<String>,
    /// The joint publisher of an `ISO/ASME` / `ASME/ANS` document.
    pub joint_publisher: Option<String>,
    /// The first publisher of a `CSA …/ASME …` / `API …/ASME …` document.
    pub first_publisher: Option<String>,
    /// The first publisher's code.
    pub first_code: Option<String>,
    /// The second publisher (`ASME`).
    pub second_publisher: Option<String>,
}

/// A normalized bound map: the span-wrapped capture leaves scalarized, the
/// null-valued members dropped, a top-level capture array folded.
type Tree = Map<String, Value>;

/// The Roman-numeral sections, longest first so `VIII` wins over `V`.
const ROMAN_SECTION: &str = "XIII|XII|XI|VIII|VII|VI|IV|IX|X|III|II|V|I";

/// The asme.org store prints a BPVC subdivision in words — "ASME BPVC
/// Section VIII Div. 1:2023" — where the catalogue designation is dotted
/// ("ASME BPVC.VIII.1-2023", the docidentifier relaton-data-asme records).
/// The product URL prints the same subdivision with dashes
/// ("BPVC-VIII-1"). Both normalize to the dotted spell the grammar reads
/// (the gem's `Parser.normalize_input`, pubid#916).
fn normalize_bpvc(input: &str) -> String {
    use std::sync::LazyLock;
    static VERBOSE: LazyLock<regex::Regex> = LazyLock::new(|| {
        crate::regex_cache::cached_regex(&format!(
            r"^(?P<head>ASME\s+BPVC)\s+(?i:Section)\s+(?P<section>{ROMAN_SECTION})\b(?:\s*,?\s*(?i:Division|Div\.?)\s*(?P<division>\d)\b)?"
        ))
    });
    static SUBDIVISION: LazyLock<regex::Regex> = LazyLock::new(|| {
        crate::regex_cache::cached_regex(&format!(
            r"^(?P<head>ASME\s+BPVC)[.-](?P<section>{ROMAN_SECTION})[.-](?P<division>\d)\b"
        ))
    });
    let caps = VERBOSE
        .captures(input)
        .or_else(|| SUBDIVISION.captures(input));
    let Some(caps) = caps else {
        return input.to_string();
    };
    let whole = caps.get(0).expect("the whole match");
    let head = caps.name("head").expect("head").as_str();
    let section = caps.name("section").expect("section").as_str();
    let division = caps
        .name("division")
        .map(|m| format!(".{}", m.as_str()))
        .unwrap_or_default();
    format!("{head}.{section}{division}{}", &input[whole.end()..])
}

/// The BSI catalogue's residual ASME spellings (relaton-data-bsi#2,
/// pubid-grammar#226) normalized onto a spelling the grammar reads:
///
/// - `ASME A18.1 Special Notice` -> `ASME A18.1 Notice`
/// - `ASME OMa Code Addenda (09/02)` -> `ASME OM Code Addenda (09/02)`
/// - `ASME A17.1 Interpret NO.29 2006-2007` -> `ASME A17.1 Interpret 29`
/// - `ASME B16. 9:2001` -> `ASME B16.9:2001`
/// - `ASME B56.11.6: 1992M (R00)` -> `ASME B56.11.6M:1992 (R00)`
fn normalize_input(input: &str) -> String {
    use std::sync::LazyLock;
    let string = normalize_bpvc(input);
    // The asme.org catalogue's stuck-space designation (relaton-data-asme#1,
    // pubid#1017): "STP- NU-015" -> "STP-NU-015".
    static STRAY_CODE_SPACE: LazyLock<regex::Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"\A(ASME [A-Z]{2,})-\s+([A-Z0-9])"));
    let string = STRAY_CODE_SPACE.replace(&string, "${1}-${2}").into_owned();
    static SPECIAL_NOTICE: LazyLock<regex::Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"\sSpecial Notice\z"));
    let string = SPECIAL_NOTICE.replace(&string, " Notice").into_owned();
    static OMA_CODE: LazyLock<regex::Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"\AASME OMa Code\b"));
    let string = OMA_CODE.replace(&string, "ASME OM Code").into_owned();
    static INTERPRET_NO: LazyLock<regex::Regex> = LazyLock::new(|| {
        crate::regex_cache::cached_regex(r"\bInterpret NO\.(\d+)(?:\s+\d{4}-\d{4})?\z")
    });
    let string = INTERPRET_NO.replace(&string, "Interpret ${1}").into_owned();
    static NUMBER_DOT_SPACE: LazyLock<regex::Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"(\d)\.\s+([0-9])"));
    let string = NUMBER_DOT_SPACE
        .replace_all(&string, "${1}.${2}")
        .into_owned();
    static YEAR_SPACE_METRIC: LazyLock<regex::Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"\A(ASME [A-Z0-9.]+): (\d{4})M(.*)\z"));
    YEAR_SPACE_METRIC
        .replace(&string, "${1}M:${2}${3}")
        .into_owned()
}

impl AsmeIdentifier {
    /// The artifact entry the grammar exposes.
    pub const ENTRY: &'static str = "identifier";

    /// Parse an input through the vendored artifact.
    pub fn parse(input: &str) -> Result<Self> {
        let normalized = normalize_input(input);
        let artifact = asme_artifact()?;
        let bound = artifact.parse_and_bind(Self::ENTRY, &normalized)?;
        Self::build(&bound)
    }

    /// Build the identifier off a bound hash (`Pubid::Asme::Builder#build`).
    pub fn build(bound: &Value) -> Result<Self> {
        let tree = bound_tree(bound);
        let text = |key: &str| tree.get(key).and_then(capture_str).map(str::to_string);

        // The publisher column follows the joint-publication shape.
        let (publisher, joint_publisher, first_publisher, first_code, second_publisher);
        if let Some(joint) = text("joint_publisher") {
            joint_publisher = Some(joint.clone());
            publisher = joint;
            first_publisher = None;
            first_code = None;
            second_publisher = None;
        } else if let Some(first) = text("first_publisher") {
            let second = text("second_publisher").unwrap_or_default();
            publisher = format!("{first}/{second}");
            joint_publisher = None;
            first_publisher = Some(first);
            first_code = text("first_code");
            second_publisher = Some(second);
        } else {
            publisher = "ASME".to_string();
            joint_publisher = None;
            first_publisher = None;
            first_code = None;
            second_publisher = None;
        }

        // `number` is the whole printed code: the composite BPVC designator
        // when the grammar bound one, else designator + number, else the
        // bare `number` capture of a joint-published reference.
        let number = if tree.contains_key("designator") || tree.contains_key("designator_code") {
            build_code(&tree)
        } else {
            text("number").ok_or(Error::MissingAttribute { capture: "number" })?
        };

        let reaffirmation = tree
            .get("reaffirmation")
            .and_then(|node| capture_at(node, "year").or_else(|| capture_str(node)))
            .map(|year| format!("R{year}"));

        let parenthetical_revision =
            text("ref_standard").map(|reference| match parse_revision_reference(&reference) {
                Some((kind, target)) => format!("({kind} of {target})"),
                None => format!("(Revision of {reference})"),
            });

        // The CSA portion may carry its own year ("B125.1-2012", "B44-16"):
        // the gem splits it off into the edition year (builder.rb
        // split_csa_year), so the capture lands on `csa_number` alone.
        let (csa_number, csa_year) = match text("csa_number") {
            Some(number) => split_csa_year(&number),
            None => (None, None),
        };

        // The storefront's product qualifier and its supplemental / errata
        // tails (pubid#916): the qualifier and each tail name a different
        // product of the standard, so they are identity, not spelling.
        let qualifier = text("qualifier");
        let addendum = text("addendum");
        // "NC (CODE CASES)" -> number "NC", qualifier "CODE CASES". The
        // storefront qualifier printed BEFORE the year ("ASME NC (Code
        // Cases)-2021 Supp1") is swallowed by the grammar's number; the
        // canonical identity carries it as `qualifier` ("ASME NC-2021
        // (CODE CASES) Supp1"), which the renderer prints after the year
        // (Builder#split_number_qualifier, pubid#955). No attested ASME
        // number carries a parenthesis.
        let (number, qualifier) = match qualifier {
            Some(qualifier) => (number, Some(qualifier)),
            None => match split_number_qualifier(&number) {
                Some((head, tail)) => (head, Some(tail)),
                None => (number, None),
            },
        };
        let errata = text("errata");

        Ok(Self {
            publisher,
            number,
            year: text("year").or(csa_year),
            reaffirmation,
            language: text("language").or_else(|| text("lang_suffix")),
            csa_number,
            draft_year: text("draft_year"),
            revision_note: text("revision_note").map(|note| format!("[{note}]")),
            parenthetical_revision,
            handbook: tree.contains_key("handbook"),
            ptc_suffix: text("ptc_suffix"),
            qualifier,
            addendum,
            errata,
            joint_publisher,
            first_publisher,
            first_code,
            second_publisher,
        })
    }

    /// Build from a canonical hash (`_type`-tagged attribute record).
    pub fn from_hash(hash: &Value) -> Result<Self> {
        check_type(hash, TYPE)?;
        Ok(Self {
            publisher: hash_str(hash, "publisher")?.to_string(),
            number: hash_str(hash, "number")?.to_string(),
            year: optional_hash_str(hash, "year").map(str::to_string),
            reaffirmation: optional_hash_str(hash, "reaffirmation").map(str::to_string),
            language: optional_hash_str(hash, "language").map(str::to_string),
            csa_number: optional_hash_str(hash, "csa_number").map(str::to_string),
            draft_year: optional_hash_str(hash, "draft_year").map(str::to_string),
            revision_note: optional_hash_str(hash, "revision_note").map(str::to_string),
            parenthetical_revision: optional_hash_str(hash, "parenthetical_revision")
                .map(str::to_string),
            handbook: hash
                .get("handbook")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            ptc_suffix: optional_hash_str(hash, "ptc_suffix").map(str::to_string),
            qualifier: optional_hash_str(hash, "qualifier").map(str::to_string),
            addendum: optional_hash_str(hash, "addendum").map(str::to_string),
            errata: optional_hash_str(hash, "errata").map(str::to_string),
            joint_publisher: optional_hash_str(hash, "joint_publisher").map(str::to_string),
            first_publisher: optional_hash_str(hash, "first_publisher").map(str::to_string),
            first_code: optional_hash_str(hash, "first_code").map(str::to_string),
            second_publisher: optional_hash_str(hash, "second_publisher").map(str::to_string),
        })
    }

    /// The canonical hash: `_type` first, then the mapped attributes (the
    /// `handbook` default `false` never serializes; absent optionals drop).
    pub fn to_hash(&self) -> Value {
        let mut object = Map::new();
        object.insert("_type".into(), TYPE.into());
        for (name, value) in [
            ("publisher", Some(&self.publisher)),
            ("number", Some(&self.number)),
            ("year", self.year.as_ref()),
            ("reaffirmation", self.reaffirmation.as_ref()),
            ("language", self.language.as_ref()),
            ("csa_number", self.csa_number.as_ref()),
            ("draft_year", self.draft_year.as_ref()),
            ("revision_note", self.revision_note.as_ref()),
            (
                "parenthetical_revision",
                self.parenthetical_revision.as_ref(),
            ),
            ("ptc_suffix", self.ptc_suffix.as_ref()),
            ("qualifier", self.qualifier.as_ref()),
            ("addendum", self.addendum.as_ref()),
            ("errata", self.errata.as_ref()),
            ("joint_publisher", self.joint_publisher.as_ref()),
            ("first_publisher", self.first_publisher.as_ref()),
            ("first_code", self.first_code.as_ref()),
            ("second_publisher", self.second_publisher.as_ref()),
        ] {
            if let Some(value) = value {
                object.insert(name.into(), value.clone().into());
            }
        }
        if self.handbook {
            object.insert("handbook".into(), Value::Bool(true));
        }
        Value::Object(object)
    }

    /// The canonical human representation (`Pubid::Asme::Renderer`).
    pub fn to_human(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        let printed = |number: &str| !number.is_empty();
        if let (Some(first_publisher), Some(first_code)) = (&self.first_publisher, &self.first_code)
        {
            // `CSA B44.10/ASME A17.10` or `API 579-2/ASME PTB-14`.
            parts.push(first_publisher.clone());
            parts.push(first_code.clone());
            if let Some(second) = &self.second_publisher {
                parts.push(format!("/{second}"));
            }
            if printed(&self.number) {
                parts.push(self.number.clone());
            }
        } else if let Some(joint) = &self.joint_publisher {
            // `ISO/ASME` or `ASME/ANS`.
            parts.push(joint.clone());
            if printed(&self.number) {
                parts.push(self.number.clone());
            }
        } else {
            parts.push(self.publisher.clone());
            parts.push(self.number.clone());
        }

        let mut result = parts.join(" ");
        if let Some(suffix) = &self.ptc_suffix {
            result.push_str(&format!(" {suffix}"));
        }
        if let Some(csa) = &self.csa_number {
            result.push_str(&format!("/CSA {csa}"));
        }
        if self.handbook {
            result.push_str(" Handbook");
        }
        if let Some(draft_year) = &self.draft_year {
            result.push_str(&format!("-{draft_year}"));
        } else if let Some(year) = &self.year {
            // A two-digit year is only reachable through the colon face
            // ("ASME B18.10:96(R00)"); printed after a dash it reads back as
            // a dash-joined number segment.
            let sep = if year.len() == 2 { ':' } else { '-' };
            result.push_str(&format!("{sep}{year}"));
        }
        if let Some(qualifier) = &self.qualifier {
            result.push_str(&format!(" ({qualifier})"));
        }
        if let Some(addendum) = &self.addendum {
            result.push_str(&format!(" {addendum}"));
        }
        if let Some(errata) = &self.errata {
            result.push_str(&format!(" {errata}"));
        }
        if let Some(revision) = &self.parenthetical_revision {
            result.push_str(&format!(" {revision}"));
        }
        if let Some(language) = &self.language {
            result.push_str(&format!(" ({language})"));
        }
        if let Some(reaffirmation) = &self.reaffirmation {
            result.push_str(&format!(" ({reaffirmation})"));
        }
        if let Some(note) = &self.revision_note {
            result.push_str(&format!(" {note}"));
        }

        // The renderer normalizes em/en dashes to the plain dash.
        result.replace(['\u{2013}', '\u{2014}'], "-")
    }

    /// The `urn:asme:…` URN (`Pubid::Asme::UrnGenerator`): the special
    /// type segment (`handbook` > `ptc` > `csa`) leads, then the publisher,
    /// the code, the year, and the identity markers in the generator's
    /// order.
    pub fn to_urn(&self) -> String {
        let special_type = if self.handbook {
            Some("handbook")
        } else if self.ptc_suffix.is_some() {
            Some("ptc")
        } else if self.csa_number.is_some() {
            Some("csa")
        } else {
            None
        };

        let mut parts = vec!["urn".to_string(), "asme".to_string()];
        if let Some(special_type) = special_type {
            parts.push(special_type.to_string());
        }
        parts.push(self.publisher.to_lowercase());
        parts.push(self.number.clone());
        if let Some(draft_year) = &self.draft_year {
            parts.push(draft_year.clone());
        } else if let Some(year) = &self.year {
            parts.push(year.clone());
        }
        if special_type != Some("ptc") {
            if let Some(suffix) = &self.ptc_suffix {
                parts.push(format!("ptc-suffix.{suffix}"));
            }
        }
        if special_type != Some("csa") {
            if let Some(csa) = &self.csa_number {
                parts.push(format!("csa.{csa}"));
            }
        }
        if let Some(first_publisher) = &self.first_publisher {
            parts.push(format!("pub1.{}", first_publisher.to_lowercase()));
        }
        if let Some(first_code) = &self.first_code {
            parts.push(format!("code1.{first_code}"));
        }
        if let Some(second_publisher) = &self.second_publisher {
            parts.push(format!("pub2.{}", second_publisher.to_lowercase()));
        }
        if let Some(joint) = &self.joint_publisher {
            parts.push(format!("joint.{}", joint.to_lowercase()));
        }
        if let Some(language) = &self.language {
            parts.push(language.to_lowercase());
        }
        if let Some(reaffirmation) = &self.reaffirmation {
            parts.push(format!("reaff.{reaffirmation}"));
        }
        if let Some(note) = &self.revision_note {
            parts.push(format!("revnote.{note}"));
        }
        if let Some(revision) = &self.parenthetical_revision {
            parts.push(format!("prev.{revision}"));
        }
        parts.join(":")
    }
}

/// The `(Proposed revision|Revision) of <target>` split of a parenthetical
/// revision; `None` when the captured reference is not that shape (the
/// builder then prints the generic `Revision of` wording).
///
/// The artifact's `parenthetical_revision` rule consumes the wording
/// without binding it (`ref_standard` is the target alone), so on the
/// parse path the reference always arrives bare and the generic wording
/// prints — the fold the corpus's `_normalization.yaml` attests
/// (`… (Proposed revision of ASME B30.1-2020)` →
/// `… (Revision of ASME B30.1-2020)`). The split is the reference
/// builder's own shape (`builder.rb`'s `/^(Proposed revision|Revision)
/// of (.+)$/`), kept so a bound map that does carry the wording renders
/// it.
fn parse_revision_reference(reference: &str) -> Option<(&'static str, &str)> {
    for kind in ["Proposed revision", "Revision"] {
        if let Some(rest) = reference
            .strip_prefix(kind)
            .and_then(|rest| rest.strip_prefix(" of "))
        {
            if !rest.is_empty() {
                return Some((kind, rest));
            }
        }
    }
    None
}

/// "B45.2-2018" -> ("B45.2", "2018"); "B44-16" -> ("B44", "16");
/// "B45.15-11:2011" -> ("B45.15-11", "2011"); a designation with no year at
/// all comes back unchanged (the gem's `Builder#split_csa_year`).
fn split_csa_year(number: &str) -> (Option<String>, Option<String>) {
    let trimmed = number.trim_end();
    let digits = trimmed
        .chars()
        .rev()
        .take_while(|c| c.is_ascii_digit())
        .count();
    if digits != 2 && digits != 4 {
        return (Some(trimmed.to_string()), None);
    }
    let head = trimmed[..trimmed.len() - digits].trim_end();
    if let Some(stripped) = head.strip_suffix(['-', ':']) {
        let stripped = stripped.trim_end();
        if !stripped.is_empty() {
            return (
                Some(stripped.to_string()),
                Some(trimmed[trimmed.len() - digits..].to_string()),
            );
        }
    }
    (Some(trimmed.to_string()), None)
}

/// The BPVC composite code (`Pubid::Asme::Builder#build_code`): the whole
/// printed code off the `designator_code` raw tree, else the plain
/// designator followed by the number.
fn build_code(tree: &Tree) -> String {
    if let Some(designator_code) = tree.get("designator_code") {
        if let Some(bpvc_code) = designator_code.get("bpvc_code") {
            return bpvc_code_string(bpvc_code);
        }
    }

    let designator = tree
        .get("designator")
        .and_then(capture_str)
        .unwrap_or_default();
    // The spaced spelling of the verification-and-validation series
    // normalizes to the ampersand form.
    let designator = if designator == "V V" {
        "V&V"
    } else {
        designator
    };
    // The code-case binders and the PVHO programme print their designator
    // in either case ("ASME NUC CODE CASES:2019" / "ASME NUC Code
    // Cases:2019", "ASME PVHO-1:2007" / "ASME PvHO-1:2007"): one canonical
    // spelling keeps the two faces of one document one record — and one
    // filename (Builder#build_code).
    let designator = if designator.eq_ignore_ascii_case("PvHO")
        || designator.to_lowercase().contains("code cases")
    {
        designator.to_uppercase()
    } else {
        designator.to_string()
    };
    let number = tree.get("number").and_then(capture_str).unwrap_or_default();
    format!("{designator}{number}")
}

/// `Builder#split_number_qualifier`: "NC (CODE CASES)" -> number "NC",
/// qualifier "CODE CASES". The storefront qualifier printed BEFORE the year
/// ("ASME NC (Code Cases)-2021 Supp1") is swallowed by the grammar's
/// number; the canonical identity carries it as `qualifier` ("ASME NC-2021
/// (CODE CASES) Supp1"), which the renderer prints after the year
/// (pubid#955). No attested ASME number carries a parenthesis.
fn split_number_qualifier(number: &str) -> Option<(String, String)> {
    let open = number.rfind('(')?;
    let rest = &number[open + 1..];
    let close = rest.find(')')?;
    // The group must close the string and carry no nested parenthesis;
    // the head must be non-empty and non-empty up to the space before "(".
    if close + 1 != rest.len() || rest[..close].contains(['(', ')']) {
        return None;
    }
    let head = number[..open].trim_end();
    if head.is_empty() {
        return None;
    }
    Some((head.to_string(), rest[..close].to_string()))
}

/// The `bpvc_code` subtree → the printed BPVC code.
fn bpvc_code_string(bpvc_code: &Value) -> String {
    if let Some(special) = bpvc_code.get("special") {
        // The captured face carries its own leading space (" COMPLETE CODE" /
        // " COMPLETE CODE BIND") and IS the designation.
        return format!("BPVC{}", capture_str(special).unwrap_or_default());
    }
    let subdivision = bpvc_code.get("subdivision");

    // `BPVC.SSC.XI.II.V.IX`. The sections sit under `ssc_code`; a bare
    // `BPVC.SSC.` (the catalogue's series identity) parses with no inner
    // capture, so `ssc_code` is the matched text itself.
    if let Some(ssc_code) = subdivision.and_then(|node| node.get("ssc_code")) {
        let sections = capture_at(ssc_code, "ssc_sections").unwrap_or_default();
        if sections.is_empty() {
            return "BPVC.SSC.".to_string();
        }
        return format!("BPVC.SSC.{sections}");
    }

    // `BPVC.CC.BPV` / `BPVC.CC.NC.XI` (the dotted case code).
    if let Some(case_code) = subdivision.and_then(|node| node.get("case_code")) {
        let case_code = capture_str(case_code).unwrap_or_default();
        let case_sub = subdivision
            .and_then(|node| node.get("case_sub"))
            .and_then(capture_str)
            .unwrap_or_default();
        if case_sub.is_empty() {
            return format!("BPVC.CC.{case_code}");
        }
        return format!("BPVC.CC.{case_code}.{case_sub}");
    }

    // `BPVC-CC-BPV` (the dash notation — the 2019 code-case supplements).
    if let Some(case_code) = bpvc_code.get("case_code") {
        return format!("BPVC-CC-{}", capture_str(case_code).unwrap_or_default());
    }

    // The standard subdivision: `BPVC.III.1.NB`, `BPVC.VIII.1_ES`.
    if let Some(subdivision) = subdivision {
        let mut parts: Vec<&str> = Vec::new();
        for key in ["section", "subsection", "sub_subsection"] {
            if let Some(part) = capture_at(subdivision, key) {
                if !part.is_empty() {
                    parts.push(part);
                }
            }
        }
        let lang_suffix = capture_at(subdivision, "lang_suffix").unwrap_or_default();
        let mut designator = format!("BPVC.{}", parts.join("."));
        if !lang_suffix.is_empty() {
            designator.push_str(&format!("_{lang_suffix}"));
        }
        return designator;
    }

    "BPVC".to_string()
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

/// A member's capture text.
fn capture_at<'a>(node: &'a Value, key: &str) -> Option<&'a str> {
    node.get(key).and_then(capture_str)
}

#[cfg(test)]
mod tests {
    use super::AsmeIdentifier;

    #[test]
    fn a_plain_standard_keeps_the_whole_code_as_the_number() {
        let id = AsmeIdentifier::parse("ASME B16.5-2020").expect("parse");
        assert_eq!(id.publisher, "ASME");
        assert_eq!(id.number, "B16.5");
        assert_eq!(id.year.as_deref(), Some("2020"));
        assert_eq!(id.to_human(), "ASME B16.5-2020");
        assert_eq!(id.to_urn(), "urn:asme:asme:B16.5:2020");
    }

    #[test]
    fn the_dash_branch_yields_the_number_and_keeps_the_trailing_year_out() {
        // `BTH-1-2020` is `BTH-1` published 2020, not `BTH` numbered
        // `-1-2020`; the `trailing_year` guard refuses the dash branch for
        // a draft or 4-digit year with no further code character.
        let id = AsmeIdentifier::parse("ASME BTH-1-2020").expect("parse");
        assert_eq!(id.number, "BTH-1");
        assert_eq!(id.year.as_deref(), Some("2020"));
        assert_eq!(id.to_human(), "ASME BTH-1-2020");
        // A designator with no number at all (`ASME PASE-2012`) keeps the
        // year it printed.
        let pase = AsmeIdentifier::parse("ASME PASE-2012").expect("parse");
        assert_eq!(pase.number, "PASE");
        assert_eq!(pase.year.as_deref(), Some("2012"));
    }

    #[test]
    fn the_bpvc_family_renders_as_it_was_written() {
        for (input, number, urn) in [
            (
                "ASME BPVC COMPLETE CODE BIND-2023",
                "BPVC COMPLETE CODE BIND",
                "urn:asme:asme:BPVC COMPLETE CODE BIND:2023",
            ),
            (
                "ASME BPVC.CC.BPV-2023",
                "BPVC.CC.BPV",
                "urn:asme:asme:BPVC.CC.BPV:2023",
            ),
            (
                "ASME BPVC.CC.NC.XI-2023",
                "BPVC.CC.NC.XI",
                "urn:asme:asme:BPVC.CC.NC.XI:2023",
            ),
            (
                "ASME BPVC-CC-BPV-2019",
                "BPVC-CC-BPV",
                "urn:asme:asme:BPVC-CC-BPV:2019",
            ),
            (
                "ASME BPVC.SSC.XI.II.V.IX-2023",
                "BPVC.SSC.XI.II.V.IX",
                "urn:asme:asme:BPVC.SSC.XI.II.V.IX:2023",
            ),
            (
                "ASME BPVC.SSC.-2023",
                "BPVC.SSC.",
                "urn:asme:asme:BPVC.SSC.:2023",
            ),
            (
                "ASME BPVC.II.D.C-2021",
                "BPVC.II.D.C",
                "urn:asme:asme:BPVC.II.D.C:2021",
            ),
            (
                "ASME BPVC.VIII.1_ES-2013",
                "BPVC.VIII.1_ES",
                "urn:asme:asme:BPVC.VIII.1_ES:2013",
            ),
        ] {
            let id = AsmeIdentifier::parse(input).expect(input);
            assert_eq!(id.number, number, "{input}");
            assert_eq!(id.to_human(), input, "{input}");
            assert_eq!(id.to_urn(), urn, "{input}");
        }
    }

    #[test]
    fn the_dotted_and_dash_bpvc_case_codes_are_two_documents() {
        let dotted = AsmeIdentifier::parse("ASME BPVC.CC.BPV-2019").expect("parse");
        let dashed = AsmeIdentifier::parse("ASME BPVC-CC-BPV-2019").expect("parse");
        assert_ne!(dotted, dashed);
        assert_eq!(dotted.to_hash()["number"], "BPVC.CC.BPV");
        assert_eq!(dashed.to_hash()["number"], "BPVC-CC-BPV");
    }

    #[test]
    fn the_ptc_space_separated_number_joins_the_designator() {
        let id = AsmeIdentifier::parse("ASME PTC 19.3 TW-2010").expect("parse");
        assert_eq!(id.number, "PTC19.3");
        assert_eq!(id.ptc_suffix.as_deref(), Some("TW"));
        assert_eq!(id.to_human(), "ASME PTC19.3 TW-2010");
        // A present `ptc_suffix` makes the URN's type segment `ptc`, which
        // then absorbs the suffix itself.
        assert_eq!(id.to_urn(), "urn:asme:ptc:asme:PTC19.3:2010");
        let tr = AsmeIdentifier::parse("ASME TR A17.1-8.4-2013").expect("parse");
        assert_eq!(tr.number, "TRA17.1-8.4");
        assert_eq!(tr.to_human(), "ASME TRA17.1-8.4-2013");
    }

    #[test]
    fn the_spaced_verification_series_normalizes_to_the_ampersand() {
        let id = AsmeIdentifier::parse("ASME V V 10-2019").expect("parse");
        assert_eq!(id.number, "V&V10");
        assert_eq!(id.to_human(), "ASME V&V10-2019");
        assert_eq!(id.to_urn(), "urn:asme:asme:V&V10:2019");
    }

    #[test]
    fn the_handbook_flag_and_the_csa_number_reach_the_urn_type_segment() {
        let handbook = AsmeIdentifier::parse("ASME A17.1/CSA B44 Handbook-2019").expect("parse");
        assert!(handbook.handbook);
        assert_eq!(handbook.csa_number.as_deref(), Some("B44"));
        assert_eq!(
            handbook.to_hash()["handbook"],
            serde_json::Value::Bool(true)
        );
        assert_eq!(
            handbook.to_urn(),
            "urn:asme:handbook:asme:A17.1:2019:csa.B44"
        );
        let plain = AsmeIdentifier::parse("ASME A112.18.1/CSA B125.1-2012").expect("parse");
        assert!(!plain.handbook);
        assert!(plain.to_hash().get("handbook").is_none());
        assert_eq!(plain.to_urn(), "urn:asme:csa:asme:A112.18.1:2012");
    }

    #[test]
    fn the_joint_publications_carry_their_own_publisher_column() {
        let iso = AsmeIdentifier::parse("ISO/ASME 14414-2015").expect("parse");
        assert_eq!(iso.publisher, "ISO/ASME");
        assert_eq!(iso.joint_publisher.as_deref(), Some("ISO/ASME"));
        assert_eq!(iso.number, "14414");
        assert_eq!(iso.to_urn(), "urn:asme:iso/asme:14414:2015:joint.iso/asme");

        let ans = AsmeIdentifier::parse("ASME/ANS RA-S-1.1-2022").expect("parse");
        assert_eq!(ans.number, "RA-S-1.1");
        assert_eq!(
            ans.to_urn(),
            "urn:asme:asme/ans:RA-S-1.1:2022:joint.asme/ans"
        );

        let api = AsmeIdentifier::parse("API 579-2 /ASME PTB-14-2009").expect("parse");
        assert_eq!(api.publisher, "API/ASME");
        assert_eq!(api.first_code.as_deref(), Some("579-2"));
        assert_eq!(api.number, "PTB-14");
        assert_eq!(
            api.to_urn(),
            "urn:asme:api/asme:PTB-14:2009:pub1.api:code1.579-2:pub2.asme"
        );

        let csa = AsmeIdentifier::parse("CSA B44.10 /ASME A17.10-2024").expect("parse");
        assert_eq!(csa.number, "A17.10");
        assert_eq!(
            csa.to_urn(),
            "urn:asme:csa/asme:A17.10:2024:pub1.csa:code1.B44.10:pub2.asme"
        );
    }

    #[test]
    fn the_draft_year_the_revision_notes_and_the_language_reach_the_urn() {
        let draft =
            AsmeIdentifier::parse("ASME B30.3-20XX (Revision of ASME B30.1-2020)").expect("parse");
        assert_eq!(draft.draft_year.as_deref(), Some("20XX"));
        assert!(draft.year.is_none());
        assert_eq!(
            draft.parenthetical_revision.as_deref(),
            Some("(Revision of ASME B30.1-2020)")
        );
        assert_eq!(
            draft.to_urn(),
            "urn:asme:asme:B30.3:20XX:prev.(Revision of ASME B30.1-2020)"
        );
        // The `Proposed revision of` wording folds to `Revision of`: the
        // grammar consumes it unbound, so the reference arrives bare. The
        // corpus attests the same fold (its `_normalization.yaml` carries
        // this exact alias pair).
        let proposed =
            AsmeIdentifier::parse("ASME B30.3-20XX (Proposed revision of ASME B30.1-2020)")
                .expect("parse");
        assert_eq!(
            proposed.parenthetical_revision.as_deref(),
            Some("(Revision of ASME B30.1-2020)")
        );

        let note = AsmeIdentifier::parse(
            "ASME B18.3-20XX [Draft Proposed Revision of ASME B18.3-2012 (R2017)]",
        )
        .expect("parse");
        assert_eq!(
            note.revision_note.as_deref(),
            Some("[Draft Proposed Revision of ASME B18.3-2012 (R2017)]")
        );

        let spanish = AsmeIdentifier::parse("ASME B31.8-2016 (SPANISH)").expect("parse");
        assert_eq!(spanish.language.as_deref(), Some("SPANISH"));
        assert_eq!(spanish.to_urn(), "urn:asme:asme:B31.8:2016:spanish");
    }

    #[test]
    fn the_reaffirmation_rides_after_the_year() {
        let id = AsmeIdentifier::parse("ASME B18.3-2018 (R2020)").expect("parse");
        assert_eq!(id.reaffirmation.as_deref(), Some("R2020"));
        assert_eq!(id.to_human(), "ASME B18.3-2018 (R2020)");
        assert_eq!(id.to_urn(), "urn:asme:asme:B18.3:2018:reaff.R2020");
    }

    #[test]
    fn the_renderer_normalizes_en_and_em_dashes() {
        let id =
            AsmeIdentifier::parse("ASME PCC-1\u{2013}20XX (Revision of ASME PCC-1\u{2013}2022)")
                .expect("parse");
        assert_eq!(
            id.to_human(),
            "ASME PCC-1-20XX (Revision of ASME PCC-1-2022)"
        );
    }

    #[test]
    fn round_trips_through_the_hash() {
        for input in [
            "ASME B16.5-2020",
            "ASME BPVC.CC.NC.XI-2023",
            "ASME A17.1/CSA B44 Handbook-2019",
            "API 579-2 /ASME PTB-14-2009",
            "ASME B18.3-2018 (R2020)",
            "ASME PTC19.3 TW-2010",
        ] {
            let id = AsmeIdentifier::parse(input).expect(input);
            let rebuilt = AsmeIdentifier::from_hash(&id.to_hash()).expect(input);
            assert_eq!(rebuilt, id, "{input}");
            assert_eq!(rebuilt.to_hash(), id.to_hash(), "{input}");
        }
    }

    #[test]
    fn rejects_what_the_grammar_rejects() {
        for input in ["nonsense", "ASME", "ISO 9001:2015", "IEEE Std 802.3-2022"] {
            assert!(
                AsmeIdentifier::parse(input).is_err(),
                "{input} unexpectedly parsed"
            );
        }
    }

    #[test]
    fn the_storefront_qualifier_splits_out_of_the_number() {
        // "ASME NC (Code Cases)-2021 Supp1" prints the qualifier BEFORE the
        // year; the canonical identity carries it as `qualifier` and prints
        // it after the year (Builder#split_number_qualifier, pubid#955).
        let code_cases =
            AsmeIdentifier::parse("ASME NC (Code Cases)-2021 Supp1").expect("code cases alias");
        assert_eq!(code_cases.number, "NC");
        assert_eq!(code_cases.qualifier.as_deref(), Some("CODE CASES"));
        assert_eq!(code_cases.addendum.as_deref(), Some("Supp1"));
        assert_eq!(code_cases.to_human(), "ASME NC-2021 (CODE CASES) Supp1");

        // The qualifier the grammar bound directly stays as printed.
        let canonical =
            AsmeIdentifier::parse("ASME NC-2021 (CODE CASES) Supp1").expect("canonical");
        assert_eq!(canonical.to_hash(), code_cases.to_hash());

        // The code-case binders and PVHO print their designator in either
        // case; one canonical spelling (Builder#build_code, pubid#947).
        let nuc = AsmeIdentifier::parse("ASME NUC Code Cases-2019").expect("nuc code cases");
        assert_eq!(nuc.number, "NUC CODE CASES");
        assert_eq!(nuc.to_human(), "ASME NUC CODE CASES-2019");
        let pvho = AsmeIdentifier::parse("ASME PvHO-1:2007").expect("pvho");
        assert_eq!(pvho.number, "PVHO-1");
        assert_eq!(pvho.to_human(), "ASME PVHO-1-2007");
    }

    #[test]
    fn a_bound_reference_that_carries_the_wording_keeps_its_kind() {
        // `builder.rb`'s `/^(Proposed revision|Revision) of (.+)$/` split:
        // both wordings resolve to their own kind, and anything else is
        // left for the generic `Revision of` wording.
        let split = super::parse_revision_reference;
        assert_eq!(
            split("Proposed revision of ASME B30.1-2020"),
            Some(("Proposed revision", "ASME B30.1-2020"))
        );
        assert_eq!(
            split("Revision of ASME B30.1-2020"),
            Some(("Revision", "ASME B30.1-2020"))
        );
        assert_eq!(split("ASME B30.1-2020"), None);
        assert_eq!(split("Revision of "), None);
        assert_eq!(split(""), None);
    }

    #[test]
    fn the_bpvc_verbose_and_dash_subdivisions_normalize_to_the_dotted_designation() {
        // The asme.org store's verbose spelling and the product URL's dash
        // form both carry the catalogue designation (pubid#916).
        for input in [
            "ASME BPVC Section VIII Div. 1:2023",
            "ASME BPVC Section VIII, Division 1:2023",
            "ASME BPVC-VIII-1:2023",
            "ASME BPVC.VIII-1:2023",
            "ASME BPVC-VIII.1:2023",
        ] {
            let id = AsmeIdentifier::parse(input).expect(input);
            assert_eq!(id.number, "BPVC.VIII.1", "{input}");
            assert_eq!(id.year.as_deref(), Some("2023"), "{input}");
            assert_eq!(id.to_human(), "ASME BPVC.VIII.1-2023", "{input}");
            assert_eq!(id.to_urn(), "urn:asme:asme:BPVC.VIII.1:2023", "{input}");
        }
        // The division is a single digit at a word boundary (a year glued
        // to the section is not one), and subdivisions beyond the
        // section/division pair keep their spelling.
        for input in [
            "ASME BPVC.I-2021",
            "ASME BPVC.III.1.NB-2023",
            "ASME BPVC-CC-BPV-2019",
        ] {
            let id = AsmeIdentifier::parse(input).expect(input);
            assert_eq!(id.to_human(), input, "{input}");
        }
    }

    #[test]
    fn the_catalogue_tranche_d_spellings_parse() {
        for (input, human) in [
            ("ASME A18.1 Special Notice", "ASME A18.1 Notice"),
            (
                "ASME OMa Code Addenda (09/02)",
                "ASME OMCode Addenda (09/02)",
            ),
            ("ASME B56.11.6: 1992M (R00)", "ASME B56.11.6M-1992 (R00)"),
            (
                "ASME A17.1 Interpret NO.29 2006-2007",
                "ASME A17.1 Interpret 29",
            ),
            ("ASME B16. 9:2001", "ASME B16.9-2001"),
            (
                "ASME RA-Sc:2007(Addenda to RA-S:2002)",
                "ASME RA-Sc-2007 (Addenda to RA-S:2002)",
            ),
        ] {
            let id = crate::asme::AsmeIdentifier::parse(input)
                .unwrap_or_else(|err| panic!("{input}: {err}"));
            assert_eq!(id.to_human(), human, "{input}");
            let reparsed = crate::asme::AsmeIdentifier::parse(human).expect("re-parse");
            assert_eq!(reparsed.to_hash(), id.to_hash(), "{input}");
        }
    }

    #[test]
    fn the_catalogue_stuck_space_stp_nu_designation_folds() {
        let catalogue =
            crate::asme::AsmeIdentifier::parse("ASME STP-NU-015-2008").expect("catalogue");
        assert_eq!(
            super::normalize_input("ASME STP- NU-015-2008"),
            "ASME STP-NU-015-2008"
        );
        let id = crate::asme::AsmeIdentifier::parse("ASME STP- NU-015-2008").expect("parse");
        assert_eq!(id.number, "STP-NU-015");
        assert_eq!(id.year.as_deref(), Some("2008"));
        assert_eq!(id.to_human(), "ASME STP-NU-015-2008");
        assert_eq!(id.to_hash(), catalogue.to_hash());
        assert_eq!(id.to_urn(), catalogue.to_urn());
        let reparsed = crate::asme::AsmeIdentifier::parse(&id.to_human()).expect("re-parse");
        assert_eq!(reparsed.to_hash(), id.to_hash());
        let from_hash = crate::asme::AsmeIdentifier::from_hash(&id.to_hash()).expect("from_hash");
        assert_eq!(from_hash.to_hash(), id.to_hash());
        for untouched in [
            "ASME STP-PT-096-1 - 2024",
            "ASME B18-6-3:2003",
            "ASME BTH -1:2014",
            "ASME RA-Sc:2007(Addenda to RA-S:2002)",
        ] {
            assert_eq!(super::normalize_input(untouched), untouched, "{untouched}");
        }
    }
}
