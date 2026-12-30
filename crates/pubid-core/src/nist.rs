//! The `nist` flavor: the National Institute of Standards and Technology's
//! designations (and their NBS-era predecessors) — the largest single
//! conformance-corpus flavor, the 21-class surface the pubid gem's
//! `Pubid::Nist` carries (`lib/pubid/nist/`).
//!
//! ```text
//! NIST SP 800-53r5                            Special Publication, revised
//! NIST SP 800-57pt1r4                         a part and a revision
//! NIST SP 800-140Br1 2pd                      a letter part and a draft stage
//! NIST FIPS 140-3                             FIPS (the official "FIPS PUB" face)
//! FIPS PUB 197                                the printed FIPS face
//! NIST IR 8115r1/Upd1-202103                  Interagency Report with an update
//! NIST HB 44e2-1955                           the Handbook dash-year edition
//! NIST TN 1297-1993                           the TN "date IS edition" rule
//! NBS CIRC 13e11sup1928                       NBS Circular with a supplement
//! NBS CIRC 15-April1909                       a historical month-year edition
//! NBS LC 1088(spa)                            Letter Circular, a translation
//! NBS CRPL 1-2pt3-1supA                       a CRPL report
//! NBS RPT 2447pt7                             an NBS Report
//! NBS MONO 113v1                              a Monograph volume
//! NBS MP 260e1965                             a Miscellaneous Publication
//! NBS CS 0-30                                 a Commercial Standard
//! NBS CS-E 104e1943                           the emergency Commercial Standard
//! NBS CSM v6n1                                Commercial Standards Monthly
//! NIST GCR 23-045-upd1                        a Grant/Contractor Report
//! NIST NCSTAR 1-1av1                          an NCSTAR report
//! NIST OWMWP 06-13e2018                       the OWMWP proceedings
//! NBS NSRDS 35v1                              an NSRDS volume
//! NIST NWIRP GCR 1-2                          a compound series (the MR face dots)
//! NIST.AMS.300-8r1-upd1                       the untyped base class, MR form
//! 800-90B                                     the default-series SP citation
//! ```
//!
//! The artifact is the contract: parse runs through the vendored
//! pubid-grammar envelope (`artifacts/nist.json`, byte-copied at the pinned
//! `grammar_ref` — see `/pins.yaml`), whose single `identifier` entry binds a
//! flat capture wire (every binding path is the capture's own name). The gem
//! still parses through its Parslet `parser.rb`; the envelope is the PEG port
//! of exactly that grammar, so the capture names line up and the builder is
//! the gem's `builder.rb` + `caster.rb` + `router.rb` +
//! `parser_output_normalizer.rb` + `circular_supplement_builder.rb`.
//!
//! The pre-parser (`preprocessor.rs`) is the gem's `preprocessor.rb` plus
//! `data/nist/update_codes.yaml`, stage for stage — its order is
//! load-bearing.
//!
//! Two render conventions are the reference's and are easy to lose:
//!
//! - a present-but-empty supplement renders `sup` while an absent one renders
//!   nothing (and emits the URN's trailing `supp` instead);
//! - the number-less historical series (`NBS CSM v6n1`, `NBS.CIRC.e2`) carry
//!   no `number`, because the renderer reads `number` to decide whether the
//!   edition glues or takes a separator (the gem's
//!   `nist-numberless-historical-series` hand-off).

pub mod builder;
pub mod model;
pub mod preprocessor;

use serde_json::Value;

use crate::artifact::nist_artifact;
use crate::error::{Error, Result};
use builder::{artifact_to_tree, NistBuilder, NistFailure, Tree};
pub use model::{
    NistCode, NistEdition, NistIdentifier, NistKind, NistPart, NistStage, NistSupplement,
    NistUpdate, SP_SUBSERIES,
};
pub use preprocessor::{preprocess, Preprocessed};

/// The compiled-pattern cache: the reference builds a handful of fixed
/// regexes per call site; compiling them on every row is the difference
/// between a second and minutes over the 19,833-row corpus.
pub(crate) fn re(pattern: &'static str) -> &'static regex::Regex {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};

    static CACHE: OnceLock<Mutex<HashMap<&'static str, &'static regex::Regex>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let mut guard = cache.lock().expect("regex cache lock");
    if let Some(compiled) = guard.get(pattern) {
        return compiled;
    }
    let compiled: &'static regex::Regex =
        Box::leak(Box::new(crate::regex_cache::cached_regex(pattern)));
    guard.insert(pattern, compiled);
    compiled
}

