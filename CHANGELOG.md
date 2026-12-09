# Changelog

All notable changes to this project will be documented in this file.

## [Unreleased]

### Changed

- `scripts/release.sh` has to be run on a branch, and no longer creates the
  tag. `main` now takes changes only through pull requests, so the release
  commit is merged through one and the tag goes on the commit that lands on
  `main`. The steps are in `RELEASING.md`
- The release workflow refuses a pushed tag whose commit is not on `main`, and
  stops before creating the GitHub Release if the tag has moved off the commit
  it built
- The release workflow packs and builds the crate before it creates the tag or
  the GitHub Release, so a crate that does not package no longer costs a
  version number

### Security

- The release workflow builds and publishes in separate jobs. The toolchain
  installer, `wasm-pack`, the binaries it downloads and the tests now run with a
  read-only token, outside the `release` environment; only the job that tags,
  creates the GitHub Release and publishes to crates.io holds `contents: write`
  and the crates.io OIDC token, and it takes nothing from the build but the
  WASM packages. It installs no toolchain and uploads the crate without
  compiling it

## [0.2.0] - 2026-11-30

### Removed

- **Breaking:** `Model::total_score()`, deprecated in 0.1.10. Read the public
  `total_score` field instead

### Added

- `ja_v0_6`, `th_v0_6`, `zh_hans_v0_6` and `zh_hant_v0_6` features: the models
  bundled up to 0.1.10, unchanged, behind `Parser::japanese_v0_6_parser()`,
  `thai_v0_6_parser()`, `simplified_chinese_v0_6_parser()` and
  `traditional_chinese_v0_6_parser()`. All opt-in. The `wasm` crate has the
  same features, but no pre-built package for them
- `ja_word` feature and `Parser::japanese_word_parser()`: BudouX's Japanese
  word segmenter model, which splits a sentence into words rather than phrases.
  Opt-in. WASM: `parse_japanese_word`, with a `ja-word` per-language package
- The release workflow can be started from the Actions tab against `main`, not
  only by pushing a tag. It takes the version from `lib/Cargo.toml` at that
  commit — there is no version input to mistype — runs the same checks, and
  creates the tag itself once the build has passed
- `train` crate with a `budoux-train` binary: a Rust port of BudouX's training
  pipeline (`encode_data.py`, `train.py` and `build_model.py`), so a custom
  model can be trained from segmented text without Python or JAX. Every file
  format is upstream's, so stages can be mixed with the Python scripts

### Changed

- **Breaking:** the `std` feature now decides whether the crate links `std`.
  It used to be a silent alias for `alloc` — the crate was `#![no_std]` either
  way — so a bare-metal target built fine with default features. It no longer
  does: `no_std` users must set `default-features = false`
- **Breaking:** the bundled `ja`, `th`, `zh_hans` and `zh_hant` models are now
  the ones in BudouX v0.10.4; they were the ones in BudouX v0.6.3. BudouX
  retrained all four, so `Parser::japanese_parser()` and the other constructors
  can split the same sentence at different places than before, and so do the
  WASM packages. To keep the previous output, switch to the `_v0_6` features
  above. The parser is unchanged
- `codegen` accepts a single model JSON as well as a directory, treats a
  feature group missing from the JSON as empty (a model trained for few rounds
  has no score in some groups), and fails with a clear message when a score
  does not fit the parser's `i16`
- `scripts/release.sh` also points the install snippets in the README at the
  version being released, so the README names the last published version until
  the release commit. The release workflow refuses a commit whose README asks
  for another version

## [0.1.10] - 2026-09-11

### Added

- CI workflow running fmt, clippy, tests and the feature-combination builds on
  every push and pull request
- Documentation comments on the public API, `keywords` / `categories` metadata
  for crates.io, and `#![forbid(unsafe_code)]`

### Changed

- `codegen` now emits byte-for-byte identical output for identical input; it
  used to iterate a `HashMap`, so regenerating the models reshuffled every
  entry
- `scripts/release.sh` no longer depends on GNU sed, and only rewrites the
  version in the `[package]` section
- Collapse the thirteen per-feature score lookup helpers into one

### Deprecated

- `Model::total_score()`, which duplicates the public `total_score` field.
  Read the field instead; the method will be removed in the next major release

### Fixed

- Apply the TW2/TW3/TW4 features at the last boundaries of a sentence, matching
  upstream BudouX. They were skipped or looked up with an over-long key near the
  end of the input, which changed where short sentences were split
  (e.g. `来ていた。` was returned as one chunk instead of `来て` / `いた。`)
- Fix a subtraction overflow panic (debug / `overflow-checks` builds) when
  parsing an input of exactly two characters
- The release workflow updates an existing GitHub Release instead of failing on
  it. `gh release create` aborts when the tag already carries a release — which
  it does whenever the tag is cut from the Releases UI, or when an earlier
  attempt of the job got that far — and that stranded the crates.io publish in
  the step after it. Attaching the WASM packages to a release this job did not
  create is now best-effort, since a published immutable release cannot take
  new assets; the job warns and carries on rather than failing

### Security

- Install `wasm-pack` from a pinned crates.io release in the release workflow,
  instead of piping an unpinned installer script into `sh` in a job that holds
  `contents: write` and the crates.io OIDC token

## [0.1.8] - 2026-07-06

### Changed

- Update `phf` dependency to 0.14.0 and regenerate all model files

### Added

- WASM release workflow and WASM usage documentation in README

### Security

- Set `persist-credentials: false` in GitHub Actions release workflow

## [0.1.7]

- intanal release

## [0.1.6] - 2026-05-08

### Added

- Automated bump-version GitHub Actions workflow

## [0.1.5] - 2026-05-08

### Added

- Release automation script and CI workflow

### Security

- Use SHA-pinned actions in GitHub Actions workflows

## [0.1.4] - 2026-05-08

### Added

- `no_std` support via `parse_with` (heap-free, works without alloc)
- WASM target support
- Test step in CI
- Release workflow

### Changed

- Remove unused features

## [0.1.2] - 2026-02-05

### Fixed

- Fix last character handling in parser

## [0.1.1] - 2026-01-30
