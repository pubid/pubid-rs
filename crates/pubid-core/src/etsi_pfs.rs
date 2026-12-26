//! The `etsi_pfs` flavor: the PFS-compiled twin of [`crate::etsi`].
//!
//! This is a **compiled** flavor: its grammar is pubid-grammar's
//! `definitions/etsi.pfs` compiled into the vendored
//! `artifacts/etsi_pfs.json` envelope — the largest corpus a compiled
//! flavor is bracketed against (24,718 rows). The definition declares the
//! ETSI scheme's canonical wire tags (`pubid:etsi:…`) and URN namespace
//! (`etsi`), so the twin registers beside the coded flavor as a parity
//! alias — one scheme, one `_type`, one global resolution — and builds the
//! coded [`EtsiIdentifier`].
//!
//! # What the compiled definition changes
//!
//! Only the bound wire map. Where the coded artifact flattens the number
//! face (the flavor re-reads the composed code from the input tail), the
//! compiled envelope binds the composed **number** directly, and its
//! declared **supplement run** binds `supplement_kind` as the bare face
//! (`A` / `C`) with the ordinal per item — the same last-wraps-first fold
//! over the base standard the coded flavor builds. The declared typed
//! stages, the `parts` list, the `ed.N` edition fold (`edition` →
//! `version` + `is_edition`) and the `(YYYY-MM)` date are the coded
//! flavor's own columns.
//!
//! # Routing
//!
//! The twin claims the coded flavor's prefixes, so detection keeps
//! resolving `ETSI …` to `etsi` (the crate's leading-token vote names
//! that flavor the owner and this module carries no arm). The twin is
//! reached through its own flavor name.

use serde_json::Value;

use crate::artifact::etsi_pfs_artifact;
use crate::bound::{capture_in, optional_at};
use crate::conformance::Identifier;
use crate::error::{Error, Result};
use crate::etsi::{EtsiIdentifier, EtsiKind};

use EtsiKind::*;

/// The `etsi_pfs` flavor's parse entry: the compiled envelope's bound hash
/// through the twin's builder cast, returning the coded ETSI identifier
/// (the scheme's single identity).
pub fn parse_entry(input: &str) -> Result<Identifier> {
    let artifact = etsi_pfs_artifact()?;
    let bound = artifact.parse_and_bind(EtsiIdentifier::ENTRY, input)?;
    Ok(Identifier::Etsi(build(&bound)?))
}

/// The builder cast: the standard's columns, then the supplement run folded
/// last-wraps-first (each entry wraps the previous result).
fn build(bound: &Value) -> Result<EtsiIdentifier> {
    let read = |key: &'static str| optional_at(bound, key).map(str::to_string);
    let parts = bound
        .get("parts")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| capture_in(item, "part").map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    // The edition fold: the declared `ed.N` face serializes as the
    // version plus the `is_edition` flag (the coded Version component).
    let (version, is_edition) = match (read("version"), read("edition")) {
        (Some(version), _) => (Some(version), false),
        (None, Some(edition)) => (Some(edition), true),
        _ => (None, false),
    };
    let mut current = EtsiIdentifier {
        kind: EtsiStandard,
        doc_type: read("type"),
        number: read("number").unwrap_or_default(),
        minor: read("minor"),
        parts,
        version,
        is_edition,
        year: read("year"),
        month: read("month"),
        base: None,
    };
    let supplements = bound
        .get("supplements")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    for supplement in supplements {
        // The run's items wrap their captures in a `supplement` node (the
        // declared supplement wrapper).
        let item = supplement
            .get("supplement")
            .cloned()
            .unwrap_or_else(|| supplement.clone());
        let kind = match optional_at(&item, "supplement_kind") {
            Some("A") => Amendment,
            Some("C") => Corrigendum,
            _ => continue,
        };
        // The ordinal is an INTEGER on the wire (the reference casts nil
        // to 0); a digit run the integer model cannot hold is an error,
        // never a silent 0.
        let number = match optional_at(&item, "supplement_number") {
            None => String::new(),
            Some(text) => {
                text.parse::<i64>().map_err(|_| Error::InvalidHash {
                    detail: format!("etsi supplement number is not a 64-bit integer: {text:?}"),
                })?;
                text.to_string()
            }
        };
        current = EtsiIdentifier {
            kind,
            doc_type: None,
            number,
            minor: None,
            parts: Vec::new(),
            version: None,
            is_edition: false,
            year: None,
            month: None,
            base: Some(Box::new(current)),
        };
    }
    Ok(current)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conformance::flavor_impl;

    /// The standard's columns: the composed number face, the dash parts,
    /// the version and the `(YYYY-MM)` date.
    #[test]
    fn parses_the_standard_faces() {
        let id = parse_entry("ETSI EG 200 053 V1.5.1 (2004-06)").unwrap();
        assert_eq!(
            id.to_hash(),
            serde_json::json!({
                "_type": "pubid:etsi:etsi-standard",
                "type": "EG",
                "number": "200 053",
                "version": "1.5.1",
                "year": "2004",
                "month": "06",
            })
        );
        assert_eq!(id.to_human(), "ETSI EG 200 053 V1.5.1 (2004-06)");
        assert_eq!(
            id.to_urn().as_deref(),
            Some("urn:etsi:eg:200 053:v1.5.1:2004-06")
        );

        let parts = parse_entry("ETSI EN 300 175-2").unwrap().to_hash();
        assert_eq!(parts["parts"], serde_json::json!(["2"]));
        let multi = parse_entry("ETSI EN 300 019-1-0 V2.1.2 (2003-09)")
            .unwrap()
            .to_hash();
        assert_eq!(multi["parts"], serde_json::json!(["1", "0"]));
    }

    /// The `ed.N` edition fold and the supplement run.
    #[test]
    fn the_edition_fold_and_the_supplement_run() {
        let edition = parse_entry("ETSI I-ETS 300 003 ed.1 (1991-08)")
            .unwrap()
            .to_hash();
        assert_eq!(edition["version"], "1");
        assert_eq!(edition["is_edition"], true);

        let amended = parse_entry("ETSI ETR 108/A1 ed.1 (1995-08)")
            .unwrap()
            .to_hash();
        assert_eq!(amended["_type"], "pubid:etsi:amendment");
        assert_eq!(amended["number"], 1);
        assert_eq!(amended["base"]["_type"], "pubid:etsi:etsi-standard");

        let chain = parse_entry("ETSI ETS 300 092-1/A1/C1 ed.1 (1994-04)")
            .unwrap()
            .to_hash();
        assert_eq!(chain["_type"], "pubid:etsi:corrigendum");
        assert_eq!(chain["base"]["_type"], "pubid:etsi:amendment");
    }

    /// The flavor is wired and detection keeps resolving the ETSI face to
    /// the coded flavor.
    #[test]
    fn the_flavor_is_wired_and_detection_stays_with_the_coded_flavor() {
        assert_eq!(flavor_impl("etsi_pfs").unwrap().name(), "etsi_pfs");
        let (flavor, _) = crate::resolver::detect_identifier("ETSI EN 300 175").unwrap();
        assert_eq!(flavor, "etsi");
    }
}
