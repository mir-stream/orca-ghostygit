# GhostyGit compatibility probe

Run from the [project root](../../README.md) with Node.js 24, Git and the pinned Rust toolchain. The probe works outside Orca. Only run it after reviewing the selected code. Cargo builds third-party dependencies and runs their build scripts with your account’s privileges.

## Published upstream

```sh
node labs/compat/check.mjs
```

[Cargo.toml](Cargo.toml) pins the Git package `ghostygit`. We import its library `rustgit_client` with the default desktop feature disabled. [Cargo.lock](Cargo.lock) fixes the resolved dependency graph. No checkout beside this repository is required.

[check.mjs](check.mjs) builds a temporary repository with `git fast-import`. It drops inherited `GIT_*` variables, disables system and global Git configuration for its children, and uses an empty template. It removes the temporary files on normal exit and on caught failures. Cargo still uses its ordinary build cache and registry. A recent Git is required for GhostyGit’s `--diff-merges=first-parent` flag. Git 2.50.1 was used for the recorded run.

[history.rs](history.rs) opens the fixture through GhostyGit, calls `prepare_log(Default::default())` once and asks the same prepared log for both pages. This uses the public entry to the desktop’s default query. The merge is commit 6, exactly the last item on page one in descending history order. It reads both pages back through `history::Store`, checks commit metadata against the uncached input, pins the two outgoing edges of the merge and compares every graph field with a single pass. A fresh graph for page two must disagree on row 201. It also checks the file statuses for a rename and a UTF-8 path between revisions 204 and 205. A generated 700 KiB file changes only on line 1,025. GhostyGit produces a single hunk larger than 512 KiB. The probe verifies the parsed line numbers and text on both sides of that change. Patch size may vary with Git settings and version.

```text
205 commits, 200 + 5 cached rows match, reset diverges at row 201
UTF-8 diff, rename and 717969-byte single-hunk patch OK
```

## Candidate with an embeddable row

Only use this mode with a **trusted local Git checkout** implementing the [proposed history view package](../../docs/upstream.md). Stock GhostyGit has no such package. Supply a reviewed, full commit ID. The example uses the [recorded local experiment](../../docs/evidence.md#local-fork-record). Replace that ID with your own candidate if you maintain a separate integration branch. This example uses a POSIX shell and assumes the checkout is a sibling directory.

```sh
candidate=8a52b010d52a07631d6d8bf248578083ef6d5153
git -C ../GhostyGit show --stat --oneline "$candidate"
node labs/compat/check.mjs ../GhostyGit "$candidate"
```

The driver creates a disposable consumer with the same Git URL and revision for the core and the view. Cargo reads committed code, ignoring uncommitted edits. The consumer uses [row.rs](row.rs) to type-check a GPUI 0.3 caller on `wasm32-unknown-unknown` and runs the native probe against the same revision. The borrowed `GraphRow` must agree across crates. There is no app launch, plugin installation or upload.

This exploratory mode resolves a fresh lockfile in the temporary directory. The SHA pins the fork only. Record and review transitive dependencies in the consuming project's checked-in lockfile before adopting a candidate. The [upgrade guide](../../docs/upstream.md) describes the release path.

## Historical graph-only control

For the earlier isolated algorithm experiment, use a checkout with the [original graph and reference modules](../history/probes/graph.mjs).

```sh
cd labs/history
node probes/graph.mjs /path/to/GhostyGit
```

The script verifies both module hashes and compiles a temporary Wasm probe with a reduced commit type. It compares 100,000 generated rows with 200- and 127-row pages. This is a diagnostic control. The plugin and the Cargo consumers do not use source inclusion.
