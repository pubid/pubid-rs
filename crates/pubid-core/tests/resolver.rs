//! The resolver tests: the citation bar and the render layer.
//!
//! The per-entry gate re-parses every entry's example under its own
//! flavor and asserts the rendered canonical URL against the attested
//! `example.url` — an entry whose pattern drifted from its citation
//! fails here rather than shipping. The rest pins the derived-slot
//! semantics (the arXiv DOI id's subject-class drop, the CELEX
//! zero-padding, the IHO series letters, the conditional W3C dated
//! path and draft revision path) and the error classes.

use pubid::conformance::flavor_impl;
use pubid::resolver::{resolve, resolver_table, resolver_version, ResolveError};

/// Every entry carries a source citation, matches on exactly one of
/// `type` / `type_prefix`, names a ported flavor, and its example
/// re-parses and re-renders to the attested URL.
#[test]
fn every_entry_is_attested_and_renders() {
    let table = resolver_table();
    assert!(!table.entries.is_empty(), "the mapping table is empty");
    for entry in &table.entries {
        assert!(
            !entry.source.trim().is_empty(),
            "entry {entry:?} carries no source citation"
        );
        assert!(
            entry.type_tag.is_some() ^ entry.type_prefix.is_some(),
            "entry for flavor {} must match on exactly one of type / type_prefix",
            entry.flavor
        );
        let Some(impl_) = flavor_impl(&entry.flavor) else {
            panic!("entry maps flavor {:?}, which is not ported", entry.flavor);
        };
        let identifier = impl_.parse(&entry.example.input).unwrap_or_else(|error| {
            panic!("example {:?} does not parse: {error}", entry.example.input)
        });
        let hash = identifier.to_hash();
        let type_tag = hash
            .get("_type")
            .and_then(serde_json::Value::as_str)
            .expect("parsed example carries a _type")
            .to_string();
        assert!(
            entry.matches(&hash),
            "entry for flavor {} does not match its own example's _type {type_tag}",
            entry.flavor
        );
        let resolved = resolve(&entry.example.input, Some(&entry.flavor)).unwrap_or_else(|error| {
            panic!(
                "example {:?} does not resolve: {error}",
                entry.example.input
            )
        });
        assert_eq!(resolved.url, entry.example.url, "canonical URL drifted");
        assert!(
            resolved.url.starts_with("https://"),
            "canonical URLs are https: {}",
            resolved.url
        );
    }
}

/// The table is versioned and carries its editorial notes.
#[test]
fn table_is_versioned() {
    assert_eq!(resolver_version(), "1.2.0");
    let table = resolver_table();
    assert!(!table.notes.is_empty(), "the table carries no notes");
}

/// The RFC entry renders the canonical RFC Editor URL, the info and
/// datatracker alternates, and the attested RFC DOI.
#[test]
fn rfc_resolves_with_doi_and_alternates() {
    let resolved = resolve("RFC 9110", Some("ietf")).expect("resolves");
    assert_eq!(resolved.url, "https://www.rfc-editor.org/rfc/rfc9110.html");
    assert_eq!(
        resolved.alternates,
        vec![
            "https://www.rfc-editor.org/info/rfc9110",
            "https://datatracker.ietf.org/doc/rfc9110/",
        ]
    );
    assert_eq!(resolved.doi.as_deref(), Some("10.17487/RFC9110"));
    assert_eq!(
        resolved.doi_url.as_deref(),
        Some("https://doi.org/10.17487/RFC9110")
    );
    assert_eq!(resolved.type_tag, "pubid:ietf:rfc");
}

