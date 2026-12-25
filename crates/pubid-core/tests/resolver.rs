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
    assert_eq!(resolver_version(), "1.1.0");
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
