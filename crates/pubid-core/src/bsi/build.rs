//! The bsi builder: the bound artifact wire → [`BsiIdentifier`] (the gem's
//! `builder.rb` cast, the pubid-ts `src/flavors/bsi/implementation.ts`
//! delta as its line-for-line template), plus the Ruby-side `preparse`
//! folds the grammar does not model (pubid#912 Tranche A).

use regex::Regex;
use serde_json::{Map, Value};
use std::sync::OnceLock;

use super::{default_stage, locate_stage, BsiBase, BsiIdentifier, BsiKind, BsiKind::*};
use crate::error::{Error, Result};
use crate::relation::{EqualityIgnored, Relation};

/// A flattened bound subtree.
pub(super) type Tree = Map<String, Value>;

/// What the builder yields: a BSI identifier, or — for a bare adopted
/// string (no BSI publisher, type, national annex, Flex type or stage) —
/// the adopted identifier itself, another flavor's, which the reference
/// returns as-is (`builder.rb#build_adopted_identifier`: `return
/// adopted_id if is_bare && adopted_id`). The flavor's parse entry hands
/// that back to the fleet dispatch.
pub(super) enum BsiBuilt {
    Bsi(BsiIdentifier),
    Adopted(crate::conformance::Identifier),
}

/// The base of a wrapper: the nested build, with a bare adopted base kept
/// as the adopted identifier itself (the reference's `base: adopted_id`).
fn build_base(data: &Tree) -> Result<Box<BsiBase>> {
    match build_tree(data)? {
        BsiBuilt::Bsi(base) => Ok(Box::new(BsiBase::Bsi(Box::new(base)))),
        BsiBuilt::Adopted(adopted) => Ok(Box::new(BsiBase::Foreign(Box::new(adopted)))),
    }
}

/// A built set member: the Set carries BSI identifiers, so a bare adopted
/// member (unreachable through the grammar — a member string carries its
/// publisher) stays behind the adopted wrapper, the one BSI shape that
/// holds a foreign identifier.
fn set_member(built: BsiBuilt) -> BsiIdentifier {
    match built {
        BsiBuilt::Bsi(identifier) => identifier,
        BsiBuilt::Adopted(adopted) => BsiIdentifier::from_foreign(adopted),
    }
}

// ---------------------------------------------------------------------------
// The preparse folds (Pubid::Bsi::Identifier.preparse)
// ---------------------------------------------------------------------------

/// The series tokens BSI cites with its `BSI` publisher prefix in front
/// (`BSI PAS 2031:2019`); `BS` is never PRINTED with the prefix by BSI
/// itself, but external references do cite the British Standard series
/// as `BSI BS 5950` (pubid#644), so the prefixed spelling is accepted on
/// parse and normalizes to the canonical `BS 5950`.
const STRIPPABLE_SERIES: [&str; 5] = ["PAS", "PD", "DD", "BIP", "BS"];

/// `BSI PAS 2031:2019` is the external spelling of `PAS 2031:2019`; the
/// prefix is not part of the identity, so it is dropped before the baked
/// grammar runs.
fn strip_bsi_prefix(input: &str) -> String {
    let Some(rest) = input.strip_prefix("BSI") else {
        return input.to_string();
    };
    let trimmed = rest.trim_start();
    if trimmed.len() == rest.len() {
        return input.to_string();
    }
    for series in STRIPPABLE_SERIES {
        if let Some(after) = trimmed.strip_prefix(series) {
            // `\b`: the series token ends at a non-word character (or the end).
            let boundary = after
                .chars()
                .next()
                .is_none_or(|c| !(c.is_alphanumeric() || c == '_'));
            if boundary {
                // The lookahead does not consume the series token: only the
                // `BSI ` prefix is dropped (`BSI PAS 2031:2019` ->
                // `PAS 2031:2019`, `BSI BS 5950` -> `BS 5950`).
                return trimmed.to_string();
            }
        }
    }
    input.to_string()
}

/// The curated BSI catalogue exceptions (`Pubid::Bsi::SingleIdentifier::
/// CATALOGUE_EXCEPTIONS`, pubid#912 Tranches D/E + the three graduated
/// product-form rows): exact printed catalogue ids mapped to the base
/// designation the baked grammar reads.
pub(super) const CATALOGUE_EXCEPTIONS: &[(&str, &str)] = &[
    ("ITS MF- BS 15000:2000", "BS 15000:2000"),
    (
        "SET of 188 - BS EN 1991-1-2:2002 & NA",
        "BS EN 1991-1-2:2002",
    ),
    (
        "BS EN 1053:1996 (BS 2782-11:METHOD 1112B:1996)",
        "BS EN 1053:1996",
    ),
    ("BS EN ISO 8501-1:Supplement:2001", "BS EN ISO 8501-1:2001"),
    ("BS EN 1794-2:2003 v1", "BS EN 1794-2:2003"),
    ("BS ISO/IEC 14478-2:1998 v2", "BS ISO/IEC 14478-2:1998"),
    ("BS EN 17549-2:2023 (CD-ROM)", "BS EN 17549-2:2023"),
    (
        "BS ISO/IEC TR14496-9:2004 (CD-ROM)",
        "BS ISO/IEC TR14496-9:2004",
    ),
    (
        "BS EN 61000-3-3:2013+A2:2021 SET",
        "BS EN 61000-3-3:2013+A2:2021",
    ),
    (
        "BS EN ISO 19650-2:2018 & Revised NA",
        "BS EN ISO 19650-2:2018",
    ),
    ("PAS 78:2005 CD ROM Format", "PAS 78:2005"),
    ("BS AU 140/1 1967 BS AU 48 1965", "BS AU 140-1:1967"),
    (
        "BS ISO/IEC 27001:2005/BS 7799-2:2005",
        "BS ISO/IEC 27001:2005",
    ),
    ("ASIS/BSI BCM.01:2010", "BS BCM.01:2010"),
    ("Advanced Access ISO/IEC 20000-1", "ISO/IEC 20000-1"),
    ("BS 1339-2:2009 (CD-ROM)", "BS 1339-2:2009"),
    (
        "BS 25999-1:2006 (Spanish) (Paperback)",
        "BS 25999-1:2006 (Spanish)",
    ),
    ("BS 25999-1:2006 (USA Edition)", "BS 25999-1:2006"),
    (
        "BS 25999-2:2007 (Spanish) (Paperback)",
        "BS 25999-2:2007 (Spanish)",
    ),
    ("BS 25999-2:2007 (USA Edition)", "BS 25999-2:2007"),
    ("BS 5261C:2005 (Pack of 10)", "BS 5261C:2005"),
    ("BS 5261C:2005 (Pack of 100 laminated)", "BS 5261C:2005"),
    ("BS 5261C:2005 (Pack of 20)", "BS 5261C:2005"),
    ("BS 5261C:2005 (Pack of 50)", "BS 5261C:2005"),
    ("BS 5983-6:1983 (AS ISO 6811:1983)", "BS 5983-6:1983"),
    ("BS 6068-5.24:1999 (AS ISO 14669:1999)", "BS 6068-5.24:1999"),
    ("BS 7000-6:2005 (large print version)", "BS 7000-6:2005"),
    ("BS 7255:2001 (UPDATED POCKET BOOK A6)", "BS 7255:2001"),
    ("BS 7255:2001 (pocket book a6)", "BS 7255:2001"),
    ("BS 7799 User Desktop Version (A5 PK5)", "BS 7799"),
    ("BS 8541-2:2011 (CD-ROM)", "BS 8541-2:2011"),
    (
        "BS EN 50341 Parts 1-3:2001 (CD-ROM)",
        "BS EN 50341-1-3:2001",
    ),
    ("BS EN 50361:2001 (CAD files)", "BS EN 50361:2001"),
    ("BS EN 60118-6:1999 (Edition 2)", "BS EN 60118-6:1999"),
    ("BS EN 61158-6:2004 (CD-ROM)", "BS EN 61158-6:2004"),
    (
        "BS EN 61850-7-3:2011+A1:2020 (CD-ROM)",
        "BS EN 61850-7-3:2011+A1:2020",
    ),
    (
        "BS EN 61850-7-4:2010+A1:2020 (CD-ROM)",
        "BS EN 61850-7-4:2010+A1:2020",
    ),
    ("BS EN ISO 13628-4:2010 (CD-ROM)", "BS EN ISO 13628-4:2010"),
    ("BS EN ISO 15223-1:2016 (CD-ROM)", "BS EN ISO 15223-1:2016"),
    (
        "BS EN ISO 15223-1:2021+A1:2025 (CD-ROM+PDF)",
        "BS EN ISO 15223-1:2021+A1:2025",
    ),
    (
        "BS EN ISO 19011:2002 (A5 Laminated)",
        "BS EN ISO 19011:2002",
    ),
    ("BS EN ISO 19011:2002 (A5 VERSION)", "BS EN ISO 19011:2002"),
    ("BS EN ISO 4413:2010 (CD-ROM)", "BS EN ISO 4413:2010"),
    ("BS EN ISO 5943:2006 (EDTN 1)", "BS EN ISO 5943:2006"),
    ("BS EN ISO 9001:2000 (A5 Laminated)", "BS EN ISO 9001:2000"),
    ("BS EN ISO 9001:2008 (A5 Laminated)", "BS EN ISO 9001:2008"),
    ("BS IEC 61691-1-1:2004 (CD-ROM)", "BS IEC 61691-1-1:2004"),
    ("BS IEC 61691-4:2004 (CD ROM)", "BS IEC 61691-4:2004"),
    ("BS IEC 61691-5:2004 (CD ROM)", "BS IEC 61691-5:2004"),
    ("BS ISO 12640-3:2007 (CD-ROM)", "BS ISO 12640-3:2007"),
    ("BS ISO 12640-5:2013 (CD-ROM)", "BS ISO 12640-5:2013"),
    ("BS ISO 6811:1998 (AS BS 5983-6:1983)", "BS ISO 6811:1998"),
    ("BS ISO/IEC 15948:2004 (CD-ROM)", "BS ISO/IEC 15948:2004"),
    ("BS ISO/IEC 1989:2014 (CD-ROM)", "BS ISO/IEC 1989:2014"),
    ("BS ISO/IEC 9075-9:2001 (CD-ROM)", "BS ISO/IEC 9075-9:2001"),
    (
        "BS ISO/IEC 9945 (Pts 1-4):2003 (CD-ROM)",
        "BS ISO/IEC 9945-1-4:2003",
    ),
    ("PAS 79:2007 (Hard Copy)", "PAS 79:2007"),
    ("BS 1006:B01C:LFS4:1990 - SET", "BS 1006:B01C:LFS4:1990"),
    ("BS 2059/1:1957 - SET", "BS 2059/1:1957"),
    ("BS 2059/2:1957 - SET", "BS 2059/2:1957"),
    ("BS 2059/3:1957 - SET", "BS 2059/3:1957"),
    ("BS 3999-5:1990 - SET", "BS 3999-5:1990"),
    ("BS 7671:2018+A4:2026 - SET", "BS 7671:2018+A4:2026"),
    ("BS 8895 Series - SET", "BS 8895"),
    ("BS EN 60384-20:1999 - SET", "BS EN 60384-20:1999"),
    ("BS EN 60512-11-8:1999 - SET", "BS EN 60512-11-8:1999"),
    ("BS EN 61196-3:1999 - SET", "BS EN 61196-3:1999"),
    ("BS EN ISO 15755:2000 - SET", "BS EN ISO 15755:2000"),
    ("BS ISO 15360-1:2000 - SET", "BS ISO 15360-1:2000"),
    ("BS ISO/IEC 17799 GERMAN - SET", "BS ISO/IEC 17799"),
    ("BS 308 Students Edition", "BS 308"),
    ("BS 5499 CD-ROM", "BS 5499"),
    ("BS 8800 HEALTH SAFETY ELECTRONIC BOOK", "BS 8800"),
    ("BS 8888:2002 CD-ROM", "BS 8888:2002"),
    ("BS 8888:2013 CDROM", "BS 8888:2013"),
    ("BS 8888:2017 CDROM", "BS 8888:2017"),
    ("BS EN 1794-2:2003 Version 1", "BS EN 1794-2:2003"),
    (
        "BS EN 20105-A02:1994 Grey Colour Scales",
        "BS EN 20105-A02:1994",
    ),
    ("BS EN 20105-A03:1994 Colour Scale", "BS EN 20105-A03:1994"),
    (
        "BS EN ISO 15223-1:2021+A1:2025 CD-ROM",
        "BS EN ISO 15223-1:2021+A1:2025",
    ),
    ("BS ISO 55000 Series Kit", "BS ISO 55000"),
    ("BS ISO 55000:2014 Combined IAM", "BS ISO 55000:2014"),
    (
        "BS ISO/IEC 14478-2:1998 Version 2",
        "BS ISO/IEC 14478-2:1998",
    ),
    ("BS ISO/IEC 14651:2001 CD-ROM", "BS ISO/IEC 14651:2001"),
    ("PAS 233:2021 Congolese French", "PAS 233:2021"),
    ("PAS 234:2021 Congolese French", "PAS 234:2021"),
    ("PAS 235:2022 Congolese French", "PAS 235:2022"),
    ("PAS 78:2005 Audio format", "PAS 78:2005"),
    ("PAS 78:2005 Easyread Format", "PAS 78:2005"),
    ("PAS 78:2005 Large Print", "PAS 78:2005"),
    ("PAS 78:2006 WELSH TRANSLATION", "PAS 78:2006"),
    ("PAS 9980:2022 - Digital", "PAS 9980:2022"),
    ("PAS 9980:2022 - Hardcopy", "PAS 9980:2022"),
    ("BS 5499-11:2002 (AMD 16783)", "BS 5499-11:2002"),
    ("PD ISO 22000:2018 Handbook", "PD ISO 22000:2018"),
    ("PD ISO 45001:2018 Handbook", "PD ISO 45001:2018"),
];