/// The draft entry renders the revision-specific alternate only when
/// the input states a version.
#[test]
fn draft_revision_alternate_needs_a_version() {
    let with_version = resolve("draft-ietf-httpbis-messaging-19", Some("ietf")).expect("resolves");
    assert_eq!(
        with_version.url,
        "https://datatracker.ietf.org/doc/draft-ietf-httpbis-messaging/"
    );
    assert_eq!(
        with_version.alternates,
        vec!["https://datatracker.ietf.org/doc/draft-ietf-httpbis-messaging/19/"]
    );
    assert_eq!(with_version.doi, None);

    let without_version = resolve("draft-ietf-httpbis-messaging", Some("ietf")).expect("resolves");
    assert_eq!(
        without_version.url,
        "https://datatracker.ietf.org/doc/draft-ietf-httpbis-messaging/"
    );
    assert!(
        without_version.alternates.is_empty(),
        "no revision stated, no revision alternate"
    );
}

/// The arXiv id keeps the subject class; the DOI id drops it, per the
/// DOI line arXiv prints on the abs page.
#[test]
fn arxiv_id_and_doi_id() {
    let old = resolve("arXiv:math.GT/0309136", Some("arxiv")).expect("resolves");
    assert_eq!(old.url, "https://arxiv.org/abs/math.GT/0309136");
    assert_eq!(old.doi.as_deref(), Some("10.48550/arXiv.math/0309136"));

    let new = resolve("arXiv:0704.0001v1", Some("arxiv")).expect("resolves");
    assert_eq!(new.url, "https://arxiv.org/abs/0704.0001");
    assert_eq!(new.doi.as_deref(), Some("10.48550/arXiv.0704.0001"));
}

/// The EU ELI form per act kind, and the CELEX alternate with the
/// four-digit zero-padded number.
#[test]
fn eu_eli_and_celex_per_kind() {
    let reg = resolve("EU Regulation 1227/2011", Some("eu")).expect("resolves");
    assert_eq!(reg.url, "https://eur-lex.europa.eu/eli/reg/2011/1227/oj");
    assert_eq!(reg.doi, None);
    assert_eq!(
        reg.alternates,
        vec!["https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32011R1227"]
    );

    // Regulation 2016/679 exercises the padding: CELEX 32016R0679.
    let short = resolve("EU Regulation 2016/679", Some("eu")).expect("resolves");
    assert_eq!(short.url, "https://eur-lex.europa.eu/eli/reg/2016/679/oj");
    assert_eq!(
        short.alternates,
        vec!["https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32016R0679"]
    );

    let dir = resolve("EU Directive 2004/38", Some("eu")).expect("resolves");
    assert_eq!(dir.url, "https://eur-lex.europa.eu/eli/dir/2004/38/oj");
    assert_eq!(
        dir.alternates,
        vec!["https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32004L0038"]
    );
}

/// The IHO page slot follows the series letter per kind.
#[test]
fn iho_page_follows_the_series_letter() {
    let s = resolve("IHO S-411 2.0.0", Some("iho")).expect("resolves");
    assert_eq!(s.url, "https://iho.int/en/s-411");
    let b = resolve("IHO B-12 2.0.3", Some("iho")).expect("resolves");
    assert_eq!(b.url, "https://iho.int/en/b-12");
}

/// The JIS Webdesk detail page keys on the printed designation, its
/// spaces query-encoded; the parts trail hyphen-joined.
#[test]
fn jis_webdesk_detail_page() {
    let plain = resolve("JIS X 0208:1997", Some("jis")).expect("resolves");
    assert_eq!(
        plain.url,
        "https://webdesk.jsa.or.jp/books/W11M0090/index/?bunsyo_id=JIS%20X%200208:1997"
    );
    assert_eq!(plain.type_tag, "pubid:jis:japanese-industrial-standard");
    let part = resolve("JIS B 4126-10:2016", Some("jis")).expect("resolves");
    assert_eq!(
        part.url,
        "https://webdesk.jsa.or.jp/books/W11M0090/index/?bunsyo_id=JIS%20B%204126-10:2016"
    );
    let nested = resolve("JIS B 2005-2-1:2019", Some("jis")).expect("resolves");
    assert_eq!(
        nested.url,
        "https://webdesk.jsa.or.jp/books/W11M0090/index/?bunsyo_id=JIS%20B%202005-2-1:2019"
    );
}

