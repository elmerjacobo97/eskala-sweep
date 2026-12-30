# AGENTS.md

Guidance for AI coding agents working in `sweep` (`clean-my-mac`). See [CLAUDE.md](CLAUDE.md) for full architecture details and [docs/releasing.md](docs/releasing.md) for release notes.

## Build & Verification

```sh
cargo build
cargo test --workspace --locked
cargo clippy --workspace --all-targets
```

- Always test against the real disk with dry runs only (never `--apply` outside throwaway fixtures).
- Keep code, comments, docs, and CLI output in English.
- Never put the maintainer's personal email in tracked files.

## Release & Version Bump Checklist

Do **not** skip any of these steps when cutting a release:

1. **Bump every version reference** (all must match):
   - `[workspace.package].version` in `Cargo.toml`
   - `sweep-core` version in `crates/sweep-api/Cargo.toml`
   - `sweep-api`, `sweep-core`, and `sweep-infra-macos` versions in `crates/sweep-cli/Cargo.toml`
   - `sweep-core` version in `crates/sweep-infra-macos/Cargo.toml`
2. **Regenerate lockfile & test**:
   - Run `cargo build` so `Cargo.lock` updates to the new version.
   - Run `cargo test --workspace --locked` and confirm all tests pass.
3. **Commit, tag, and push**:
   - Commit with `chore: release X.Y.Z`.
   - Create an exact matching tag `vX.Y.Z` (`.github/workflows/release.yml` fails if `v$version != $GITHUB_REF_NAME`).
   - Push both branch and tag: `git push origin main vX.Y.Z`.
4. **Verify CI & Homebrew tap sync**:
   - `.github/workflows/release.yml` runs `release` (builds macOS `aarch64` + `x86_64` tarballs, `SHA256SUMS`, and publishes/uploads to GitHub Releases) and `update-homebrew-tap` (updates `elmerjacobo97/homebrew-tap`).
   - `update-homebrew-tap` requires the `HOMEBREW_TAP_TOKEN` repository secret (with write access to `elmerjacobo97/homebrew-tap`) and fails if it is missing or expired.
   - `Publish` is idempotent (`gh release upload --clobber` if the release already exists).
5. **Local smoke check**:
   - Run `brew update && brew upgrade elmerjacobo97/tap/sweep && sweep --version` and confirm it prints `X.Y.Z`.

## Architecture & Safety Rules (Quick Reference)

- **Hexagonal boundaries**: `sweep-core` has all business logic and must not depend on `clap`, `indicatif`, `serde`, or `sweep-infra-macos`.
- **Plan, then apply**: Removing commands expose `plan_*` (read-only) and `apply_*` (re-plans, validates live disk state, respects `~/.config/sweep/ignore`, moves to Trash by default).
- **JSON contract**: Changing DTOs in `sweep-api` requires updating `skills/sweep/references/json.md`.
- **Git workflow**: `direct` on GitHub against `main`. Commit only when asked.
