# Releasing

Version bumps and the changelog live in a **single human commit**; CI only
builds, tests, and publishes. CI never edits a tracked file, so there is no push
race between a version bump and a changelog update. The one thing it may write
is the tag, and only as a pointer to a commit whose version and changelog it has
already verified — derived from that commit, never from an input that could
disagree with it.

## During development

Add every notable change under the `## [Unreleased]` section of
[`CHANGELOG.md`](CHANGELOG.md) as part of the PR that makes the change. Use the
standard subsections (`Added`, `Changed`, `Fixed`, `Security`, …).

## Cutting a release

1. Start a branch from an up-to-date `main` with a clean working tree, then run:

   ```bash
   scripts/release.sh 0.1.9      # the new X.Y.Z version
   ```

   This bumps `lib/Cargo.toml` and `wasm/Cargo.toml`, refreshes `Cargo.lock`,
   points the install snippets in `README.md` at the new `X.Y`, promotes
   `## [Unreleased]` to `## [0.1.9] - <today>` (and opens a fresh
   `[Unreleased]`), then creates a single commit `release: v0.1.9`. **Nothing is
   pushed, and no tag is made** — the tag belongs on the commit that reaches
   `main`, which does not exist yet. The script refuses to run on `main` itself.

2. Review the commit:

   ```bash
   git show
   ```

3. Get the commit onto `main` through a pull request. `main` takes no direct
   pushes, so push the branch, open the PR and merge it once CI has passed:

   ```bash
   git push -u origin HEAD
   ```

   Then start the release one of two ways.

   **Push the tag.** Tag the commit the merge put on `main`, not the one on
   your branch: a squash or rebase merge leaves that one out of `main`. The
   merged PR's page names the commit. It is `origin/main` only while nothing
   else has landed since, and tagging a later commit would release that work
   too:

   ```bash
   git fetch origin
   git tag v0.1.9 <merged commit>
   git push origin v0.1.9
   ```

   **Or run the workflow against `main`:** from the Actions tab, *Release* →
   *Run workflow* → branch `main`. The job reads the version out of
   `lib/Cargo.toml` at that commit, runs the same checks, and creates the tag
   itself once the build has passed. There is no version to type in, so the tag
   cannot end up naming something other than what the commit contains. Use this
   when you cannot push a tag from where you are — it is also the only path
   available to an agent, whose credentials are scoped to branch refs.

   Either way the run checks, tests and builds first, in a job that can write
   nothing, and then waits on the `release` environment for approval before the
   job that tags, releases and publishes. Approve a run only if you started it:
   the approval is what stands between a pushed tag and crates.io.

   > **Do not cut the tag from the Releases page.** Creating a release in the UI
   > creates the tag *and* an empty release. This repository has immutable
   > releases enabled, so a published release can never be given assets
   > afterwards: the workflow would find the release already there, and the WASM
   > packages would have nowhere to go. The tag name cannot be freed by deleting
   > the release either — an immutable release burns its tag name permanently.

Both paths run [`.github/workflows/release.yml`](.github/workflows/release.yml),
which has two jobs.

`build` holds a read-only token and nothing else. It:

- verifies the tag matches the versions in both `Cargo.toml` files, that
  `CHANGELOG.md` has a section for it and that the install snippets in
  `README.md` ask for it (fails fast otherwise),
- on the tag path, refuses a tag whose commit is not on `main`,
- runs the tests, then packs the crate as `cargo publish` will and builds what
  it packed,
- builds the WASM packages.

`publish` runs once `build` has passed and the `release` environment has been
approved. It:

- creates the tag, on the Actions-tab path,
- on the tag path, checks that the tag still names the commit `build` built,
  and stops if it has moved,
- creates the GitHub Release with notes extracted from `CHANGELOG.md` and the
  WASM packages `build` made,
- publishes `budoux-phf-rs` to crates.io (via OIDC), without building it again.