/// The ETSI deliver directories: the kind directory, the number's
/// hundred bucket and the leaf (the digits plus the zero-padded
/// parts).
#[test]
fn etsi_deliver_directories() {
    let en = resolve("ETSI EN 300 451 V1.1.1 (2001-02)", Some("etsi")).expect("resolves");
    assert_eq!(
        en.url,
        "https://www.etsi.org/deliver/etsi_en/300400_300499/300451/"
    );
    let ts = resolve("ETSI TS 128 656 V11.3.0 (2016-08)", Some("etsi")).expect("resolves");
    assert_eq!(
        ts.url,
        "https://www.etsi.org/deliver/etsi_ts/128600_128699/128656/"
    );
    let part = resolve("ETSI EG 201 026-1 V1.1.1 (1997-07)", Some("etsi")).expect("resolves");
    assert_eq!(
        part.url,
        "https://www.etsi.org/deliver/etsi_eg/201000_201099/20102601/"
    );
    // Two parts nest into a four-digit leaf, and the first hundred's
    // bucket label starts at 001 (the probed 300001_300099 form).
    let nested = resolve("ETSI EN 300 019-1-0 V2.1.2 (2003-09)", Some("etsi")).expect("resolves");
    assert_eq!(
        nested.url,
        "https://www.etsi.org/deliver/etsi_en/300001_300099/3000190100/"
    );
}

/// The ETSI letter-prefixed and dotted kinds carry their own path
/// shape, and the 3-digit/6-digit buckets keep the number's width.
#[test]
fn etsi_prefix_and_dotted_kinds() {
    let gs = resolve("ETSI GS AFI 001 V1.1.1 (2011-06)", Some("etsi")).expect("resolves");
    assert_eq!(
        gs.url,
        "https://www.etsi.org/deliver/etsi_gs/AFI/001_099/001/"
    );
    let gr = resolve("ETSI GR SAI 001 V1.1.1 (2022-01)", Some("etsi")).expect("resolves");
    assert_eq!(
        gr.url,
        "https://www.etsi.org/deliver/etsi_gr/SAI/001_099/001/"
    );
    let gts = resolve("ETSI GTS 03.04 V3.1.0 (1995-01)", Some("etsi")).expect("resolves");
    assert_eq!(gts.url, "https://www.etsi.org/deliver/etsi_gts/03/0304/");
    let i_ets = resolve("ETSI I-ETS 300 305 ed.1 (1994-12)", Some("etsi")).expect("resolves");
    assert_eq!(
        i_ets.url,
        "https://www.etsi.org/deliver/etsi_i_ets/300300_300399/300305/"
    );
    let etr = resolve("ETSI ETR 059 ed.1 (1993-01)", Some("etsi")).expect("resolves");
    assert_eq!(
        etr.url,
        "https://www.etsi.org/deliver/etsi_etr/001_099/059/"
    );
    let sr = resolve("ETSI SR 003 232 V1.1.1 (2011-02)", Some("etsi")).expect("resolves");
    assert_eq!(
        sr.url,
        "https://www.etsi.org/deliver/etsi_sr/003200_003299/003232/"
    );
}

/// The ETSI kind with no deliver directory stays `Unmapped`: the
/// entry's `when` names only the kinds the directory serves, so the
/// ETS kind never renders a link the publisher does not carry.
#[test]
fn etsi_kind_without_a_deliver_directory_is_unmapped() {
    let error = resolve("ETSI ETS 300 012 ed.1 (1993-08)", Some("etsi"))
        .expect_err("ETS has no deliver directory");
    match error {
        ResolveError::Unmapped { flavor, type_tag } => {
            assert_eq!(flavor, "etsi");
            assert_eq!(type_tag, "pubid:etsi:etsi-standard");
        }
        other => panic!("expected Unmapped, got {other:?}"),
    }
}