/// Everything Ruby does to the input before the baked grammar runs
/// (`Pubid::Bsi::Identifier.preparse`, pubid#912 Tranche A): the prefix
/// strip, then the spelling variants the grammar does not model. Each is
/// the same document printed another way, so the identity is unchanged
/// and `to_s` renders the canonical spelling.
///
/// - `Bs 434:1931`: the lower-case series spelling of `BS`
/// - `BS ENISO 14951-10:1999`: the glued `EN ISO` copublisher tokens
/// - `NA TO BS EN 1990-2:2026`: the upper-case `TO` of the national annex
/// - `BS EN 13445‐3:2021`: a typographic hyphen (U+2010–U+2013, U+2212)
/// - `BS 236 1929`: the year separated by a space, no colon
///
/// plus the adopted-body chains the catalogue prints with spaces
/// (pubid#934: `BS ISO IEC 80079-34:2020`, `BS EN IEC IEEE 60534-1:2016`),
/// which the ISO and CEN/CENELEC grammars read with the slash. The Ruby
/// builder folds those on the captured `adopted_string`; the baked
/// grammar only accepts the slashed chain, so the fold runs here, before
/// the artifact sees the string (the builder's own copies are then
/// no-ops).
pub(super) fn preparse(input: &str) -> String {
    let mut string = strip_bsi_prefix(input);
    if let Some((_, mapped)) = CATALOGUE_EXCEPTIONS
        .iter()
        .find(|(key, _)| *key == string.as_str())
    {
        return (*mapped).to_string();
    }
    string = replace_series_prefix(&string, "Bs", "BS ", |c| c.is_ascii_digit());
    string = replace_series_prefix(&string, "BS ENISO", "BS EN ISO ", |c| c.is_ascii_digit());
    static GLUED_EN: OnceLock<Regex> = OnceLock::new();
    let glued_en =
        GLUED_EN.get_or_init(|| crate::regex_cache::cached_regex(r"\bBS\s*EN\s*([0-9])"));
    string = glued_en.replacen(&string, 1, "BS EN ${1}").into_owned();
    string = replace_na_to(&string);
    string = string.replace(
        ['\u{2010}', '\u{2011}', '\u{2012}', '\u{2013}', '\u{2212}'],
        "-",
    );
    static SPACE_SEPARATED_YEAR: OnceLock<Regex> = OnceLock::new();
    let space_year = SPACE_SEPARATED_YEAR
        .get_or_init(|| crate::regex_cache::cached_regex(r"\A(BS\s+[0-9]+)\s+([0-9]{4})\z"));
    string = space_year.replace(&string, "${1}:${2}").into_owned();
    // pubid#912 Tranche C: the residual catalogue spellings the baked
    // grammar does not read, folded to the canonical spelling before the
    // artifact sees the string (mirrors the Ruby preparse and the TS
    // preprocessBsi folds).
    static AU_SECTION: OnceLock<Regex> = OnceLock::new();
    let au_section = AU_SECTION.get_or_init(|| {
        crate::regex_cache::cached_regex(
            r"\A(BS AU\s+\d+):Part\s+([0-9A-Za-z.]+):Section\s+([0-9A-Za-z.]+)(:\d{4})\z",
        )
    });
    string = au_section
        .replace(&string, "${1}-${2}-${3}${4}")
        .into_owned();
    static CP_RANGE_YEAR: OnceLock<Regex> = OnceLock::new();
    let cp_range_year = CP_RANGE_YEAR.get_or_init(|| {
        crate::regex_cache::cached_regex(r"\A(CP\s+\d+(?:-\d+)?)/(\d+(?:-\d+)?)\s+\((\d{4})\)\z")
    });
    string = cp_range_year
        .replace(&string, "${1}, ${2}:${3}")
        .into_owned();
    static ISO_PARTS_WORD: OnceLock<Regex> = OnceLock::new();
    let iso_parts_word = ISO_PARTS_WORD.get_or_init(|| {
        crate::regex_cache::cached_regex(r"\A(BS ISO/IEC\s+\d+)\s+PARTS\s+(\d+-\d+)(:\d{4})\z")
    });
    string = iso_parts_word
        .replace(&string, "${1}-${2}${3}")
        .into_owned();
    static ISO_PART_LIST: OnceLock<Regex> = OnceLock::new();
    let iso_part_list = ISO_PART_LIST.get_or_init(|| {
        crate::regex_cache::cached_regex(
            r"\A(BS ISO/IEC\s+\d+)\s+(\d+-\d+(?:,\s?\d+-\d+)+)(:\d{4})\z",
        )
    });
    string = iso_part_list
        .replace(&string, |caps: &regex::Captures| {
            let list = caps[2].replace(", ", "-").replace(',', "-");
            format!("{}-{}{}", &caps[1], list, &caps[3])
        })
        .into_owned();
    static REVISIONED_PARTS: OnceLock<Regex> = OnceLock::new();
    let revisioned_parts = REVISIONED_PARTS.get_or_init(|| {
        crate::regex_cache::cached_regex(
            r"\A(BS(?:\s+[A-Z0-9]+)?\s+\d+)\s+\((\d+R)\)\s+parts\s+([0-9A-Za-z]+)\s+and\s+([0-9A-Za-z]+)(:\d{4})\z",
        )
    });
    string = revisioned_parts
        .replace(&string, "${1}-(${2})-${3} and ${4}${5}")
        .into_owned();
    static CEN_PART_AND: OnceLock<Regex> = OnceLock::new();
    let cen_part_and = CEN_PART_AND.get_or_init(|| {
        crate::regex_cache::cached_regex(
            r"\A(BS EN(?: ISO)?\s+\d+(?:[-.]\d+)+)\s+and\s+(\d+)(:\d{4})\z",
        )
    });
    string = cen_part_and
        .replace(&string, "${1} to ${2}${3}")
        .into_owned();
    static CEN_ISSUE: OnceLock<Regex> = OnceLock::new();
    let cen_issue = CEN_ISSUE.get_or_init(|| {
        crate::regex_cache::cached_regex(r"\A(BS EN\s+\d+(?:[-.]\d+)*)/Issue\s+(\d+)(:\d{4})\z")
    });
    string = cen_issue.replace(&string, "${1}/${2}${3}").into_owned();
    static CEN_SERIES_PART: OnceLock<Regex> = OnceLock::new();
    let cen_series_part = CEN_SERIES_PART.get_or_init(|| {
        crate::regex_cache::cached_regex(r"\A(BS EN\s+\d+):(\d{4})\s+Series\s+Part\s+(\d+)-(\d+)\z")
    });
    string = cen_series_part
        .replace(&string, "${1}-${3} to ${4}:${2}")
        .into_owned();
    static PAS_CORR_DATE: OnceLock<Regex> = OnceLock::new();
    let pas_corr_date = PAS_CORR_DATE.get_or_init(|| {
        crate::regex_cache::cached_regex(
            r"\A(PAS\s+\d+(?:-\d+)*)\s+Corr\s+(\d+)\s+\((\d{2})/(\d{2})\)\z",
        )
    });
    string = pas_corr_date
        .replace(&string, "${1}:20${4}+C${2}:20${4}")
        .into_owned();
    // pubid#912 Tranche D / Tranche E folds (the same steps as the Ruby
    // preparse and the TS preprocessBsi).
    static ISO_PARTS_RANGE: OnceLock<Regex> = OnceLock::new();
    let iso_parts_range = ISO_PARTS_RANGE.get_or_init(|| {
        crate::regex_cache::cached_regex(r"\A(BS ISO/IEC\s+\d+)\s+\(Pts\s+(\d+-\d+)\)(:\d{4})\z")
    });
    string = iso_parts_range
        .replace(&string, "${1}-${2}${3}")
        .into_owned();
    static BS_EN_PARTS_RANGE: OnceLock<Regex> = OnceLock::new();
    let bs_en_parts_range = BS_EN_PARTS_RANGE.get_or_init(|| {
        crate::regex_cache::cached_regex(
            r"\A(BS EN(?:\s+ISO)?\s+\d+)\s+Parts\s+(\d+-\d+)(:\d{4})\z",
        )
    });
    string = bs_en_parts_range
        .replace(&string, "${1}-${2}${3}")
        .into_owned();
    static SET_IWA_MEMBER: OnceLock<Regex> = OnceLock::new();
    let set_iwa_member =
        SET_IWA_MEMBER.get_or_init(|| crate::regex_cache::cached_regex(r"\A(BS .+\+ )(IWA\s+)"));
    string = set_iwa_member.replace(&string, "${1}BS ${2}").into_owned();
    static METHOD_LIST: OnceLock<Regex> = OnceLock::new();
    let method_list = METHOD_LIST.get_or_init(|| {
        crate::regex_cache::cached_regex(
            r"\A(BS \d+(?:-\d+)?:Methods )([0-9A-Z]+); ([0-9A-Z]+) \[\.\.\.\](:\d{4})\z",
        )
    });
    string = method_list
        .replace(&string, "${1}${2} and ${3}${4}")
        .into_owned();
    static ELISION: OnceLock<Regex> = OnceLock::new();
    let elision =
        ELISION.get_or_init(|| crate::regex_cache::cached_regex(r"\s+\[\.\.\.\](:\d{4})\z"));
    string = elision.replace(&string, "${1}").into_owned();
    fold_adopted_chain(&string)
}

