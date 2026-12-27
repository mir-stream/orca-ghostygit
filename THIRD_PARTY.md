# Source and distribution status

This repository is a source preview. The owner has not selected a license for its original code and documentation. No open-source grant is implied. Choose terms and review contributions before public release. See [GitHub’s licensing guidance](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/licensing-a-repository).

| Material | Where it comes from | What is included |
| --- | --- | --- |
| GhostyGit | [Upstream tree at the probe revision](https://github.com/W0lfEnd/GhostyGit/tree/0a8628f232b01fed2539036a098e4100e809c33f), [NOTICE](https://github.com/W0lfEnd/GhostyGit/blob/0a8628f232b01fed2539036a098e4100e809c33f/NOTICE.txt), [third-party notices](https://github.com/W0lfEnd/GhostyGit/blob/0a8628f232b01fed2539036a098e4100e809c33f/THIRD_PARTY_NOTICES.md) | An opt-in dependency pin and original API probes. No vendored sources, assets, fork patch files or compiled GhostyGit binaries. |
| GPUI | [GPUI 0.3.0](https://github.com/zed-industries/gpui/blob/531fd5df2f7fb9c6f8406f885c5254dfa5755ba9/crates/gpui/Cargo.toml#L1-L8) | The demo links GPUI at build time. Its [Apache 2.0 notice and license](labs/history/plugin/GPUI-APACHE.txt) ship with the lab. |
| Geist and Geist Mono | [Pinned Vercel font sources and OFL](https://github.com/vercel/geist-font/tree/d07fbc10040381664adb11ca590ba9402ee1914c) | The [builder](labs/history/build.mjs) checks the three font files and `OFL.txt` by hash and writes them into the build output. |
| Orca | [Orca Desktop](https://github.com/stablyai/orca) | Public API references and screenshots captured using generated projects. No copy of the desktop application. |

We did not find a project-wide license in the inspected GhostyGit tree. The upstream notices identify additional materials including IntelliJ and Rebased. Confirm the terms for using, adapting and distributing each relevant component with its rights holders before publishing a modified fork or derived package. An accepted change upstream would address maintenance separately from redistribution.

Before a binary release, review the full resolved dependency set for each target, collect required notices, check brand usage against [Orca’s listing policy](https://github.com/stablyai/orca/blob/6584648a984ad5a0f6209a01ff0fd695f3b6da6d/docs/reference/plugin-listing-policy.md), and verify the exact distributed files. The table above covers the main inputs and is not a complete dependency license audit.