/// The artifact entry the grammar exposes.
pub const ENTRY: &str = "identifier";

/// Parse an input spelling into a NIST identifier.
pub fn parse(input: &str) -> Result<NistIdentifier> {
    NistIdentifier::parse(input)
}

impl NistIdentifier {
    /// Parse an input spelling into a NIST identifier (the flavor's
    /// `FlavorImpl` entry).
    pub fn parse(input: &str) -> Result<Self> {
        parse_impl(input).map_err(Error::from)
    }
}

/// The parse pipeline: strip the shared "(all parts)" suffix, preprocess, run
/// the grammar, then build (`Nist.parse` + `Parser.class_parse_with_preprocessing`
/// + `Builder#build`).
fn parse_impl(input: &str) -> std::result::Result<NistIdentifier, NistFailure> {
    // The shared Grammar strips a trailing "(all parts)", but the NIST
    // preprocessor runs first and would swallow it — strip before it.
    let (stripped, all_parts) = match input.find("(all parts)") {
        Some(position) => (
            format!(
                "{}{}",
                &input[..position],
                &input[position + "(all parts)".len()..]
            ),
            true,
        ),
        None => (input.to_string(), false),
    };
    let preprocessed: Preprocessed = preprocess(&stripped);
    let artifact = nist_artifact().map_err(NistFailure::Failed)?;
    let bound = artifact
        .parse_and_bind(ENTRY, &preprocessed.cleaned)
        .map_err(|error| NistFailure::Failed(Error::Parse(Box::new(error))))?;
    let mut tree: Tree = artifact_to_tree(&bound);
    if all_parts {
        tree.insert("all_parts".to_string(), Value::Bool(true));
    }
    let builder = NistBuilder;
    builder.build(&tree, preprocessed.mr).map_err(Into::into)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    /// Parse `input`, then attest all four surfaces against the reference
    /// gem's own output (`Pubid::Nist.parse(input)`): the canonical hash,
    /// the human render, the URN, and the `from_hash(to_hash())` round
    /// trip.
    fn assert_faces(input: &str, hash: Value, human: &str, urn: &str) {
        let identifier = parse(input).unwrap_or_else(|err| panic!("{input:?}: {err}"));
        assert_eq!(identifier.to_hash(), hash, "{input:?} hash");
        assert_eq!(identifier.to_human(), human, "{input:?} human");
        assert_eq!(identifier.to_urn(), urn, "{input:?} urn");

        let rebuilt = NistIdentifier::from_hash(&hash).expect("from_hash");
        assert_eq!(rebuilt.to_hash(), hash, "{input:?} round trip");
    }

    #[test]
    fn special_publication_revisions_and_parts() {
        assert_faces(
            "NIST SP 800-53r5",
            json!({
                "_type": "pubid:nist:special-publication",
                "number": "800-53",
                "edition": {"type": "r", "id": "5"},
                "publisher": "NIST",
                "series": "SP",
                "subseries": "800",
            }),
            "NIST SP 800-53r5",
            "urn:nist:sp:800-53.r5.supp",
        );
        assert_faces(
            "NIST SP 800-57pt1r4",
            json!({
                "_type": "pubid:nist:special-publication",
                "number": "800-57",
                "part": {"type": "pt", "value": "1"},
                "edition": {"type": "r", "id": "4"},
                "publisher": "NIST",
                "series": "SP",
                "subseries": "800",
            }),
            "NIST SP 800-57pt1r4",
            "urn:nist:sp:800-57.r4.pt1.supp",
        );
        // A letter part and a draft stage.
        assert_faces(
            "NIST SP 800-140Br1 2pd",
            json!({
                "_type": "pubid:nist:special-publication",
                "number": "800-140",
                "part": {"value": "B"},
                "edition": {"type": "r", "id": "1"},
                "publisher": "NIST",
                "stage": {"id": "2", "type": "pd"},
                "series": "SP",
                "subseries": "800",
            }),
            "NIST SP 800-140Br1 2pd",
            "urn:nist:sp:800-140.r1.B.2pd.supp",
        );
        // A letter suffix on a revision keeps its case (`r1A`).
        assert_faces(
            "NIST SP 800-22r1A",
            json!({
                "_type": "pubid:nist:special-publication",
                "number": "800-22",
                "edition": {"type": "r", "id": "1A"},
                "publisher": "NIST",
                "series": "SP",
                "subseries": "800",
            }),
            "NIST SP 800-22r1A",
            "urn:nist:sp:800-22.r1A.supp",
        );
    }

    #[test]
    fn fips_official_pub_face_and_bare_spelling() {
        // The spelled NIST publisher renders the official "FIPS PUB" lead.
        assert_faces(
            "NIST FIPS 140-3",
            json!({
                "_type": "pubid:nist:federal-information-processing-standards",
                "number": "140-3",
                "publisher": "NIST",
                "series": "FIPS",
            }),
            "FIPS PUB 140-3",
            "urn:nist:fips:140-3.supp",
        );
        assert_faces(
            "FIPS PUB 197",
            json!({
                "_type": "pubid:nist:federal-information-processing-standards",
                "number": "197",
                "publisher": "NIST",
                "series": "FIPS",
            }),
            "FIPS PUB 197",
            "urn:nist:fips:197.supp",
        );
        // A bare "FIPS …" fills the series default publisher but keeps the
        // bare face (`publisher_was_parsed: false`).
        let bare = parse("FIPS 140-3").expect("bare FIPS parses");
        assert_eq!(
            bare.to_hash(),
            json!({
                "_type": "pubid:nist:federal-information-processing-standards",
                "number": "140-3",
                "publisher": "NIST",
                "series": "FIPS",
                "publisher_was_parsed": false,
            })
        );
        assert_eq!(bare.to_human(), "FIPS 140-3");
        assert_eq!(bare.to_urn(), "urn:nist:fips:140-3.supp");
    }

    #[test]
    fn interagency_report_update_and_handbook_dash_year() {
        assert_faces(
            "NIST IR 8115r1/Upd1-202103",
            json!({
                "_type": "pubid:nist:interagency-report",
                "number": "8115",
                "edition": {"type": "r", "id": "1"},
                "publisher": "NIST",
                "series": "IR",
                "update_component": {"number": "1", "year": "2021", "month": "03", "prefix": "slash"},
                "update": {"number": "1", "year": "2021", "month": "03", "prefix": "slash"},
            }),
            "NIST IR 8115r1/Upd1-202103",
            "urn:nist:ir:8115.r1./Upd1-202103.supp",
        );
        // The Handbook dash-year edition renders with a dash, not a dot.
        assert_faces(
            "NIST HB 44e2-1955",
            json!({
                "_type": "pubid:nist:handbook",
                "number": "44",
                "edition": {"type": "e", "id": "2", "additional_text": "1955"},
                "publisher": "NIST",
                "series": "HB",
            }),
            "NIST HB 44e2-1955",
            "urn:nist:hb:44.e2.1955.supp",
        );
        // A compound handbook number keeps its prefix (`105-1e2019`).
        assert_faces(
            "NIST HB 105-1e2019",
            json!({
                "_type": "pubid:nist:handbook",
                "number": "105-1",
                "edition": {"type": "e", "id": "2019"},
                "publisher": "NIST",
                "series": "HB",
            }),
            "NIST HB 105-1e2019",
            "urn:nist:hb:105-1.e2019.supp",
        );
    }

    #[test]
    fn technical_note_date_is_edition() {
        assert_faces(
            "NIST TN 1297-1993",
            json!({
                "_type": "pubid:nist:technical-note",
                "number": "1297",
                "edition": {"type": "e", "id": "1993"},
                "publisher": "NIST",
                "series": "TN",
            }),
            "NIST TN 1297e1993",
            "urn:nist:tn:1297.e1993.supp",
        );
        // The MR form keeps the `.Add.` tail.
        assert_faces(
            "NBS TN 467pt1.Add.",
            json!({
                "_type": "pubid:nist:technical-note",
                "number": "467",
                "part": {"type": "pt", "value": "1"},
                "publisher": "NBS",
                "series": "TN",
                "addendum": "true",
            }),
            "NBS TN 467pt1 Add.",
            "urn:nist:tn:467.pt1.supp.add.",
        );
    }

    #[test]
    fn a_historical_dash_edition_renders_after_the_update() {
        // The edition `-1` belongs to the update, not to the number: the
        // grammar reads it after the update, so the render keeps it there
        // (pubid#954).
        assert_faces(
            "NBS TN 7C/Upd89-1",
            json!({
                "_type": "pubid:nist:technical-note",
                "number": "7",
                "part": {"value": "C"},
                "edition": {"type": "-", "id": "1"},
                "publisher": "NBS",
                "series": "TN",
                "update_component": {"number": "89", "prefix": "slash"},
                "update": {"number": "89", "prefix": "slash"},
            }),
            "NBS TN 7C/Upd89-1",
            "urn:nist:tn:7.-1.C./Upd89.supp",
        );
    }

    #[test]
    fn circular_supplements_and_historical_editions() {
        assert_faces(
            "NBS CIRC 13e11sup1928",
            json!({
                "_type": "pubid:nist:circular",
                "number": "13",
                "edition": {"type": "e", "id": "11"},
                "publisher": "NBS",
                "series": "CIRC",
                "supplement": {"year": "1928"},
            }),
            "NBS CIRC 13e11sup1928",
            "urn:nist:circ:13.e11.supp-1928",
        );
        // A historical month-year edition renders `-April1909` and records
        // the legacy edition year.
        assert_faces(
            "NBS CIRC 15-April1909",
            json!({
                "_type": "pubid:nist:circular",
                "number": "15",
                "edition": {"type": "-", "additional_text": "April1909"},
                "publisher": "NBS",
                "series": "CIRC",
                "edition_year": "1909",
            }),
            "NBS CIRC 15-April1909",
            "urn:nist:circ:15.-April1909.supp",
        );
        // The dotted edition face re-reads as the `rev` form.
        assert_faces(
            "NBS CIRC 13e2.June1908",
            json!({
                "_type": "pubid:nist:circular",
                "number": "13",
                "edition": {"type": "e", "id": "2", "additional_text": "June1908"},
                "publisher": "NBS",
                "series": "CIRC",
            }),
            "NBS CIRC 13e2.June1908",
            "urn:nist:circ:13.e2.June1908.supp",
        );
    }

    #[test]
    fn letter_circular_translation_and_crpl_report() {
        assert_faces(
            "NBS LC 1088(spa)",
            json!({
                "_type": "pubid:nist:letter-circular",
                "number": "1088",
                "publisher": "NBS",
                "series": "LCIRC",
                "translation_component": {"code": "spa"},
                "translation": "(spa)",
            }),
            "NBS LC 1088(spa)",
            "urn:nist:lcirc:1088.supp:spa",
        );
        // The CRPL range form (`1-2_3-1`) canonicalises to `pt3-1`.
        assert_faces(
            "NBS CRPL 1-2pt3-1",
            json!({
                "_type": "pubid:nist:crpl-report",
                "number": "1-2",
                "part": {"type": "pt", "value": "3-1"},
                "publisher": "NBS",
                "series": "CRPL",
            }),
            "NBS CRPL 1-2pt3-1",
            "urn:nist:crpl:1-2.pt3-1.supp",
        );
    }

    #[test]
    fn report_monograph_mp_cs_and_series_defaults() {
        assert_faces(
            "NBS RPT 2447pt7",
            json!({
                "_type": "pubid:nist:report",
                "number": "2447",
                "part": {"type": "pt", "value": "7"},
                "publisher": "NBS",
                "series": "RPT",
            }),
            "NBS RPT 2447pt7",
            "urn:nist:rpt:2447.pt7.supp",
        );
        assert_faces(
            "NBS MONO 113v1",
            json!({
                "_type": "pubid:nist:monograph",
                "number": "113",
                "publisher": "NBS",
                "series": "MONO",
                "volume": "1",
            }),
            "NBS MONO 113v1",
            "urn:nist:mono:113.v1.supp",
        );
        assert_faces(
            "NBS MP 260e1965",
            json!({
                "_type": "pubid:nist:miscellaneous-publication",
                "number": "260",
                "edition": {"type": "e", "id": "1965"},
                "publisher": "NBS",
                "series": "MP",
            }),
            "NBS MP 260e1965",
            "urn:nist:mp:260.e1965.supp",
        );
        assert_faces(
            "NBS CS 0-30",
            json!({
                "_type": "pubid:nist:commercial-standard",
                "number": "0-30",
                "publisher": "NBS",
                "series": "CS",
            }),
            "NBS CS 0-30",
            "urn:nist:cs:0-30.supp",
        );
        assert_faces(
            "NBS CS-E 104e1943",
            json!({
                "_type": "pubid:nist:commercial-standard-emergency",
                "number": "104",
                "edition": {"type": "e", "id": "1943"},
                "publisher": "NBS",
                "series": "CS-E",
            }),
            "NBS CS-E 104e1943",
            "urn:nist:cs-e:104.e1943.supp",
        );
        // The emergency compound (`e104-43`) folds to `104e1943`.
        assert_faces(
            "NBS CS e104-43",
            json!({
                "_type": "pubid:nist:commercial-standard-emergency",
                "number": "104",
                "edition": {"type": "e", "id": "1943"},
                "publisher": "NBS",
                "series": "CS",
            }),
            "NBS CS-E 104e1943",
            "urn:nist:cs:104.e1943.supp",
        );
    }

    #[test]
    fn commercial_standards_monthly_volume_and_issue() {
        // The number-less historical series: the renderer reads `number`
        // for the separator decision, so it must stay unset.
        assert_faces(
            "NBS CSM v6n1",
            json!({
                "_type": "pubid:nist:commercial-standards-monthly",
                "part": {"type": "n", "value": "1"},
                "publisher": "NBS",
                "series": "CSM",
                "volume": "6",
            }),
            "NBS CSM v6n1",
            "urn:nist:csm:v6.n1.supp",
        );
    }

    #[test]
    fn gcr_ncstar_owmwp_nsrds_and_compound_series() {
        assert_faces(
            "NIST GCR 23-045-upd1",
            json!({
                "_type": "pubid:nist:grant-contractor-report",
                "number": "23-045",
                "publisher": "NIST",
                "series": "GCR",
                "update_component": {"number": "1", "prefix": "slash"},
                "update": {"number": "1", "prefix": "slash"},
            }),
            "NIST GCR 23-045/Upd1",
            "urn:nist:gcr:23-045./Upd1.supp",
        );
        assert_faces(
            "NIST NCSTAR 1-1av1",
            json!({
                "_type": "pubid:nist:ncstar",
                "number": "1-1a",
                "publisher": "NIST",
                "series": "NCSTAR",
                "volume": "1",
            }),
            "NIST NCSTAR 1-1av1",
            "urn:nist:ncstar:1-1a.v1.supp",
        );
        // NCSTAR keeps the lowercase letter in the compound number, and a
        // lone trailing letter is a part.
        assert_faces(
            "NIST NCSTAR 1A",
            json!({
                "_type": "pubid:nist:ncstar",
                "number": "1",
                "part": {"value": "A"},
                "publisher": "NIST",
                "series": "NCSTAR",
            }),
            "NIST NCSTAR 1A",
            "urn:nist:ncstar:1.A.supp",
        );
        assert_faces(
            "NIST OWMWP 06-13e2018",
            json!({
                "_type": "pubid:nist:owmwp",
                "number": "06-13",
                "edition": {"type": "e", "id": "2018"},
                "publisher": "NIST",
                "series": "OWMWP",
            }),
            "NIST OWMWP 06-13e2018",
            "urn:nist:owmwp:06-13.e2018.supp",
        );
        assert_faces(
            "NBS NSRDS 35v1",
            json!({
                "_type": "pubid:nist:nsrds",
                "number": "35",
                "publisher": "NBS",
                "series": "NSRDS",
                "volume": "1",
            }),
            "NBS NSRDS 35v1",
            "urn:nist:nsrds:35.v1.supp",
        );
        // A spaced compound series keeps its space in the value (the MR
        // face dots it).
        assert_faces(
            "NIST NWIRP GCR 1-2",
            json!({
                "_type": "pubid:nist:identifier",
                "number": "1-2",
                "publisher": "NIST",
                "series": "NWIRP GCR",
            }),
            "NIST NWIRP GCR 1-2",
            "urn:nist:nwirp gcr:1-2.supp",
        );
        // An untyped series falls back to the base class; a CRPL-band
        // series that is not one of the CRPL classes stays base too.
        assert_faces(
            "NBS BRPD-CRPL-D 1",
            json!({
                "_type": "pubid:nist:identifier",
                "number": "1",
                "publisher": "NBS",
                "series": "BRPD-CRPL-D",
            }),
            "NBS BRPD-CRPL-D 1",
            "urn:nist:brpd-crpl-d:1.supp",
        );
    }

    #[test]
    fn mr_format_round_trips_as_mr() {
        assert_faces(
            "NIST.AMS.300-8r1-upd1",
            json!({
                "_type": "pubid:nist:identifier",
                "number": "300-8",
                "edition": {"type": "r", "id": "1"},
                "publisher": "NIST",
                "series": "AMS",
                "update_component": {"number": "1", "prefix": "slash"},
                "parsed_format": "mr",
                "update": {"number": "1", "prefix": "slash"},
            }),
            "NIST.AMS.300-8r1-upd1",
            "urn:nist:ams:300-8.r1./Upd1.supp",
        );
        // A dot-separated FIPS record keeps its MR face.
        assert_faces(
            "NBS.FIPS.11-1e3009",
            json!({
                "_type": "pubid:nist:federal-information-processing-standards",
                "number": "11-1",
                "edition": {"type": "e", "id": "3009"},
                "publisher": "NBS",
                "series": "FIPS",
                "parsed_format": "mr",
            }),
            "NBS.FIPS.11-1e3009",
            "urn:nist:fips:11-1.e3009.supp",
        );
    }

    #[test]
    fn default_series_plain_number_and_bare_series_reference() {
        // The docnumber-shaped citation names an SP document and carries
        // the series' NIST publisher without printing it.
        assert_faces(
            "800-90B",
            json!({
                "_type": "pubid:nist:special-publication",
                "number": "800-90",
                "part": {"value": "B"},
                "publisher": "NIST",
                "series": "SP",
                "subseries": "800",
                "publisher_was_parsed": false,
            }),
            "SP 800-90B",
            "urn:nist:sp:800-90.B.supp",
        );
        assert_faces(
            "SP 800-53",
            json!({
                "_type": "pubid:nist:special-publication",
                "number": "800-53",
                "publisher": "NIST",
                "series": "SP",
                "subseries": "800",
                "publisher_was_parsed": false,
            }),
            "SP 800-53",
            "urn:nist:sp:800-53.supp",
        );
    }

    #[test]
    fn a_supplement_marker_renders_sup_and_the_urn_omits_it() {
        // The `suprev` marker is a structured supplement: it renders
        // `suprev` and emits `supprev` in the URN.
        assert_faces(
            "NBS.CIRC.154suprev",
            json!({
                "_type": "pubid:nist:circular",
                "number": "154",
                "publisher": "NBS",
                "series": "CIRC",
                "parsed_format": "mr",
                "supplement": {"has_revision": true},
            }),
            "NBS.CIRC.154suprev",
            "urn:nist:circ:154.supprev",
        );
        // A present-but-EMPTY supplement is the bare `sup` marker: it
        // renders `sup`, drops out of the hash, and emits NO URN segment
        // (while an absent supplement emits the URN's trailing `supp`).
        let bare = parse("NBS CIRC 154sup").expect("bare sup parses");
        assert_eq!(
            bare.to_hash(),
            json!({
                "_type": "pubid:nist:circular",
                "number": "154",
                "publisher": "NBS",
                "series": "CIRC",
            })
        );
        assert_eq!(bare.to_human(), "NBS CIRC 154sup");
        assert_eq!(bare.to_urn(), "urn:nist:circ:154");

        // …and an absent supplement renders nothing and emits `supp`.
        let absent = parse("NBS CIRC 154").expect("no supplement parses");
        assert_eq!(absent.to_human(), "NBS CIRC 154");
        assert_eq!(absent.to_urn(), "urn:nist:circ:154.supp");
    }

    #[test]
    fn rejected_input_is_an_error() {
        assert!(
            parse("NIST").is_err(),
            "a bare publisher is not an identifier"
        );
        assert!(parse("zzqx-nonsense-9714").is_err());
    }
}