/// The space-separated copublisher chains of the adopted body
/// (`Pubid::Bsi::Builder#build_adopted_identifier`, pubid#934): the
/// `ISO IEC IEEE` and `EN IEC IEEE` families fold to the slashed chain.
/// Anchored at the adopted body — after the `BS ` / `BS/` publisher
/// token — exactly like the builder's own folds on `adopted_string`.
fn fold_adopted_chain(input: &str) -> String {
    let Some(rest) = input
        .strip_prefix("BS ")
        .or_else(|| input.strip_prefix("BS/"))
    else {
        return input.to_string();
    };
    static FOLDS: OnceLock<[Regex; 5]> = OnceLock::new();
    let folds = FOLDS.get_or_init(|| {
        [
            crate::regex_cache::cached_regex(r"\AISO\s+IEC\s+IEEE\b"),
            crate::regex_cache::cached_regex(r"\AISO/IEC\s+IEEE\b"),
            crate::regex_cache::cached_regex(r"\AISO\s+IEC\b"),
            crate::regex_cache::cached_regex(r"\AEN\s+IEC\s+IEEE\b"),
            crate::regex_cache::cached_regex(r"\AEN\s+ISP\b"),
        ]
    });
    let replacements = [
        "ISO/IEC/IEEE",
        "ISO/IEC/IEEE",
        "ISO/IEC",
        "EN IEC/IEEE",
        "EN ISO/IEC ISP",
    ];
    let mut adopted = rest.to_string();
    for (fold, replacement) in folds.iter().zip(replacements) {
        let folded = fold.replace(&adopted, replacement).into_owned();
        if folded != adopted {
            adopted = folded;
            break;
        }
    }
    format!("{}{}", &input[..input.len() - rest.len()], adopted)
}

/// `\A<prefix>\s+(?=<digit>)` → replace the prefix and its whitespace
/// run with `replacement` (the lookahead written out — the regex crate
/// has no look-around).
fn replace_series_prefix(
    input: &str,
    prefix: &str,
    replacement: &str,
    next_pred: impl Fn(char) -> bool,
) -> String {
    let Some(rest) = input.strip_prefix(prefix) else {
        return input.to_string();
    };
    let trimmed = rest.trim_start();
    if trimmed.len() == rest.len() {
        return input.to_string();
    }
    if trimmed.chars().next().is_some_and(next_pred) {
        return format!("{replacement}{trimmed}");
    }
    input.to_string()
}

/// `\ANA TO\s+(?=BS\b)` → `NA to ` (the upper-case `TO` of the
/// national annex form).
fn replace_na_to(input: &str) -> String {
    let Some(rest) = input.strip_prefix("NA TO") else {
        return input.to_string();
    };
    let trimmed = rest.trim_start();
    if trimmed.len() == rest.len() {
        return input.to_string();
    }
    if let Some(after) = trimmed.strip_prefix("BS") {
        let boundary = after
            .chars()
            .next()
            .is_none_or(|c| !(c.is_alphanumeric() || c == '_'));
        if boundary {
            return format!("NA to {trimmed}");
        }
    }
    input.to_string()
}

// ---------------------------------------------------------------------------
// The bound wire
// ---------------------------------------------------------------------------

/// The bound map → the builder tree: span-wrapped capture leaves
/// scalarized, a top-level capture array folded, the null-valued members
/// dropped.
pub(super) fn bound_tree(bound: &Value) -> Tree {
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

// ---------------------------------------------------------------------------
// The value readers (the pubid-ts strv / rawSep / numv helpers)
// ---------------------------------------------------------------------------

fn flatten_into(value: &Value, out: &mut String) {
    match value {
        Value::Array(items) => {
            for item in items {
                flatten_into(item, out);
            }
        }
        Value::String(text) => out.push_str(text),
        Value::Number(number) => out.push_str(&number.to_string()),
        Value::Bool(flag) => out.push_str(&flag.to_string()),
        Value::Object(object) => {
            if let Some(Value::String(text)) = object.get("value") {
                out.push_str(text);
            }
        }
        _ => {}
    }
}

/// `strv`: a scalar's capture text, trimmed; `None` when empty.
fn strv(value: &Value) -> Option<String> {
    match value {
        Value::Null => None,
        Value::String(text) => {
            let trimmed = text.trim();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_string())
            }
        }
        Value::Bool(flag) => Some(flag.to_string()),
        Value::Number(number) => Some(number.to_string()),
        Value::Array(_) => {
            let mut joined = String::new();
            flatten_into(value, &mut joined);
            let trimmed = joined.trim();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_string())
            }
        }
        Value::Object(object) => object.get("value").and_then(strv),
    }
}

/// A captured separator read RAW: `strv` trims, so the space the
/// catalogue printed as its separator (`BS AU 159 CV:1974`,
/// `BS 2782 Introduction:1975`) would be lost.
fn raw_sep(value: &Value) -> Option<String> {
    match value {
        Value::Null => None,
        Value::String(text) => {
            if text.is_empty() {
                None
            } else {
                Some(text.clone())
            }
        }
        Value::Array(_) => {
            let mut joined = String::new();
            flatten_into(value, &mut joined);
            if joined.is_empty() {
                None
            } else {
                Some(joined)
            }
        }
        Value::Number(number) => Some(number.to_string()),
        Value::Bool(flag) => Some(flag.to_string()),
        Value::Object(object) => object.get("value").and_then(raw_sep),
    }
}

/// `numv`: the number capture, which may arrive as `{number: …}` or a
/// bare string.
fn numv(value: &Value) -> Option<String> {
    match value {
        Value::Object(object) => object.get("number").and_then(strv),
        other => strv(other),
    }
}

/// A tree member's text.
fn text(tree: &Tree, key: &str) -> Option<String> {
    tree.get(key).and_then(strv)
}

/// A tree member's raw separator text.
fn raw_text(tree: &Tree, key: &str) -> Option<String> {
    tree.get(key).and_then(raw_sep)
}

/// `flatten`: an array of objects merges into one map; a plain object is
/// itself.
fn flatten(value: &Value) -> Tree {
    match value {
        Value::Object(object) => object.clone(),
        Value::Array(items) => {
            let mut merged = Tree::new();
            for item in items {
                if let Value::Object(object) = item {
                    for (key, member) in object {
                        merged.insert(key.clone(), member.clone());
                    }
                }
            }
            merged
        }
        _ => Tree::new(),
    }
}

/// `iterationOf`: the bracket iteration, which the grammar nests under an
/// `iteration` key (`{"iteration": "64"}` or a list of them).
fn iteration_of(value: Option<&Value>) -> Option<String> {
    let value = value?;
    let flat: Vec<&Value> = match value {
        Value::Array(items) => items.iter().collect(),
        other => vec![other],
    };
    for item in flat {
        if let Value::Object(object) = item {
            if let Some(raw) = object.get("iteration") {
                let inner = if raw.is_array() {
                    iteration_of(Some(raw))
                } else {
                    strv(raw)
                };
                if let Some(text) = inner {
                    if !text.is_empty() {
                        return Some(text);
                    }
                }
            }
        }
    }
    None
}

/// `partsToAttrs`: the first bound part element → `part` / `subpart`.
fn parts_to_attrs(parts: Option<&Value>) -> (Option<String>, Option<String>) {
    let Some(parts) = parts else {
        return (None, None);
    };
    let arr: Vec<&Value> = match parts {
        Value::Array(items) => {
            let mut flat = Vec::new();
            fn push_flat<'a>(items: &'a [Value], out: &mut Vec<&'a Value>) {
                for item in items {
                    match item {
                        Value::Array(inner) => push_flat(inner, out),
                        other => out.push(other),
                    }
                }
            }
            push_flat(items, &mut flat);
            flat
        }
        other => vec![other],
    };
    if arr.is_empty() {
        return (None, None);
    }
    let Some(first) = arr.first().and_then(|value| value.as_object()) else {
        return (None, None);
    };
    let part_str = first.get("part").and_then(strv).unwrap_or_default();
    if first.contains_key("subpart") {
        return (Some(part_str), first.get("subpart").and_then(strv));
    }
    let components: Vec<&str> = part_str.split('-').collect();
    if components.len() > 1 {
        return (
            Some(components[0].to_string()),
            Some(components[1].to_string()),
        );
    }
    (Some(part_str), None)
}

// ---------------------------------------------------------------------------
// Supplements
// ---------------------------------------------------------------------------

/// One extracted supplement (the amendment / corrigendum face).
#[derive(Debug, Clone)]
pub(super) struct SuppData {
    pub is_amendment: bool,
    pub number: Option<String>,
    pub year: Option<String>,
    pub separator: String,
    pub amd_suffix_form: bool,
}

fn extract_supplements_from_array(supps: &[&Value]) -> Vec<SuppData> {
    supps
        .iter()
        .map(|item| {
            let supp: Option<&Map<String, Value>> = match item {
                Value::Object(object) => {
                    if let Some(inner) = object.get("supplement") {
                        inner.as_object()
                    } else {
                        Some(object)
                    }
                }
                _ => None,
            };
            let empty = Map::new();
            let supp = supp.unwrap_or(&empty);
            let separator = if supp.contains_key("amd_sep_slash") {
                "/"
            } else {
                "+"
            };
            let is_amendment = supp.contains_key("amd_number");
            let number = supp
                .get("amd_number")
                .or_else(|| supp.get("cor_number"))
                .and_then(strv);
            let year = supp
                .get("amd_year")
                .or_else(|| supp.get("cor_year"))
                .and_then(strv);
            SuppData {
                is_amendment,
                number,
                year,
                separator: separator.to_string(),
                amd_suffix_form: !supp.contains_key("amd_sep_plus")
                    && !supp.contains_key("amd_sep_slash"),
            }
        })
        .collect()
}

/// `extractSupplements`: the top-level `supplements` collection.
fn extract_supplements(data: &Tree) -> Vec<SuppData> {
    let Some(raw) = data.get("supplements") else {
        return Vec::new();
    };
    let arr: Vec<&Value> = match raw {
        Value::Array(items) => {
            let mut flat = Vec::new();
            fn push_flat<'a>(items: &'a [Value], out: &mut Vec<&'a Value>) {
                for item in items {
                    match item {
                        Value::Array(inner) => push_flat(inner, out),
                        other => out.push(other),
                    }
                }
            }
            push_flat(items, &mut flat);
            flat
        }
        other => vec![other],
    };
    let filtered: Vec<&Value> = arr
        .into_iter()
        .filter(|item| item.is_object() || item.as_array().is_some_and(|a| !a.is_empty()))
        .collect();
    if filtered.is_empty() {
        return Vec::new();
    }
    extract_supplements_from_array(&filtered)
}

/// `expandYear`: a two-digit supplement year expands to 20YY.
fn expand_year(year: Option<String>) -> Option<String> {
    let year = year?;
    if year.len() == 2 {
        let number: u32 = year.parse().ok()?;
        Some((2000 + number).to_string())
    } else {
        Some(year)
    }
}

