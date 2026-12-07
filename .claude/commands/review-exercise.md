---
description: Write a blind reference solution for an exercise, compare it with the learner's, and write REVIEW.md
argument-hint: <exercise number, e.g. 03>
---

Review exercise **$ARGUMENTS** of this repo. Follow these steps in order. Read `CLAUDE.md` first if you haven't.

## 0. Preconditions

1. Resolve the exercise folder: `exercises/$ARGUMENTS-*` (accept `3`, `03` or the full name). Abort if not found.
2. Check the current branch with `git branch --show-current`. It must be `solve/<NN>-...` for **this** exercise.
   - On `main` or another exercise's branch, **stop**. Tell the learner to run `git switch -c solve/<NN>-<name> main` (or switch to the existing branch), and do nothing else.
3. If `reference/` or `REVIEW.md` already exist, ask whether to regenerate them before continuing.
4. Make sure the learner's work is committed (`git status`). If `solution/` has uncommitted changes, ask them to commit first, so the review matches a commit.

## 1. Grade the learner's solution (read-only)

Run, from `solution/`, and record the full results. **Do not read the source yet.**
- Rust exercises: `cargo test 2>&1`, `cargo clippy --all-targets 2>&1`, `cargo build --release`
- Exercise 08: create/refresh `solution/.venv`, `pip install maturin pytest`, `maturin develop --release`, `pytest ../tests -v`
- Exercise 05: also `cargo run --release --bin bench -- ../../../data/shards` (generate `data/big` with `--scale 20` if missing and bench that too)
Failing tests don't stop the review. They become part of it.

## 2. Write the reference solution, blind

**Do not open, grep, or list anything inside `solution/` during this step.** The value of the comparison depends on it.

1. `cp -r starter/ reference/` (exclude any `target/` or `.venv/`).
2. Read the exercise `README.md`, `tests/`, `docs/LOG_FORMAT.md` and the starter code. Implement everything, aiming for code you'd show as **idiomatic, clear, production-quality Rust** at the level the exercise teaches. Don't use crates beyond the README's "Crates allowed". Add a few focused unit tests where the README asks learners to.
3. Iterate until `cargo test` passes and `cargo clippy --all-targets` is clean (exercise 08: pytest in `reference/.venv`). Complete the README tasks that aren't tested too (e.g. `main.rs` output, Dockerfile + compose for 06, the full UI for 07, `INCIDENT.md` is the learner's, so skip it).
4. Keep it honest: if a README requirement is ambiguous, choose one reading and note it for the review.

## 3. Compare

Now read the learner's `solution/` in full and compare it with `reference/`. Evaluate:

| Area | Look for |
|---|---|
| Correctness | test results; edge cases the tests miss (try a few quickly); panics on bad input |
| Idiomatic Rust | iterator use, pattern matching, `?`, `let … else`, std APIs they reinvented, naming |
| Ownership & types | unnecessary `clone()`/`to_string()`, borrowing vs owning in signatures, lifetimes, `&str` vs `String`, `Option`/`Result` modelling |
| Error handling | `unwrap`/`expect` on fallible input, error types, messages, exit codes / HTTP statuses |
| Design & readability | module/function boundaries, duplication, comments, how easy it would be to extend |
| Performance | only where it matters for this exercise (05, 08, hot loops elsewhere); measure, don't guess |
| Exercise goals | every item in the README's "Learning goals" and "Done when" |

Be specific and fair: call out what the learner did *better* than the reference, too. Where opinions differ legitimately, say so.

## 4. Write `exercises/<NN>-*/REVIEW.md`

Use this structure:

```markdown
# Review · <NN> <Exercise name>

**Branch:** solve/... @ <short sha> · **Tests:** x/y passing · **Clippy:** n warnings · **Date:** YYYY-MM-DD

## Verdict
2–4 sentences: overall level, the single most important thing to improve.

## Scorecard
| Area | | Notes |
|---|---|---|
| Correctness | ✅/⚠️/❌ | … |
| Idiomatic Rust | … | … |
| Ownership & types | … | … |
| Error handling | … | … |
| Design & readability | … | … |
| Performance | … (or "n/a") | … |

## What you did well
- concrete, with file:line references

## What to improve
For each item (most important first): **what**, **why it matters in Rust**, and a short side-by-side:
yours (`solution/src/…:line`) vs an improved version (from `reference/` or written for the point).

## Differences that are just style
Brief. Things where both versions are fine.

## Ambiguities I resolved
(only if any)

## Concepts to revisit
- bullets with links (The Book, std docs, crate docs)

## Questions to answer for yourself
The "explain …" items from the README's Done-when list, phrased as questions.

## Follow-up challenges
1–3 small exercises (≤ 1 hour each) targeting the weakest areas above.
```

Keep it readable: aim for a review a person would actually read in 10 minutes. Code snippets ≤ ~15 lines each.

## 5. Commit

```bash
git add exercises/<NN>-*/reference exercises/<NN>-*/REVIEW.md
git commit -m "review(<NN>): reference solution and review"
```

Make sure no `target/`, `.venv/`, `*.db` or `__pycache__` got staged. Don't push. Finish with a 3–5 line summary in chat: test results, verdict, top 2 improvements, and that `REVIEW.md` is ready.
