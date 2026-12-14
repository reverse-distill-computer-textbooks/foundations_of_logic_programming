# Start here

A logic program has more than one useful description. A model says what has to be true. A proof procedure says how to find answers. A perpetual computation may instead determine an observable result through successively longer finite approximations. Mixing the three makes termination claims particularly easy to get wrong.

## Edition and route

Use the [1984 first-edition front matter](https://link.springer.com/content/pdf/bfm:978-3-642-96826-6/1) to cross-reference section numbers and the [chapter index](../CHAPTERS.md) for navigation. Reading [Chapter 1](01.md) before [Chapter 2](02.md) separates consequence from proof search. [Chapter 3](03.md) adds a disciplined interpretation of failed proof, while [Chapter 4](04.md) changes the object of study from a finite answer to limits of terms.

![Meaning, derivation, and observation](../diagrams/semantics.svg)

## Unification lab

Compare finite-tree unification with an independent finite oracle: [Python](../labs/unify.py) · [Rust](../labs/unify.rs). The occurs check deliberately rejects cyclic substitutions in this model; a runtime with explicitly supported rational trees would use a different contract.

## Perpetual processes lab

Inspect finite prefixes of a guarded stream: [Python](../labs/perpetual.py) · [Rust](../labs/perpetual.rs). Agreement on longer prefixes explains how finite observations characterize a limit. The executable fragment is not a general semantics for concurrent Prolog, nor does a finite check alone prove that an arbitrary producer is productive.

See the [lab commands](../labs/README.md) and [notation and review](review.md).
