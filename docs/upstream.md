# Following GhostyGit upstream

[Architecture](architecture.md) · [Reproduction](../labs/compat/README.md) · [Evidence](evidence.md)

## Sources of truth

| Repository | What belongs there |
| --- | --- |
| [W0lfEnd/GhostyGit](https://github.com/W0lfEnd/GhostyGit/tree/0a8628f232b01fed2539036a098e4100e809c33f) | Authoritative application history. The baseline in [the native probe](../labs/compat/Cargo.toml) is `0a8628f232b01fed2539036a098e4100e809c33f`. |
| [mir-stream/GhostyGit](https://github.com/mir-stream/GhostyGit/tree/embed/history-v1) | `main` tracks the accepted upstream base. `embed/history-v1` carries the four integration patches through [bc9c3a2](https://github.com/mir-stream/GhostyGit/commit/bc9c3a2d63d1e4b7eaed69e7a43aa93ca29f375b). Keep past tips reachable. |
| This repository | Orca adaptation, packaging, experiments, integration tests and compatibility records. Never vendor an application subtree or read a sibling source file from product code. |
| [Orca](https://github.com/stablyai/orca) | A public host API change would have its own proposal and release floor. No private imports from the desktop application. |

A Cargo package can be consumed by [Git revision](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html#specifying-dependencies-from-git-repositories) even when it sets `publish = false`. The package is `ghostygit`, the library is `rustgit_client`, and disabling default features avoids its desktop UI. There is no promise of API compatibility between upstream commits.

## Four patches in the fork

| Order | Change in the fork | Acceptance check |
| --- | --- | --- |
| 1 | Gate `pub mod worker` in `src/lib.rs` on non-Wasm targets. The [worker](https://github.com/W0lfEnd/GhostyGit/blob/0a8628f232b01fed2539036a098e4100e809c33f/src/worker.rs#L595) uses a blocking channel operation unavailable on this target. | Native library still exposes the worker. An external Wasm consumer compiles the in-memory modules. No claim that filesystem or process APIs work in a browser. |
| 2 | Move loaded commit row layout, ref icon, graph cell and line painting out of `src/ui.rs` into `src/ui/history_row/mod.rs`. Accept borrowed values, colors, column visibility and a tooltip factory. Preserve the desktop defaults and event handlers. | The desktop uses this module directly. Review upstream screenshots, keyboard, context menu and selection at supported Windows sizes before proposing a merge. |
| 3 | Add `src/ui/history_row/Cargo.toml` with `[lib] path = "mod.rs"`. Name the package `ghostygit-history-view`. Depend on GPUI 0.3 without default features and the root package via a relative path with desktop UI off. | An external Cargo consumer gets the view and core by the same Git revision. Desktop GPUI 0.2.2, root manifest and desktop lockfile stay unchanged. |
| 4 | Add `git::with_supervised_git` to select a fixed executable for the current thread and let a Unix supervisor own the process group. | The desktop retains its original defaults. The [lifetime probe](../scripts/lifetime.mjs) must terminate the reader, blocked Git and its child on cancellation, reader loss and supervisor loss. |

The nested package gives a Git consumer access to a single Rust module with its own dependency graph. It avoids a dependency cycle from the desktop package back through the view. If upstream later exposes a compatible public view, adopt that API and delete the local packaging trick. Keep a split only while it reduces maintenance.

**Upstream contribution order.** Confirm willingness to support embedding and clarify [rights](../THIRD_PARTY.md). Offer the Wasm guard with a compile example, then the host-independent extraction with desktop evidence. Discuss the package layout and the optional Git supervisor interface separately. Keep all Orca terminology, IPC and release logic out of those changes. Track which patches each upstream commit replaces. Drop accepted patches on the next integration branch. Once all necessary interfaces are upstream, repoint both plugin dependencies to the original repository and retire the fork after verifying rollback.

## Upgrade rehearsal

Use a **clean throwaway clone**. The commands below start in a new directory and use the [published integration commit](evidence.md#local-fork-record). Inspect each step before continuing. For later releases take `old_base` and `old_tip` from the last compatibility record. Select and review the next revision, including changes to build scripts and dependency locks. In this example `upstream/main` is resolved once after fetching.

```sh
git clone https://github.com/mir-stream/GhostyGit.git ghostygit-upgrade
cd ghostygit-upgrade
git remote add upstream https://github.com/W0lfEnd/GhostyGit.git
git fetch --no-tags upstream main
old_base=0a8628f232b01fed2539036a098e4100e809c33f
old_tip=bc9c3a2d63d1e4b7eaed69e7a43aa93ca29f375b
git cat-file -e "$old_tip^{commit}"
new_base=$(git rev-parse FETCH_HEAD)
git log --oneline --max-count=30 "$old_base..$new_base"
git diff --stat "$old_base" "$new_base" -- Cargo.toml Cargo.lock build.rs src
```

If the base is unchanged, there is nothing to port. Stop for manual investigation if ancestry has changed or the previous series contains merges. Inspect the complete diff where it affects the worker, view, commands and graph even if the replay is clean. Once the base is reviewed, create a new branch.

```sh
test "$(git rev-list --count --merges "$old_base..$old_tip")" = 0 &&
git merge-base --is-ancestor "$old_base" "$old_tip" &&
git merge-base --is-ancestor "$old_base" "$new_base" &&
git switch -c try/history-next "$old_tip" &&
git -c rebase.updateRefs=false rebase --onto "$new_base" "$old_base"
```

A conflict in the deleted desktop row can contain a change that belongs in the extracted component. Check both locations. Reapply the intent to the single shared file and review the desktop event bindings. Stage the resolved files and continue with `git -c rebase.updateRefs=false rebase --continue`. Use `git rebase --abort` to abandon an unresolved attempt. When upstream already provides the change, drop its patch only after checking equivalent behavior.

```sh
git range-diff "$old_base..$old_tip" "$new_base..HEAD"
git diff --check "$new_base" HEAD
git diff --stat "$new_base" HEAD
git rev-parse HEAD
```

[Rebase](https://git-scm.com/docs/git-rebase) runs only on the candidate branch. Keep previously consumed commits reachable by immutable refs. [Range-diff](https://git-scm.com/docs/git-range-diff) compares the patch series for human review. It cannot detect semantic drift by itself. In the [rehearsal](evidence.md#upgrade-rehearsal), a width change produced a conflict and a Git-only change applied cleanly.

## Adoption checks

1. Build the desktop binary on its supported Windows toolchain. On macOS the provisional compile check is `cargo check --locked --bin ghostygit --features gpui/runtime_shaders`. Compare the desktop and Wasm row at wide and narrow sizes. Check focus, labels, selection, hover and context menus on their respective hosts.
2. In this repository run `node labs/compat/check.mjs` for the upstream control and [candidate mode](../labs/compat/README.md#candidate-with-an-embeddable-row) with the new fork path and SHA. Confirm the 200 + 5 graph and diff checks and the external Wasm caller. Re-run the larger graph probe after reviewing any source-hash changes. A failed hash check calls for source review.
3. Publish the reviewed candidate to a fresh fork branch, such as `embed/history-v2`. Keep both dependencies under `[workspace.dependencies]` with exactly the same reachable Git URL and 40-character `rev`. Disable default features for both. Members inherit the entries. Update the two pins and `Cargo.lock` in one change. Check both resolved package sources with `cargo metadata --locked --format-version 1`. Reject mixed origins, extra core versions and desktop features leaking into Wasm. Build both targets with `--locked`. A local `file:` URL must never enter a release.
4. Run `node scripts/build.mjs` and `node scripts/verify.mjs --package` using the remote SHA. Verify the artifact in a disposable Orca profile as described in [Contributing](../CONTRIBUTING.md). Keep the existing integration branch for rollback.
5. Record the upstream base, fork URL and tip, retained patches, plugin source commit, lockfile, toolchains, supported Orca and Git versions, checks and remaining exceptions in the release record. If the candidate needs a second copy of a renderer or invasive platform changes, hold the last known-good pin and re-evaluate that feature.

## Release and rollback

The development branch contains sources, including two labs. A future release must provide a **built plugin tree** with the manifest at its install root. Use an immutable artifact commit and tag for Git installation, or an explicitly selected directory via [catalog `source.path`](https://github.com/stablyai/orca/blob/6584648a984ad5a0f6209a01ff0fd695f3b6da6d/docs/reference/plugin-catalog.md). Do not point the installer at this source root or assume it runs Cargo.

- The manifest ID is `ghostygit` and the development key is `local.ghostygit`. [Orca reserves IDs beginning with `orca-`](https://github.com/stablyai/orca/blob/6584648a984ad5a0f6209a01ff0fd695f3b6da6d/docs/reference/plugin-catalog.md#publisher-names-and-trust), so the source repository name cannot double as that ID.
- Verify licenses, notices, signatures, executable bits after installation, platform/architecture selection, missing Git behavior and rejection of unsupported targets. Scan built artifacts for local paths and identifiers. Measure the [2,000-entry (including directories) and 50 MiB tree limits](https://github.com/stablyai/orca/blob/6584648a984ad5a0f6209a01ff0fd695f3b6da6d/src/main/plugins/artifacts/plugin-content-hash.ts) and [16 MiB Wasm limit](https://github.com/stablyai/orca/blob/6584648a984ad5a0f6209a01ff0fd695f3b6da6d/src/shared/plugins/frames/plugin-frame-entry-limits.ts). A single bundle with all helpers must fit. Otherwise constrain the supported platforms or resolve artifact selection with Orca before shipping.
- Inspect, validate and check the exact tree. Test a fresh install, permission review, upgrade and disable in disposable profiles. Record the Orca content hash and source-to-artifact mapping. A new worker requires an explicit trust decision. Never upgrade the sandbox lab into a privileged plugin.
- On a regression, stop promotion, revert the plugin pin and lockfile together, rebuild the last verified combination and release a new corrective version. Discard incompatible sessions and caches. Never move a released tag or silently substitute binaries.
