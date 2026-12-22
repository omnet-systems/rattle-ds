# Adding a structure or an algorithm

## The rules

1. **No public function has a `requires`.** Give out-of-range input a defined answer, such as `None`, `false` or no change, and state it. `scripts/catalog` refuses a public precondition.
2. **Everything is total.** The crate is `#![total]`, so each function has to finish and never panic.
3. **The contract is the whole truth.** Say what the result is, and what stays the same. Ask what a lazy or hostile implementation could return and still pass. For a best answer, say that no other solution beats it, over all solutions.
4. **No axioms, no `unproved`, no holes.** If it can't be proved, it doesn't go in.
5. **Break it on purpose.** Plant a bug in a copy and see the prover refuse it.

## The files

| File | What it holds |
|---|---|
| `src/name.rt` | The code, with `//!` on what it is for and `///` on each public item |
| `specs/Name.antt` | The mathematics that the contracts use |
| `proofs/Invariants/Name.antt` | Loop invariants and measures |
| `proofs/Name.antt` | Answers to the goals that the default tactic leaves |
| `proofs/NameLaws.antt` | Lemmas that mention no program |
| `tests/name.rs` | `pub fn test()`, which compares it with a plain model |

`scripts/index` lists them in the files that need it, and `scripts/catalog` writes `CATALOG.md` and `llms.txt`.

## The loop

```sh
scripts/index
scripts/check --only name   # proofs of one module, in a second or two
scripts/check               # all of them
scripts/test name
scripts/prove               # the full proof and a verdict
```

## What makes proofs short

- Put the algorithm in private functions on slices, whose `requires` may state what they need. Make the type a thin wrapper with a `Model`, the mathematical value that contracts see.
- Pick the representation that is easiest to reason about among the fast ones. In `union_find`, a root is always the least of its group, so climbing plainly ends.
- Return early instead of joining branches: a join leaves one goal that covers every way in.
- Prove that the old meaning satisfies the new structure's equations, then use a lemma that only one function does.
- Put sortedness and the like before an `→` in an `ensures`, not in a `requires`.
