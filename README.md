# Lumen

> Working title for an open-source research project exploring intent-oriented,
> AI-native programming.

Computers no longer suffer from a shortage of instructions. They suffer from a
shortage of meaning.

Lumen explores a programming model in which developers describe intent,
constraints, and evidence instead of prescribing every implementation detail.
The compiler may use AI to propose an implementation, but AI output is never
trusted merely because it compiles or looks plausible.

## The three layers

```text
intent      What outcome is required?
constraints What boundaries must every implementation respect?
evidence    Why should a human trust the result?
```

An early sketch:

```intent
pay invoice

within 2s
idempotent
audit

verify
explain
```

## Trust comes before autonomy

Lumen's central security rule is:

> AI may propose. Deterministic systems must check. Humans define what
> acceptance means.

Generated code is treated as untrusted input. A successful AI self-check is
useful evidence, but never an independent guarantee. Human-authored acceptance
tests, enforceable policies, reproducible builds, sandboxing, and independent
verification form the trust boundary.

Read:

- [The Intent Programming Manifesto](docs/MANIFESTO.md)
- [Trust and Self-Test Model](docs/TRUST_MODEL.md)
- [Research Roadmap](docs/ROADMAP.md)
- [Contributing](CONTRIBUTING.md)

## Status

Lumen is at the pre-language research stage. There is intentionally no parser,
compiler, or syntax specification yet. The first milestone is to identify a
problem and trust model compelling enough to justify a new programming model.

## License

This project is intended to remain open source. A license will be selected
before accepting external contributions.