/// The IALA product pages key on the lowercase designator; the annex
/// resolves to its base document's page.
#[test]
fn iala_product_pages_follow_the_kind_letter() {
    let g = resolve("IALA G1004 Ed 3", Some("iala")).expect("resolves");
    assert_eq!(g.url, "https://www.iala-aism.org/product/g1004");
    let r = resolve("IALA R0101 Ed 3.0", Some("iala")).expect("resolves");
    assert_eq!(r.url, "https://www.iala-aism.org/product/r0101");
    let s = resolve("IALA S1010 Ed 2.0", Some("iala")).expect("resolves");
    assert_eq!(s.url, "https://www.iala-aism.org/product/s1010");
    let m = resolve("IALA M0001 Ed 9.0", Some("iala")).expect("resolves");
    assert_eq!(m.url, "https://www.iala-aism.org/product/m0001");
    let c = resolve("IALA C0103-1 Ed 3.0", Some("iala")).expect("resolves");
    assert_eq!(c.url, "https://www.iala-aism.org/product/c0103-1");
    let annex = resolve("IALA G1045 Annex Ed 1", Some("iala")).expect("resolves");
    assert_eq!(annex.url, "https://www.iala-aism.org/product/g1045");
    let publication = resolve("IALA 14th-iala-symposium-report", Some("iala")).expect("resolves");
    assert_eq!(
        publication.url,
        "https://www.iala-aism.org/product/14th-iala-symposium-report"
    );
}

/// The IALA kinds with no product page stay `Unmapped` (an annex
/// too, when its base kind has none).
#[test]
fn iala_kinds_without_a_product_page_are_unmapped() {
    for input in [
        "IALA L2.1.11 Ed 2",
        "IALA A12-01",
        "S-201",
        "S-201 ANNEX B2",
    ] {
        let error = resolve(input, Some("iala")).expect_err("no IALA product page");
        assert!(
            matches!(error, ResolveError::Unmapped { ref flavor, .. } if flavor == "iala"),
            "{input}: got {error:?}"
        );
    }
}

/// The ISBN entry renders WorldCat's ISBN search on the
/// separator-free `raw` ISBN (no alternate: the documented Open
/// Library deep link could not be probed from this host).
#[test]
fn isbn_resolves_to_the_worldcat_isbn_search() {
    let hyphenated = resolve("ISBN 978-0-306-40615-7", Some("isbn")).expect("resolves");
    assert_eq!(
        hyphenated.url,
        "https://search.worldcat.org/search?q=bn:9780306406157"
    );
    assert!(hyphenated.alternates.is_empty());
    let isbn10 = resolve("ISBN 0-306-40615-2", Some("isbn")).expect("resolves");
    assert_eq!(
        isbn10.url,
        "https://search.worldcat.org/search?q=bn:0306406152"
    );
    let raw = resolve("ISBN 9783161484100", Some("isbn")).expect("resolves");
    assert_eq!(
        raw.url,
        "https://search.worldcat.org/search?q=bn:9783161484100"
    );
}

/// The W3C dated alternate renders only when the identifier carries a
/// date and its kind prints a maturity token.
#[test]
fn w3c_dated_alternate_is_conditional() {
    let dated = resolve("W3C CR-exi-20091208", Some("w3c")).expect("resolves");
    assert_eq!(dated.url, "https://www.w3.org/TR/exi/");
    assert_eq!(
        dated.alternates,
        vec!["https://www.w3.org/TR/2009/CR-exi-20091208/"]
    );
}

/// The UN symbol slot joins the path tokens with the trailing number.
#[test]
fn un_symbol_joins_the_path() {
    let resolved = resolve("A/RES/78/1", Some("un")).expect("resolves");
    assert_eq!(resolved.url, "https://docs.un.org/en/A/RES/78/1");
}

/// Detection resolves an unambiguous input without naming a flavor.
#[test]
fn detection_resolves_the_unambiguous_input() {
    let resolved = resolve("doi:10.1000/182", None).expect("resolves");
    assert_eq!(resolved.flavor, "doi");
    assert_eq!(resolved.url, "https://doi.org/10.1000/182");
    assert_eq!(resolved.alternates, vec!["https://dx.doi.org/10.1000/182"]);
}

