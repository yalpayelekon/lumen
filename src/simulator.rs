use std::collections::BTreeSet;

use crate::candidate::{CandidatePlan, Operation};
use crate::model::{Capability, CapabilitySet, Intent};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaymentRecord {
    pub invoice_id: String,
    pub customer_id: String,
    pub amount_cents: u64,
    pub idempotency_key: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditRecord {
    pub sequence: u64,
    pub invoice_id: String,
    pub action: String,
}

#[derive(Debug, Clone, Default)]
pub struct PaymentSimulator {
    payments: Vec<PaymentRecord>,
    audit_log: Vec<AuditRecord>,
    seen_keys: BTreeSet<String>,
    elapsed_ms: u64,
}

impl PaymentSimulator {
    pub fn execute(
        &mut self,
        plan: &CandidatePlan,
        intent: &Intent,
        granted: &CapabilitySet,
    ) -> Result<(), String> {
        for operation in &plan.operations {
            match operation {
                Operation::Transfer { deduplicate } => {
                    self.require(granted, Capability::PaymentWrite)?;
                    if !deduplicate || self.seen_keys.insert(intent.idempotency_key.clone()) {
                        self.payments.push(PaymentRecord {
                            invoice_id: intent.invoice_id.clone(),
                            customer_id: intent.customer_id.clone(),
                            amount_cents: intent.amount_cents,
                            idempotency_key: intent.idempotency_key.clone(),
                        });
                    }
                }
                Operation::AppendAudit => {
                    self.require(granted, Capability::AuditWrite)?;
                    self.audit_log.push(AuditRecord {
                        sequence: self.audit_log.len() as u64 + 1,
                        invoice_id: intent.invoice_id.clone(),
                        action: "payment-attempt".into(),
                    });
                }
            }
            self.elapsed_ms += 1;
        }
        Ok(())
    }

    fn require(&self, granted: &CapabilitySet, capability: Capability) -> Result<(), String> {
        if granted.contains(capability) {
            Ok(())
        } else {
            Err(format!(
                "operation requires ungranted capability {capability:?}"
            ))
        }
    }

    pub fn payments(&self) -> &[PaymentRecord] {
        &self.payments
    }

    pub fn audit_log(&self) -> &[AuditRecord] {
        &self.audit_log
    }

    pub fn elapsed_ms(&self) -> u64 {
        self.elapsed_ms
    }
}
