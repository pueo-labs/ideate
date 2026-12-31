//! Versioned route evidence sidecar and offline trade-off decision support.
//! Keeps historical route catalogs and card digests untouched while separating
//! hard feasibility exclusions from qualitative stack trade-offs.

use super::{Filter, Route, SEEDED, allows, display_name, routes, values};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, sync::LazyLock};

const EVIDENCE_JSON: &str = include_str!("../../catalog/route-evidence.json");
pub const ROUTE_FIT_VERSION: &str = "route-fit-1";

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceStatus {
    DocumentedOnly,
    CheckedOnly,
    LinkedOnly,
    BuiltOnly,
    Ran,
}

impl EvidenceStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::DocumentedOnly => "documented only",
            Self::CheckedOnly => "checked only",
            Self::LinkedOnly => "linked only",
            Self::BuiltOnly => "built only (not run)",
            Self::Ran => "ran in fixture trial",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct RawEvidenceRecord {
    status: EvidenceStatus,
    checked: String,
    #[serde(default)]
    runtime_version: String,
    #[serde(default)]
    host: String,
    #[serde(default)]
    built_targets: Vec<String>,
    #[serde(default)]
    ran_targets: Vec<String>,
    #[serde(default)]
    emulated_targets: Vec<String>,
    #[serde(default)]
    hardware_tested: Vec<String>,
    #[serde(default)]
    store_tested: Vec<String>,
    summary: String,
    gaps: Vec<String>,
    source: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawEvidencePack {
    version: String,
    default_checked: String,
    default_source: String,
    records: BTreeMap<String, RawEvidenceRecord>,
}

static EVIDENCE_PACK: LazyLock<RawEvidencePack> =
    LazyLock::new(|| serde_json::from_str(EVIDENCE_JSON).expect("embedded route evidence sidecar"));

/// Versioned factual evidence for a single route, separate from documented claims.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RouteEvidence {
    pub version: String,
    pub status: EvidenceStatus,
    pub checked: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub runtime_version: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub host: String,
    pub built_targets: Vec<String>,
    pub ran_targets: Vec<String>,
    pub emulated_targets: Vec<String>,
    pub hardware_tested: Vec<String>,
    pub store_tested: Vec<String>,
    pub summary: String,
    pub gaps: Vec<String>,
    pub source: String,
}

impl RouteEvidence {
    pub fn line(&self) -> String {
        let mut parts = vec![format!(
            "{} (checked {})",
            self.status.label(),
            self.checked
        )];
        if !self.runtime_version.is_empty() {
            parts.push(self.runtime_version.clone());
        }
        if !self.ran_targets.is_empty() {
            parts.push(format!("ran on {}", self.ran_targets.join(", ")));
        }
        if !self.emulated_targets.is_empty() {
            parts.push(format!("emulated on {}", self.emulated_targets.join(", ")));
        }
        if self.ran_targets.is_empty()
            && self.emulated_targets.is_empty()
            && !self.built_targets.is_empty()
        {
            parts.push(format!("built for {}", self.built_targets.join(", ")));
        }
        parts.join("; ")
    }
}

/// Look up recorded evidence for any catalog route ID. Routes without trials
/// explicitly resolve to `documented_only` rather than claiming verification.
pub fn route_evidence(route_id: &str) -> RouteEvidence {
    let pack = &*EVIDENCE_PACK;
    if let Some(rec) = pack.records.get(route_id) {
        RouteEvidence {
            version: pack.version.clone(),
            status: rec.status,
            checked: rec.checked.clone(),
            runtime_version: rec.runtime_version.clone(),
            host: rec.host.clone(),
            built_targets: rec.built_targets.clone(),
            ran_targets: rec.ran_targets.clone(),
            emulated_targets: rec.emulated_targets.clone(),
            hardware_tested: rec.hardware_tested.clone(),
            store_tested: rec.store_tested.clone(),
            summary: rec.summary.clone(),
            gaps: rec.gaps.clone(),
            source: rec.source.clone(),
        }
    } else {
        RouteEvidence {
            version: pack.version.clone(),
            status: EvidenceStatus::DocumentedOnly,
            checked: pack.default_checked.clone(),
            runtime_version: String::new(),
            host: String::new(),
            built_targets: vec![],
            ran_targets: vec![],
            emulated_targets: vec![],
            hardware_tested: vec![],
            store_tested: vec![],
            summary:
                "Documented from official references only; no build or runtime trial recorded."
                    .into(),
            gaps: vec![
                "No local build, runtime, physical hardware or store acceptance check recorded."
                    .into(),
            ],
            source: pack.default_source.clone(),
        }
    }
}

