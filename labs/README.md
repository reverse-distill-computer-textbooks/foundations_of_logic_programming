# Logic programming labs

Run from the repository root:

```sh
for lab in unify perpetual; do
  python3 "labs/$lab.py" --test
  rustc --edition=2021 -D warnings --test "labs/$lab.rs" -o "/tmp/$lab-test"
  "/tmp/$lab-test"
  rustc --edition=2021 -D warnings "labs/$lab.rs" -o "/tmp/$lab"
  diff -u <(python3 "labs/$lab.py") <("/tmp/$lab")
done
```

## Finite terms

[Python](unify.py) · [Rust](unify.rs)

Decompose equal constructors and propagate each binding before considering the next equation. The occurs check inspects the substituted right side, so an indirect cycle fails even if no variable initially appears on both sides of the same equation. The substitution map is triangular; applying it follows bindings transitively. Tests include a separate enumeration of ground witnesses for 64 pairs from a depth-one term fixture. That bounded oracle is a regression check for this fixture, not a general decision procedure.

## Productive infinite stream

[Python](perpetual.py) · [Rust](perpetual.rs)

A valid state emits exactly one bit and names its next state. Even a cycle emits a longer prefix on every step; no evaluator has to construct the infinite value. With the prefix metric, two sequences agreeing for (n) positions are at distance at most (2^{-n}). Tests use a fresh transition walk for every indexed observation across all 216 three-state binary generators, three start states, and 13 requested lengths (8,424 comparisons). This is a guarded deterministic illustration, not an implementation of general infinite-tree logic or concurrency.