The split is there because building means running other people's code: the
toolchain installer, `wasm-pack` and the crates it is built from, the
`wasm-bindgen` and `wasm-opt` binaries it downloads. In a single job all of
that ran next to the crates.io token. Now `publish` takes only the WASM
packages from `build` — it works out the version, the tag and the release notes
again from its own checkout — so a compromised build tool can spoil the WASM
packages of that release, and nothing else. `publish` itself installs nothing
and compiles nothing: it uses the `cargo` that comes with the runner image and
uploads the crate with `--no-verify`, which is why `build` has to have packed
and built the crate first.

## Re-running a failed release

If only `publish` failed, and for a reason outside the repository, use *Re-run
failed jobs* on that run: it keeps the packages `build` made and carries on,
finding the tag and the release it already created.

Otherwise fix the cause first. If the tag does not exist yet — `build` failed
on a run started from the Actions tab, and `publish` is what creates the tag —
run the workflow against `main` again. If the tag already exists, re-run the
workflow manually from the Actions tab against the **tag ref** (`v0.1.9`).
The `skip_publish` input skips the crates.io publish, for testing or when the
crate is already on crates.io. Publishing is the last step, so a run that fails
there because the crate was already published has left nothing undone.

Note that a re-run reads the workflow from the tag it runs against, so a fix
pushed to `main` does not reach a tag that was already cut. Fixes to
`release.yml` only take effect from the next tag onward.

Tag creation and the release live in the same workflow run on purpose.
Splitting them — one workflow to create the tag, another triggered by the tag
push — does not work: [a tag pushed with `GITHUB_TOKEN` does not start another
workflow run](https://docs.github.com/en/actions/concepts/security/github_token),
so the release would never fire without adding a PAT or App token to the
repository.

If the release was already published from the UI, the workflow updates its
notes and warns instead of failing, so the crates.io publish still runs. The
WASM packages cannot be attached to it — build them locally with
`scripts/build-wasm.sh` if they are needed for that version, or ship them with
the next one.

A release left by an earlier attempt of the job needs nothing from you. If that
attempt published it, the re-run finds it with its packages and goes on. If the
attempt was cut off while the release was still a draft, the re-run deletes the
draft and creates the release again. It does that to any draft for the tag,
one saved by hand on the Releases page included.

Only one `publish` job runs at a time, across all runs of the workflow. If a
release sits waiting without asking for approval, or without starting once
approved, look for an older run of the workflow that is still open and reject
or cancel it.

## Releases from a maintenance branch

Not supported. Every release is cut from `main`: `build` refuses a tag whose
commit is not on it, the Actions-tab path refuses any other branch, and the
`release` environment admits only `main` and `v*` tags.

Should an older line ever need a patch release (say 0.2.x after 0.3.0), these
are the things to change, and none of them is hard to do then:

- Pick a branch name that follows from the version, such as `0.2.x`, so that a
  tag says which branch it has to be on.
- The workflow that runs for a tag is the copy at the tagged commit. Make the
  changes on the maintenance branch, not only on `main` — and a branch cut from
  a tag older than the `build`/`publish` split needs that split brought over too.
- In `release.yml`, accept a tag on that branch in *Check the tagged commit is
  on the default branch*, and pass `--latest=false` to `gh release create`, or
  the patch release is shown as the latest one.
- Extend the `main` ruleset (pull request and `check` required) to the branch.
  Without it the branch takes direct pushes, and CI runs only on pull requests
  into it. To release from the Actions tab as well, allow the branch in the
  `release` environment.
- `scripts/release.sh` refuses to run on the default branch only; refuse the
  maintenance branch too.

## Notes

- The version in the tag is the single source of truth; the workflow refuses to
  run if `Cargo.toml` and the tag disagree.
- Release notes come only from `CHANGELOG.md` — there is no auto-generated
  notes fallback, so keep `[Unreleased]` current.