/// A parsed identifier with no attested mapping is `Unmapped`, not a
/// parse failure.
#[test]
fn unmapped_flavor_is_unmapped() {
    let error = resolve("ANSI 802.3-2012", Some("ansi"))
        .expect_err("ansi carries no attested landing page");
    match error {
        ResolveError::Unmapped { flavor, type_tag } => {
            assert_eq!(flavor, "ansi");
            assert_eq!(type_tag, "pubid:ansi:standard");
        }
        other => panic!("expected Unmapped, got {other:?}"),
    }
}

/// An input no flavor accepts is a rejection.
#[test]
fn rejected_input_is_rejected() {
    let error = resolve("this is not an identifier of any ported flavor", None)
        .expect_err("rejection expected");
    assert!(
        matches!(error, ResolveError::Rejected { .. }),
        "got {error}"
    );
}

/// An ambiguous input names the flavors and requires `--flavor`.
#[test]
fn ambiguous_input_names_the_flavors() {
    // `S-411 1.2.1` parses under both the wmo (S-100 spec) and the
    // iho (S-series) flavors — the canonical ambiguity case.
    let error = resolve("S-411 1.2.1", None).expect_err("ambiguity expected");
    match error {
        ResolveError::Ambiguous { flavors } => {
            assert!(flavors.contains(&"wmo".to_string()), "got {flavors:?}");
            assert!(flavors.contains(&"iho".to_string()), "got {flavors:?}");
            // Naming the flavor resolves the ambiguity: the wmo pick
            // parses (then unmapped — wmo carries no attested page),
            // the iho pick renders its series landing page.
            match resolve("S-411 1.2.1", Some("wmo")) {
                Err(ResolveError::Unmapped { flavor, .. }) => assert_eq!(flavor, "wmo"),
                other => panic!("expected Unmapped for the wmo pick, got {other:?}"),
            }
            let resolved = resolve("S-411 1.2.1", Some("iho")).expect("resolves");
            assert_eq!(resolved.url, "https://iho.int/en/s-411");
        }
        other => panic!("expected Ambiguous, got {other:?}"),
    }
}

/// An unknown flavor name is its own error class.
#[test]
fn unknown_flavor_name_is_its_own_error() {
    let error = resolve("RFC 9110", Some("nosuchflavor")).expect_err("rejection expected");
    match error {
        ResolveError::UnknownFlavor { name } => {
            assert_eq!(name, "nosuchflavor");
        }
        other => panic!("expected UnknownFlavor, got {other:?}"),
    }
}

