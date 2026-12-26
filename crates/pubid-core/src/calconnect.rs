//! The coded `calconnect` flavor: the CalConnect standards (`CC 11001:2024`
//! and the `/series` faces `CC/DIR 10006:2019`, `CC/A 0812-1:2008`,
//! `CC/WD 51017:2024-07-23`).
//!
//! This is the **coded** port of the scheme whose compiled twin landed first
//! (`calconnect_pfs`, pubid/pubid-rs#50): the definition declares the
//! scheme's canonical wire tag (`pubid:calconnect:standard`) and URN
//! namespace (`calconnect`), so the twin carries the identity and this port
//! adds only the second parse lane — the coded grammar's bound map
//! (`number`, `series`, `year`, `month`, `day` and the separator captures
//! the code reads positionally) read into that same
//! [`CalconnectIdentifier`]. Every row's hash / human / URN is therefore
//! byte-identical with the twin's, exactly as `doi_pfs` / `cen_pfs` return
//! their coded flavors' identities in the other direction.
//!
//! The flavor's parse entry returns the fleet [`Identifier`] because the
//! identity is the twin's (the `flavor_impls!` `entry = …` form, the bsi
//! precedent).
//!
//! **Routing**: the `CC` leading token stays with `calconnect_pfs`, which
//! claimed it while no coded flavor existed; both build the same identity, so
//! a detection vote is unchanged whichever of the two is reached by name.

use serde_json::Value;

use crate::artifact::calconnect_artifact;
use crate::bound::bound_str;
use crate::calconnect_pfs::CalconnectIdentifier;
use crate::conformance::Identifier;
use crate::error::Result;

/// The artifact entry the coded grammar exposes.
pub const ENTRY: &str = "identifier";

/// Parse an input through the vendored **coded** artifact and bind the
/// scheme's columns onto the shared identity.
pub fn parse(input: &str) -> Result<CalconnectIdentifier> {
    let artifact = calconnect_artifact()?;
    let bound = artifact.parse_and_bind(ENTRY, input)?;
    let read = |key: &'static str| crate::bound::optional_at(&bound, key).map(str::to_string);
    Ok(CalconnectIdentifier {
        series: read("series"),
        number: bound_str(&bound, "number")?.to_string(),
        year: read("year"),
        month: read("month"),
        day: read("day"),
    })
}

/// The flavor's parse entry: the shared identity, wrapped for the fleet
/// dispatch (`flavor_impls!` `entry = …`).
pub fn parse_entry(input: &str) -> Result<Identifier> {
    Ok(Identifier::Calconnect(parse(input)?))
}

/// The coded artifact's bound map → the identity (kept for the tests and
/// for a future schema materialization).
pub fn from_bound(bound: &Value) -> Result<CalconnectIdentifier> {
    let read = |key: &'static str| crate::bound::optional_at(bound, key).map(str::to_string);
    Ok(CalconnectIdentifier {
        series: read("series"),
        number: bound_str(bound, "number")?.to_string(),
        year: read("year"),
        month: read("month"),
        day: read("day"),
    })
}

#[cfg(test)]
mod tests {
    use super::{parse, parse_entry};
    use crate::calconnect_pfs::CalconnectIdentifier;
    use crate::conformance::Identifier;

    #[test]
    fn the_coded_lane_builds_the_twin_identity() {
        for input in [
            "CC 11001:2024",
            "CC 18011",
            "CC/DIR 10006:2019",
            "CC/A 0812-1:2008",
            "CC/WD 51017:2024-07-23",
        ] {
            let coded = parse(input).unwrap_or_else(|err| panic!("{input}: {err}"));
            let twin =
                CalconnectIdentifier::parse(input).unwrap_or_else(|err| panic!("{input}: {err}"));
            assert_eq!(coded, twin, "{input}");
            assert_eq!(coded.to_hash(), twin.to_hash(), "{input}");
            assert_eq!(coded.to_human(), twin.to_human(), "{input}");
            assert_eq!(coded.to_urn(), twin.to_urn(), "{input}");
        }
        assert_eq!(
            parse("CC 11001:2024").unwrap().to_hash(),
            serde_json::json!({
                "_type": "pubid:calconnect:standard",
                "number": "11001",
                "year": "2024",
            })
        );
    }

    #[test]
    fn the_entry_returns_the_fleet_identifier() {
        let identifier = parse_entry("CC 18011:2018").expect("parse");
        assert!(matches!(identifier, Identifier::Calconnect(_)));
        assert_eq!(identifier.to_human(), "CC 18011:2018");
        assert_eq!(
            identifier.to_urn().as_deref(),
            Some("urn:calconnect:18011:2018")
        );
    }

    #[test]
    fn rejects_what_the_twin_rejects() {
        for input in ["", "nonsense", "ISO 9001:2015", "CC 18011:", "CC18011:2018"] {
            assert!(super::parse(input).is_err(), "{input} unexpectedly parsed");
        }
    }
}