/// All route IDs explicitly tracked in the sidecar, for catalog integrity checks.
pub fn evidence_record_ids() -> Vec<&'static str> {
    EVIDENCE_PACK.records.keys().map(String::as_str).collect()
}

/// User quality-attribute priorities for comparing feasible routes.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "kebab-case")]
pub enum Priority {
    MinimalSetup,
    Reach,
    Budget,
    Accessibility,
    Maintenance,
    Offline,
    Footprint,
    Evidence,
}

impl Priority {
    pub const ALL: [Self; 8] = [
        Self::MinimalSetup,
        Self::Reach,
        Self::Budget,
        Self::Accessibility,
        Self::Maintenance,
        Self::Offline,
        Self::Footprint,
        Self::Evidence,
    ];

    pub const DEFAULT: [Self; 4] = [
        Self::MinimalSetup,
        Self::Reach,
        Self::Offline,
        Self::Evidence,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::MinimalSetup => "minimal-setup",
            Self::Reach => "reach",
            Self::Budget => "budget",
            Self::Accessibility => "accessibility",
            Self::Maintenance => "maintenance",
            Self::Offline => "offline",
            Self::Footprint => "footprint",
            Self::Evidence => "evidence",
        }
    }

    pub fn parse_list(raw: &str) -> Result<Vec<Self>, String> {
        let trimmed = raw.trim();
        if trimmed.is_empty() || matches!(trimmed, "auto" | "balanced") {
            return Ok(Self::DEFAULT.to_vec());
        }
        let mut out = Vec::new();
        for token in trimmed.split(',') {
            let item = match token.trim() {
                "minimal-setup" => Self::MinimalSetup,
                "reach" => Self::Reach,
                "budget" => Self::Budget,
                "accessibility" => Self::Accessibility,
                "maintenance" => Self::Maintenance,
                "offline" => Self::Offline,
                "footprint" => Self::Footprint,
                "evidence" => Self::Evidence,
                other => {
                    let valid: Vec<_> = Self::ALL.iter().map(|p| p.as_str()).collect();
                    return Err(format!(
                        "Unknown priority {other}. Choose auto or comma-separated values from {}",
                        valid.join(", ")
                    ));
                }
            };
            if !out.contains(&item) {
                out.push(item);
            }
        }
        Ok(out)
    }
}

/// Qualitative fit signal for a single priority (no false decimal precision).
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FitSignal {
    Strong,
    Partial,
    Unknown,
    Cost,
}

