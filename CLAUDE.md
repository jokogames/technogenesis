# CLAUDE.md

Technogenesis: a lab between a tool and a game where life forms whose DNA is a line of
instructions (their behavior) drift, fuse and mutate under random rays (Rust, Bevy 0.19, Tokio for
the headless runner). Nobody ever steers a life form: only the lab's settings and the speed of
time change. README.md (in French, like the user)
says what it is; docs/ holds the design notes. The user writes in French: answer in French.

- `sim/` has no Bevy: keep the simulation there, deterministic (one seeded `Rng`, fixed `STEP`),
  with unit tests for every rule.
- Build and test single-job: `cargo build -j 1`, `cargo test -j 1 -- --test-threads=1`
  (or `./run.ps1 -Test -Jobs 1`). `run.ps1` and `run.sh` have the same options in every Joko Games
  project: keep them so.
- CI runs on `v*` tags only; the tag must match `[workspace.package] version`.
- No machine address in the repository: deployment reads the `DEPLOY_*` secrets.
