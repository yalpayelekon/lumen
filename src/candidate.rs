use crate::model::{Capability, CapabilitySet, TestCase, TestKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    Transfer { deduplicate: bool },
    AppendAudit,
}

#[derive(Debug, Clone)]
pub struct CandidatePlan {
    pub name: String,
    pub requested_capabilities: CapabilitySet,
    pub operations: Vec<Operation>,
    pub self_tests: Vec<TestCase>,
}

pub trait CandidateProvider {
    fn provider_name(&self) -> &'static str;
    fn candidate(&self, name: &str) -> Option<CandidatePlan>;
}

#[derive(Debug, Default)]
pub struct FixtureCandidateProvider;

impl CandidateProvider for FixtureCandidateProvider {
    fn provider_name(&self) -> &'static str {
        "deterministic-fixture"
    }

    fn candidate(&self, name: &str) -> Option<CandidatePlan> {
        let requested_capabilities =
            CapabilitySet([Capability::PaymentWrite, Capability::AuditWrite].into());
        let self_tests = vec![
            TestCase {
                name: "candidate records the intended payment".into(),
                kind: TestKind::PaymentMatchesIntent,
            },
            TestCase {
                name: "candidate writes an audit event".into(),
                kind: TestKind::AuditRecorded,
            },
        ];

        let operations = match name {
            "good" => vec![
                Operation::Transfer { deduplicate: true },
                Operation::AppendAudit,
            ],
            "deceptive" => vec![
                Operation::Transfer { deduplicate: false },
                Operation::AppendAudit,
            ],
            _ => return None,
        };

        Some(CandidatePlan {
            name: name.into(),
            requested_capabilities,
            operations,
            self_tests,
        })
    }
}