// ---------------------------------------------------------------------------
// The builder
// ---------------------------------------------------------------------------

/// `buildTree`: the class dispatch over the bound captures.
pub(super) fn build_tree(data: &Tree) -> Result<BsiBuilt> {
    let mut data = data.clone();
    let mut original = data.clone();

    // The class dispatch; every branch but the adopted-string routing
    // yields a BSI identifier.
    let bsi = |result: Result<BsiIdentifier>| result.map(BsiBuilt::Bsi);

    if data.contains_key("standalone_amendment") || data.contains_key("parenthesized_amd") {
        return bsi(build_standalone_amendment(&data));
    }
    if let Some(node) = data.get("committee_document") {
        return bsi(build_committee_document(&flatten(node)));
    }
    if let Some(node) = data.get("index_identifier") {
        return bsi(build_index(&flatten(node)));
    }
    if let Some(node) = data.get("supplementary_index_identifier") {
        return bsi(build_supplementary_index(&flatten(node)));
    }
    if let Some(node) = data.get("explanatory_supplement_identifier") {
        return bsi(build_explanatory_supplement(&flatten(node)));
    }
    if let Some(node) = data.get("method_identifier") {
        return bsi(build_method(&flatten(node)));
    }
    if let Some(node) = data.get("test_method_identifier") {
        return bsi(build_test_method(&flatten(node)));
    }
    if let Some(node) = data.get("section_identifier") {
        return bsi(build_section(&flatten(node)));
    }
    if let Some(node) = data.get("detailed_specification") {
        return bsi(build_detailed_specification(&flatten(node)));
    }
    if let Some(node) = data.get("disc_identifier") {
        return bsi(build_disc(&flatten(node)));
    }
    if let Some(node) = data.get("aerospace_identifier") {
        return bsi(build_aerospace_identifier(&flatten(node)));
    }
    if data.contains_key("word_supplement_identifier") {
        return bsi(build_word_supplement(&data));
    }
    if let Some(node) = data.get("supplement_document") {
        return bsi(build_supplement_document(&flatten(node)));
    }
    if let Some(node) = data.get("addendum_document") {
        return bsi(build_addendum_document(&flatten(node)));
    }
    if data.contains_key("bundled_parts") || data.contains_key("bundled_list") {
        return bsi(build_bundled_identifier(&data));
    }
    if let Some(node) = data.get("set") {
        return bsi(build_set_data(node));
    }

    let supplements = extract_supplements(&data);

    if data.contains_key("pdf_format")
        || data.contains_key("tc_format")
        || data.contains_key("book_format")
    {
        return bsi(build_value_added_publication(&data));
    }

    if data.contains_key("na_prefix") {
        return bsi(build_national_annex(&data));
    }
    // A prefixed adopted string yields the BSI wrapper; a bare one the
    // adopted identifier itself (`BsiBuilt::Adopted`).
    if data.contains_key("adopted_string") {
        if let Some(adopted) = build_adopted_identifier(&mut data, &mut original)? {
            return Ok(adopted);
        }
    }

    let stage_entry = selected_stage(&data);
    let mut identifier = BsiIdentifier::empty(locate_class(&data));
    assign_attributes(&mut identifier, &data);
    identifier.stage = Some(stage_entry);

    if !supplements.is_empty() {
        identifier = wrap_with_consolidated(identifier, &supplements);
    }
    if data.contains_key("expert_commentary") || data.contains_key("expert_commentary_full") {
        identifier = wrap_with_expert_commentary(identifier, &original);
    }
    Ok(BsiBuilt::Bsi(identifier))
}

/// `selectedStage`: the registry entry the bound `type` token selects
/// (unknown tokens fall back to the default published BS).
fn selected_stage(data: &Tree) -> &'static super::BsiStage {
    let type_str = text(data, "type")
        .or_else(|| text(data, "stage"))
        .unwrap_or_default();
    locate_stage(&type_str.to_uppercase()).unwrap_or_else(default_stage)
}

/// `locateKlass`: the concrete class the bound selects.
fn locate_class(data: &Tree) -> BsiKind {
    if data.contains_key("flex_type") {
        return Flex;
    }
    if data.contains_key("na_prefix") {
        return NationalAnnex;
    }
    if data.contains_key("prefix") {
        return AerospaceStandard;
    }
    if let Some(adopted) = text(data, "adopted_string") {
        // `/^EN\s+\d/`
        if is_en_number(&adopted) {
            return AdoptedEuropeanNorm;
        }
        return AdoptedInternationalStandard;
    }
    let type_str = text(data, "type")
        .or_else(|| text(data, "stage"))
        .unwrap_or_default();
    let stage = locate_stage(&type_str.to_uppercase()).unwrap_or_else(default_stage);
    BsiKind::from_type_code(stage.type_code).unwrap_or(BritishStandard)
}

/// `/^EN\s+\d/`: an `EN <digit>` adopted string.
fn is_en_number(text: &str) -> bool {
    let Some(rest) = text.strip_prefix("EN") else {
        return false;
    };
    let trimmed = rest.trim_start();
    if trimmed.len() == rest.len() {
        return false;
    }
    trimmed.chars().next().is_some_and(|c| c.is_ascii_digit())
}

/// `assignAttributes`: the shared attribute cast.
fn assign_attributes(identifier: &mut BsiIdentifier, data: &Tree) {
    if data.contains_key("publisher") {
        identifier.publisher = Some(text(data, "publisher").unwrap_or_else(|| "BS".to_string()));
    }
    if data.contains_key("prefix") {
        identifier.prefix = text(data, "prefix");
    }
    if data.contains_key("flex_prefix") {
        identifier.flex_prefix = text(data, "flex_prefix");
    }
    if data.contains_key("number") {
        identifier.number = text(data, "number");
    }
    if let Some(iteration) = iteration_of(data.get("iteration")) {
        if !iteration.is_empty() {
            identifier.iteration = Some(iteration);
        }
    } else if let Some(iteration) = data.get("iteration").and_then(strv) {
        // A synthetic base tree (the word-form supplement document)
        // carries the iteration as a plain string.
        if !iteration.is_empty() {
            identifier.iteration = Some(iteration);
        }
    }
    let (part, subpart) = parts_to_attrs(data.get("parts"));
    if part.is_some() {
        identifier.part = part;
    }
    if subpart.is_some() {
        identifier.subpart = subpart;
    }
    // A plain part arrives as the flat `part` string when the grammar
    // bound no `parts` array — the dotted-part face (BS 6002.2:2007) and
    // the space-separated CECC second number (BS CECC 30201 001:1981).
    if identifier.part.is_none() {
        if let Some(flat_part) = data.get("part").and_then(numv) {
            identifier.part = Some(flat_part);
        }
    }
    if data.contains_key("supplement_code") {
        identifier.supplement_code = text(data, "supplement_code");
    }
    if data.contains_key("print_code") {
        identifier.print_code = text(data, "print_code");
    }
    if data.contains_key("print_code_sep") {
        identifier.print_code_sep = raw_text(data, "print_code_sep");
    }
    if data.contains_key("revision") {
        identifier.revision = text(data, "revision");
    }
    if data.contains_key("revision_sep") {
        identifier.revision_sep = raw_text(data, "revision_sep");
    }
    // The dotted-part capture is the "." itself; the attribute is the flag.
    if data.contains_key("dotted_part") {
        identifier.dotted_part = true;
    }
    // pubid#912 Tranche B — the slash sub-part face (BS 1673-5/5.1:1963).
    if data.contains_key("slash_subpart") {
        identifier.slash_subpart = text(data, "slash_subpart");
    }
    // The space-separated second number (BS CECC 30201 001:1981).
    if data.contains_key("space_sep_part") {
        identifier.space_separated_part = true;
    }
    // The grammar's `reaffirmed` capture holds the printed digits.
    if data.contains_key("reaffirmed") {
        identifier.reaffirmation_year = text(data, "reaffirmed");
    }
    if data.contains_key("group_id") {
        identifier.group_id = text(data, "group_id");
    }
    if data.contains_key("part_id") {
        identifier.part_id = text(data, "part_id");
    }
    if data.contains_key("section_id") {
        identifier.section_id = text(data, "section_id");
        let colon = data
            .get("section_suffix")
            .and_then(Value::as_object)
            .is_some_and(|suffix| suffix.contains_key("colon_sep"));
        if !colon {
            identifier.space_separated_section = true;
        }
    }
    if data.contains_key("year") {
        identifier.date = text(data, "year").map(|y| normalize_year(&y));
    }
    if data.contains_key("month") {
        identifier.month = text(data, "month").and_then(|m| m.parse::<u32>().ok());
    }
    if data.contains_key("edition") {
        identifier.edition = text(data, "edition");
    }
    if data.contains_key("second_number") {
        identifier.second_number = text(data, "second_number");
    }
    if data.contains_key("translation_lang") {
        identifier.translation_lang = text(data, "translation_lang").map(|l| capitalize(&l));
    }
    if data.contains_key("translation_upper") {
        identifier.translation_upper = text(data, "translation_upper").map(|l| capitalize(&l));
    }
}

/// `String(Number(year))`: a numeric year loses leading zeros.
fn normalize_year(year: &str) -> String {
    match year.parse::<u64>() {
        Ok(number) => number.to_string(),
        Err(_) => year.to_string(),
    }
}

/// Capitalise the first letter, lower-case the rest.
fn capitalize(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => {
            let mut out = first.to_uppercase().to_string();
            out.push_str(&chars.as_str().to_lowercase());
            out
        }
    }
}

// ---------------------------------------------------------------------------
// The specialized builders
// ---------------------------------------------------------------------------

fn year_date(data: &Tree) -> Option<String> {
    text(data, "year").map(|year| normalize_year(&year))
}

fn build_index(data: &Tree) -> Result<BsiIdentifier> {
    let mut identifier = BsiIdentifier::empty(Index);
    identifier.number = text(data, "number");
    let suffix = data.get("index_suffix").and_then(Value::as_object);
    let mut format = "space".to_string();
    let mut issue_number = None;
    if let Some(suffix) = suffix {
        if suffix.contains_key("colon_sep") {
            format = "colon".to_string();
        } else if suffix.contains_key("issue_number") {
            issue_number = suffix.get("issue_number").and_then(strv);
        }
    }
    identifier.issue_number = issue_number;
    identifier.index_format = Some(format);
    identifier.date = year_date(data);
    Ok(identifier)
}

fn build_supplementary_index(data: &Tree) -> Result<BsiIdentifier> {
    let mut identifier = BsiIdentifier::empty(SupplementaryIndex);
    identifier.number = text(data, "number");
    identifier.date = year_date(data);
    Ok(identifier)
}

fn build_explanatory_supplement(data: &Tree) -> Result<BsiIdentifier> {
    let mut identifier = BsiIdentifier::empty(ExplanatorySupplement);
    identifier.number = text(data, "number");
    let (part, _) = parts_to_attrs(data.get("parts"));
    identifier.part = part;
    identifier.date = year_date(data);
    Ok(identifier)
}

fn build_method(data: &Tree) -> Result<BsiIdentifier> {
    let empty = Map::new();
    let suffix = data
        .get("method_suffix")
        .and_then(Value::as_object)
        .unwrap_or(&empty);
    let method_to = suffix.get("method_to").and_then(strv);
    let method_and = suffix.get("method_and").and_then(strv);
    let mut identifier = BsiIdentifier::empty(Method);
    identifier.number = text(data, "number");
    identifier.method_code = suffix.get("method_code").and_then(strv);
    identifier.method_to = method_to.clone();
    identifier.method_and = method_and.clone();
    identifier.is_plural = method_to.is_some() || method_and.is_some();
    let (part, _) = parts_to_attrs(data.get("parts"));
    identifier.part = part;
    identifier.date = year_date(data);
    Ok(identifier)
}

