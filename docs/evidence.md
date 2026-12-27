# What has been verified

[Architecture](architecture.md) · [Lab notes in Korean](../labs/history/RESEARCH.md) · [Raw measurements](../labs/history/evidence/measurements.json)

The experiments answer different questions. No run connected a user’s repository to a production Orca plugin.

## Desktop lab, 2026-12-23

- A GPUI 0.3 Wasm panel and an isolated file editor ran in hidden Orca Desktop windows with generated data. WebGPU, WebGL2 fallback in a floating editor, theme changes, keyboard navigation, Korean composition via CDP and 100,000 generated rows were observed. The fixture repeats 32 subjects. It cannot predict storage, search or frame time on a real 100,000-commit graph.
- The optimized experimental Wasm was 8,493,315 bytes. Median measured physical footprint for the editor renderer was 93.52 MiB at 10,000 rows versus 16.49 MiB for the empty control. A second panel added a separate renderer at 89.42 MiB. Start with one panel. These measurements exclude the main, GPU and worker processes.
- An independent, temporary trusted-worker experiment delivered 200 synthetic records from native Rust to Wasm. A 935,846-byte JSON result passed and adding 1 MiB of padding to the base response failed. A 300 ms timeout aborted a child. Hiding the sidebar while an editor remained open allowed a 2.5 s child to finish. The lab contains neither that worker nor its executable.

The public [host source baseline](https://github.com/stablyai/orca/tree/6584648a984ad5a0f6209a01ff0fd695f3b6da6d) has the same referenced plugin files as the local test revision. This does not establish a support matrix for installed Orca releases.

## Standalone source and Git probes, 2026-12-27

Environment recorded for the following runs was macOS arm64, Rust 1.100.1, Git 2.50.1, Node.js 24.16.0 and wasm-bindgen CLI 0.2.130. The host CLI was Orca 1.4.319.

| Check | Observed result | Limit |
| --- | --- | --- |
| [Standalone UI build](../README.md#try-the-interface) | Ordinary build, 12 files, Wasm under the 16 MiB limit. Orca validation, inspection and check passed with no capabilities. | HTML panel rendering requires a separate desktop run. The CLI reports an empty components panel list. |
| [Native control](../labs/compat/README.md#published-upstream) | On upstream `0a8628f`, 205 synthetic Git commits, 200 + 5 cached rows, a UTF-8 filename, rename status and parsed diffs passed using the prepared log query. One edited line yielded a 717,969-byte single-hunk patch. The changed row was 1,025 on each side. A reset at row 201 diverged. | One Git version, one merge, unfiltered date order. The transport is still a design proposal. |
| Native target checks | The upstream probe passed `cargo check --locked --bin history` for `x86_64-unknown-linux-gnu` and `x86_64-pc-windows-msvc` from macOS. | Type checking only. No linking, process execution or GPUI desktop build on either OS. |
| [Algorithm control](../labs/history/probes/graph.mjs) | 100,000 generated commits, 18,750 merges. All rows matched on 200- and 127-row pages. Reset first disagreed at 201. | Two hash-checked modules and a reduced input type. No Git or GPU. |
| [Local fork](upstream.md#three-candidate-patches) | Three commits, four files changed. Desktop GPUI 0.2.2 passed `cargo check` using `gpui/runtime_shaders`. External GPUI 0.3 Wasm caller and native probe accepted the same fork revision. | The default macOS shader build needs the missing Metal toolchain. Desktop warnings were in existing tab-drag code. Windows runtime parity remains open. |

The [CI workflow](../.github/workflows/check.yml) passed static checks with `actionlint`. No GitHub Actions runner was used.

### Rebuilding outside the workspace

We exported the tracked source into a path containing a space, used an empty Cargo cache and built both labs without a sibling fork. The ordinary UI build embedded the temporary registry location in the Wasm. With [registry path remapping](../CONTRIBUTING.md#build-privacy) the two local builds, each using a different source and cache directory, produced identical bytes for all 12 plugin files. Before any optional `wasm-opt` pass, the remapped Wasm was 9,691,732 bytes with SHA-256 `cfc2379b29c395f82d732b8d41d9cc7ed24bd5370a8c756e8160bae6448a67f4`. Both versions passed the CLI checks. This is a same-machine result.

## Local fork record

This record identifies the exact local Git objects. They are not available from the public upstream URL and are not dependencies of the default build.

| Item | Value |
| --- | --- |
| Upstream base | `0a8628f232b01fed2539036a098e4100e809c33f` |
| Local tag | `proof/history-v1` |
| Tested integration tip | `8a52b010d52a07631d6d8bf248578083ef6d5153` |
| Source tree | `6ab9171b9a157343de0c2a7cca3ca9f21662954e` |
| Series | `55bc09a` worker guard → `111662d` row extraction → `8a52b01` GPUI 0.3 package |

The candidate probe resolves its own temporary lockfile. Its dependency versions can vary. The two standalone labs each use their own committed lockfile. The browser experiment first used the same tree before the local series was consolidated. A second run used the recorded tip and reproduced all six PNG files byte for byte on the same machine.

## Shared row rendering

A separate browser harness linked the fork row against GPUI 0.3.0. It rendered five synthetic commits, two lanes and a merge in headless Chromium 156.0.8078.4 with WebGL2 and SwiftShader. We compared an always-visible author and date against a caller that shows both at widths of 640 pixels or more. At 349 × 156 CSS pixels and DPR 1 the desktop layout left the first subject as an ellipsis. Hiding author and date restored `변경 205`. At 640 × 156 in light mode and 1,000 × 156 in dark mode the before and after PNGs were byte-identical.

The control used the extracted component with desktop columns enabled. Window size was the only input to the responsive column choice. This did not exercise the Windows application or Orca’s worker. The local fork, render harness and derived images are excluded from this source tree. [Candidate mode](../labs/compat/README.md#candidate-with-an-embeddable-row) reproduces the compile check and native control given a compatible fork.

## Upgrade rehearsal

No later application release was used. In a disposable Git clone, a simulated upstream change to the Git diff limit replayed cleanly. Widening the author column from 98 to 118 pixels conflicted once in the extraction and again in a separate column-visibility change. Grouping those two patches produced the same final source tree and reduced that conflict to one.

After carrying the new width into the shared file, `git range-diff` showed only the extraction patch changed. The rebased tree differed from the previous candidate only in the two intended values. The macOS desktop check, external Wasm caller and 205-commit fixture passed again. This establishes a workable [upgrade procedure](upstream.md#upgrade-rehearsal). An upstream UI rewrite could still require redesign.