/// The ITU pages: recommendation series landings, report publication
/// pages, resolutions (with the dated revision alternate), handbooks,
/// radio regulations (dated and undated landings) and the operational
/// bulletin page. The unattested facets (edition word, series-less
/// report, annex, supplement) stay `Unmapped`.
#[test]
fn itu_pages_follow_the_sector_and_code() {
    let rec = resolve("ITU-T G.711", Some("itu")).expect("resolves");
    assert_eq!(rec.url, "https://www.itu.int/rec/T-REC-G.711/en");
    let subseries = resolve("ITU-T G.722.2", Some("itu")).expect("resolves");
    assert_eq!(subseries.url, "https://www.itu.int/rec/T-REC-G.722.2/en");
    let radio = resolve("ITU-R BT.2020", Some("itu")).expect("resolves");
    assert_eq!(radio.url, "https://www.itu.int/rec/R-REC-BT.2020/en");
    // A stated date still lands on the series page (the latest edition).
    let dated = resolve("ITU-T G.711 (11/1988)", Some("itu")).expect("resolves");
    assert_eq!(dated.url, "https://www.itu.int/rec/T-REC-G.711/en");

    let report = resolve("Report ITU-R BT.2020-1 (2000)", Some("itu")).expect("resolves");
    assert_eq!(report.url, "https://www.itu.int/pub/R-REP-BT.2020");

    let resolution = resolve("Resolution ITU-R 1-9 (2023)", Some("itu")).expect("resolves");
    assert_eq!(resolution.url, "https://www.itu.int/pub/R-RES-R.1");
    assert_eq!(
        resolution.alternates,
        vec!["https://www.itu.int/pub/R-RES-R.1-9-2023"]
    );
    let undated_resolution = resolve("Resolution ITU-R 1", Some("itu")).expect("resolves");
    assert_eq!(undated_resolution.url, "https://www.itu.int/pub/R-RES-R.1");
    assert!(
        undated_resolution.alternates.is_empty(),
        "no year, no dated revision alternate"
    );

    let handbook = resolve("ITU-R 23.HDB", Some("itu")).expect("resolves");
    assert_eq!(handbook.url, "https://www.itu.int/pub/R-HDB-23");

    let dated_rr = resolve("ITU-R RR (2020)", Some("itu")).expect("resolves");
    assert_eq!(dated_rr.url, "https://www.itu.int/pub/R-REG-RR-2020");
    let undated_rr = resolve("ITU-R RR", Some("itu")).expect("resolves");
    assert_eq!(undated_rr.url, "https://www.itu.int/pub/R-REG-RR");

    let bulletin = resolve("ITU OB No. 1096 - 15.III.2016", Some("itu")).expect("resolves");
    assert_eq!(bulletin.url, "https://www.itu.int/pub/T-SP-OB.1096");
}

/// The ITU shapes with no attested page stay `Unmapped`, not a render
/// failure.
#[test]
fn itu_unattested_facets_are_unmapped() {
    for input in [
        "ITU-T E.250 bis (12/1972)",
        "ITU-R 01-201",
        "Report ITU-R 2205",
        "ITU-T A.23 Annex A (06/2014)",
        "ITU-T H Suppl. 1",
    ] {
        let error = resolve(input, Some("itu")).expect_err("no attested ITU page");
        assert!(
            matches!(error, ResolveError::Unmapped { ref flavor, .. } if flavor == "itu"),
            "{input}: got {error:?}"
        );
    }
}

/// The NIST DOI rows: `10.6028/NIST.{series}.{number}{part}{edition}{volume}`,
/// with the year-form `e` edition (the publication date) and the
/// handbook dash year outside the DOI id.
#[test]
fn nist_dois_follow_the_series_number_edition() {
    let sp = resolve("NIST SP 800-57pt1r4", Some("nist")).expect("resolves");
    assert_eq!(sp.url, "https://doi.org/10.6028/NIST.SP.800-57pt1r4");
    assert_eq!(sp.doi.as_deref(), Some("10.6028/NIST.SP.800-57pt1r4"));
    assert_eq!(
        sp.doi_url.as_deref(),
        Some("https://doi.org/10.6028/NIST.SP.800-57pt1r4")
    );
    let letter = resolve("NIST SP 800-140Br1", Some("nist")).expect("resolves");
    assert_eq!(letter.url, "https://doi.org/10.6028/NIST.SP.800-140Br1");
    let volume = resolve("NIST SP 1000-5v1", Some("nist")).expect("resolves");
    assert_eq!(volume.url, "https://doi.org/10.6028/NIST.SP.1000-5v1");

    let fips = resolve("NIST FIPS 140-3", Some("nist")).expect("resolves");
    assert_eq!(fips.url, "https://doi.org/10.6028/NIST.FIPS.140-3");
    let ir = resolve("NIST IR 8115r1", Some("nist")).expect("resolves");
    assert_eq!(ir.url, "https://doi.org/10.6028/NIST.IR.8115r1");
    // The TN year-form edition is the publication date, not a DOI token.
    let tn = resolve("NIST TN 1297e1993", Some("nist")).expect("resolves");
    assert_eq!(tn.url, "https://doi.org/10.6028/NIST.TN.1297");

    let ams = resolve("NIST AMS 100-45r1", Some("nist")).expect("resolves");
    assert_eq!(ams.url, "https://doi.org/10.6028/NIST.AMS.100-45r1");
    let gcr = resolve("NIST GCR 01-820", Some("nist")).expect("resolves");
    assert_eq!(gcr.url, "https://doi.org/10.6028/NIST.GCR.01-820");
    let ncstar = resolve("NIST NCSTAR 1-1Av1", Some("nist")).expect("resolves");
    assert_eq!(ncstar.url, "https://doi.org/10.6028/NIST.NCSTAR.1-1Av1");
}