impl FitSignal {
    fn rank(self) -> u8 {
        match self {
            Self::Strong => 3,
            Self::Partial => 2,
            Self::Unknown => 1,
            Self::Cost => 0,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Strong => "strong",
            Self::Partial => "partial",
            Self::Unknown => "unknown",
            Self::Cost => "trade-off",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PriorityAssessment {
    pub priority: Priority,
    pub signal: FitSignal,
    pub note: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ExclusionGroup {
    pub reason: String,
    pub count: usize,
    pub sample_routes: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RouteTradeoff {
    pub route_id: String,
    pub gains: Vec<String>,
    pub sacrifices: Vec<String>,
    pub evidence_note: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct EvaluatedRoute {
    pub route_id: String,
    pub kinds: Vec<String>,
    pub languages: Vec<String>,
    pub targets: Vec<String>,
    pub capabilities: Vec<String>,
    pub creative_constraint: bool,
    pub creative_note: Option<String>,
    pub evidence: RouteEvidence,
    pub assessments: Vec<PriorityAssessment>,
    pub strengths: Vec<String>,
    pub sacrifices: Vec<String>,
    pub unresolved: Vec<String>,
    pub test: String,
    pub sources: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RouteAdvice {
    pub version: String,
    pub evidence_version: String,
    pub status: String,
    pub priorities: Vec<Priority>,
    pub total_routes: usize,
    pub feasible_count: usize,
    pub no_fit_reason: Option<String>,
    pub recommended: Option<EvaluatedRoute>,
    pub alternatives: Vec<EvaluatedRoute>,
    pub tradeoffs: Vec<RouteTradeoff>,
    pub exclusions: Vec<ExclusionGroup>,
    pub digest: String,
}

impl RouteAdvice {
    pub fn text(&self) -> String {
        let priority_names: Vec<_> = self.priorities.iter().map(|p| p.as_str()).collect();
        let mut out = format!(
            "Offline route decision support ({})\nPriorities: {}\nFeasible routes: {} of {}\n",
            self.version,
            priority_names.join(", "),
            self.feasible_count,
            self.total_routes
        );
        if let Some(reason) = &self.no_fit_reason {
            out.push_str(&format!("\nNo compatible route found.\n{reason}\n"));
        }
        if let Some(rec) = &self.recommended {
            out.push_str(&format!(
                "\nRecommended: {} | {} | {}\n",
                rec.route_id,
                rec.languages.join("/"),
                rec.targets.join(", ")
            ));
            if let Some(note) = &rec.creative_note {
                out.push_str(&format!("Constraint: {note}\n"));
            }
            out.push_str(&format!("Evidence: {}\n", rec.evidence.line()));
            for a in &rec.assessments {
                out.push_str(&format!(
                    "  [{}] {}: {}\n",
                    a.signal.label(),
                    a.priority.as_str(),
                    a.note
                ));
            }
            if !rec.unresolved.is_empty() {
                out.push_str("Unresolved:\n");
                for gap in &rec.unresolved {
                    out.push_str(&format!("  - {gap}\n"));
                }
            }
            out.push_str(&format!("First check: {}\n", rec.test));
        }
        if !self.alternatives.is_empty() {
            out.push_str("\nAlternatives:\n");
            for (alt, diff) in self.alternatives.iter().zip(&self.tradeoffs) {
                out.push_str(&format!(
                    "\n- {} | {} | {}\n  Evidence: {}\n",
                    alt.route_id,
                    alt.languages.join("/"),
                    alt.targets.join(", "),
                    alt.evidence.line()
                ));
                if !diff.gains.is_empty() {
                    out.push_str(&format!("  Gains: {}\n", diff.gains.join("; ")));
                }
                if !diff.sacrifices.is_empty() {
                    out.push_str(&format!("  Sacrifices: {}\n", diff.sacrifices.join("; ")));
                }
                if !alt.unresolved.is_empty() {
                    out.push_str(&format!("  Unresolved: {}\n", alt.unresolved[0]));
                }
            }
        }
        if !self.exclusions.is_empty() {
            out.push_str("\nHard exclusions:\n");
            for group in &self.exclusions {
                out.push_str(&format!(
                    "  - {} ({}, e.g. {})\n",
                    group.reason,
                    group.count,
                    group.sample_routes.join(", ")
                ));
            }
        }
        out.push_str(&format!("\nDigest: {}\n", self.digest));
        out
    }
}

fn has_any(route: &Route, tags: &[&str]) -> bool {
    route
        .capabilities
        .iter()
        .any(|c| tags.contains(&c.as_str()))
}

fn exclusion_reason(filter: &Filter, route: &Route) -> Option<&'static str> {
    if route.id == "blood-cli"
        && !(filter.requests_blood() && filter.allows_blood_place() && !filter.requests_consoles())
    {
        return Some("opt_in_experimental_blood");
    }
    if route.id == "unity-console" && !filter.requests_consoles() {
        return Some("opt_in_console_policy");
    }
    let explicit_shared_core = allows(&filter.stack, &route.id) && !filter.stack.is_empty()
        || values(&filter.capability).any(|c| c == "shared-core");
    if has_any(route, &["shared-core"]) && !explicit_shared_core {
        return Some("shared_core_component_only");
    }
    if !matches!(filter.era.as_str(), "" | "mixed") && route.legacy() != (filter.era == "retro") {
        return Some("era_mismatch");
    }
    if !allows(&filter.stack, &route.id) {
        return Some("stack_mismatch");
    }
    if !filter.runs.is_empty() && (filter.runs == "cloud") != has_any(route, &["managed"]) {
        return Some("runs_mismatch");
    }
    if !route.kinds.iter().any(|k| allows(&filter.kind, k)) {
        return Some("kind_mismatch");
    }
    if !route.languages.iter().any(|l| allows(&filter.language, l)) {
        return Some("language_mismatch");
    }
    if !values(&filter.platform).all(|p| route.targets.iter().any(|t| p == t)) {
        return Some("platform_mismatch");
    }
    if !values(&filter.capability).all(|c| route.capabilities.iter().any(|t| c == t)) {
        return Some("capability_mismatch");
    }
    if !filter.family.is_empty() {
        let fits_family = SEEDED.ideas.iter().any(|idea| {
            allows(&filter.family, &idea.family)
                && idea.fits(route)
                && idea
                    .kinds()
                    .iter()
                    .any(|k| allows(&filter.kind, k) && route.kinds.iter().any(|name| name == k))
        });
        if !fits_family {
            return Some("family_capability_mismatch");
        }
    }
    None
}

fn assess_priority(
    route: &Route,
    evidence: &RouteEvidence,
    requested_platforms: &[&str],
    priority: Priority,
) -> (FitSignal, String, Option<String>) {
    match priority {
        Priority::MinimalSetup => {
            if has_any(route, &["console"]) {
                (
                    FitSignal::Cost,
                    "Requires platform-holder approval, NDA and console devkit setup.".into(),
                    None,
                )
            } else if has_any(route, &["experimental"]) {
                (
                    FitSignal::Cost,
                    "Requires a pinned pre-alpha compiler toolchain with no stability guarantee."
                        .into(),
                    None,
                )
            } else if route.legacy() || has_any(route, &["bare-metal", "microcontroller"]) {
                (
                    FitSignal::Cost,
                    "Requires cross-compilation toolchain and target emulator or flashing setup."
                        .into(),
                    None,
                )
            } else if has_any(route, &["managed"]) {
                (
                    FitSignal::Cost,
                    "Requires cloud account configuration, deployment tooling and runtime billing limits."
                        .into(),
                    None,
                )
            } else if matches!(
                route.id.as_str(),
                "unreal-5"
                    | "unity-6-player"
                    | "unity-6-web"
                    | "dotnet-maui-native"
                    | "qt6-desktop"
                    | "flutter-dart"
                    | "android-ndk-vulkan"
            ) {
                (
                    FitSignal::Cost,
                    "Heavy multi-component SDK or native toolchain setup required.".into(),
                    None,
                )
            } else if has_any(route, &["std-only", "fantasy-console"])
                || (has_any(route, &["cli"]) && !has_any(route, &["experimental"]))
                || (route.targets.iter().all(|t| t == "web")
                    && route
                        .languages
                        .iter()
                        .any(|l| matches!(l.as_str(), "javascript" | "typescript" | "ink")))
                || matches!(
                    route.id.as_str(),
                    "python-tk" | "pygame" | "pyxel" | "love2d"
                )
            {
                (
                    FitSignal::Strong,
                    "Single lightweight toolchain or standard library without heavy SDK overhead."
                        .into(),
                    None,
                )
            } else {
                (
                    FitSignal::Partial,
                    "Standard single-ecosystem toolchain and package dependencies required.".into(),
                    None,
                )
            }
        }
        Priority::Reach => {
            let count = route.targets.len();
            let mobile_pair = route.targets.iter().any(|t| t == "ios")
                && route.targets.iter().any(|t| t == "android");
            let has_web = route.targets.iter().any(|t| t == "web");
            if count >= 4 || (count >= 3 && (has_web || mobile_pair)) {
                (
                    FitSignal::Strong,
                    format!(
                        "Documented across {} targets ({}).",
                        count,
                        route.targets.join(", ")
                    ),
                    None,
                )
            } else if count >= 2 {
                (
                    FitSignal::Partial,
                    format!(
                        "Documented across {} targets ({}).",
                        count,
                        route.targets.join(", ")
                    ),
                    None,
                )
            } else {
                (
                    FitSignal::Cost,
                    format!("Limited to a single target ({}).", route.targets.join(", ")),
                    None,
                )
            }
        }
        Priority::Budget => {
            if route.legacy()
                || has_any(
                    route,
                    &[
                        "bare-metal",
                        "no-std",
                        "microcontroller",
                        "retro",
                        "fixed-form",
                        "std-only",
                        "low-level",
                        "low-latency-audio",
                        "numeric-arrays",
                    ],
                )
            {
                (
                    FitSignal::Strong,
                    "Explicitly suited to tight hardware, memory or deterministic native budgets."
                        .into(),
                    None,
                )
            } else if has_any(route, &["managed", "scene-editor"])
                || matches!(
                    route.id.as_str(),
                    "blazor-wasm" | "javafx-27" | "dotnet-maui-native" | "flutter-dart"
                )
            {
                (
                    FitSignal::Cost,
                    "Carries larger engine, VM or managed-runtime overhead than lean native stacks."
                        .into(),
                    None,
                )
            } else {
                (
                    FitSignal::Partial,
                    "Moderate runtime footprint; measure memory and frame budgets on target."
                        .into(),
                    None,
                )
            }
        }
        Priority::Accessibility => {
            if has_any(
                route,
                &[
                    "native-ui",
                    "native-gui",
                    "gtk",
                    "win32",
                    "widgets",
                    "forms",
                    "declarative-ui",
                    "adaptive-layout",
                    "shared-ui",
                    "web-ui",
                    "cli",
                ],
            ) && !has_any(route, &["immediate-mode", "custom-renderer"])
            {
                (
                    FitSignal::Partial,
                    "Uses platform, DOM or CLI controls with accessibility hooks; assistive-tech verification is still unresolved."
                        .into(),
                    Some("Assistive technology, screen-reader and keyboard focus checks are not yet verified for this route.".into()),
                )
            } else if has_any(
                route,
                &[
                    "immediate-mode",
                    "custom-renderer",
                    "canvas",
                    "webgl",
                    "webgpu",
                    "framebuffer",
                    "planar-graphics",
                    "quickdraw",
                    "character-grid",
                    "tui",
                    "raw-mode",
                ],
            ) {
                (
                    FitSignal::Cost,
                    "Custom-rendered or raw terminal surface requires explicit accessibility work."
                        .into(),
                    Some("Screen-reader and high-contrast accessibility require custom wiring and remain unverified.".into()),
                )
            } else {
                (
                    FitSignal::Unknown,
                    "Catalog does not establish assistive-technology support for this route."
                        .into(),
                    Some(
                        "Accessibility behavior is unknown in catalog records and must be tested."
                            .into(),
                    ),
                )
            }
        }
        Priority::Maintenance => {
            if has_any(route, &["experimental"]) {
                (
                    FitSignal::Cost,
                    "Pre-alpha language/runtime with breaking changes and unaudited crypto/TLS."
                        .into(),
                    None,
                )
            } else if has_any(route, &["console"]) {
                (
                    FitSignal::Cost,
                    "Subject to platform-holder SDK policies, renewal and certification rules."
                        .into(),
                    None,
                )
            } else if route.legacy() {
                (
                    FitSignal::Cost,
                    "Depends on niche retro cross-compilers and emulator maintenance.".into(),
                    None,
                )
            } else if has_any(route, &["std-only", "native-ui", "native-api", "web-ui"])
                || (has_any(route, &["cli", "self-hosted"]) && !has_any(route, &["experimental"]))
            {
                (
                    FitSignal::Strong,
                    "Relies on standard library, platform SDK or stable web primitives.".into(),
                    None,
                )
            } else {
                (
                    FitSignal::Partial,
                    "Relies on third-party framework releases and license terms; verify before committing."
                        .into(),
                    None,
                )
            }
        }
        Priority::Offline => {
            if has_any(route, &["managed", "edge"]) {
                (
                    FitSignal::Cost,
                    "Managed cloud execution requires network connectivity and hosted deployment."
                        .into(),
                    None,
                )
            } else if has_any(
                route,
                &[
                    "offline",
                    "self-hosted",
                    "service-worker",
                    "std-only",
                    "bare-metal",
                    "legacy",
                    "cli",
                    "desktop",
                    "native-gui",
                    "native-ui",
                    "client-side",
                    "fantasy-console",
                ],
            ) {
                (
                    FitSignal::Strong,
                    "Runs locally or offline without a required hosted backend.".into(),
                    None,
                )
            } else {
                (
                    FitSignal::Partial,
                    "Local execution is documented; confirm runtime asset and network independence."
                        .into(),
                    None,
                )
            }
        }
        Priority::Footprint => {
            if has_any(
                route,
                &[
                    "std-only",
                    "no-std",
                    "bare-metal",
                    "low-latency-audio",
                    "low-level",
                    "legacy",
                    "fantasy-console",
                    "pixel-art",
                ],
            ) || (has_any(route, &["cli"])
                && route.languages.iter().any(|l| {
                    matches!(
                        l.as_str(),
                        "rust" | "go" | "c" | "cpp" | "fortran" | "blood"
                    )
                }))
            {
                (
                    FitSignal::Strong,
                    "Compact native or low-level runtime suited to small binaries and low latency."
                        .into(),
                    None,
                )
            } else if has_any(route, &["managed", "scene-editor"])
                || matches!(
                    route.id.as_str(),
                    "flutter-dart"
                        | "dotnet-maui-native"
                        | "javafx-27"
                        | "blazor-wasm"
                        | "qt6-desktop"
                )
            {
                (
                    FitSignal::Cost,
                    "Larger binary, engine or runtime bundle than minimal native stacks.".into(),
                    None,
                )
            } else {
                (
                    FitSignal::Partial,
                    "Moderate binary size and startup latency; measure with a minimal fixture."
                        .into(),
                    None,
                )
            }
        }
        Priority::Evidence => {
            let covers_requested = |targets: &[String]| {
                !targets.is_empty()
                    && (requested_platforms.is_empty()
                        || requested_platforms
                            .iter()
                            .all(|p| targets.iter().any(|t| t == p)))
            };
            match evidence.status {
                EvidenceStatus::Ran
                    if covers_requested(&evidence.ran_targets)
                        || covers_requested(&evidence.emulated_targets) =>
                {
                    let note = if !evidence.emulated_targets.is_empty()
                        && evidence.ran_targets.is_empty()
                    {
                        format!(
                            "Executed in emulator ({}); physical hardware remains untested.",
                            evidence.runtime_version
                        )
                    } else {
                        format!(
                            "Fixture ran on requested target ({}).",
                            evidence.runtime_version
                        )
                    };
                    (FitSignal::Strong, note, None)
                }
                EvidenceStatus::Ran => (
                    FitSignal::Partial,
                    format!(
                        "Fixture ran on {}, not every requested target.",
                        evidence
                            .ran_targets
                            .iter()
                            .chain(&evidence.emulated_targets)
                            .cloned()
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                    Some("Requested target was not covered in recorded runtime trials.".into()),
                ),
                EvidenceStatus::BuiltOnly => (
                    FitSignal::Partial,
                    format!(
                        "Fixture built for {} ({}); runtime behavior not executed.",
                        evidence.built_targets.join(", "),
                        evidence.runtime_version
                    ),
                    Some(
                        "Build-only evidence does not establish runtime or device behavior.".into(),
                    ),
                ),
                EvidenceStatus::LinkedOnly => (
                    FitSignal::Partial,
                    format!(
                        "Linked only for {} ({}); emulator and hardware runs not recorded.",
                        evidence.built_targets.join(", "),
                        evidence.runtime_version
                    ),
                    Some("Linked image has no emulator or physical hardware run recorded.".into()),
                ),
                EvidenceStatus::CheckedOnly => (
                    FitSignal::Unknown,
                    "Source checked only; no packaged build or runtime trial recorded.".into(),
                    Some("Checked-only code has no packaged build or runtime verification.".into()),
                ),
                EvidenceStatus::DocumentedOnly => (
                    FitSignal::Unknown,
                    "Documented from references only; no build or runtime trial recorded.".into(),
                    Some("No build or runtime trial has been executed for this route.".into()),
                ),
            }
        }
    }
}

fn creative_constraint_note(route: &Route) -> Option<String> {
    if route.legacy() {
        Some(format!(
            "Chosen for a retro/legacy hardware or dialect constraint ({}) rather than modern convenience.",
            route
                .targets
                .iter()
                .map(|t| display_name(t))
                .collect::<Vec<_>>()
                .join(", ")
        ))
    } else if has_any(route, &["experimental"]) {
        Some(
            "Explicitly requested experimental language route; kept opt-in and unqualified.".into(),
        )
    } else if has_any(route, &["fantasy-console"]) {
        Some(
            "Chosen for deliberate fantasy-console memory, palette and cartridge constraints."
                .into(),
        )
    } else {
        None
    }
}

fn evaluate_single(
    route: &Route,
    requested_platforms: &[&str],
    priorities: &[Priority],
) -> EvaluatedRoute {
    let evidence = route_evidence(&route.id);
    let mut assessments = Vec::with_capacity(priorities.len());
    let mut strengths = Vec::new();
    let mut sacrifices = Vec::new();
    let mut unresolved = evidence.gaps.clone();
    for &priority in priorities {
        let (signal, note, gap) = assess_priority(route, &evidence, requested_platforms, priority);
        match signal {
            FitSignal::Strong => strengths.push(format!("{}: {note}", priority.as_str())),
            FitSignal::Cost => sacrifices.push(format!("{}: {note}", priority.as_str())),
            FitSignal::Partial | FitSignal::Unknown => {}
        }
        if let Some(gap) = gap
            && !unresolved.contains(&gap)
        {
            unresolved.push(gap);
        }
        assessments.push(PriorityAssessment {
            priority,
            signal,
            note,
        });
    }
    let creative_note = creative_constraint_note(route);
    EvaluatedRoute {
        route_id: route.id.clone(),
        kinds: route.kinds.clone(),
        languages: route.languages.clone(),
        targets: route.targets.clone(),
        capabilities: route.capabilities.clone(),
        creative_constraint: creative_note.is_some(),
        creative_note,
        evidence,
        assessments,
        strengths,
        sacrifices,
        unresolved,
        test: route.test.clone(),
        sources: route.sources.clone(),
    }
}

/// Compare two compatible routes across target reach, evidence depth and quality priorities.
pub fn compare_routes(
    primary: &Route,
    alternate: &Route,
    requested_platforms: &[&str],
    priorities: &[Priority],
) -> RouteTradeoff {
    let p_ev = route_evidence(&primary.id);
    let a_ev = route_evidence(&alternate.id);
    let mut gains = Vec::new();
    let mut sacrifices = Vec::new();

    for &priority in priorities {
        let (ps, _, _) = assess_priority(primary, &p_ev, requested_platforms, priority);
        let (asig, anote, _) = assess_priority(alternate, &a_ev, requested_platforms, priority);
        if asig.rank() > ps.rank() {
            gains.push(format!("{}: {anote}", priority.as_str()));
        } else if asig.rank() < ps.rank() {
            sacrifices.push(format!(
                "{}: {} (vs {} on {})",
                priority.as_str(),
                asig.label(),
                ps.label(),
                primary.id
            ));
        }
    }

    let extra_targets: Vec<_> = alternate
        .targets
        .iter()
        .filter(|t| !primary.targets.contains(t))
        .cloned()
        .collect();
    if !extra_targets.is_empty() {
        gains.push(format!("Adds targets: {}", extra_targets.join(", ")));
    }
    let missing_targets: Vec<_> = primary
        .targets
        .iter()
        .filter(|t| !alternate.targets.contains(t))
        .cloned()
        .collect();
    if !missing_targets.is_empty() {
        sacrifices.push(format!("Drops targets: {}", missing_targets.join(", ")));
    }
    if alternate.languages != primary.languages {
        gains.push(format!(
            "Uses {} instead of {}",
            alternate.languages.join("/"),
            primary.languages.join("/")
        ));
    }
    if a_ev.status < p_ev.status {
        sacrifices.push(format!(
            "Lower recorded evidence ({} vs {})",
            a_ev.status.label(),
            p_ev.status.label()
        ));
    } else if a_ev.status > p_ev.status {
        gains.push(format!(
            "Stronger recorded evidence ({} vs {})",
            a_ev.status.label(),
            p_ev.status.label()
        ));
    }

    if gains.is_empty() {
        gains.push(format!(
            "Different ecosystem/tooling ({}) under the same constraints",
            alternate.id
        ));
    }
    if sacrifices.is_empty() {
        sacrifices.push(format!(
            "Leaves {} ecosystem and its recorded defaults behind",
            primary.id
        ));
    }

    let evidence_note = format!(
        "{}: {}; {}: {}",
        primary.id,
        p_ev.status.label(),
        alternate.id,
        a_ev.status.label()
    );
    RouteTradeoff {
        route_id: alternate.id.clone(),
        gains,
        sacrifices,
        evidence_note,
    }
}

/// Evaluate all catalog routes against hard constraints first (cross-consistency),
/// then produce an explainable qualitative selection and trade-off comparison.
pub fn evaluate_routes(filter: &Filter, priorities: &[Priority]) -> Result<RouteAdvice, String> {
    filter.check()?;
    let active_priorities = if priorities.is_empty() {
        Priority::DEFAULT.to_vec()
    } else {
        priorities.to_vec()
    };
    let requested_platforms: Vec<&str> = values(&filter.platform).collect();
    let all = routes();

    let mut feasible: Vec<&Route> = Vec::new();
    let mut excluded: BTreeMap<&'static str, Vec<String>> = BTreeMap::new();
    for route in all {
        if let Some(reason) = exclusion_reason(filter, route) {
            excluded.entry(reason).or_default().push(route.id.clone());
        } else {
            feasible.push(route);
        }
    }

    let exclusions: Vec<ExclusionGroup> = excluded
        .into_iter()
        .map(|(reason, ids)| ExclusionGroup {
            reason: reason.into(),
            count: ids.len(),
            sample_routes: ids.into_iter().take(4).collect(),
        })
        .collect();

    if feasible.is_empty() {
        let mut active_constraints = Vec::new();
        for (name, val) in [
            ("kind", &filter.kind),
            ("family", &filter.family),
            ("platform", &filter.platform),
            ("language", &filter.language),
            ("stack", &filter.stack),
            ("capability", &filter.capability),
            ("era", &filter.era),
            ("runs", &filter.runs),
        ] {
            if !val.is_empty() {
                active_constraints.push(format!("{name}={val}"));
            }
        }
        let reason = format!(
            "No catalog route satisfies all hard constraints ({}). Review the hard exclusions below rather than relaxing requirements silently.",
            active_constraints.join(", ")
        );
        let mut advice = RouteAdvice {
            version: ROUTE_FIT_VERSION.into(),
            evidence_version: EVIDENCE_PACK.version.clone(),
            status: "no_fit".into(),
            priorities: active_priorities,
            total_routes: all.len(),
            feasible_count: 0,
            no_fit_reason: Some(reason),
            recommended: None,
            alternatives: vec![],
            tradeoffs: vec![],
            exclusions,
            digest: String::new(),
        };
        advice.digest = advice_digest(&advice);
        return Ok(advice);
    }

    let feasible_count = feasible.len();
    let mut evaluated: Vec<(&Route, EvaluatedRoute)> = feasible
        .into_iter()
        .map(|r| {
            (
                r,
                evaluate_single(r, &requested_platforms, &active_priorities),
            )
        })
        .collect();

    // Lexicographic ordering over qualitative priority signals (respecting user priority order),
    // then recorded evidence tier, then route ID for deterministic replay.
    evaluated.sort_by(|(_, ea), (_, eb)| {
        let key = |e: &EvaluatedRoute| {
            let sigs: Vec<u8> = e.assessments.iter().map(|a| a.signal.rank()).collect();
            let strong_count = e
                .assessments
                .iter()
                .filter(|a| a.signal == FitSignal::Strong)
                .count();
            let cost_count = e
                .assessments
                .iter()
                .filter(|a| a.signal == FitSignal::Cost)
                .count();
            (
                std::cmp::Reverse(sigs),
                std::cmp::Reverse(strong_count),
                cost_count,
                std::cmp::Reverse(e.evidence.status),
                e.route_id.clone(),
            )
        };
        key(ea).cmp(&key(eb))
    });

    let (primary_route, recommended) = evaluated.remove(0);
    // Pick up to 3 contrasting alternatives (favoring distinct languages/ecosystems first).
    let mut chosen_alts: Vec<(&Route, EvaluatedRoute)> = Vec::new();
    let mut seen_langs: Vec<&[String]> = vec![&primary_route.languages];
    for entry in &evaluated {
        if chosen_alts.len() >= 3 {
            break;
        }
        if !seen_langs.contains(&entry.0.languages.as_slice()) {
            seen_langs.push(&entry.0.languages);
            chosen_alts.push(entry.clone());
        }
    }
    for entry in evaluated {
        if chosen_alts.len() >= 3 {
            break;
        }
        if !chosen_alts.iter().any(|(r, _)| r.id == entry.0.id) {
            chosen_alts.push(entry);
        }
    }

    let tradeoffs: Vec<RouteTradeoff> = chosen_alts
        .iter()
        .map(|(alt, _)| {
            compare_routes(primary_route, alt, &requested_platforms, &active_priorities)
        })
        .collect();
    let alternatives: Vec<EvaluatedRoute> = chosen_alts.into_iter().map(|(_, e)| e).collect();

    let mut advice = RouteAdvice {
        version: ROUTE_FIT_VERSION.into(),
        evidence_version: EVIDENCE_PACK.version.clone(),
        status: "ok".into(),
        priorities: active_priorities,
        total_routes: all.len(),
        feasible_count,
        no_fit_reason: None,
        recommended: Some(recommended),
        alternatives,
        tradeoffs,
        exclusions,
        digest: String::new(),
    };
    advice.digest = advice_digest(&advice);
    Ok(advice)
}

fn advice_digest(advice: &RouteAdvice) -> String {
    let mut hash = Sha256::new();
    hash.update(serde_json::to_vec(advice).expect("serialize route advice"));
    format!("{:x}", hash.finalize())
}
