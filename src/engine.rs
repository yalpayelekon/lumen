use std::fs;
use std::path::Path;

use sha2::{Digest, Sha256};
use thiserror::Error;

use crate::candidate::{CandidatePlan, CandidateProvider};
use crate::model::{
    Capability, CheckResult, Decision, EvidenceReport, IntentKind, Provenance, Scenario, TestCase,
    TestKind, TestOrigin, TestSuite,
};
use crate::simulator::PaymentSimulator;

#[derive(Debug, Error)]
pub enum LumenError {
    #[error("could not read {path}: {source}")]
    Read {
        path: String,
        source: std::io::Error,
    },
    #[error("invalid TOML in {path}: {source}")]
    Toml {
        path: String,
        source: toml::de::Error,
    },
    #[error("unsupported candidate '{0}' (expected good or deceptive)")]
    UnknownCandidate(String),
    #[error("invalid scenario: {0}")]
    InvalidScenario(String),
}

#[derive(Debug)]
pub struct VerificationOutcome {
    pub report: EvidenceReport,
}

impl VerificationOutcome {
    pub fn accepted(&self) -> bool {
        self.report.decision == Decision::Accepted
    }
}

pub fn load_and_verify(
    scenario_path: &Path,
    candidate_name: &str,
    provider: &dyn CandidateProvider,
) -> Result<VerificationOutcome, LumenError> {
    let scenario_text = read_text(scenario_path)?;
    let scenario: Scenario = toml::from_str(&scenario_text).map_err(|source| LumenError::Toml {
        path: scenario_path.display().to_string(),
        source,
    })?;
    validate_scenario(&scenario)?;

    let suite_path = scenario_path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join(&scenario.evidence.acceptance_suite);
    let suite_bytes = fs::read(&suite_path).map_err(|source| LumenError::Read {
        path: suite_path.display().to_string(),
        source,
    })?;
    let actual_digest = hex_digest(&suite_bytes);
    let suite: TestSuite = toml::from_slice(&suite_bytes).map_err(|source| LumenError::Toml {
        path: suite_path.display().to_string(),
        source,
    })?;
    validate_suite(&suite)?;

    let candidate = provider
        .candidate(candidate_name)
        .ok_or_else(|| LumenError::UnknownCandidate(candidate_name.into()))?;

    Ok(VerificationOutcome {
        report: verify(
            &scenario,
            &suite,
            &actual_digest,
            &candidate,
            provider.provider_name(),
        ),
    })
}

fn read_text(path: &Path) -> Result<String, LumenError> {
    fs::read_to_string(path).map_err(|source| LumenError::Read {
        path: path.display().to_string(),
        source,
    })
}

fn validate_scenario(scenario: &Scenario) -> Result<(), LumenError> {
    if scenario.schema_version != 1 {
        return Err(LumenError::InvalidScenario(
            "scenario schema_version must be 1".into(),
        ));
    }
    if scenario.id.trim().is_empty()
        || scenario.intent.invoice_id.trim().is_empty()
        || scenario.intent.customer_id.trim().is_empty()
        || scenario.intent.idempotency_key.trim().is_empty()
    {
        return Err(LumenError::InvalidScenario(
            "scenario and intent identifiers must not be empty".into(),
        ));
    }
    if scenario.intent.amount_cents == 0 {
        return Err(LumenError::InvalidScenario(
            "amount_cents must be greater than zero".into(),
        ));
    }
    if scenario.constraints.latency_budget_ms == 0 {
        return Err(LumenError::InvalidScenario(
            "latency_budget_ms must be greater than zero".into(),
        ));
    }
    if scenario.evidence.acceptance_sha256.len() != 64
        || !scenario
            .evidence
            .acceptance_sha256
            .chars()
            .all(|character| character.is_ascii_hexdigit())
    {
        return Err(LumenError::InvalidScenario(
            "acceptance_sha256 must be a 64-character hexadecimal digest".into(),
        ));
    }
    Ok(())
}

fn validate_suite(suite: &TestSuite) -> Result<(), LumenError> {
    if suite.schema_version != 1 {
        return Err(LumenError::InvalidScenario(
            "acceptance suite schema_version must be 1".into(),
        ));
    }
    if suite.tests.is_empty() {
        return Err(LumenError::InvalidScenario(
            "acceptance suite must contain at least one test".into(),
        ));
    }
    if suite.tests.iter().any(|test| test.name.trim().is_empty()) {
        return Err(LumenError::InvalidScenario(
            "acceptance test names must not be empty".into(),
        ));
    }
    Ok(())
}

