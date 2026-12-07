---
description: Give one graduated hint for an exercise without writing the solution
argument-hint: <exercise number> [what you're stuck on]
---

The learner wants a hint for exercise **$ARGUMENTS**.

1. Find `exercises/<NN>-*` (first word of the arguments). Read its `README.md`, the relevant tests in `tests/`, and the learner's current `solution/` code.
2. If they described what they're stuck on, focus there. Otherwise run `cargo test 2>&1 | head -80` in `solution/` (pytest for 08) and pick the first meaningful failure or compiler error.
3. Give **one** hint at the lowest level that unblocks them, in this order of preference:
   - a question that points at the problem ("what does `recv()` return once every sender is dropped?")
   - the concept + a link (The Book / std docs / crate docs)
   - the relevant std/crate API name and what it does
   - a tiny generic example (≤ 5 lines) that is **not** their code
4. Do not write or edit code in `solution/`. Do not paste a solution to the task. Don't reveal the case's culprit or numbers for exercises 01–04.
5. End by offering a stronger hint if this one isn't enough.
