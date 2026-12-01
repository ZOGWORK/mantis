# AGENTS.md

How to work in this repo (humans and coding agents alike). Mantis:
agentic hardware IDE in Rust on GPUI. Fork of `GrowlyX/mantis` maintained under `ZOGWORK/mantis` with full Windows support.

## Workflow

1. **Every change goes through a pull request.** Branch from `main`, push, and open the PR against `ZOGWORK/mantis`. Never push to `main` directly. Cut branches with `git checkout --no-track -b <branch> origin/main` and push with `git push -u origin HEAD:refs/heads/<branch>`.
2. **Loopy review to 5/5 — Loopy is the only reviewer.** Trigger with a `@loopyreviews-bot review` comment, fix every finding, reply on and resolve each thread, push, and re-trigger. Merge only when the latest Loopy comment says **Confidence 5/5**, its "last reviewed" commit is the PR's **current head commit**, **0 threads are unresolved**, and CI is green. Read the bot's comment itself, not only the `loopy/review` status. If Loopy is down, stop and ask the owner: there is no self-review fallback.
3. **Tests, formatting, and lints before pushing.** Run `cargo fmt --manifest-path vendor/mantis-ui/Cargo.toml --check` and `rustfmt --edition 2024 --check` on fork-added Rust files (`crates/mantis-core/src/paths.rs`, `crates/mantis-app/src/snapshot.rs`, `crates/mantis-agent/src/harness.rs`), `cargo clippy --workspace --all-targets`, and `cargo test --workspace`. Avoid running `rustfmt` across unmodified upstream `GrowlyX/mantis` files to keep upstream sync diffs clean. A bug fix comes with a test that fails on `main` and passes on the branch.
4. **Keep upstream compatibility.** Preserve `#[cfg(target_os = "macos")]` / `#[cfg(unix)]` paths untouched wherever possible and isolate Windows-specific implementations under `#[cfg(target_os = "windows")]`, so `upstream` (`GrowlyX/mantis`) stays easy to sync and our changes can be upstreamed cleanly.

## Screenshots and verification

5. **UI changes ship with screenshots, captured before the PR opens.** If the diff changes anything a user sees in `mantis-app` (layout, panels, colors, 3D viewport, controls, dialogs), the PR body embeds at least one screenshot of the rendered change inline — before/after when the change is visual. A link out, a screenshot of code, or a promise to demo later does not satisfy this. A PR with no user-visible change writes `"No user-visible change."` in the template's `## Screenshots` section rather than deleting it, so the reviewer sees the claim and can disagree.
6. **Capture with `scripts/shots.ps1` (Windows) or `MANTIS_SNAPSHOT` (macOS), never ad-hoc scripts.** It runs `mantis` headless via `MANTIS_SNAPSHOT`, `MANTIS_STATE`, `MANTIS_DO`, and `MANTIS_SIZE`, and writes PNGs **outside the repository** (under `$env:TEMP\mantis-shots`). Attach them with the GitHub CLI: `gh pr create --attach 'file.png#alt text'` or `gh pr comment <n> --attach ...`. Never commit screenshots to the repo.

## Code conventions

7. **Line endings:** LF (`\n`) for Rust/TOML/YAML/Markdown; PowerShell scripts (`.ps1`) may use UTF-8. No spaces in file names.
8. **Secrets:** Never commit API keys (`ANTHROPIC_API_KEY`, `EXA_API_KEY`, `MANTIS_STORE_TOKEN`) or `.db` files.
9. **Upstream sync:** `origin` is `ZOGWORK/mantis` and `upstream` is `GrowlyX/mantis`. Sync `main` via `git fetch upstream` and PRs, never force-push `main`.

## Useful commands

```powershell
cargo test --workspace                          # run all Rust unit/integration tests
cargo clippy --workspace --all-targets          # lint workspace
cargo run --release -p mantis-app               # launch the GPUI desktop app
cargo run --release -p mantis-cli -- demo out   # build and route reference board
.\scripts\shots.ps1                             # capture PR screenshots outside repo
.\scripts\bundle.ps1                            # build release Windows package
```