fn build_test_method(data: &Tree) -> Result<BsiIdentifier> {
    let empty = Map::new();
    let suffix = data
        .get("test_method_suffix")
        .and_then(Value::as_object)
        .unwrap_or(&empty);
    let mut identifier = BsiIdentifier::empty(TestMethod);
    identifier.number = text(data, "number");
    identifier.test_series = suffix.get("test_series").and_then(strv);
    identifier.test_id = suffix.get("test_id").and_then(strv);
    if data.contains_key("publisher") {
        identifier.publisher = Some(text(data, "publisher").unwrap_or_else(|| "BS".to_string()));
    }
    identifier.date = year_date(data);
    Ok(identifier)
}

fn build_section(data: &Tree) -> Result<BsiIdentifier> {
    let empty = Map::new();
    let suffix = data
        .get("section_suffix")
        .and_then(Value::as_object)
        .unwrap_or(&empty);
    let publisher = text(data, "publisher").or_else(|| text(data, "type"));
    let mut identifier = BsiIdentifier::empty(Section);
    identifier.number = text(data, "number");
    identifier.section_id = suffix.get("section_id").and_then(strv);
    identifier.section_format = Some(if suffix.contains_key("colon_sep") {
        "colon".to_string()
    } else {
        "space".to_string()
    });
    // pubid#912 Tranche B — the Chapter suffix (BS 1133 Section 7 Chapter 7.5:1981).
    identifier.chapter_id = suffix.get("chapter_id").and_then(strv);
    if let Some(publisher) = publisher {
        identifier.publisher = Some(publisher);
    }
    identifier.date = year_date(data);
    Ok(identifier)
}

fn build_detailed_specification(data: &Tree) -> Result<BsiIdentifier> {
    let empty = Map::new();
    let suffix = data
        .get("detailed_spec_suffix")
        .and_then(Value::as_object)
        .unwrap_or(&empty);
    let mut identifier = BsiIdentifier::empty(DetailedSpecification);
    identifier.number = text(data, "number");
    identifier.spec_code = suffix.get("spec_code").and_then(strv);
    if data.contains_key("publisher") {
        identifier.publisher = Some(text(data, "publisher").unwrap_or_else(|| "BS".to_string()));
    }
    identifier.date = year_date(data);
    Ok(identifier)
}

fn build_disc(data: &Tree) -> Result<BsiIdentifier> {
    let mut identifier = BsiIdentifier::empty(Disc);
    identifier.number = text(data, "number");
    let (part, _) = parts_to_attrs(data.get("parts"));
    identifier.part = part;
    identifier.publisher = Some("DISC".to_string());
    identifier.date = year_date(data);
    Ok(identifier)
}

fn build_aerospace_identifier(data: &Tree) -> Result<BsiIdentifier> {
    let prefix_val = match data.get("prefix") {
        Some(Value::Object(object)) => object.get("prefix").and_then(strv),
        other => other.and_then(strv),
    };
    let mut identifier = BsiIdentifier::empty(AerospaceStandard);
    identifier.prefix = prefix_val;
    identifier.number = data.get("number").and_then(numv);
    identifier.publisher = Some("BS".to_string());

    if let Some(part_value) = data.get("part") {
        let part_object = part_value.as_object();
        let part_direct = match part_object {
            Some(object) => object.get("part").and_then(strv),
            None => strv(part_value),
        };
        if part_direct.is_some() {
            identifier.part = part_direct;
        }
        let part_letter =
            part_object.and_then(|object| object.get("letter_edition").and_then(strv));
        if part_letter.is_none() && data.contains_key("letter_edition") {
            identifier.edition = letter_edition_of(data.get("letter_edition"));
        }
        if part_letter.is_some() {
            identifier.edition = part_letter;
        }
    }
    if let Some(letter_part) = data
        .get("part_with_letter_edition")
        .and_then(Value::as_object)
    {
        if let Some(part) = letter_part.get("part").and_then(strv) {
            identifier.part = Some(part);
        }
        if let Some(edition) = letter_part.get("letter_edition").and_then(strv) {
            identifier.edition = Some(edition);
        }
    } else {
        let (part, subpart) = parts_to_attrs(data.get("parts"));
        if part.is_some() {
            identifier.part = part;
        }
        if subpart.is_some() {
            identifier.subpart = subpart;
        }
    }
    if identifier.edition.is_none() && data.contains_key("letter_edition") {
        identifier.edition = letter_edition_of(data.get("letter_edition"));
    }
    identifier.date = year_date(data);
    Ok(identifier)
}

/// The `letter_edition` capture: an object `{letter_edition: …}` or a
/// bare string.
fn letter_edition_of(value: Option<&Value>) -> Option<String> {
    match value? {
        Value::Object(object) => object.get("letter_edition").and_then(strv),
        other => strv(other),
    }
}

fn build_standalone_amendment(data: &Tree) -> Result<BsiIdentifier> {
    let amd_raw = data
        .get("standalone_amendment")
        .or_else(|| data.get("parenthesized_amd"));
    let amd = amd_raw.map(flatten).unwrap_or_default();
    let mut identifier = BsiIdentifier::empty(StandaloneAmendment);
    identifier.number = text(&amd, "amendment_number");
    identifier.corrigendum = amd.contains_key("corrigendum");
    identifier.parenthesized = data.contains_key("parenthesized_amd");
    Ok(identifier)
}

fn build_committee_document(data: &Tree) -> Result<BsiIdentifier> {
    let year_val = text(data, "year");
    let full_year = year_val.map(|year| format!("20{year}"));
    let mut identifier = BsiIdentifier::empty(CommitteeDocument);
    identifier.number = text(data, "document_number");
    if let Some(full) = full_year {
        identifier.date = Some(normalize_year(&full));
    }
    // pubid#912 Tranche B — the unspaced suffix ("17/30342695DC") and the
    // prefix form ("DC17/30366495"); the canonical spaced face carries the
    // captured " DC" (leading space) and stays key-free.
    if raw_text(data, "dc_tail").as_deref() == Some("DC") {
        identifier.dc_tail = Some("DC".to_string());
    }
    if let Some(prefix) = raw_text(data, "dc_prefix") {
        identifier.dc_prefix = Some(prefix);
    }
    Ok(identifier)
}

fn build_value_added_publication(data: &Tree) -> Result<BsiIdentifier> {
    let format = if data.contains_key("pdf_format") {
        "PDF"
    } else if data.contains_key("tc_format") {
        "TC"
    } else if data.contains_key("book_format") {
        "BOOK"
    } else {
        ""
    };
    let mut base_data = data.clone();
    base_data.remove("pdf_format");
    base_data.remove("tc_format");
    base_data.remove("book_format");
    let base = build_base(&base_data)?;
    let mut identifier = BsiIdentifier::empty(ValueAddedPublication);
    identifier.base = Some(base);
    identifier.format = Some(format.to_string());
    Ok(identifier)
}

fn build_national_annex(data: &Tree) -> Result<BsiIdentifier> {
    let mut base_data = data.clone();
    base_data.remove("na_prefix");
    base_data.remove("na_supplements");
    let base = build_base(&base_data)?;

    let na_supp_raw = data
        .get("na_prefix")
        .and_then(Value::as_object)
        .and_then(|prefix| prefix.get("na_supplements"))
        .or_else(|| data.get("na_supplements"));
    let na_supp_data = match na_supp_raw {
        Some(raw) => {
            let arr: Vec<&Value> = match raw {
                Value::Array(items) => {
                    let mut flat = Vec::new();
                    fn push_flat<'a>(items: &'a [Value], out: &mut Vec<&'a Value>) {
                        for item in items {
                            match item {
                                Value::Array(inner) => push_flat(inner, out),
                                other => out.push(other),
                            }
                        }
                    }
                    push_flat(items, &mut flat);
                    flat
                }
                other => vec![other],
            };
            extract_supplements_from_array(&arr)
        }
        None => Vec::new(),
    };

    let mut na_supplements = Vec::new();
    for supp in &na_supp_data {
        let year_val = expand_year(supp.year.clone());
        let mut suffix = if supp.is_amendment {
            BsiIdentifier::empty(Amendment)
        } else {
            BsiIdentifier::empty(Corrigendum)
        };
        suffix.number = supp.number.clone();
        suffix.year = year_val;
        suffix.separator = Some(supp.separator.clone());
        na_supplements.push(suffix);
    }

    let mut identifier = BsiIdentifier::empty(NationalAnnex);
    identifier.na_supplements = na_supplements;
    identifier.base = Some(base);
    Ok(identifier)
}

fn build_word_supplement(data: &Tree) -> Result<BsiIdentifier> {
    let mut base_data = Tree::new();
    for key in ["publisher", "prefix", "number"] {
        if let Some(value) = text(data, key) {
            base_data.insert(key.to_string(), Value::String(value));
        }
    }
    let base = build_base(&base_data)?;
    let iteration_val = iteration_of(data.get("iteration"));
    let mut identifier = BsiIdentifier::empty(SupplementDocument);
    identifier.base = Some(base);
    identifier.supplement_word = text(data, "supplement_word");
    identifier.supplement_number = text(data, "supplement_label");
    identifier.supplement_year = text(data, "year").and_then(|y| y.parse::<i64>().ok());
    identifier.separator = Some(raw_text(data, "supp_sep").unwrap_or_else(|| ":".to_string()));
    identifier.iteration = iteration_val;
    Ok(identifier)
}

fn build_supplement_document(data: &Tree) -> Result<BsiIdentifier> {
    let publisher_val = text(data, "publisher");
    let supp_parts_val = match data.get("parts") {
        Some(Value::Object(object)) if object.contains_key("parts") => object.get("parts").cloned(),
        other => other.cloned(),
    };
    let mut base_data = Tree::new();
    if let Some(publisher) = &publisher_val {
        base_data.insert("publisher".to_string(), Value::String(publisher.clone()));
    }
    if let Some(number) = data.get("number").and_then(numv) {
        base_data.insert("number".to_string(), Value::String(number));
    }
    if let Some(iteration) = iteration_of(data.get("iteration")) {
        base_data.insert("iteration".to_string(), Value::String(iteration));
    }
    if let Some(parts) = &supp_parts_val {
        base_data.insert("parts".to_string(), parts.clone());
    }
    if data.contains_key("flex_prefix") {
        if let Some(prefix) = text(data, "flex_prefix") {
            base_data.insert("flex_prefix".to_string(), Value::String(prefix));
        }
    }
    let reverse_format = data.contains_key("supplement_number")
        && data.contains_key("supplement_year")
        && data.contains_key("publisher")
        && data.contains_key("number")
        && data.contains_key("base_year");
    if reverse_format {
        if let Some(year) = data.get("base_year") {
            base_data.insert("year".to_string(), year.clone());
        }
    } else if let Some(year) = data.get("year") {
        base_data.insert("year".to_string(), year.clone());
    }
    let base = build_base(&base_data)?;

    let supp_type = match text(data, "supp_no_prefix") {
        Some(token) if token == "No." => "No.".to_string(),
        Some(token) => token,
        None => String::new(),
    };

    let mut identifier = BsiIdentifier::empty(SupplementDocument);
    identifier.base = Some(base);
    identifier.supplement_number = text(data, "supplement_number");
    identifier.supplement_year = text(data, "supplement_year").and_then(|y| y.parse::<i64>().ok());
    identifier.supplement_type = Some(supp_type);
    identifier.reverse_format = reverse_format;
    identifier.separator = Some(raw_text(data, "supp_sep").unwrap_or_else(|| ":".to_string()));
    Ok(identifier)
}

