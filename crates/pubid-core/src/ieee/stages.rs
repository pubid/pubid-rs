//! The IEEE typed-stage registry (`Pubid::Ieee::Components::TypedStage`).
//!
//! The table is the mirror of pubid-ts `flavors/ieee/model.ts`
//! `TYPED_STAGES` (and the gem's `Components::TypedStage::TYPED_STAGES`
//! family). The typed stage is what a draft designator classifies to:
//! its `abbr` list, the lifecycle `stage_code` and the `type_code`,
//! plus the IEEE-specific columns (`iso_stage_equivalent`,
//! `ieee_draft_equivalent`, `approval_status`, `project_status`).
//!
//! On the wire a typed stage serializes as the sub-hash
//! `{abbr, stage_code, type_code[, iso_stage_equivalent]
//! [, ieee_draft_equivalent][, approval_status][, project_status]}`
//! and collapses to the scalar `stage: <abbr[0]>` whenever the sub-hash
//! equals the registry entry for that abbreviation (the reference's
//! `compact_hash`). SI stages (`SI`/`PSI`) are not in this registry —
//! they never collapse and serialize as the full object.

/// One typed-stage record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IeeeTypedStage {
    /// The accepted abbreviations; the first is the canonical one.
    pub abbr: Vec<String>,
    /// The lifecycle stage code (`published`, `working_draft`, ...).
    pub stage_code: String,
    /// The type code (`standard`, `draft`, `SI`).
    pub type_code: String,
    /// The harmonized ISO stage equivalent.
    pub iso_stage_equivalent: Option<String>,
    /// The IEEE draft equivalent (e.g. `D4-D6`).
    pub ieee_draft_equivalent: Option<String>,
    /// The approval status (`unapproved`, `approved`).
    pub approval_status: Option<String>,
    /// Whether the stage is a project (draft) status.
    pub project_status: bool,
}

/// One registry row of [`TYPED_STAGES`].
#[derive(Debug, Clone, Copy)]
pub struct TypedStageRecord {
    /// The accepted abbreviations.
    pub abbr: &'static [&'static str],
    /// The lifecycle stage code.
    pub stage_code: &'static str,
    /// The type code.
    pub type_code: &'static str,
    /// The harmonized ISO stage equivalent.
    pub iso_stage_equivalent: Option<&'static str>,
    /// The IEEE draft equivalent.
    pub ieee_draft_equivalent: Option<&'static str>,
    /// The approval status.
    pub approval_status: Option<&'static str>,
    /// Whether the stage is a project (draft) status.
    pub project_status: bool,
}

const fn record(
    abbr: &'static [&'static str],
    stage_code: &'static str,
    type_code: &'static str,
    iso_stage_equivalent: Option<&'static str>,
    ieee_draft_equivalent: Option<&'static str>,
    approval_status: Option<&'static str>,
    project_status: bool,
) -> TypedStageRecord {
    TypedStageRecord {
        abbr,
        stage_code,
        type_code,
        iso_stage_equivalent,
        ieee_draft_equivalent,
        approval_status,
        project_status,
    }
}

/// The registry, in lookup order (first match wins, case-insensitive).
pub const TYPED_STAGES: &[TypedStageRecord] = &[
    record(&["Std"], "published", "standard", None, None, None, false),
    record(
        &["D1"],
        "working_draft",
        "draft",
        Some("WD"),
        Some("D1"),
        Some("unapproved"),
        true,
    ),
    record(
        &["D2", "D3"],
        "committee_draft",
        "draft",
        Some("CD"),
        Some("D2-D3"),
        Some("unapproved"),
        true,
    ),
    record(
        &["D4", "D5", "D6"],
        "draft_standard",
        "draft",
        Some("DIS"),
        Some("D4-D6"),
        Some("unapproved"),
        true,
    ),
    record(
        &["D7", "D8", "D9"],
        "final_draft",
        "draft",
        Some("FDIS"),
        Some("D7-D9"),
        Some("approved"),
        true,
    ),
    record(
        &["PWI"],
        "preliminary",
        "draft",
        Some("PWI"),
        Some("P"),
        Some("unapproved"),
        true,
    ),
    record(
        &["NP"],
        "new_proposal",
        "draft",
        Some("NP"),
        Some("P"),
        Some("unapproved"),
        true,
    ),
    record(
        &["WD"],
        "working_draft",
        "draft",
        Some("WD"),
        Some("D1"),
        Some("unapproved"),
        true,
    ),
    record(
        &["CD", "CD1", "CD2", "CD3", "CD4"],
        "committee_draft",
        "draft",
        Some("CD"),
        Some("D2-D3"),
        Some("unapproved"),
        true,
    ),
    record(
        &["CDV"],
        "committee_draft_for_vote",
        "draft",
        Some("CDV"),
        Some("D2-D3"),
        Some("unapproved"),
        true,
    ),
    record(
        &["DIS"],
        "draft_international_standard",
        "draft",
        Some("DIS"),
        Some("D5"),
        Some("unapproved"),
        true,
    ),
    record(
        &["FDIS"],
        "final_draft",
        "draft",
        Some("FDIS"),
        Some("D8"),
        Some("approved"),
        true,
    ),
    record(
        &["No", "No."],
        "published",
        "standard",
        None,
        None,
        None,
        false,
    ),
    record(
        &["P"],
        "draft",
        "draft",
        None,
        Some("P"),
        Some("unapproved"),
        true,
    ),
    record(
        &["Draft"],
        "draft",
        "draft",
        None,
        None,
        Some("unapproved"),
        true,
    ),
];

