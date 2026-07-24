# Trust and Self-Test Model

## Status

This is a research baseline, not a completed security specification.

## Core principle

AI output is untrusted input.

The system must never treat a generated implementation, test, proof sketch,
confidence score, or explanation as trustworthy solely because it was produced
by a capable model or accepted by that same model.

## Separate the roles

The architecture must keep these roles conceptually separate:

| Role | Responsibility | May not do alone |
| --- | --- | --- |
| Author | Defines intent and constraints | Approve its own interpretation |
| Generator | Proposes implementation candidates | Declare a candidate safe |
| Test designer | Defines executable acceptance criteria | Silently weaken intent |
| Verifier | Checks tests, policies, and provable properties | Invent missing requirements |
| Runtime guard | Enforces permissions and observes behavior | Expand its own authority |
| Human reviewer | Owns residual risk decisions | Be replaced by a confidence score |

One model may assist more than one role, but its outputs do not become
independent evidence merely because they were produced in separate prompts.

## The evidence ladder

Evidence has different strengths and must not be collapsed into a single
"verified" badge:

1. **Generated self-checks** catch obvious mistakes quickly.
2. **Human-authored acceptance tests** anchor expected behavior outside the
   generator's control.
3. **Property and fuzz tests** explore cases nobody enumerated.
4. **Static policy checks** enforce privacy, capability, and information-flow
   rules.
5. **Reproducible simulation** evaluates behavior in isolated environments.
6. **Formal proofs** establish precisely stated properties within explicit
   assumptions.
7. **Runtime monitors** detect violated assumptions in the deployed system.

No rung proves more than it actually checks.

## Two test suites

Every consequential program should distinguish at least two suites:

### Candidate self-tests

These may be proposed or expanded by AI. They are fast feedback and part of the
candidate artifact. They do not approve the candidate.

### Acceptance tests

These are controlled by the human or organization that owns the intent. The
generator cannot edit, delete, skip, reinterpret, or selectively execute them.
Changes require explicit review and create a new acceptance baseline.

Hidden evaluation cases may be useful for resisting overfitting, but secrecy is
not a substitute for a sound specification.

## Security invariants

The initial design must preserve these invariants:

- Generated code receives no ambient authority.
- File, network, process, secret, and deployment access require explicit
  capabilities.
- Sensitive data labels survive generation and optimization.
- Tests run in isolation with bounded time, memory, network, and side effects.
- Tool and model outputs are provenance-tracked.
- Compiler decisions and policy exceptions are auditable.
- Builds and verification results are reproducible where technically possible.
- Failure to establish required evidence causes refusal, not silent downgrade.
- Deployment requires an explicit evidence policy for the target risk class.

## Hallucination is not one failure mode

"Hallucination" may mean an invented API, a false assumption, an incomplete
requirement, a fabricated proof, a misleading explanation, or a test suite
that merely confirms the generated implementation. Each requires a different
control. The language must represent uncertainty without converting a
probability into permission.

## Human trust boundary

Humans should not be asked to inspect unlimited generated code. They should
control smaller, stable artifacts:

- intent;
- invariants;
- acceptance examples;
- security and privacy policy;
- allowed capabilities;
- residual-risk decisions.

The system's job is to show traceable evidence connecting those artifacts to
the candidate implementation.

## Open research questions

- How do we prove that generated tests are independent enough to add evidence?
- Which intent forms can be compiled deterministically?
- How do we prevent optimization from changing security semantics?
- How should uncertainty flow through types and control decisions?
- What evidence is required for each risk class?
- How can a human review intent-to-implementation traceability without reading
  all generated code?
- Which parts must remain in a small, non-AI trusted computing base?
