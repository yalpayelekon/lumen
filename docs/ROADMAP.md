# Research Roadmap

## Phase 0 — Thesis

Produce a falsifiable answer to:

> Why would a developer choose Lumen over Python, Rust, or TypeScript?

Deliverables:

- manifesto;
- threat and trust model;
- target user and first use case;
- explicit non-goals;
- criteria for deciding whether a new language is justified.

Exit condition: one narrow problem where intent, constraints, and evidence
provide a measurable advantage over a library or existing language.

## Phase 1 — Executable thought experiments

Design five small programs on paper before fixing syntax:

- invoice payment with idempotency and audit requirements;
- private-data analytics with forbidden information flows;
- latency-constrained data retrieval;
- continuously running queue processor with recovery behavior;
- uncertain AI classification requiring human escalation.

For each example, record intent, constraints, evidence, generated decisions,
failure behavior, and the human review surface.

### First vertical slice

The invoice-payment experiment is now executable through the Rust CLI. It uses
a temporary TOML IR, deterministic fixture candidates, immutable acceptance
suite digest pinning, capability checks, and separate self-test and acceptance
evidence. The deceptive fixture demonstrates that generated self-tests cannot
approve their own candidate.

This implementation validates the trust-model shape; it does not yet satisfy
the remaining four thought experiments or constitute the semantic kernel.

## Phase 2 — Minimal semantic kernel

Define the smallest deterministic core capable of representing:

- effects and capabilities;
- data sensitivity;
- preconditions and postconditions;
- evidence obligations;
- uncertainty without implicit coercion;
- decision provenance.

The AI component remains outside the trusted computing base.

## Phase 3 — Research prototype

Build a narrow compiler experiment only after the kernel is reviewable:

1. parse a deliberately small intermediate representation;
2. generate candidate implementations;
3. execute candidates in a sandbox;
4. run immutable acceptance tests and generated self-tests separately;
5. emit an evidence report and refuse when obligations are unmet.

## Phase 4 — Evaluation

Compare the prototype against an implementation in an established language:

- defect discovery;
- reviewer effort;
- policy violations prevented;
- reproducibility;
- performance cost;
- false confidence created by the tool.

The project should be willing to conclude that a library, DSL, or verifier is a
better answer than a new general-purpose language.
