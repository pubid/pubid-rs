//! Fuzz target: the parse -> render -> parse closure, plus the
//! deserialize closure, on arbitrary input.
//!
//! Whatever the bytes: when a flavor parses an input, rendering it and
//! re-parsing must land on the same canonical hash, and
//! `from_hash(to_hash())` must be hash-stable. A panic or an assertion
//! failure aborts the harness and libFuzzer records the input — the
//! differential-in-a-fuzzer that backs the property suite.

#![no_main]

use libfuzzer_sys::fuzz_target;
use pubid::conformance::Identifier;
use pubid::flavor_impl;

// Whether the parsed document is the BSI abbreviated national annex — one
// of the documented exceptions to the render closure.
//
// The reference parses the abbreviated annex (`NA0008`, `NA 0008`, the
// dash-joined `NA0001-NA0006`, and the written-out `NAS 1149` / `NAM 1113`,
// which the bsi grammar reads as an annex carrying a stage-letter number)
// into a stage-bearing NationalAnnex whose render is the wrapper face
// `NA to BS <n>`. That re-parses as a DIFFERENT document — the annex
// carrying `base: british-standard <n>` — so `parse(render(x)).to_hash !=
// x.to_hash` holds on gem main 5d291d7c too, and the bsi port mirrors the
// reference here. The AIA NAS family prints the same `NA` token (pubid#936),
// so that flavor's seed corpus reaches it.
//
// The condition is the parsed shape, not an input spelling: a
// `pubid:bsi:national-annex` hash with no `base` is exactly the abbreviated
// face (its wrapper face carries `base`), and every such seed in the corpus
// drifts while every other bsi seed is stable.
//
// DELETE THIS ARM when pubid/pubid#951 is fixed and the mirror follows: the
// deserialize closure still binds on these inputs.
//
// The other exception is the IEC draft-stage supplement: the reference
// prints the typed-stage abbreviation upper-cased (`IEC 60038-1/WD AMD 1`,
// `…/WDCOR 1`, `…/PWI AMD 1`) while its parser only accepts the mixed-case
// token (`WD Amd`, `WDCor`, `PWI Amd`), so `parse(render(x))` rejects its
// own render on the reference too. The port mirrors the render; the stage
// code is the condition (`wd_amd`, `pwi_amd`, `np_amd`, `anw_amd`,
// `wdcor`, `pwi_cor`, `np_cor`, `anw_cor`), looked up down the `base`
// chain (a second supplement layer hides the draft stage beneath the top
// one: `IEC 60038-1/WD Amd 1/COR1:2000`).
fuzz_target!(|data: &[u8]| {
    let input = String::from_utf8_lossy(data);
    for name in pubid::implemented_flavors() {
        let Some(impl_) = flavor_impl(name) else {
            continue;
        };
        let Ok(identifier) = impl_.parse(&input) else {
            continue; // a reject is fine; the closure only binds on parse
        };
        let hash = identifier.to_hash();
        // The deserialize closure: from_hash(to_hash()) keeps the hash.
        let rebuilt = Identifier::from_hash(&hash)
            .unwrap_or_else(|err| panic!("{name}: from_hash failed: {err}"));
        assert!(
            rebuilt.to_hash() == hash,
            "{name}: deserialize drift on {input:?}"
        );
        // The render closure: parse(render(x)) keeps the hash — for every
        // flavor but the two documented reference defects above.
        let abbreviated_bsi_national_annex = name == "bsi"
            && hash.get("_type").and_then(|value| value.as_str())
                == Some("pubid:bsi:national-annex")
            && hash.get("base").is_none();
        let mut iec_draft_stage_supplement = false;
        let mut node = &hash;
        loop {
            if name == "iec"
                && matches!(
                    node.get("stage").and_then(|value| value.as_str()),
                    Some(
                        "wd_amd"
                            | "pwi_amd"
                            | "np_amd"
                            | "anw_amd"
                            | "wdcor"
                            | "pwi_cor"
                            | "np_cor"
                            | "anw_cor"
                    )
                )
            {
                iec_draft_stage_supplement = true;
                break;
            }
            match node.get("base") {
                Some(base) => node = base,
                None => break,
            }
        }
        if abbreviated_bsi_national_annex || iec_draft_stage_supplement {
            continue;
        }
        let rendered = identifier.to_human();
        let reparsed = impl_
            .parse(&rendered)
            .unwrap_or_else(|err| panic!("{name}: render {rendered:?} does not re-parse: {err}"));
        assert!(
            reparsed.to_hash() == hash,
            "{name}: render drift on {input:?} -> {rendered:?}"
        );
    }
});