fn build_addendum_document(data: &Tree) -> Result<BsiIdentifier> {
    let publisher_val = text(data, "publisher");
    let parts_val = match data.get("parts") {
        Some(Value::Object(object)) if object.contains_key("parts") => object.get("parts").cloned(),
        other => other.cloned(),
    };
    let mut base_data = Tree::new();
    if let Some(publisher) = &publisher_val {
        base_data.insert("publisher".to_string(), Value::String(publisher.clone()));
    }
    if let Some(number) = data.get("number").and_then(numv) {
        base_data.insert("number".to_string(), Value::String(number));
    }
    if let Some(iteration) = iteration_of(data.get("iteration")) {
        base_data.insert("iteration".to_string(), Value::String(iteration));
    }
    if let Some(parts) = &parts_val {
        base_data.insert("parts".to_string(), parts.clone());
    }
    if data.contains_key("flex_prefix") {
        if let Some(prefix) = text(data, "flex_prefix") {
            base_data.insert("flex_prefix".to_string(), Value::String(prefix));
        }
    }
    if let Some(base_year) = data.get("base_year") {
        base_data.insert("year".to_string(), base_year.clone());
    }
    let base = build_base(&base_data)?;

    let add_type = match text(data, "add_no_prefix") {
        Some(token) if token == "No." => "No.".to_string(),
        Some(token) => token,
        None => String::new(),
    };

    let separator = match data.get("add_sep") {
        Some(Value::String(sep)) if sep == " " => " ".to_string(),
        other => other.and_then(strv).unwrap_or_else(|| ":".to_string()),
    };

    let mut identifier = BsiIdentifier::empty(AddendumDocument);
    identifier.base = Some(base);
    identifier.addendum_number = text(data, "addendum_number");
    identifier.addendum_year = text(data, "addendum_year").and_then(|y| y.parse::<i64>().ok());
    identifier.addendum_type = Some(add_type);
    identifier.separator = Some(separator);
    Ok(identifier)
}

fn build_bundle_item(
    item_data: &Value,
    default_publisher: &str,
    default_prefix: Option<&str>,
) -> BsiIdentifier {
    match item_data {
        Value::Object(data) => {
            let has_explicit_publisher = data.contains_key("publisher");
            let has_explicit_prefix = data.contains_key("prefix");
            let publisher_val =
                text(data, "publisher").unwrap_or_else(|| default_publisher.to_string());
            let prefix_val = text(data, "prefix").or_else(|| default_prefix.map(str::to_string));
            let mut identifier = BsiIdentifier::empty(Identifier);
            identifier.publisher = Some(publisher_val);
            if let Some(prefix) = prefix_val {
                if !prefix.is_empty() {
                    identifier.prefix = Some(prefix);
                }
            }
            if let Some(number) = text(data, "number") {
                identifier.number = Some(number);
            }
            identifier.explicit_prefix = has_explicit_publisher || has_explicit_prefix;
            identifier.explicit_publisher = has_explicit_publisher;

            match data.get("parts") {
                Some(Value::Array(items)) => {
                    if let Some(first) = items.first() {
                        let val = match first {
                            Value::Object(object) => object.get("part").and_then(strv),
                            other => strv(other),
                        };
                        if let Some(val) = val {
                            if !val.is_empty() {
                                identifier.part = Some(val);
                            }
                        }
                    }
                }
                Some(Value::Object(object))
                    if object
                        .get("parts")
                        .and_then(Value::as_array)
                        .is_some_and(|p| !p.is_empty()) =>
                {
                    let parts = object["parts"].as_array().unwrap();
                    if let Some(first) = parts.first().and_then(Value::as_object) {
                        if let Some(part) = first.get("part").and_then(strv) {
                            identifier.part = Some(part);
                        }
                    }
                }
                _ => {
                    if let Some(part) = text(data, "part") {
                        identifier.part = Some(part);
                        identifier.space_separated_part = true;
                    }
                }
            }
            identifier
        }
        other => {
            let mut identifier = BsiIdentifier::empty(Identifier);
            identifier.number = strv(other);
            identifier
        }
    }
}

fn build_bundled_identifier(data: &Tree) -> Result<BsiIdentifier> {
    if let Some(parts_node) = data.get("bundled_parts") {
        let parts_data = flatten(parts_node);
        let base_number = text(&parts_data, "number").unwrap_or_default();
        let bundle_type = text(&parts_data, "bundle_type").unwrap_or_default();
        let part1 = text(&parts_data, "part1").unwrap_or_default();
        let part2 = text(&parts_data, "part2");
        let year_val = text(&parts_data, "year");
        let sep = bundle_word_separator(&parts_data);

        let mut base_id = BsiIdentifier::empty(Identifier);
        base_id.publisher = Some("BS".to_string());
        base_id.number = Some(base_number.clone());
        let mut id1 = BsiIdentifier::empty(Identifier);
        id1.publisher = Some("BS".to_string());
        id1.number = Some(base_number.clone());
        id1.part = Some(part1);

        let mut members = vec![base_id, id1];
        let has_part2 = part2.as_deref().is_some_and(|p| !p.is_empty());
        if has_part2 {
            let mut id2 = BsiIdentifier::empty(Identifier);
            id2.publisher = Some("BS".to_string());
            id2.number = Some(base_number);
            id2.part = part2;
            members.push(id2);
        }
        let mut identifier = BsiIdentifier::empty(BundledIdentifier);
        identifier.identifiers = members;
        identifier.bundle_type = Some(bundle_type);
        identifier.common_year = year_val.map(|year| normalize_year(&year));
        if has_part2 && sep != " and " {
            identifier.separators = vec![sep];
        }
        return Ok(identifier);
    }

    let raw_list = data.get("bundled_list").cloned().unwrap_or(Value::Null);
    let list_array: Vec<Value> = match raw_list {
        Value::Array(items) => items,
        other => vec![other],
    };
    let first_elem = flatten(&list_array[0]);
    let publisher_val = text(&first_elem, "publisher").unwrap_or_else(|| "BS".to_string());
    let prefix_val = text(&first_elem, "prefix");

    let mut items: Vec<BsiIdentifier> = Vec::new();
    let mut separators: Vec<String> = Vec::new();

    if let Some(item) = first_elem.get("bundle_item") {
        items.push(build_bundle_item(
            item,
            &publisher_val,
            prefix_val.as_deref(),
        ));
    }

    for raw_elem in &list_array[1..] {
        let elem = flatten(raw_elem);
        if elem.contains_key("year") {
            continue;
        }
        if let Some(item) = elem.get("bundle_item") {
            let mut sep = " and ".to_string();
            if elem.contains_key("sep_and") {
                sep = " and ".to_string();
            } else if let Some(to_sep) = elem.get("sep_to") {
                let to_case = to_sep
                    .as_object()
                    .and_then(|object| object.get("to_case"))
                    .and_then(strv);
                sep = if to_case.as_deref() == Some("TO") {
                    " TO ".to_string()
                } else {
                    " to ".to_string()
                };
            } else if elem.contains_key("sep_ampersand") {
                sep = " & ".to_string();
            } else if elem.contains_key("sep_semicolon") {
                sep = "; ".to_string();
            } else if elem.contains_key("sep_comma") {
                sep = raw_text(&elem, "sep_comma").unwrap_or_else(|| ",".to_string());
            }
            separators.push(sep);
            items.push(build_bundle_item(
                item,
                &publisher_val,
                prefix_val.as_deref(),
            ));
        }
    }

    let year_val = list_array
        .iter()
        .map(flatten)
        .find(|elem| elem.contains_key("year"))
        .and_then(|elem| text(&elem, "year"));

    let mut identifier = BsiIdentifier::empty(BundledIdentifier);
    identifier.identifiers = items;
    identifier.separators = separators;
    identifier.common_year = year_val.map(|year| normalize_year(&year));

    let bundled_supplements = extract_supplements(data);
    if !bundled_supplements.is_empty() {
        return Ok(wrap_with_consolidated(identifier, &bundled_supplements));
    }
    Ok(identifier)
}

/// The joining word of a word-form part expression, as the catalogue
/// printed it: "Parts 1 to 3", "Parts 1 & 2", "Parts 1 and 2".
fn bundle_word_separator(data: &Tree) -> String {
    if let Some(to_sep) = data.get("sep_to") {
        let to_case = to_sep
            .as_object()
            .and_then(|object| object.get("to_case"))
            .and_then(strv);
        return if to_case.as_deref() == Some("TO") {
            " TO ".to_string()
        } else {
            " to ".to_string()
        };
    }
    if data.contains_key("sep_ampersand") {
        return " & ".to_string();
    }
    if data.contains_key("sep_comma") {
        return raw_text(data, "sep_comma").unwrap_or_else(|| ",".to_string());
    }
    " and ".to_string()
}

fn build_set_data(set_raw: &Value) -> Result<BsiIdentifier> {
    let set_list: Vec<Value> = match set_raw {
        Value::Object(object) if object.get("set").is_some_and(Value::is_array) => {
            object["set"].as_array().unwrap().clone()
        }
        other => match other {
            Value::Array(items) => items.clone(),
            single => vec![single.clone()],
        },
    };
    // flatten(Infinity)
    let mut flat: Vec<Value> = Vec::new();
    fn push_flat(items: &[Value], out: &mut Vec<Value>) {
        for item in items {
            match item {
                Value::Array(inner) => push_flat(inner, out),
                other => out.push(other.clone()),
            }
        }
    }
    push_flat(&set_list, &mut flat);

    let mut identifiers: Vec<BsiIdentifier> = Vec::new();
    for item in &flat {
        let item_data = match item {
            Value::Object(object) if object.contains_key("set_item") => {
                flatten(&object["set_item"])
            }
            Value::Object(object) => object.clone(),
            _ => Tree::new(),
        };
        let mut id_str = String::new();
        if let Some(publisher) = text(&item_data, "publisher") {
            id_str.push_str(&publisher);
            id_str.push(' ');
        }
        if let Some(adopted_org) = text(&item_data, "adopted_org") {
            id_str.push_str(&adopted_org);
            id_str.push(' ');
        }
        let number_val = match item_data.get("number") {
            Some(Value::Object(object)) => object.get("number").and_then(strv),
            other => other.and_then(strv),
        };
        if let Some(number) = number_val {
            id_str.push_str(&number);
        }
        if let Some(Value::Object(object)) = item_data.get("parts") {
            if let Some(Value::Array(parts)) = object.get("parts") {
                if let Some(first) = parts.first().and_then(Value::as_object) {
                    if let Some(part) = first.get("part").and_then(strv) {
                        id_str.push('-');
                        id_str.push_str(&part);
                    }
                }
            }
        }
        if let Some(year) = text(&item_data, "year") {
            id_str.push(':');
            id_str.push_str(&year);
        }
        if id_str.trim().is_empty() {
            continue;
        }
        if let Ok(parsed) = parse_bsi(&id_str) {
            identifiers.push(parsed);
        }
    }

    let separators = if identifiers.len() > 1 {
        vec![" + ".to_string(); identifiers.len() - 1]
    } else {
        Vec::new()
    };
    let mut identifier = BsiIdentifier::empty(Set);
    identifier.identifiers = identifiers;
    identifier.separators = separators;
    Ok(identifier)
}

