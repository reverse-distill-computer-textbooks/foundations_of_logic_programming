# Notation and review

## Working notation

- **`T_P`**: given a set of ground atoms, produce heads of ground rule instances whose bodies hold in that set.
- **MGU**: a unifier through which every other unifier factors by further substitution.
- **SLD**: resolve a selected goal atom with a renamed definite clause, replacing it by the instantiated body.
- **Finite failure**: failure of every branch of a finite search tree; contrasted with divergence and interruption.

## A selected atom is not a selected branch

**Question.** If a theorem allows the computation rule to choose any goal atom, does ordinary depth-first search necessarily find all answers?

**Answer.** No. Selection of an atom within a goal and traversal among matching clauses are different choices. One infinite traversal branch can starve its siblings.

## A callback that never returns can still be productive

**Question.** One service emits a byte before each recursive call; another recurses first and never emits. Are the two equally informative because neither finishes?

**Answer.** No. The first supplies a finite observation for each requested prefix, provided later recursion keeps making progress. The second supplies no observation at all.

## Source back matter

The original bibliography, notation and index start at printed pp. 113, 119 and 121. See the [publisher’s first-edition record](https://link.springer.com/book/10.1007/978-3-642-96826-6) for the back matter. This study review is not a reproduction of those pages.