/// The NIST update/draft stages and the historical NBS-published rows
/// stay `Unmapped`.
#[test]
fn nist_unattested_shapes_are_unmapped() {
    for input in [
        "NIST IR 8115r1/Upd1-202103",
        "NBS SP 236e1970",
        "NIST HB 44e2-1955",
    ] {
        let error = resolve(input, Some("nist")).expect_err("no attested NIST DOI");
        assert!(
            matches!(error, ResolveError::Unmapped { ref flavor, .. } if flavor == "nist"),
            "{input}: got {error:?}"
        );
    }
}

/// The IEEE legacy standard deep links: the dotted designation with
/// underscores plus the year. Amendments, P-prefixed approved drafts
/// and non-IEEE-published rows stay `Unmapped`.
#[test]
fn ieee_legacy_standard_deep_links() {
    for (input, url) in [
        (
            "IEEE Std 802.3-2022",
            "https://standards.ieee.org/standard/802_3-2022.html",
        ),
        (
            "IEEE Std C95.1-2019",
            "https://standards.ieee.org/standard/C95_1-2019.html",
        ),
        (
            "IEEE Std 1003.1-1988",
            "https://standards.ieee.org/standard/1003_1-1988.html",
        ),
        (
            "IEEE Std C37.06.1-2000",
            "https://standards.ieee.org/standard/C37_06_1-2000.html",
        ),
    ] {
        let resolved = resolve(input, Some("ieee")).expect("resolves");
        assert_eq!(resolved.url, url, "{input}");
    }
    for input in [
        "IEEE Std 802.11-2012/Amd 1-2015",
        "IEEE Approved Std P1512.4Rev44, Sep 2006",
        "ANSI C135.14-1979",
    ] {
        let error = resolve(input, Some("ieee")).expect_err("no legacy page");
        assert!(
            matches!(error, ResolveError::Unmapped { ref flavor, .. } if flavor == "ieee"),
            "{input}: got {error:?}"
        );
    }
}

/// The ASTM store product keys per kind, and the kinds without an
/// attested key staying `Unmapped`.
#[test]
fn astm_store_keys_per_kind() {
    for (input, url) in [
        (
            "ASTM A204/A204M-17(2022)",
            "https://store.astm.org/a0204_a0204m-17r22.html",
        ),
        ("ASTM D1234-13", "https://store.astm.org/d1234-13.html"),
        (
            "ASTM D519-04 (R2013)",
            "https://store.astm.org/d0519-04r13.html",
        ),
        (
            "ASTM E2701-13(2020)e1",
            "https://store.astm.org/e2701-13r20e01.html",
        ),
        (
            "ASTM MNL1-9TH-EB",
            "https://store.astm.org/mnl1-9th-eb.html",
        ),
        (
            "ASTM MONO12-4TH-EB",
            "https://store.astm.org/mono12-4th-eb.html",
        ),
        ("ASTM DS11-S1-EB", "https://store.astm.org/ds11-s1-eb.html"),
        ("ASTM DS55S-S1-EB", "https://store.astm.org/ds55s1-eb.html"),
        (
            "ASTM RR:A01-1001",
            "https://store.astm.org/rr-a01-1001.html",
        ),
        ("ASTM ADJD2148", "https://store.astm.org/adjd2148.html"),
        ("TR1-EB", "https://store.astm.org/tr1-eb.html"),
    ] {
        let resolved = resolve(input, Some("astm")).expect("resolves");
        assert_eq!(resolved.url, url, "{input}");
    }
    for input in [
        "ASTM D1234",
        "ASTM ADJF3504-EA",
        "ASTM MNLTP15-EB",
        "ISO/ASTMTR52905-EB",
        "ASTM 52303-24e1",
    ] {
        let error = resolve(input, Some("astm")).expect_err("no attested store key");
        assert!(
            matches!(error, ResolveError::Unmapped { ref flavor, .. } if flavor == "astm"),
            "{input}: got {error:?}"
        );
    }
}

