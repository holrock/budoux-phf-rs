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

   Either way the release job then waits on the `release` environment for
   approval before it builds or publishes anything.

   > **Do not cut the tag from the Releases page.** Creating a release in the UI
   > creates the tag *and* an empty release. This repository has immutable
   > releases enabled, so a published release can never be given assets
   > afterwards: the workflow would find the release already there, and the WASM
   > packages would have nowhere to go. The tag name cannot be freed by deleting
   > the release either — an immutable release burns its tag name permanently.

Both paths run [`.github/workflows/release.yml`](.github/workflows/release.yml),
which:

- verifies the tag matches the versions in both `Cargo.toml` files, that
  `CHANGELOG.md` has a section for it and that the install snippets in
  `README.md` ask for it (fails fast otherwise),
- runs the tests and builds the WASM packages,
- creates the GitHub Release with notes extracted from `CHANGELOG.md`,
- publishes `budoux-phf-rs` to crates.io (via OIDC).

## Re-running a failed release

If a release job fails after the tag already exists, fix the cause and re-run
the workflow manually from the Actions tab against the **tag ref** (`v0.1.9`).
The `skip_publish` input skips the crates.io publish for testing. If the crate
was already published, that step will fail — re-run only the parts that are
still pending, or cut a new patch version.

Note that a re-run reads the workflow from the tag it runs against, so a fix
pushed to `main` does not reach a tag that was already cut. Fixes to
`release.yml` only take effect from the next tag onward.

Tag creation and the release live in the same job on purpose. Splitting them —
one workflow to create the tag, another triggered by the tag push — does not
work: [a tag pushed with `GITHUB_TOKEN` does not start another workflow
run](https://docs.github.com/en/actions/concepts/security/github_token), so the
release would never fire without adding a PAT or App token to the repository.

If the release itself was already published (by the UI, or by an earlier
attempt of the job), the workflow updates its notes and warns instead of
failing, so the crates.io publish still runs. The WASM packages cannot be
attached to it — build them locally with `scripts/build-wasm.sh` if they are
needed for that version, or ship them with the next one.

## Notes

- The version in the tag is the single source of truth; the workflow refuses to
  run if `Cargo.toml` and the tag disagree.
- Release notes come only from `CHANGELOG.md` — there is no auto-generated
  notes fallback, so keep `[Unreleased]` current.
