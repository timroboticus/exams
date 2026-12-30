# exams (Rust module)

The judge: arenas, tasks, verdicts, the conductor and the exam that gives a robot's networks their numbers, as a
library and the program `exam`. It comes after robots-gym and before training (root ADR 0064).

This module follows the root `CLAUDE.md` (outside-in rule, conventions). Rules here add to it.

## Commands

- `go-task check` — must pass before every commit (fmt, clippy `-D warnings`, tests). The tests need the humanoid's
  body (`python -m robots_gym.get humanoid`, or `$ROBOTS_BODIES`) and the objects; the networks are fetched.
- `go-task fmt` — format.
- `go-task dist` — the program with what it needs, as a release carries it.

## Rules

- The public API is what `README.md` documents. Update it in the same change as the code.
- Other modules are dependencies pinned by git tag or version, never path dependencies. The engine's tag is the one
  robots-gym has: two tags are two crates to Cargo.
- A change of an arena, a task or a verdict changes what the numbers mean: say so in the release, and never compare
  results of two versions without running both.
- Seeds below 1 000 000 are for practice, from 1 000 000 for exams, from 2 000 000 for tuning.
- An exam never reads what changes on the disk while it runs, and is the same for a seed every time.
- What is for one robot is a file of its own; arenas and verdicts are for every robot.
