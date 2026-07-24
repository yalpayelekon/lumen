# The Intent Programming Manifesto

## Computers no longer suffer from a shortage of instructions.
## They suffer from a shortage of meaning.

Software can now be generated faster than it can be understood, reviewed, or
trusted. Producing more code is not the central problem. Expressing the right
outcome, preserving the right boundaries, and producing convincing evidence
are.

We believe the next meaningful abstraction in programming will not be a
shorter function declaration or another way to write a loop. It will be a model
that lets people state:

1. **Intent** — the outcome the system must achieve.
2. **Constraints** — the boundaries no implementation may violate.
3. **Evidence** — the tests, proofs, simulations, and explanations required
   before the result may be trusted.

In this model, a compiler may search, optimize, generate, and deploy. AI may
help the compiler explore implementations. Formal methods may prove selected
properties. Runtimes may observe and heal continuously.

But authority remains explicit.

AI-generated output is untrusted until independently checked. Confidence is
not correctness. An explanation is not a proof. A self-test written by the same
system that produced an implementation is not independent evidence.

Humans must be able to define acceptance criteria outside the generator's
control. Security and privacy must be enforceable properties, not promises in
a prompt. Every consequential decision must be inspectable, reproducible, and
attributable.

Therefore, we value:

- **Intent over incidental procedure**
- **Explicit constraints over implicit assumptions**
- **Independent evidence over generated confidence**
- **Human-defined acceptance over self-approval**
- **Least authority over convenient access**
- **Reproducible decisions over opaque automation**
- **Graceful refusal over unsafe completion**
- **Open governance over proprietary language control**

The items on the right still matter. The items on the left determine whether
the result deserves to exist.

Our goal is not merely to create a new programming language.

Our goal is to discover the next level of programming abstraction: one where
humans specify meaning and boundaries, machines explore implementations, and
trust is earned through evidence.

## The promise

A developer should choose this model when the cost of misunderstanding,
security failure, or unverifiable automation is higher than the cost of
writing instructions by hand.

## The non-promise

This project does not promise that AI eliminates engineering judgment. It aims
to make that judgment explicit, enforceable, and reviewable.
