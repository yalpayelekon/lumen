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

Lumen is at the pre-language research stage. The repository now contains one
working, deterministic vertical slice for an invoice-payment intent. It is not
a parser, compiler, payment system, or syntax specification.

## Run the experiment

Requirements: Rust 1.97 or newer.

The accepted candidate:

```console
cargo run -- verify examples/invoice/scenario.toml \
  --candidate good \
  --report good.report.json
```

The deceptive candidate passes both generator-owned self-tests, then fails the
human-owned idempotency acceptance test:

```console
cargo run -- verify examples/invoice/scenario.toml \
  --candidate deceptive \
  --report deceptive.report.json
```

Exit codes are `0` for accepted evidence, `1` for a verification refusal, and
`2` for invalid configuration or infrastructure failure. Reports are emitted
as stable JSON while a concise summary is printed to the terminal.

The TOML files are a temporary structured intermediate representation. They do
not commit the project to a future Lumen syntax. Candidate operations run only
inside a deterministic, in-memory simulator; no model, network, real payment,
or deployment integration exists.

## Development checks

```console
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

## License

This project is intended to remain open source. A license will be selected
before accepting external contributions.
