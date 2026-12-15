# Contributing to WingetStore

Thanks for helping out! Bug reports, new catalog apps, translations and code are all welcome.

## Ways to contribute

- **Report a bug / request a feature** — open an [issue](../../issues/new/choose).
- **Add an app to the catalog** — edit `assets/catalog.json` (verify the id with `winget show <id>`).
- **Add or fix a translation** — copy `assets/locales/en-EN.json` to `<code>.json`, translate the values. A test checks that every locale contains all UI keys.
- **Fix code** — see below.

## Development setup

1. Windows 10/11 with winget.
2. Install Rust via [rustup](https://rustup.rs). The nightly toolchain is selected automatically from `rust-toolchain.toml`.
3. Fork and clone, then:

```sh
cargo run
cargo test
cargo fmt
cargo clippy --all-targets
```

## Project layout

| Path | Purpose |
| --- | --- |
| `src/winget.rs` | winget command runner and pure output parsers (unit tested) |
| `src/catalog.rs`, `src/i18n.rs`, `src/assets.rs` | catalog / translations loaded from `assets/` |
| `src/model.rs`, `src/selection.rs`, `src/store.rs` | state and operations |
| `src/view.rs`, `src/ui/` | rendering and reusable UI components |

## Pull request workflow

1. Fork, then create a branch: `git checkout -b feat/short-description`.
2. Keep changes small and focused; one topic per PR.
3. Add or update tests for behaviour changes (parsers and selection logic are easy to test).
4. Make sure `cargo fmt --check`, `cargo clippy --all-targets` and `cargo test` pass — CI runs the same.
5. Add a line under **Unreleased** in `CHANGELOG.md`.
6. Open the PR and fill in the template.

## Commit messages

Use [Conventional Commits](https://www.conventionalcommits.org/): `feat:`, `fix:`, `docs:`, `refactor:`, `test:`, `chore:`.

## Releases (maintainers)

1. Move the **Unreleased** notes in `CHANGELOG.md` under a new `## [x.y.z] - YYYY-MM-DD` heading and bump `version` in `Cargo.toml`.
2. Commit, then tag and push: `git tag vX.Y.Z && git push origin vX.Y.Z`.
3. The `Release` workflow builds the exe and publishes a GitHub Release using that changelog section.

## Code of Conduct

By participating you agree to abide by the [Code of Conduct](CODE_OF_CONDUCT.md).
