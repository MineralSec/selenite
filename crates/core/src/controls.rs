//! Compliance control references for risk rules (`controls = [...]`).
//!
//! A reference is `FRAMEWORK:ID`, e.g. `SOC2:CC8.1` or `OWASP-ASI:ASI02`.
//! The catalog (`rules/controls.toml`) lists the frameworks helmlock knows
//! and the ids verified against each official source. helmlock provides
//! evidence relevant to these controls; it never claims compliance.

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

const CATALOG: &str = include_str!("../rules/controls.toml");

/// Shown wherever controls are shown (UI, API, docs).
pub const DISCLAIMER: &str = "helmlock provides evidence that may be relevant to these controls. It does not determine compliance; whether a control is met is determined by an auditor.";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Control {
    pub id: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Framework {
    pub id: String,
    pub name: String,
    pub url: String,
    /// Date the ids were checked against the official source.
    pub verified: String,
    #[serde(rename = "control")]
    pub controls: Vec<Control>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CatalogFile {
    framework: Vec<Framework>,
}

/// The built-in catalog.
pub fn catalog() -> &'static [Framework] {
    static C: OnceLock<Vec<Framework>> = OnceLock::new();
    C.get_or_init(|| {
        toml::from_str::<CatalogFile>(CATALOG)
            .map(|c| c.framework)
            .unwrap_or_default()
    })
}

/// Split `FRAMEWORK:ID`.
pub fn split(reference: &str) -> Option<(&str, &str)> {
    let (fw, id) = reference.split_once(':')?;
    let ok = |s: &str| {
        !s.is_empty()
            && s.len() <= 64
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    };
    (ok(fw) && ok(id)).then_some((fw, id))
}

/// Check a reference: well-formed, and listed in the catalog if its
/// framework is one helmlock knows. Unknown frameworks are allowed (custom
/// rules), unknown ids of known frameworks are not (typos).
pub fn check(reference: &str) -> Result<(), String> {
    let (fw, id) = split(reference).ok_or_else(|| {
        format!("control {reference:?} must look like FRAMEWORK:ID, e.g. SOC2:CC8.1")
    })?;
    match catalog().iter().find(|f| f.id == fw) {
        None => Ok(()),
        Some(f) if f.controls.iter().any(|c| c.id == id) => Ok(()),
        Some(f) => Err(format!(
            "control {reference:?} is not in the {} catalog (known: {})",
            f.id,
            f.controls
                .iter()
                .map(|c| c.id.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        )),
    }
}

/// Catalog entry for a reference, if known.
pub fn lookup(reference: &str) -> Option<(&'static Framework, &'static Control)> {
    let (fw, id) = split(reference)?;
    let f = catalog().iter().find(|f| f.id == fw)?;
    let c = f.controls.iter().find(|c| c.id == id)?;
    Some((f, c))
}

/// The OWASP Agentic Top 10 id in a list of references, if any.
pub fn owasp_id(controls: &[String]) -> Option<String> {
    controls
        .iter()
        .find_map(|c| c.strip_prefix("OWASP-ASI:").map(str::to_owned))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_parses_with_verified_frameworks() {
        let c = catalog();
        let ids: Vec<&str> = c.iter().map(|f| f.id.as_str()).collect();
        assert_eq!(ids, ["SOC2", "OWASP-ASI", "ATLAS"]);
        for f in c {
            assert!(f.url.starts_with("https://"));
            assert_eq!(f.verified.len(), 10, "verified is a date");
            assert!(!f.controls.is_empty());
        }
        let owasp = &c[1];
        let asi: Vec<&str> = owasp.controls.iter().map(|c| c.id.as_str()).collect();
        assert_eq!(
            asi,
            [
                "ASI01", "ASI02", "ASI03", "ASI04", "ASI05", "ASI06", "ASI07", "ASI08", "ASI09",
                "ASI10"
            ]
        );
        // MITRE ATLAS (v2026.11): technique ids, checked against MITRE's data.
        let atlas = &c[2];
        assert!(atlas.controls.iter().all(|t| t.id.starts_with("AML.T")));
        assert!(check("ATLAS:AML.T0080.000").is_ok());
        assert!(
            check("ATLAS:AML.T0057").is_err(),
            "removed from ATLAS in v2026.11"
        );
        let soc2: Vec<&str> = c[0].controls.iter().map(|c| c.id.as_str()).collect();
        assert_eq!(
            soc2,
            [
                "CC6.1", "CC6.6", "CC6.7", "CC6.8", "CC7.2", "CC7.3", "CC7.4", "CC8.1"
            ]
        );
    }

    #[test]
    fn references_are_checked() {
        assert!(check("SOC2:CC8.1").is_ok());
        assert!(check("OWASP-ASI:ASI05").is_ok());
        assert!(
            check("ISO27001:A.8.5").is_ok(),
            "unknown frameworks are allowed"
        );
        assert!(
            check("SOC2:CC9.9").is_err(),
            "typos in known frameworks are not"
        );
        assert!(check("CC8.1").is_err());
        assert!(check("SOC2:").is_err());
        assert!(check("SOC 2:CC8.1").is_err());
        assert_eq!(
            lookup("OWASP-ASI:ASI01").map(|(_, c)| c.title.as_str()),
            Some("Agent Goal Hijack")
        );
        assert_eq!(
            owasp_id(&["SOC2:CC7.2".into(), "OWASP-ASI:ASI02".into()]),
            Some("ASI02".into())
        );
    }

    #[test]
    fn wording_never_claims_compliance() {
        let all = format!("{CATALOG}{DISCLAIMER}").to_ascii_lowercase();
        for banned in [
            "violation",
            "violates",
            "compliant",
            "non-compliant",
            "certified",
        ] {
            assert!(!all.contains(banned), "found {banned:?}");
        }
    }
}