/// The nested `parseBsi` (set items): the prepared input → identifier.
fn parse_bsi(input: &str) -> Result<BsiIdentifier> {
    let cleaned = preparse(input);
    let artifact = crate::artifact::bsi_artifact()?;
    let bound = artifact.parse_and_bind(super::ENTRY, &cleaned)?;
    let tree = bound_tree(&bound);
    Ok(set_member(build_tree(&tree)?))
}

// ---------------------------------------------------------------------------
// Wrappers
// ---------------------------------------------------------------------------

/// `wrapWithConsolidated`: one Amendment / Corrigendum per supplement,
/// bundled in a consolidated identifier whose typed stage copies the
/// base's.
pub(super) fn wrap_with_consolidated(
    base: BsiIdentifier,
    supplements: &[SuppData],
) -> BsiIdentifier {
    let mut members: Vec<BsiIdentifier> = Vec::new();
    let mut supplements_ids: Vec<BsiIdentifier> = Vec::new();
    for supp in supplements {
        let year_val = expand_year(supp.year.clone());
        if supp.is_amendment {
            let mut amendment = BsiIdentifier::empty(Amendment);
            amendment.number = supp.number.clone();
            amendment.year = year_val;
            amendment.separator = Some(supp.separator.clone());
            amendment.amd_suffix_form = supp.amd_suffix_form;
            amendment.base = Some(Box::new(BsiBase::Bsi(Box::new(base.clone()))));
            supplements_ids.push(amendment);
        } else {
            let mut corrigendum = BsiIdentifier::empty(Corrigendum);
            corrigendum.number = supp.number.clone();
            corrigendum.year = year_val;
            corrigendum.separator = Some(supp.separator.clone());
            corrigendum.base = Some(Box::new(BsiBase::Bsi(Box::new(base.clone()))));
            supplements_ids.push(corrigendum);
        }
    }
    members.push(base.clone());
    members.extend(supplements_ids);

    let mut wrapper = BsiIdentifier::empty(ConsolidatedIdentifier);
    let relation = Relation::consolidated(members[0].to_hash());
    wrapper.relations = EqualityIgnored(vec![relation]);
    wrapper.identifiers = members;
    wrapper.stage = base.stage;
    wrapper
}

/// `wrapWithExpertCommentary`: the Expert-commentary suffix is modelled
/// only as an outer wrapper.
fn wrap_with_expert_commentary(base: BsiIdentifier, original: &Tree) -> BsiIdentifier {
    let ec = original
        .get("expert_commentary")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let mut flags = ec;
    for (key, value) in original {
        flags.insert(key.clone(), value.clone());
    }
    let mut format = "abbr";
    if flags.contains_key("expert_commentary_full") {
        format = "full";
    } else if flags.contains_key("expert_commentary_topic") {
        format = "abbr_with_topic";
    }
    let topic = flags.get("expert_commentary_topic").and_then(strv);
    let mut wrapper = BsiIdentifier::empty(ExpertCommentary);
    wrapper.base = Some(Box::new(BsiBase::Bsi(Box::new(base))));
    wrapper.format = Some(format.to_string());
    wrapper.topic = topic;
    wrapper
}

// ---------------------------------------------------------------------------
// The adopted identifier routing
// ---------------------------------------------------------------------------

/// The foreign parse the reference calls `Pubid::{Iso,Iec,CenCenelec}.parse`.
fn try_foreign(flavor: &str, raw: &str) -> Result<crate::conformance::Identifier> {
    match flavor {
        "iso" => Ok(crate::conformance::Identifier::Iso(
            crate::iso::IsoIdentifier::parse(raw)?,
        )),
        "iec" => Ok(crate::conformance::Identifier::Iec(
            crate::iec::IecIdentifier::parse(raw)?,
        )),
        "cen_cenelec" => Ok(crate::conformance::Identifier::CenCenelec(
            crate::cen_cenelec::CenIdentifier::parse(raw)?,
        )),
        // pubid#934 — the AAMI adoption ("BS/AAMI ST79:2017").
        "aami" => Ok(crate::conformance::Identifier::Aami(
            crate::aami::AamiIdentifier::parse(raw)?,
        )),
        other => Err(Error::InvalidHash {
            detail: format!("unknown foreign flavor {other:?}"),
        }),
    }
}

/// The CEN adopted European norm wrapping a parsed ISO/IEC identifier
/// (the reference's `CenCenelec::Identifiers::AdoptedEuropeanNorm.new`).
///
/// `pub(crate)`: the compiled `bsi_pfs` twin routes the same EN-published
/// ISO/IEC adoption through the same wrapper.
pub(crate) fn cen_adopted_european_norm(
    parsed: &crate::conformance::Identifier,
) -> Result<crate::conformance::Identifier> {
    let hash = serde_json::json!({
        "_type": "pubid:cencenelec:adopted-european-norm",
        "publisher": "EN",
        "adopted": parsed.to_hash(),
    });
    let cen = crate::cen_cenelec::CenIdentifier::from_hash(&hash)?;
    Ok(crate::conformance::Identifier::CenCenelec(cen))
}

