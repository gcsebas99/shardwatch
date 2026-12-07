---
description: Run the tests and clippy for the learner's solution and explain the results
argument-hint: <exercise number>
---

Check the learner's solution for exercise **$ARGUMENTS**.

1. Find `exercises/<NN>-*`. In `solution/`, run `cargo test 2>&1` and `cargo clippy --all-targets 2>&1` (exercise 08: `maturin develop --release` then `pytest ../tests -v` in `solution/.venv`).
2. Summarize: tests passed/failed, clippy warnings by kind.
3. For each failure (group similar ones), explain in plain words what the test expects versus what happened, and point at the spec line in the README or test. For clippy warnings, explain *why* the lint exists.
4. Explain, but don't fix. Don't edit `solution/` unless the learner asks. Offer `/hint <NN>` if they want a nudge.
5. If everything passes, say so, walk through the README's "Done when" checklist for the items tests can't check, and suggest `/review-exercise <NN>`.
