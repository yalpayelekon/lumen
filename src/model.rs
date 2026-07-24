use std::collections::BTreeSet;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scenario {
    pub schema_version: u32,
    pub id: String,
    pub intent: Intent,
    pub constraints: Constraints,
    pub evidence: EvidenceRequirements,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Intent {
    pub kind: IntentKind,
    pub invoice_id: String,
    pub customer_id: String,
    pub amount_cents: u64,
    pub idempotency_key: String,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum IntentKind {
    PayInvoice,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Constraints {
    pub idempotent: bool,
    pub require_audit: bool,
    pub latency_budget_ms: u64,
    pub allowed_capabilities: CapabilitySet,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EvidenceRequirements {
    pub acceptance_suite: PathBuf,
    pub acceptance_sha256: String,
    pub require_self_tests: bool,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "kebab-case")]
pub enum Capability {
    PaymentWrite,
    AuditWrite,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(transparent)]
pub struct CapabilitySet(pub BTreeSet<Capability>);

impl CapabilitySet {
    pub fn contains(&self, capability: Capability) -> bool {
        self.0.contains(&capability)
    }

    pub fn is_subset(&self, other: &Self) -> bool {
        self.0.is_subset(&other.0)
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TestSuite {
    pub schema_version: u32,
    pub tests: Vec<TestCase>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TestCase {
    pub name: String,
    pub kind: TestKind,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum TestKind {
    PaymentMatchesIntent,
    AuditRecorded,
    RetryIsIdempotent,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TestOrigin {
    Generated,
    Human,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct CheckResult {
    pub name: String,
    pub passed: bool,
    pub detail: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<TestOrigin>,
}

impl CheckResult {
    pub fn pass(name: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            passed: true,
            detail: detail.into(),
            origin: None,
        }
    }

    pub fn fail(name: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            passed: false,
            detail: detail.into(),
            origin: None,
        }
    }

    pub fn with_origin(mut self, origin: TestOrigin) -> Self {
        self.origin = Some(origin);
        self
    }
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Decision {
    Accepted,
    Refused,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Provenance {
    pub provider: String,
    pub candidate: String,
    pub deterministic: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct EvidenceReport {
    pub schema_version: u32,
    pub scenario_id: String,
    pub acceptance_suite_sha256: String,
    pub provenance: Provenance,
    pub intent: CheckResult,
    pub capability_checks: Vec<CheckResult>,
    pub constraint_checks: Vec<CheckResult>,
    pub self_tests: Vec<CheckResult>,
    pub acceptance_tests: Vec<CheckResult>,
    pub decision: Decision,
}

impl EvidenceReport {
    pub fn all_checks(&self) -> impl Iterator<Item = &CheckResult> {
        std::iter::once(&self.intent)
            .chain(self.capability_checks.iter())
            .chain(self.constraint_checks.iter())
            .chain(self.self_tests.iter())
            .chain(self.acceptance_tests.iter())
    }
}