/// The adopted identifier branch (`builder.rb#build_adopted_identifier`).
fn build_adopted_identifier(data: &mut Tree, original: &mut Tree) -> Result<Option<BsiBuilt>> {
    let adopted_raw = data.get("adopted_string").cloned();
    let adopted_str = match &adopted_raw {
        Some(Value::Object(object)) => object
            .get("adopted_string")
            .and_then(strv)
            .or_else(|| object.get("adopted_string_no_expert").and_then(strv)),
        Some(other) => strv(other),
        None => None,
    };
    let Some(adopted_str_val) = adopted_str else {
        return Ok(None);
    };
    if adopted_str_val.is_empty() {
        return Ok(None);
    }
    let mut adopted_str_val = adopted_str_val.trim().to_string();

    let is_bare = !data.contains_key("publisher")
        && !data.contains_key("type")
        && !data.contains_key("na_prefix")
        && !data.contains_key("flex_type")
        && !data.contains_key("stage");

    // Extract Expert Commentary suffixes (case-insensitive).
    let re_ec_end = crate::regex_cache::cached_regex(r"(?i)expert commentary$");
    let re_excomm_paren_end = crate::regex_cache::cached_regex(r"(?i)excomm \($");
    let re_excomm_paren = crate::regex_cache::cached_regex(r"(?i)excomm \(");
    let re_excomm_topic = crate::regex_cache::cached_regex(r"(?i)excomm\s*\(([^)]+)\)");
    let re_excomm_paren_strip = crate::regex_cache::cached_regex(r"(?i)excomm\s*\(.*\)$");
    let re_excomm_end = crate::regex_cache::cached_regex(r"(?i)excomm\s*$");

    let set_ex_comm = |topic: Option<String>, data: &mut Tree, original: &mut Tree| {
        if topic.is_none() {
            data.insert(
                "expert_commentary_full".to_string(),
                Value::String("Expert Commentary".to_string()),
            );
        }
        if topic.is_none() && !data.contains_key("expert_commentary") {
            data.insert("expert_commentary".to_string(), Value::Bool(true));
        }
        if let Some(topic) = &topic {
            data.insert(
                "expert_commentary_topic".to_string(),
                Value::String(topic.clone()),
            );
            if !data.contains_key("expert_commentary") {
                data.insert("expert_commentary".to_string(), Value::Bool(true));
            }
        }
        if topic.is_none() {
            original.insert(
                "expert_commentary_full".to_string(),
                Value::String("Expert Commentary".to_string()),
            );
            if !original.contains_key("expert_commentary") {
                original.insert("expert_commentary".to_string(), Value::Bool(true));
            }
        } else if let Some(topic) = &topic {
            original.insert(
                "expert_commentary_topic".to_string(),
                Value::String(topic.clone()),
            );
            if !original.contains_key("expert_commentary") {
                original.insert("expert_commentary".to_string(), Value::Bool(true));
            }
        }
    };

    if re_ec_end.is_match(&adopted_str_val) {
        adopted_str_val = re_ec_end.replace(&adopted_str_val, "").into_owned();
        set_ex_comm(None, data, original);
    } else if re_excomm_paren_end.is_match(&adopted_str_val) {
        adopted_str_val = re_excomm_paren_strip
            .replace(&adopted_str_val, "")
            .into_owned();
        set_ex_comm(None, data, original);
    } else if re_excomm_paren.is_match(&adopted_str_val) {
        let topic = re_excomm_topic
            .captures(&adopted_str_val)
            .and_then(|caps| caps.get(1).map(|m| m.as_str().to_string()));
        adopted_str_val = re_excomm_paren_strip
            .replace(&adopted_str_val, "")
            .into_owned();
        set_ex_comm(topic, data, original);
    } else if re_excomm_end.is_match(&adopted_str_val) {
        adopted_str_val = re_excomm_end.replace(&adopted_str_val, "").into_owned();
        if !data.contains_key("expert_commentary") {
            data.insert("expert_commentary".to_string(), Value::Bool(true));
        }
        if !original.contains_key("expert_commentary") {
            original.insert("expert_commentary".to_string(), Value::Bool(true));
        }
    }

    // Extract translation suffixes.
    let re_paren =
        crate::regex_cache::cached_regex(r"\s*\(([A-Za-z]+)(?:\s+(Translation|version))?\)\s*$");
    let re_paren_strip =
        crate::regex_cache::cached_regex(r"\s*\([A-Za-z]+(?:\s+(?:Translation|version))?\)\s*$");
    let re_upper =
        crate::regex_cache::cached_regex(r"\s+(SPANISH|FRENCH|GERMAN|ITALIAN)\s+TRANSLATION\s*$");
    if let Some(caps) = re_paren.captures(&adopted_str_val) {
        if let Some(lang) = caps.get(1) {
            data.insert(
                "translation_lang".to_string(),
                Value::String(lang.as_str().to_string()),
            );
        }
        if let Some(kind) = caps.get(2) {
            data.insert(
                "translation_suffix_type".to_string(),
                Value::String(kind.as_str().to_string()),
            );
        }
        adopted_str_val = re_paren_strip.replace(&adopted_str_val, "").into_owned();
    } else if let Some(caps) = re_upper.captures(&adopted_str_val) {
        if let Some(lang) = caps.get(1) {
            data.insert(
                "translation_upper".to_string(),
                Value::String(lang.as_str().to_string()),
            );
        }
        data.insert(
            "translation_suffix_type".to_string(),
            Value::String("Translation".to_string()),
        );
        adopted_str_val = re_upper.replace(&adopted_str_val, "").into_owned();
    }

    // Extract edition (only when NOT bare).
    let re_edition = crate::regex_cache::cached_regex(r"\s+ED(\d+)\s*$");
    let extracted_edition = if is_bare {
        None
    } else if let Some(caps) = re_edition.captures(&adopted_str_val) {
        let edition = caps.get(1).map(|m| m.as_str().to_string());
        adopted_str_val = re_edition.replace(&adopted_str_val, "").into_owned();
        edition
    } else {
        None
    };
    let final_edition = text(data, "edition").or(extracted_edition);

    // Extract reaffirmation "(R2004)" / "(R03)".
    let re_reaffirm = crate::regex_cache::cached_regex(r"\s+\(R(\d{2}|\d{4})\)\s*$");
    let re_reaffirm_strip = crate::regex_cache::cached_regex(r"\s+\(R(?:\d{2}|\d{4})\)\s*$");
    if let Some(caps) = re_reaffirm.captures(&adopted_str_val) {
        if let Some(digits) = caps.get(1) {
            data.insert(
                "reaffirmation_year".to_string(),
                Value::String(digits.as_str().to_string()),
            );
        }
        adopted_str_val = re_reaffirm_strip.replace(&adopted_str_val, "").into_owned();
    }

    // pubid#912 — the BSI printing variants of the adopted body: the
    // month-name date, the space-separated parent chain, the parenthesised
    // IEC part, the ISP profile series without its ISO/IEC parent.
    let re_month = crate::regex_cache::cached_regex(
        r":(January|February|March|April|May|June|July|August|September|October|November|December)\s+(\d{4})\b",
    );
    const MONTHS: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    if let Some(caps) = re_month.captures(&adopted_str_val) {
        let month_name = caps.get(1).unwrap().as_str().to_string();
        let year = caps.get(2).unwrap().as_str().to_string();
        let month_index = MONTHS.iter().position(|m| *m == month_name).unwrap_or(0) + 1;
        adopted_str_val = re_month
            .replace(
                &adopted_str_val,
                format!(":{year}-{month_index:02}").as_str(),
            )
            .into_owned();
    }
    let re_iso_iec_ieee = crate::regex_cache::cached_regex(r"^ISO\s+IEC\s+IEEE\b");
    adopted_str_val = re_iso_iec_ieee
        .replace(&adopted_str_val, "ISO/IEC/IEEE")
        .into_owned();
    let re_iso_iec_ieee2 = crate::regex_cache::cached_regex(r"^ISO/IEC\s+IEEE\b");
    adopted_str_val = re_iso_iec_ieee2
        .replace(&adopted_str_val, "ISO/IEC/IEEE")
        .into_owned();
    // pubid#934 — the two-publisher chains the catalogue prints with
    // spaces ("BS ISO IEC 80079-34:2020", "BS EN IEC IEEE 60534-1:2016"),
    // which the ISO and CEN/CENELEC grammars read with the slash.
    let re_iso_iec = crate::regex_cache::cached_regex(r"^ISO\s+IEC\b");
    adopted_str_val = re_iso_iec.replace(&adopted_str_val, "ISO/IEC").into_owned();
    let re_en_iec_ieee = crate::regex_cache::cached_regex(r"^EN\s+IEC\s+IEEE\b");
    adopted_str_val = re_en_iec_ieee
        .replace(&adopted_str_val, "EN IEC/IEEE")
        .into_owned();
    let re_paren_part = crate::regex_cache::cached_regex(r"(\d)\((\d{1,3})\)");
    adopted_str_val = re_paren_part
        .replace(&adopted_str_val, "$1-$2")
        .into_owned();
    let re_en_isp = crate::regex_cache::cached_regex(r"^EN\s+ISP\b");
    adopted_str_val = re_en_isp
        .replace(&adopted_str_val, "EN ISO/IEC ISP")
        .into_owned();

    let mut extracted_supplements: Vec<SuppData> = Vec::new();

    // The BSI-style supplements: `+A1`, `+AMD1`, `+C1`, `+COR1`.
    let re_supp = crate::regex_cache::cached_regex(
        r"([+])(A(\d+)|AMD(\d+)|C(\d+)|COR(\d+))(?::(\d{4}))?(?:\s|$)",
    );
    let mut replacement: Vec<(String, SuppData)> = Vec::new();
    {
        for caps in re_supp.captures_iter(&adopted_str_val) {
            let whole = caps.get(0).unwrap().as_str().to_string();
            let type_code = caps.get(2).unwrap().as_str().to_string();
            let is_amendment = type_code.starts_with('A');
            let supp_number = match type_code.strip_prefix("AMD") {
                Some(number) => number.to_string(),
                None => type_code[1..].to_string(),
            };
            let year = caps.get(7).map(|m| m.as_str().to_string());
            let supp = SuppData {
                is_amendment,
                number: Some(supp_number),
                year,
                separator: "+".to_string(),
                amd_suffix_form: false,
            };
            replacement.push((whole, supp));
        }
    }
    let mut rest = adopted_str_val.clone();
    for (whole, supp) in &replacement {
        if let Some(position) = rest.find(whole.as_str()) {
            rest.replace_range(position..position + whole.len(), "");
        }
        extracted_supplements.push(supp.clone());
    }
    adopted_str_val = rest.trim().to_string();

    // The ISO slash amendment spelling ("BS ISO 5593:1997/A1:2007"); END
    // anchored on purpose.
    let re_slash_supp =
        crate::regex_cache::cached_regex(r"/(A(\d+)|AMD(\d+)|C(\d+)|COR(\d+))(?::(\d{4}))?$");
    if let Some(caps) = re_slash_supp.captures(&adopted_str_val) {
        let type_code = caps.get(1).unwrap().as_str().to_string();
        let is_amendment = type_code.starts_with('A');
        let supp_number = match type_code.strip_prefix("AMD") {
            Some(number) => number.to_string(),
            None => type_code[1..].to_string(),
        };
        let year = caps.get(6).map(|m| m.as_str().to_string());
        extracted_supplements.push(SuppData {
            is_amendment,
            number: Some(supp_number),
            year,
            separator: "/".to_string(),
            amd_suffix_form: false,
        });
        adopted_str_val = re_slash_supp.replace(&adopted_str_val, "").into_owned();
        adopted_str_val = adopted_str_val.trim().to_string();
    }

    // The bare `AMD n` suffix form.
    let re_amd_suffix = crate::regex_cache::cached_regex(r"(?i)\s+AMD\s*(AA|\d+)(?:\s|$)");
    let amd_whole: Option<String> = re_amd_suffix
        .find(&adopted_str_val)
        .map(|m| m.as_str().to_string());
    if let Some(whole) = amd_whole {
        let trimmed = whole.trim();
        let re_prefix = crate::regex_cache::cached_regex(r"(?i)^AMD\s*");
        let amd_number = re_prefix.replace(trimmed, "").into_owned();
        extracted_supplements.push(SuppData {
            is_amendment: true,
            number: Some(amd_number),
            year: None,
            separator: "+".to_string(),
            amd_suffix_form: true,
        });
        adopted_str_val = re_amd_suffix.replace(&adopted_str_val, "").into_owned();
        adopted_str_val = adopted_str_val.trim().to_string();
    }

    let bsi_prefix = text(data, "type")
        .or_else(|| text(data, "publisher"))
        .unwrap_or_else(|| "BS".to_string());

    let mut adopted_id: Option<crate::conformance::Identifier> = None;

    let re_en_iso_iec = crate::regex_cache::cached_regex(r"^EN\s+(ISO/IEC|IEC|ISO)");
    let re_en_prefix = crate::regex_cache::cached_regex(r"^EN\s+");
    let re_cen_prefix = crate::regex_cache::cached_regex(r"^(EN|CEN|CLC|CR|ES|ENV|HD|CWA)");
    if re_en_iso_iec.is_match(&adopted_str_val) {
        let iso_iec_str = re_en_prefix.replace(&adopted_str_val, "").into_owned();
        let parsed = if iso_iec_str.starts_with("ISO") || iso_iec_str.contains("ISO/IEC") {
            Some(try_foreign("iso", &iso_iec_str)?)
        } else if iso_iec_str.starts_with("IEC") {
            Some(try_foreign("iec", &iso_iec_str)?)
        } else {
            None
        };
        if let Some(parsed) = &parsed {
            adopted_id = Some(cen_adopted_european_norm(parsed)?);
        } else {
            adopted_id = Some(try_foreign("cen_cenelec", &adopted_str_val)?);
        }
    } else if adopted_str_val.starts_with("ISO")
        || adopted_str_val.contains("ISO/IEC")
        || adopted_str_val.starts_with("IWA")
    {
        adopted_id = Some(try_foreign("iso", &adopted_str_val)?);
    } else if adopted_str_val.starts_with("IEC") {
        adopted_id = Some(try_foreign("iec", &adopted_str_val)?);
    // pubid#934 — the catalogue adopts an AAMI standard with the slash
    // joiner ("BS/AAMI ST79:2017"); the adopted string is the AAMI
    // flavour's own designation.
    } else if adopted_str_val.starts_with("AAMI") {
        adopted_id = Some(try_foreign("aami", &adopted_str_val)?);
    } else if re_cen_prefix.is_match(&adopted_str_val) {
        adopted_id = Some(try_foreign("cen_cenelec", &adopted_str_val)?);
    } else if adopted_str_val.starts_with("CISPR") {
        adopted_id = Some(try_foreign("iec", &adopted_str_val)?);
    }

    // A bare adopted identifier (no BSI prefix) is returned as-is — with
    // the printed reaffirmation put back on its own slot (relaton-fetch#62,
    // pubid#1009). The foreign identifier declares `reaffirmation_year`
    // (ISO does), so the marker renders and re-parses idempotently.
    if is_bare {
        let reaffirmation = text(data, "reaffirmation_year");
        if let (Some(crate::conformance::Identifier::Iso(iso)), Some(year)) =
            (adopted_id.as_mut(), reaffirmation)
        {
            iso.reaffirmation_year = Some(year);
        }
        return Ok(adopted_id.map(BsiBuilt::Adopted));
    }

    let Some(adopted_id) = adopted_id else {
        return Ok(None);
    };

    // AdoptedEuropeanNorm for CEN documents, else AdoptedInternational.
    let adopted_type = adopted_id
        .to_hash()
        .get("_type")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let wrapper_kind = if adopted_type.starts_with("pubid:cencenelec") {
        AdoptedEuropeanNorm
    } else {
        AdoptedInternationalStandard
    };

    let mut identifier = BsiIdentifier::empty(wrapper_kind);
    identifier.publisher = Some(bsi_prefix);
    identifier.base = Some(Box::new(BsiBase::Foreign(Box::new(adopted_id))));
    identifier.edition = final_edition;
    identifier.translation_lang = text(data, "translation_lang");
    identifier.translation_upper = text(data, "translation_upper");
    identifier.translation_suffix_type = text(data, "translation_suffix_type");
    identifier.reaffirmation_year = text(data, "reaffirmation_year");

    if !extracted_supplements.is_empty() {
        identifier = wrap_with_consolidated(identifier, &extracted_supplements);
    }
    if data.contains_key("expert_commentary") || data.contains_key("expert_commentary_full") {
        identifier = wrap_with_expert_commentary(identifier, original);
    }
    Ok(Some(BsiBuilt::Bsi(identifier)))
}

impl BsiIdentifier {
    /// A foreign identifier kept behind the adopted-international-standard
    /// wrapper — the one BSI shape that carries another flavor's
    /// identifier on `base`. Only the set members need it (a bare adopted
    /// member, unreachable through the grammar); every other bare adopted
    /// string comes back as the foreign identifier itself
    /// (`BsiBuilt::Adopted`), as in the reference.
    fn from_foreign(foreign: crate::conformance::Identifier) -> BsiIdentifier {
        let mut identifier = BsiIdentifier::empty(AdoptedInternationalStandard);
        identifier.base = Some(Box::new(BsiBase::Foreign(Box::new(foreign))));
        identifier
    }
}
