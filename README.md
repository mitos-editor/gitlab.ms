# GitLab for Mitos

Sign in with `glab auth login`. Use `:gitlab.issues` or `:gitlab.merge-requests` to preview open items. Type to filter the first 30 results and press Enter to open one in your browser.

The plugin uses the current repository. Add a project path to browse another one, for example `:gitlab.issues gitlab-org/cli`.

See the GitLab CLI docs for [issues](https://docs.gitlab.com/cli/issue/list/) and [merge requests](https://docs.gitlab.com/cli/mr/list/).

## Install

Check that `ms --health --summary` shows plugin API 0.4, then run

```fish
ms --install-plugin mitos-editor/gitlab.ms
```

For older editors, pin a release in your [Mitos config](https://github.com/mitos-editor/mitos/blob/main/book/src/plugins.md#keep-your-plugin-list-in-configtoml).
Use [v0.3.0](https://github.com/mitos-editor/gitlab.ms/releases/tag/v0.3.0) for API 0.3 and [v0.1.0](https://github.com/mitos-editor/gitlab.ms/releases/tag/v0.1.0) for API 0.2.

In an open editor, run `:plugin-reload gitlab`. Only run tools in a project you trust. Use `:workspace-trust` to review access.

## Build locally

With Rust, `wasm-tools` and Mitos installed, run

```fish
cargo build --locked --release --target wasm32-unknown-unknown
wasm-tools component new target/wasm32-unknown-unknown/release/mitos_gitlab.wasm -o plugin.wasm
ms --package-plugin . gitlab.tar.gz
```