/// The SAE 10.4271 DOI document ids.
#[test]
fn sae_dois_follow_the_document_id() {
    for (input, url) in [
        ("SAE AMS4121J", "https://doi.org/10.4271/AMS4121J"),
        (
            "SAE AMS-QQ-A-250/4B",
            "https://doi.org/10.4271/AMSQQA250/4B",
        ),
        ("SAE J3016_202104", "https://doi.org/10.4271/J3016_202104"),
        (
            "SAE J3117/2_202209",
            "https://doi.org/10.4271/J3117/2_202209",
        ),
        ("SAE AS5259/7A_A1", "https://doi.org/10.4271/AS5259/7A"),
        (
            "SAE AMS5354G:2018 (R2023)",
            "https://doi.org/10.4271/AMS5354G",
        ),
    ] {
        let resolved = resolve(input, Some("sae")).expect("resolves");
        assert_eq!(resolved.url, url, "{input}");
        assert_eq!(resolved.doi_url.as_deref(), Some(url), "{input}");
    }
}

/// The ECMA technical-report landing page and the memento PDF (with
/// the mementos index as the alternate).
#[test]
fn ecma_technical_reports_and_mementos() {
    let tr = resolve("ECMA TR/100 ed1", Some("ecma")).expect("resolves");
    assert_eq!(
        tr.url,
        "https://www.ecma-international.org/publications-and-standards/technical-reports/ecma-tr-100/"
    );
    let memory = resolve("ECMA MEM/1962", Some("ecma")).expect("resolves");
    assert_eq!(
        memory.url,
        "https://ecma-international.org/wp-content/uploads/Ecma-memento-1962-public.pdf"
    );
    assert_eq!(
        memory.alternates,
        vec!["https://ecma-international.org/publications-and-standards/mementos/"]
    );
}

/// The OIML recommendation pages (number-keyed), and the other OIML
/// series staying `Unmapped`.
#[test]
fn oiml_recommendation_pages() {
    let part = resolve("OIML R 35-1:2007", Some("oiml")).expect("resolves");
    assert_eq!(
        part.url,
        "https://www.oiml.org/en/publications/recommendations/35/"
    );
    let plain = resolve("OIML R 106", Some("oiml")).expect("resolves");
    assert_eq!(
        plain.url,
        "https://www.oiml.org/en/publications/recommendations/106/"
    );
    let guide = resolve("OIML G 14:2011", Some("oiml")).expect_err("no guide page");
    assert!(
        matches!(guide, ResolveError::Unmapped { ref flavor, .. } if flavor == "oiml"),
        "got {guide:?}"
    );
}

/// The OMG specification pages key on the acronym (a slash in the
/// acronym is a path segment).
#[test]
fn omg_specification_pages() {
    let uml = resolve("OMG UML 2.5.1", Some("omg")).expect("resolves");
    assert_eq!(uml.url, "https://www.omg.org/spec/UML/");
    let fibo = resolve("OMG EDMC-FIBO/BE 1.1", Some("omg")).expect("resolves");
    assert_eq!(fibo.url, "https://www.omg.org/spec/EDMC-FIBO/BE/");
    let vsipl = resolve("OMG VSIPL++ 1.3", Some("omg")).expect("resolves");
    assert_eq!(vsipl.url, "https://www.omg.org/spec/VSIPL++/");
}