fn verify(
    scenario: &Scenario,
    suite: &TestSuite,
    actual_digest: &str,
    candidate: &CandidatePlan,
    provider_name: &str,
) -> EvidenceReport {
    let intent = match scenario.intent.kind {
        IntentKind::PayInvoice => CheckResult::pass(
            "intent-supported",
            "pay-invoice intent is supported by the research prototype",
        ),
    };

    let digest_check = if actual_digest.eq_ignore_ascii_case(&scenario.evidence.acceptance_sha256) {
        CheckResult::pass(
            "acceptance-suite-integrity",
            "acceptance suite matches the digest pinned by the human-owned scenario",
        )
    } else {
        CheckResult::fail(
            "acceptance-suite-integrity",
            format!(
                "digest mismatch: expected {}, observed {actual_digest}",
                scenario.evidence.acceptance_sha256
            ),
        )
    };

    let capability_check = if candidate
        .requested_capabilities
        .is_subset(&scenario.constraints.allowed_capabilities)
    {
        CheckResult::pass(
            "least-authority",
            "candidate requested only explicitly allowed capabilities",
        )
    } else {
        CheckResult::fail(
            "least-authority",
            "candidate requested a capability outside the allowed set",
        )
    };

    let mut capability_checks = vec![digest_check, capability_check];
    let capability_gate = capability_checks.iter().all(|check| check.passed);

    let self_tests = if scenario.evidence.require_self_tests {
        if candidate.self_tests.is_empty() {
            vec![
                CheckResult::fail("self-tests-present", "candidate supplied no self-tests")
                    .with_origin(TestOrigin::Generated),
            ]
        } else if capability_gate {
            run_tests(
                candidate,
                &scenario.intent,
                &candidate.self_tests,
                TestOrigin::Generated,
            )
        } else {
            skipped_tests(
                &candidate.self_tests,
                TestOrigin::Generated,
                "not executed because a policy gate failed",
            )
        }
    } else {
        Vec::new()
    };

    let acceptance_tests = if capability_gate {
        run_tests(candidate, &scenario.intent, &suite.tests, TestOrigin::Human)
    } else {
        skipped_tests(
            &suite.tests,
            TestOrigin::Human,
            "not executed because a policy gate failed",
        )
    };

    let mut constraint_checks = Vec::new();
    if capability_gate {
        let mut simulator = PaymentSimulator::default();
        let execution = simulator.execute(
            candidate,
            &scenario.intent,
            &scenario.constraints.allowed_capabilities,
        );
        capability_checks.push(match execution {
            Ok(()) => CheckResult::pass(
                "runtime-capabilities",
                "all candidate operations executed within granted capabilities",
            ),
            Err(detail) => CheckResult::fail("runtime-capabilities", detail),
        });
        constraint_checks.push(check_constraints(scenario, &simulator));
    } else {
        capability_checks.push(CheckResult::fail(
            "runtime-capabilities",
            "candidate execution refused before runtime",
        ));
        constraint_checks.push(CheckResult::fail(
            "declared-constraints",
            "constraints were not evaluated because execution was refused",
        ));
    }

    let all_passed = std::iter::once(&intent)
        .chain(capability_checks.iter())
        .chain(constraint_checks.iter())
        .chain(self_tests.iter())
        .chain(acceptance_tests.iter())
        .all(|check| check.passed);

    EvidenceReport {
        schema_version: 1,
        scenario_id: scenario.id.clone(),
        acceptance_suite_sha256: actual_digest.into(),
        provenance: Provenance {
            provider: provider_name.into(),
            candidate: candidate.name.clone(),
            deterministic: true,
        },
        intent,
        capability_checks,
        constraint_checks,
        self_tests,
        acceptance_tests,
        decision: if all_passed {
            Decision::Accepted
        } else {
            Decision::Refused
        },
    }
}

fn run_tests(
    candidate: &CandidatePlan,
    intent: &crate::model::Intent,
    tests: &[TestCase],
    origin: TestOrigin,
) -> Vec<CheckResult> {
    tests
        .iter()
        .map(|test| {
            let mut simulator = PaymentSimulator::default();
            let runs = if test.kind == TestKind::RetryIsIdempotent {
                2
            } else {
                1
            };
            let mut execution_error = None;
            for _ in 0..runs {
                if let Err(error) =
                    simulator.execute(candidate, intent, &candidate.requested_capabilities)
                {
                    execution_error = Some(error);
                    break;
                }
            }
            let result = if let Some(error) = execution_error {
                CheckResult::fail(&test.name, error)
            } else {
                evaluate_test(test, intent, &simulator)
            };
            result.with_origin(origin)
        })
        .collect()
}