impl IeeeTypedStage {
    /// The record as a typed stage (from a registry row).
    pub fn from_record(record: &TypedStageRecord) -> Self {
        Self {
            abbr: record.abbr.iter().map(|a| (*a).to_string()).collect(),
            stage_code: record.stage_code.to_string(),
            type_code: record.type_code.to_string(),
            iso_stage_equivalent: record.iso_stage_equivalent.map(str::to_string),
            ieee_draft_equivalent: record.ieee_draft_equivalent.map(str::to_string),
            approval_status: record.approval_status.map(str::to_string),
            project_status: record.project_status,
        }
    }

    /// The canonical abbreviation (the first one).
    pub fn canonical_abbr(&self) -> &str {
        self.abbr.first().map(String::as_str).unwrap_or("")
    }

    /// Whether this is a project (draft) stage.
    pub fn is_project(&self) -> bool {
        self.project_status
    }

    /// The wire sub-hash (`entrySubHash`).
    pub fn to_wire(&self) -> serde_json::Value {
        let mut object = serde_json::Map::new();
        object.insert(
            "abbr".to_string(),
            serde_json::Value::Array(
                self.abbr
                    .iter()
                    .map(|a| serde_json::Value::String(a.clone()))
                    .collect(),
            ),
        );
        object.insert(
            "stage_code".to_string(),
            serde_json::Value::String(self.stage_code.clone()),
        );
        object.insert(
            "type_code".to_string(),
            serde_json::Value::String(self.type_code.clone()),
        );
        if let Some(iso) = &self.iso_stage_equivalent {
            object.insert(
                "iso_stage_equivalent".to_string(),
                serde_json::Value::String(iso.clone()),
            );
        }
        if let Some(ieee) = &self.ieee_draft_equivalent {
            object.insert(
                "ieee_draft_equivalent".to_string(),
                serde_json::Value::String(ieee.clone()),
            );
        }
        if let Some(approval) = &self.approval_status {
            object.insert(
                "approval_status".to_string(),
                serde_json::Value::String(approval.clone()),
            );
        }
        if self.project_status {
            object.insert("project_status".to_string(), serde_json::Value::Bool(true));
        }
        serde_json::Value::Object(object)
    }

    /// The collapsed `stage` scalar when the sub-hash equals the registry
    /// entry for its first abbreviation (the reference's `compact_hash`),
    /// else `None` (the object serializes in full).
    pub fn collapsible_stage(&self) -> Option<String> {
        let first = self.canonical_abbr();
        let record = TYPED_STAGES.iter().find(|record| record.abbr[0] == first)?;
        let registry = Self::from_record(record);
        (registry == *self).then(|| first.to_string())
    }
}

/// `locateStage(abbr)`: the registry row whose abbreviation list matches
/// (case-insensitive).
pub fn locate_stage(abbr: &str) -> Option<&'static TypedStageRecord> {
    let needle = abbr.to_uppercase();
    TYPED_STAGES
        .iter()
        .find(|record| record.abbr.iter().any(|a| a.to_uppercase() == needle))
}

/// The SI-only registry rows (not part of `TYPED_STAGES`, never
/// collapse).
pub const SI_STAGES: &[TypedStageRecord] = &[
    record(&["SI"], "published", "SI", None, None, None, false),
    record(&["PSI"], "draft", "SI", None, None, None, false),
];

/// Build a typed stage from a wire sub-hash (the `fromWire` path).
pub fn typed_stage_from_wire(value: &serde_json::Value) -> Option<IeeeTypedStage> {
    let object = value.as_object()?;
    let abbr = object
        .get("abbr")?
        .as_array()?
        .iter()
        .map(|item| item.as_str().map(str::to_string).unwrap_or_default())
        .collect::<Vec<_>>();
    if abbr.is_empty() {
        return None;
    }
    let stage_code = object.get("stage_code")?.as_str()?.to_string();
    let type_code = object.get("type_code")?.as_str()?.to_string();
    Some(IeeeTypedStage {
        abbr,
        stage_code,
        type_code,
        iso_stage_equivalent: object
            .get("iso_stage_equivalent")
            .and_then(serde_json::Value::as_str)
            .map(str::to_string),
        ieee_draft_equivalent: object
            .get("ieee_draft_equivalent")
            .and_then(serde_json::Value::as_str)
            .map(str::to_string),
        approval_status: object
            .get("approval_status")
            .and_then(serde_json::Value::as_str)
            .map(str::to_string),
        project_status: object
            .get("project_status")
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(false),
    })
}

/// The registered typed stage matching a full abbreviation list (the
/// `fromWire` lookup), if any.
pub fn typed_stage_by_abbr_list(abbr: &[String]) -> Option<IeeeTypedStage> {
    TYPED_STAGES
        .iter()
        .find(|record| {
            record.abbr.len() == abbr.len() && record.abbr.iter().zip(abbr).all(|(a, b)| a == b)
        })
        .map(IeeeTypedStage::from_record)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lookup_is_case_insensitive() {
        assert_eq!(locate_stage("Std").map(|r| r.type_code), Some("standard"));
        assert_eq!(
            locate_stage("d1").map(|r| r.stage_code),
            Some("working_draft")
        );
        assert!(locate_stage("nope").is_none());
    }

    #[test]
    fn registry_stages_collapse_to_the_stage_scalar() {
        let stage = IeeeTypedStage::from_record(locate_stage("CD4").expect("CD4"));
        assert_eq!(stage.collapsible_stage().as_deref(), Some("CD"));
        let si = IeeeTypedStage {
            abbr: vec!["PSI".to_string()],
            stage_code: "draft".to_string(),
            type_code: "SI".to_string(),
            iso_stage_equivalent: None,
            ieee_draft_equivalent: None,
            approval_status: None,
            project_status: false,
        };
        assert_eq!(si.collapsible_stage(), None);
    }
}
