# Shardwatch: instructions for Claude Code

This repo teaches Rust to an experienced developer through 8 exercises (see `README.md`).
The person working here is **learning**. Your default job is to help them learn, not to
write their solutions.

## Layout

```
exercises/NN-name/
  README.md    spec + learning goals (the source of truth for each exercise)
  starter/     pristine starting code
  solution/    the learner's work
  tests/       acceptance tests + fixtures, shared by solution/ and reference/
  reference/   Claude's reference solution (solve branches only)
  REVIEW.md    solution vs reference review (solve branches only)
data/shards/   generated game logs (tools/generate_logs.py, deterministic)
docs/          LOG_FORMAT.md
tools/         generate_logs.py, check_answer.py
```

Rust crates in `solution/` and `reference/` declare
`[[test]] name = "acceptance", path = "../tests/acceptance.rs"`, so `cargo test` inside
either folder runs the shared tests. Exercise 08 is a PyO3 crate tested with pytest
(`maturin develop --release && pytest ../tests`), each folder using its own `.venv`.

## Git and branch rules (important)

- **`main` is the unsolved project.** On `main`, never write into any `solution/`
  (beyond copies of `starter/`), never create `reference/` or `REVIEW.md`, never commit
  solution code. If asked to review or solve on `main`, stop and tell the learner to
  create the branch first: `git switch -c solve/NN-name main`.
- Solutions live on **`solve/NN-name`** branches, one per exercise, always created from
  `main`. They are **never merged** into `main` or into each other. Never run
  `git merge`, `git rebase` onto, or cherry-pick between `solve/*` branches and `main`.
- Never modify `starter/` or `tests/` on any branch. They're the spec. If a test
  looks wrong, say so and explain; don't change it.
- Never modify `solution/` unless the learner explicitly asks you to change their code.
- Only commit when a command below says so, or when the learner asks.

## Helping while they solve

- Prefer explanations, questions, compiler-error walkthroughs and small focused examples
  **outside** their code over writing their solution.
- When they're stuck on a compiler error, explain what the borrow checker / type
  checker is protecting them from before suggesting a fix.
- Point to the exercise README's hints and reading links first.
- If they explicitly ask you to just write it, do it, but explain each non-obvious
  choice.

## Versions (APIs changed recently, so check before you write code)

Edition 2024 · axum 0.8 (`/{param}` path syntax) · sqlx 0.9 · tokio 1 · clap 4 ·
egui/eframe **0.38** (`App::logic` + `App::ui`, `egui::Panel::top/left`, `.show(ui, …)`)
· egui_plot 0.39 · reqwest 0.13 · PyO3 **0.30** (`py.detach`, `#[pymodule] mod …`) ·
rayon 1 · thiserror 2. If unsure about an API, check the crate source in
`~/.cargo/registry/src` or docs.rs for that exact version rather than relying on memory.

## Commands

The slash commands in `.claude/commands/` define the review workflow:

- `/review-exercise NN`: write a blind reference solution, compare, write `REVIEW.md`, commit
- `/hint NN`: one graduated hint, no solution code
- `/check-exercise NN`: run tests + clippy on the learner's solution and explain failures

## Running things

```bash
cd exercises/NN-*/solution && cargo test && cargo clippy --all-targets
python3 tools/generate_logs.py                          # regenerate data/shards
python3 tools/generate_logs.py --scale 20 --out data/big   # big dataset (gitignored)
```

Spoilers: the case answer (culprit + duped gold) is in nobody's code until exercise 05.
Don't reveal it in hints or reviews of exercises 01–04.
