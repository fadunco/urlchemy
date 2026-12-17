# URLchemy

A lightweight, keyboard-driven URL launcher for macOS.
Build URLs from local configuration instead of navigating web application menus.

**Status:** the native Rust + GPUI Kit application is implemented and available from source.
It supports nested folders, aliases, navigation ordinals, suggestions, branching flows, and answer correction.
The latest implementation merged through [PR #7](https://github.com/fadunco/urlchemy/pull/7).
MVP acceptance remains open for the native checks in the [acceptance matrix](docs/mvp-acceptance.md).
There is no packaged or signed release.

The project uses the MIT license.
Third-party material retains its own licenses.

The [product definition](docs/product.md) records the agreed scope.
The approved [YAML contract](docs/superpowers/specs/2026-11-14-yaml-url-contract-design.md) and
[interaction contract](docs/superpowers/specs/2026-11-15-interaction-contract-design.md) resolve the detailed behavior.
See the [roadmap](ROADMAP.md) for delivery checkpoints.

## Configure and run from source

The native application requires macOS and the development prerequisites in the [harness guide](docs/harness.md).
The project pins Rust in `rust-toolchain.toml` and retains resolved dependencies in `Cargo.lock`.

This procedure starts a visible app and registers a real global shortcut.
Completing a flow opens its URL in the default browser.
Agents must obtain permission before launching it or opening a browser.

1. Run `sh scripts/doctor.sh` from the repository root to check prerequisites.
2. Create `~/Library/Application Support/URLchemy/` if it does not exist.
3. Create `config.yaml` in that directory with a text editor.
4. Use the complete [linear fixture](docs/superpowers/specs/yaml-url-contract/linear.yaml) as a starting point.
5. Replace its fictitious service URLs and labels with your own values.
6. Run the application:

```sh
cargo run -p urlchemy-app --locked
```

Do not overwrite an existing configuration without retaining a copy.
URLchemy reads this single file once at startup.
Restart the application after editing it.
The app does not create a configuration, search the working directory, or partially load an invalid file.
Loading failures show a diagnostic instead of executable flows.

See [native development](docs/native-development.md) for configurable shortcuts, startup recovery, and isolated test fixtures.
The complete [fixture set](docs/superpowers/specs/yaml-url-contract/expectations.json) also covers fixed and branching flows.

## Keyboard usage

| Input | Behavior |
| --- | --- |
| Control+Option+Space | Invoke a fresh root with the default global shortcut |
| Text | Filter labels or enter a value. Exact navigation aliases activate immediately |
| Up / Down | Move the active row or explicitly select a suggestion |
| Enter | Activate or confirm with the default launch binding |
| Command+1 through Command+9 | Activate the indicated fully visible navigation entry |
| Command+[ | Return one navigation level or construction step |
| Tab / Shift+Tab | Cycle through the field and applicable command buttons |
| Escape | Dismiss context help first if visible. Otherwise dismiss the palette |
| Command+Q | Quit and release the global shortcut |

Ordinals apply to folders and flows at every navigation level, not to options or suggestions.
Clicking a suggestion selects its configured value without advancing.
Without an explicit suggestion selection, confirmation uses the literal text.
Changing a committed answer discards later answers.
Every invocation starts from the root.

Escape hides the palette but leaves URLchemy running.
If the invocation shortcut conflicts, use the Dock or **Open launcher…** in the application menu.
Quit older instances before starting another copy.

## Development and verification

The workspace contains `urlchemy-core` and `urlchemy-app`.
The core has no GPUI or macOS dependency and performs no browser opening or external data retrieval.
Run these checks without launching the native app:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

The tests exercise the production core, controller, palette, and shell.
Normal workspace tests do not read personal launcher configuration or open real URLs.
The [acceptance matrix](docs/mvp-acceptance.md) separates automated results from maintainer-reported native evidence.
Headless tests do not establish global shortcut, native focus, Spaces, IME, or VoiceOver behavior.

## Agent development setup

Read [the harness guide](docs/harness.md), then run:

```sh
sh scripts/doctor.sh
sh scripts/test-doctor.sh
```

The project includes OpenCode V2 configuration, project instructions, skills and `/check`, `/review`, `/prepare-pr` commands. General Rust/GitHub skills can also be installed globally using `sh scripts/install-global-skills.sh`.

The maintainer also uses global **Superpowers** and **find-skills**. See [the toolkit guide](docs/agent-toolkit.md) for installation, pinned versions, update ownership and project-specific approval rules. A clone does not install these global tools automatically.

Framework skills are checked in as a reviewed snapshot. Use `scripts/install-gpui-skills.sh` only when bootstrapping a copy missing those skills, not to update an existing installation.

A temporary keyboard/focus and Metal screenshot experiment established a working agent-testing path.
See [the testing probe report](docs/testing-probe.md).
The experiment did not scaffold the application.

Repository: [fadunco/urlchemy](https://github.com/fadunco/urlchemy).
Commits and remote mutations require explicit maintainer approval.
See `AGENTS.md`.