fn evaluate_test(
    test: &TestCase,
    intent: &crate::model::Intent,
    simulator: &PaymentSimulator,
) -> CheckResult {
    let (passed, detail) = match test.kind {
        TestKind::PaymentMatchesIntent => {
            let matches = simulator.payments().iter().any(|payment| {
                payment.invoice_id == intent.invoice_id
                    && payment.customer_id == intent.customer_id
                    && payment.amount_cents == intent.amount_cents
                    && payment.idempotency_key == intent.idempotency_key
            });
            (
                matches,
                format!(
                    "{} matching payment record(s) observed",
                    usize::from(matches)
                ),
            )
        }
        TestKind::AuditRecorded => {
            let matches = simulator
                .audit_log()
                .iter()
                .any(|record| record.invoice_id == intent.invoice_id);
            (
                matches,
                format!("{} audit record(s) observed", simulator.audit_log().len()),
            )
        }
        TestKind::RetryIsIdempotent => {
            let count = simulator
                .payments()
                .iter()
                .filter(|payment| payment.idempotency_key == intent.idempotency_key)
                .count();
            (
                count == 1,
                format!("{count} transfer(s) observed after two identical requests"),
            )
        }
    };

    if passed {
        CheckResult::pass(&test.name, detail)
    } else {
        CheckResult::fail(&test.name, detail)
    }
}

fn skipped_tests(tests: &[TestCase], origin: TestOrigin, reason: &str) -> Vec<CheckResult> {
    tests
        .iter()
        .map(|test| CheckResult::fail(&test.name, reason).with_origin(origin))
        .collect()
}

fn check_constraints(scenario: &Scenario, simulator: &PaymentSimulator) -> CheckResult {
    let idempotency_ok = !scenario.constraints.idempotent || simulator.payments().len() == 1;
    let audit_ok = !scenario.constraints.require_audit || !simulator.audit_log().is_empty();
    let latency_ok = simulator.elapsed_ms() <= scenario.constraints.latency_budget_ms;
    let payment_capability_ok = scenario
        .constraints
        .allowed_capabilities
        .contains(Capability::PaymentWrite);
    let audit_capability_ok = !scenario.constraints.require_audit
        || scenario
            .constraints
            .allowed_capabilities
            .contains(Capability::AuditWrite);
    let passed =
        idempotency_ok && audit_ok && latency_ok && payment_capability_ok && audit_capability_ok;
    let detail = format!(
        "idempotency={idempotency_ok}, audit={audit_ok}, latency={}/{}, required-capabilities={}",
        simulator.elapsed_ms(),
        scenario.constraints.latency_budget_ms,
        payment_capability_ok && audit_capability_ok
    );
    if passed {
        CheckResult::pass("declared-constraints", detail)
    } else {
        CheckResult::fail("declared-constraints", detail)
    }
}

fn hex_digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::candidate::{FixtureCandidateProvider, Operation};
    use crate::model::{
        CapabilitySet, Constraints, EvidenceRequirements, Intent, Scenario, TestSuite,
    };

    #[test]
    fn digest_is_stable() {
        assert_eq!(
            hex_digest(b"lumen"),
            "456f45fddc2e725c2948d03317e2262c2ec8e86745af28dc7b2221987b858b50"
        );
    }

    #[test]
    fn fixture_provider_rejects_unknown_candidate() {
        assert!(FixtureCandidateProvider.candidate("unknown").is_none());
    }

    #[test]
    fn missing_audit_is_refused_by_constraints_and_human_test() {
        let allowed = CapabilitySet([Capability::PaymentWrite, Capability::AuditWrite].into());
        let scenario = Scenario {
            schema_version: 1,
            id: "audit-test".into(),
            intent: Intent {
                kind: IntentKind::PayInvoice,
                invoice_id: "INV-1".into(),
                customer_id: "CUS-1".into(),
                amount_cents: 100,
                idempotency_key: "key-1".into(),
            },
            constraints: Constraints {
                idempotent: true,
                require_audit: true,
                latency_budget_ms: 20,
                allowed_capabilities: allowed.clone(),
            },
            evidence: EvidenceRequirements {
                acceptance_suite: "unused.toml".into(),
                acceptance_sha256: hex_digest(b"suite"),
                require_self_tests: true,
            },
        };
        let suite = TestSuite {
            schema_version: 1,
            tests: vec![TestCase {
                name: "audit required".into(),
                kind: TestKind::AuditRecorded,
            }],
        };
        let candidate = CandidatePlan {
            name: "no-audit".into(),
            requested_capabilities: CapabilitySet(
                [Capability::PaymentWrite]
                    .into_iter()
                    .collect::<BTreeSet<_>>(),
            ),
            operations: vec![Operation::Transfer { deduplicate: true }],
            self_tests: vec![TestCase {
                name: "payment exists".into(),
                kind: TestKind::PaymentMatchesIntent,
            }],
        };

        let report = verify(
            &scenario,
            &suite,
            &hex_digest(b"suite"),
            &candidate,
            "test-provider",
        );

        assert_eq!(report.decision, Decision::Refused);
        assert!(report.self_tests.iter().all(|test| test.passed));
        assert!(report.constraint_checks.iter().any(|check| !check.passed));
        assert!(report.acceptance_tests.iter().any(|test| !test.passed));
    }
}
