# What has been verified

[Architecture](architecture.md) · [Lab notes in Korean](../labs/history/RESEARCH.md) · [Raw measurements](../labs/history/evidence/measurements.json)

The integrated development plugin was exercised on generated Git repositories. Older sandbox and compatibility measurements are preserved separately below.

## Repository picker and local installation, 0.3.0 · 2026-12-28

[Source at validation](https://github.com/mir-stream/orca-ghostygit/tree/664928605628919eeed38938bc47dea66569cba5) · [Folder landing screen](screens/folder.png) · [Repository list](screens/repositories.png)

- In a fresh macOS arm64 profile, the installed 0.2.0 panel showed a project label with no action for a folder without a frame-visible workspace ID. A regular local-folder install of 0.3.0 replaced 0.2.0 in place. The approval grants were identical. The new folder had 18 files, 13,793,736 bytes and CLI content hash `e695d0bdb96840563dc26483345becb2e59f22f2fc8c6ea5169d710e8094413b`.
- Playwright CDP drove a hidden development build of Orca at `6a8b124fe779e55b3d43230dd6e29a5229d35aa9` with a synthetic folder and two Git projects. In a 432 × 279 panel at DPR 2, typing part of a branch and pressing Enter opened the corresponding checkout. Its first-parent diff was visible. Opening the picker alone started no reader. Switching workspaces cleared the result and stopped the reader. Mouse selection also worked in the dark theme.
- The packaged [verification driver](../scripts/verify.mjs) checked folder and absent focus, a path-bearing worker identity, the active folder as a Git root, cross-panel rejection, stale selections, focus changes and the 25,000-commit comparison. Orca CLI validation, inspection, testing and checks passed. Desktop behavior on other operating systems remains unverified.

## GitHub CLI integration, 0.2.0 · 2026-12-27

[Source at validation](https://github.com/mir-stream/orca-ghostygit/tree/8881296b527456d0915a0a8c041d94f272c4ae1e) · [CLI adapter](../plugin/worker/github.mjs) · [Wide panel](screens/github.png) · [Narrow panel](screens/github-349.png)

The macOS arm64 build used the Desktop revision and toolchain recorded below, plus GitHub CLI 2.93.0. The isolated profiles had no regular account configuration. Panel screenshots use generated repositories and simulated GitHub data.

| Layer | Observation |
| --- | --- |
| Built folder | Orca `validate`, `inspect`, `test` and `check` passed with the same grants as 0.1.0. The 18 files totalled 13,763,981 bytes. Wasm accounted for 9,886,900 bytes. The inspected content hash was `d401fb9aa46436c8552fa3318e4a13399e5b1402dc3379598dd236592b89b146`. The reader passed local signature verification. |
| Real CLI, public data | The packaged adapter ran outside Electron with the active GitHub.com login. It returned passing checks for [this project](https://github.com/mir-stream/orca-ghostygit/commit/db603af063805424631f8558c0200332380bfef5) and a merged [PR #86632](https://github.com/stablyai/orca/pull/86632) with passing checks for [an Orca commit](https://github.com/stablyai/orca/commit/8ce47bf54e730dc5d0f7596042e137d437184eba). |
| Desktop, signed out | The unmodified folder ran in a temporary profile with the real CLI and an isolated home. The button showed login instructions. Opening a file then loaded its local diff in the same reader. |
| Desktop, simulated replies | A temporary copy pointed the CLI path at a fixture. Opening history and the file list produced no CLI calls. The button and `G` exercised merged and draft PRs, successful and failed checks, no results, authentication failure and an eight-second timeout. Local diff remained available. Changing `origin` mid-request cleared the view and stopped the reader. |
| PR link | A separate run captured the bridge's external-link request for a valid PR. Malformed targets and a closed session produced no request. The OS browser was not launched. |
| Local verification | The native and worker checks rejected ambiguous origins, a different response repository or commit, and frame-supplied repository arguments. The packaged reader also passed the 25,000-commit comparison and process cleanup checks. |

Desktop with an authenticated personal profile, interactive login, browser navigation and platform-specific credential stores on Linux and Windows remain unverified. See [trust and data handling](../SECURITY.md#github-cli).

## Integrated plugin, 2026-12-27

[Application source at validation](https://github.com/mir-stream/orca-ghostygit/tree/318c4b1649be694207756b2e23ff237f436e971e) · [GhostyGit pin](https://github.com/mir-stream/GhostyGit/tree/bc9c3a2d63d1e4b7eaed69e7a43aa93ca29f375b) · [Verification driver](../scripts/verify.mjs)

The macOS arm64 development run used Rust 1.100.1, wasm-bindgen CLI 0.2.130, Git 2.50.1, Node.js 24.16.0 and Orca CLI 1.4.319. The desktop host was a locally built Orca development checkout at `6a8b124fe779e55b3d43230dd6e29a5229d35aa9` with Electron 45.6.1. Each run used an isolated home and profile. Playwright and CDP drove an invisible window with a 1512 × 748 viewport. The 349 × 688 and 899 × 688 plugin views ran at DPR 2. The observations cover the first integrated build and follow-up fixes, including the renewal deadline and rename explanation.

| Check | Observation |
| --- | --- |
| Local package | Orca inspected 16 files, 13,684,168 bytes. Wasm was 9,838,843 bytes. The development folder included one `reader-darwin-arm64`. The CLI content hash for this build was `245d54c5cb4653bb7fb1f36daffbf349ba6181e2083db1c7e06cb20c840b61e2`. |
| Manifest and tests | `validate`, `inspect`, `test` and `check` passed. The one additional capability was `workspace:read`. HTML canvas rendering was observed separately in Desktop. |
| Clean build | A fresh public [checkout](https://github.com/mir-stream/orca-ghostygit/tree/761fd1ce6e41855d98f43d75b11cb7812128403a) in a path containing a space built with an empty Cargo cache. The packaged verification passed. We rebuilt both directories after the Git selection fix. The Wasm and 14 supporting files were identical across directories. Only the Mach-O UUID and ad hoc signature bytes differed in the native reader. Both copies passed `codesign --verify --strict` on the same Mac. |
| Real panel traversal | The panel identified the active project before starting Git. **Open history** loaded 200 commits. Loading five more preserved both merge lanes at rows 200–201. The native reader remained the same across page requests. |
| Rendering and input | Light and dark theme changes, narrow history, side-by-side file list, unified and split diffs, keyboard navigation and a Korean query with CDP composition were observed. A second generated project included three merges, branch labels, tags and a TypeScript diff. |
| Details | The first-parent file list included the renamed `final.txt` and `문서/파일.txt`. A one-hunk patch of 717,969 bytes produced 1,025 aligned rows in four replies. The final change was visible in the panel. The driver checked every line number and repeated the first chunk. |
| Invalidations | Switching projects with the same branch cleared the results, including a switch immediately after Open. Creating a second branch at the same tip invalidated the next page. Explicit Close removed the reader. Hiding the sidebar initially left it running. After adding the renewable lifecycle request it was gone when checked 11 seconds later. |
| Idle session | With the sidebar open in the hidden window, the session expired after five minutes without a data request. The reader exited. Opening the same worktree again and closing with Escape succeeded. |
| Reader pagination | [`--large-history`](../scripts/large-history.mjs) generated 25,210 commits including long subjects. The packaged worker and reader returned 25,000 short IDs in Git's `--all --date-order` sequence across 126 replies. The first reply held 74 rows. Repeating that request after reaching the limit returned the same data. This used the driver's synthetic host projection outside Electron. |
| Native failure cases | The driver covered incomplete and nonlocal projections, mismatched callers, retry cursors, invalid handles, abort, detached linked worktrees, unborn branches, literal metacharacters in paths, binary files, a truncated preview and a single oversized row. The original fixture's working tree stayed clean. |
| Git selection | The [first macOS CI run](https://github.com/mir-stream/orca-ghostygit/actions/runs/52062311668/job/160977941747) reported an incompatible Git even though the shell had Git 2.56.1. The reader now chooses the first compatible Git from the worker’s fixed paths. The [process fixture](../scripts/lifetime.mjs) exercises an old-only list and an old Git followed by a compatible one. After this change, five Desktop captures (merge boundary, large diff, graph, files and split diff) were byte-identical to the previous run. |
| Process tree | `scripts/lifetime.mjs` substituted a blocking Git process with a live descendant. Cancellation, terminating the reader, and terminating its Node supervisor each removed all three measured child processes on macOS. The fork’s six targeted upstream cancellation tests passed. |
| Tooling | The reader and Wasm view passed Clippy with warnings denied in the consuming workspace. The reader also passed cross-target `cargo check` for Linux x64 and Windows MSVC x64 from macOS. See [CI runs](https://github.com/mir-stream/orca-ghostygit/actions/workflows/check.yml) for runner-specific results. |

[History in light](screens/history-light.png) and [dark](screens/history-dark.png) · [Files](screens/files-dark.png) · [Split diff](screens/diff-dark.png) · [Narrow graph](screens/history-349.png) and [unified diff](screens/diff-349.png)

Reproduce with [the contributor guide](../CONTRIBUTING.md). The test fixture uses real Git objects. Its authors, file contents and branches are synthetic. This run does not establish installed-plugin support on other operating systems, Windows desktop visual parity, native IME behavior, binary distribution rights or performance on a large personal project.

## Desktop lab, 2026-12-23

- A GPUI 0.3 Wasm panel and an isolated file editor ran in hidden Orca Desktop windows with generated data. WebGPU, WebGL2 fallback in a floating editor, theme changes, keyboard navigation, Korean composition via CDP and 100,000 generated rows were observed. The fixture repeats 32 subjects. It cannot predict storage, search or frame time on a real 100,000-commit graph.
- The optimized experimental Wasm was 8,493,315 bytes. Median measured physical footprint for the editor renderer was 93.52 MiB at 10,000 rows versus 16.49 MiB for the empty control. A second panel added a separate renderer at 89.42 MiB. Start with one panel. These measurements exclude the main, GPU and worker processes.
- An independent, temporary trusted-worker experiment delivered 200 synthetic records from native Rust to Wasm. A 935,846-byte JSON result passed and adding 1 MiB of padding to the base response failed. A 300 ms timeout aborted a child. Hiding the sidebar while an editor remained open allowed a 2.5 s child to finish. The lab contains neither that worker nor its executable.

The public [host source baseline](https://github.com/stablyai/orca/tree/6584648a984ad5a0f6209a01ff0fd695f3b6da6d) has the same referenced plugin files as the local test revision. This does not establish a support matrix for installed Orca releases.

## Standalone source and Git probes, 2026-12-27

Environment recorded for the following runs was macOS arm64, Rust 1.100.1, Git 2.50.1, Node.js 24.16.0 and wasm-bindgen CLI 0.2.130. The host CLI was Orca 1.4.319.

| Check | Observed result | Limit |
| --- | --- | --- |
| [Standalone UI build](../README.md#experiments) | Ordinary build, 12 files, Wasm under the 16 MiB limit. Orca validation, inspection and check passed with no capabilities. | HTML panel rendering requires a separate desktop run. The CLI reports an empty components panel list. |
| [Native control](../labs/compat/README.md#published-upstream) | On upstream `0a8628f`, 205 synthetic Git commits, 200 + 5 cached rows, a UTF-8 filename, rename status and parsed diffs passed using the prepared log query. One edited line yielded a 717,969-byte single-hunk patch. The changed row was 1,025 on each side. A reset at row 201 diverged. | One Git version, one merge, unfiltered date order. The transport is still a design proposal. |
| Native target checks | The upstream probe passed `cargo check --locked --bin history` for `x86_64-unknown-linux-gnu` and `x86_64-pc-windows-msvc` from macOS. | Type checking only. No linking, process execution or GPUI desktop build on either OS. |
| [Algorithm control](../labs/history/probes/graph.mjs) | 100,000 generated commits, 18,750 merges. All rows matched on 200- and 127-row pages. Reset first disagreed at 201. | Two hash-checked modules and a reduced input type. No Git or GPU. |
| [Local fork](upstream.md#four-patches-in-the-fork) | Three commits, four files changed. Desktop GPUI 0.2.2 passed `cargo check` using `gpui/runtime_shaders`. External GPUI 0.3 Wasm caller and native probe accepted the same fork revision. | The default macOS shader build needs the missing Metal toolchain. Desktop warnings were in existing tab-drag code. Windows runtime parity remains open. |

The original lab workflow passed `actionlint` locally. The [current CI workflow](../.github/workflows/check.yml) also covers the integrated plugin.

### Rebuilding outside the workspace

We exported the tracked source into a path containing a space, used an empty Cargo cache and built both labs without a sibling fork. The ordinary UI build embedded the temporary registry location in the Wasm. With [registry path remapping](../CONTRIBUTING.md#build-privacy) the two local builds, each using a different source and cache directory, produced identical bytes for all 12 plugin files. Before any optional `wasm-opt` pass, the remapped Wasm was 9,691,732 bytes with SHA-256 `cfc2379b29c395f82d732b8d41d9cc7ed24bd5370a8c756e8160bae6448a67f4`. Both versions passed the CLI checks. This is a same-machine result.

## Local fork record

The original three commits remain reachable from the public [integration branch](https://github.com/mir-stream/GhostyGit/tree/embed/history-v1). The integrated plugin adds the fourth patch for process supervision. Only the first three were involved in the original row rehearsal.

| Item | Value |
| --- | --- |
| Upstream base | `0a8628f232b01fed2539036a098e4100e809c33f` |
| Local tag | `proof/history-v1` |
| Original row experiment | `8a52b010d52a07631d6d8bf248578083ef6d5153` |
| Original row tree | `6ab9171b9a157343de0c2a7cca3ca9f21662954e` |
| Row series | `55bc09a` worker guard → `111662d` row extraction → `8a52b01` GPUI 0.3 package |
| Integrated reader and row | `bc9c3a2d63d1e4b7eaed69e7a43aa93ca29f375b` adds `git::with_supervised_git` |
| Integration source tree | `cf397121793e0977e0bb8166602656adade1dc3b` |

The candidate probe resolves its own temporary lockfile. Its dependency versions can vary. The two standalone labs each use their own committed lockfile. The browser experiment first used the same tree before the local series was consolidated. A second run used the recorded tip and reproduced all six PNG files byte for byte on the same machine.

## Shared row rendering

A separate browser harness linked the fork row against GPUI 0.3.0. It rendered five synthetic commits, two lanes and a merge in headless Chromium 156.0.8078.4 with WebGL2 and SwiftShader. We compared an always-visible author and date against a caller that shows both at widths of 640 pixels or more. At 349 × 156 CSS pixels and DPR 1 the desktop layout left the first subject as an ellipsis. Hiding author and date restored `변경 205`. At 640 × 156 in light mode and 1,000 × 156 in dark mode the before and after PNGs were byte-identical.

The control used the extracted component with desktop columns enabled. Window size was the only input to the responsive column choice. This did not exercise the Windows application or Orca’s worker. The local fork, render harness and derived images are excluded from this source tree. [Candidate mode](../labs/compat/README.md#candidate-with-an-embeddable-row) reproduces the compile check and native control given a compatible fork.

## Upgrade rehearsal

No later application release was used. In a disposable Git clone, a simulated upstream change to the Git diff limit replayed cleanly. Widening the author column from 98 to 118 pixels conflicted once in the extraction and again in a separate column-visibility change. Grouping those two patches produced the same final source tree and reduced that conflict to one.

After carrying the new width into the shared file, `git range-diff` showed only the extraction patch changed. The rebased tree differed from the previous candidate only in the two intended values. The macOS desktop check, external Wasm caller and 205-commit fixture passed again. This establishes a workable [upgrade procedure](upstream.md#upgrade-rehearsal). An upstream UI rewrite could still require redesign.
