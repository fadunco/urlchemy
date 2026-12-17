# MVP acceptance evidence

## Status and scope

Milestone 7 is in progress.
The implementation baseline is `main` at merge commit `24cff9f`, from [PR #7](https://github.com/fadunco/urlchemy/pull/7).
The post-merge workspace run passed 115 tests, including 35 production-view UI tests and 18 shell tests.
The independent core run passed 39 tests.
These counts describe the recorded baseline, not a substitute for future verification runs.

This document maps the eight [product acceptance criteria](product.md#mvp-acceptance-criteria) to current evidence.
It does not change those criteria or declare full MVP acceptance.
The [YAML contract](superpowers/specs/2026-11-14-yaml-url-contract-design.md) and
[interaction contract](superpowers/specs/2026-11-15-interaction-contract-design.md) supply the resolved implementation details.
Historical design questions in the product record are not new implementation requirements.

## Evidence categories

- **Core/controller:** automated logic tests without a real desktop.
- **Headless UI/shell:** real production views with simulated input and injected desktop services.
- **Manual native:** maintainer-reported observations from authorized macOS fixture runs.
- **Pending:** no recorded native result for that specific scenario.

Passing headless tests does not establish native activation, focus, accessibility, or OS input behavior.
Manual native evidence covers only the scenarios explicitly reported.
The [native guide](native-development.md#manual-native-evidence) retains the original observations and their limits.

## Acceptance matrix

Test names below identify executable evidence.
The linked test files contain the assertions.

| Product criterion | Core/controller evidence | Headless evidence | Manual native evidence | Remaining check |
| --- | --- | --- | --- | --- |
| 1. Configuration | [Contract tests](../crates/urlchemy-core/tests/contract.rs): `all_contract_examples_execute`. [File lifecycle](../crates/urlchemy-core/tests/lifecycle.rs): `missing_and_unreadable_files_are_diagnostics`, `bounded_read_and_no_mutation` | [Shell](../crates/urlchemy-app/tests/shell.rs): `invalid_config_remains_reachable_without_a_binding`, `loading_reads_the_supplied_file_once` | Valid catalogs, invalid/missing-file diagnostics, and invalid-to-valid recovery after correcting the same temporary file and restarting through production background loading | Native home-directory discovery remains unverified. Recovery substituted only the configuration path |
| 2. Invocation | [Controller](../crates/urlchemy-app/tests/controller.rs): `back_and_dismiss_preserve_only_committed_history` | Shell: `reopen_and_hotkey_share_fresh_invocation`, `menu_from_a_focused_window_replaces_it` | Global invocation from another app and while an unfinished session remained visible. Reinvocation produced one fresh-root palette without the draft | Rapid invocation/dismissal races and platform checks remain below |
| 3. Navigation | [Core navigation](../crates/urlchemy-core/src/session/navigation.rs): `alias_context` | [Journeys](../crates/urlchemy-app/tests/support/journeys.rs): `nested_and_direct_aliases_keep_their_scope`, `navigation_rows_show_configured_metadata`. [Ordinals](../crates/urlchemy-app/tests/support/ordinals.rs): `ordinal_activation_matches_the_displayed_hint` | Root ordinals, Back, Tab cycles, viewport filtering/scrolling, scoped dd and dashboards aliases, arrow selection, and pointer activation | Verify configured emoji presentation natively |
| 4. Construction | Contract: fixed, linear, shared-continuation, and branching fixtures | Journeys: `branching_journeys_use_labels_without_substituting_literals`, `common_choice_changes_invalidate_the_shared_suffix` | Linear flow, both dashboard branches, shared environment continuation, and distinct URLs for literal acc versus selected Accounts | No remaining representative construction journey in the listed fixtures. Platform checks remain below |
| 5. URLs | Contract exact-URL expectations. [Resolver](../crates/urlchemy-core/src/url/resolve.rs): `encoding_and_prefix` | Journeys: `view_preserves_context_specific_url_text` | The browser URL matched the configured prefix/query. Application `a/b&c` became `a%2Fb%26c` in both the path and query | No remaining reserved-character check for this representative value. Destination-page availability is not an acceptance requirement |
| 6. Correction | [Session](../crates/urlchemy-core/src/session/mod.rs): `review_and_invalidation`, `choice_identity_and_common_suffix` | Journeys: `unchanged_answers_preserve_the_committed_suffix`, `back_and_branch_change_discard_only_invalidated_answers` | Unchanged Y preserved Z. Changed Y cleared Z. Changed Environment cleared Application. Changing HTTP Traffic to User Activity showed an empty User identifier and produced the correct userID URL | No remaining representative correction journey in the listed fixtures |
| 7. Completion | Controller: `literal_and_suggestion_paths_emit_exact_urls`, `opening_retry_is_not_core_confirmation` | Journeys: `fixed_destinations_complete_without_an_input_screen`. Shell: `open_failure_retry_and_start_over`, `pending_opening_blocks_duplicate_submission` | Linear completion, Service status, and the terminal Overview option opened their expected URLs without an additional screen. The palette closed without recovering focus | Check opening failure/retry if safely reproducible |
| 8. Cancellation and privacy | Controller: `back_and_dismiss_preserve_only_committed_history`. Core keeps URL construction separate from external services | Shell: `focus_restore_depends_on_close_reason`, `old_completions_do_not_close_new_windows` | Escape returned focus to the previous app. Clicking another application dismissed the unfinished palette without focus recovery. Later invocation showed an empty root | Further interruption races remain unverified. No remote data source belongs to the MVP |

Options and suggestions intentionally do not support Command+1 through Command+9.
The maintainer deferred that extension after the navigation checks.
Its absence is not an acceptance failure.

## Next native checkpoints

These are pending checks, not authorization to launch an app or open a browser.
Use only temporary fixture configuration.
Do not edit the maintainer's real launcher data.
Close earlier instances before each new runner to avoid shortcut conflicts.

1. **Construction results.** Fixed destinations, terminal options, both dashboard branches, the shared continuation, and literal text versus explicit suggestions have manual native evidence.
   Keep those results separate from the pending correction and platform scenarios below.
2. **Committed-answer correction.** Unchanged answers, changed free-text answers, shared-continuation choices, and branch-specific correction now have manual native evidence.
3. **Configuration recovery.** Missing-file and invalid-file diagnostic presentation now has manual screenshot evidence.
   Invalid-to-valid correction and native restart at the same temporary path also have manual evidence.
4. **Invocation limits.** Visible-session invocation now has manual evidence of one fresh-root palette.
   The maintainer confirmed five rapid invocation/Escape cycles followed by one usable palette, without duplicate windows or unexpected dismissal.
   This bounded check does not establish exhaustive race coverage.
5. **Native recovery and platform limits.** Check a controlled shortcut conflict, Dock/menu recovery, and multiple monitors.
   Record each result separately.
   Outside-click dismissal and fresh-root reinvocation now have manual native evidence.
   Invocation, input, and Escape dismissal in another Space and over a fullscreen application also have manual evidence.
   Focus remained in the invocation Space.
   Changing Spaces with the palette open briefly displayed it in the destination Space before dismissal.
   The maintainer deferred this visual issue. Its cause remains uninvestigated.
6. **Input and accessibility.** Check OS IME composition and VoiceOver.
   Do not infer either result from headless composition or accessibility snapshots.

The runner now supports fixed, branching, answer-review, and shared-continuation fixtures in addition to linear and scrolling fixtures.
The `invalid` and `missing` variants prepare configuration diagnostics for the real shell.
The [native guide](native-development.md#additional-acceptance-fixtures) gives the names, expected URLs, and manual steps.
These variants enable the pending checks but do not establish native acceptance.
They inject prepared startup states rather than exercising native home-directory lookup or background configuration loading.
Changing a variant starts a new temporary home.
The separate `native_recovery` runner now supports an invalid-to-valid restart at the same temporary path.
It uses production background loading with a test-only path adapter.
On 2026-12-16, the maintainer confirmed the first diagnostic window and the functional catalog after correction and restart.
The parent process then exited successfully.
This verifies the representative same-path recovery, not native home-directory discovery or every configuration failure mode.
See the [recovery procedure](native-development.md#recovery-at-the-same-configuration-path).
Do not change production configuration lookup or use private data to bypass these limits.

Browser-opening checks need permission separate from window launch.
Tests do not require the fictitious destination page to load.
If a check requires OS permissions or unavailable hardware, record the blocker instead of a passing result.

## Repeatable automated checks

Run these from the repository root:

```sh
sh scripts/doctor.sh
sh scripts/test-doctor.sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo test -p urlchemy-core --locked
cargo test -p urlchemy-app --features native-acceptance --test native_acceptance --no-run --locked
```

Use `$HOME/.cargo/bin/cargo` if Cargo is not on PATH.
The final command compiles the native harness without starting it.
Keep credentials, private configuration, and session transcripts out of evidence intended for commits.

On 2026-11-18, all commands above passed against the implementation baseline with documentation-only changes.
The workspace run passed 115 tests, and the independent core run passed 39 tests.
All three diagnostic regressions passed.
This documentation update did not start a native app or open a browser.

The later runner extension adds six automated tests in
[`native_fixtures.rs`](../crates/urlchemy-app/tests/native_fixtures.rs).
They cover bounded selection, valid catalogs, isolated diagnostics, preservation of an existing file, and correction at the same temporary path.
Those tests run without native activation, shortcut registration, or browser opening.
The runner-extension verification on 2026-11-18 passed 121 workspace tests and 39 independent core tests.
Formatting, Clippy including the native target, diagnostic checks, and native compilation without execution also passed.
No new manual native result follows from those commands.

On 2026-12-16, the workspace passed 122 tests and the independent core run passed 39 tests.
The added production-view test covers changing an answer after first preserving its committed suffix.
Formatting, Clippy including native acceptance, native harness compilation without execution, and all three diagnostic regressions passed.
The prerequisite check failed because the selected Xcode 27.3 installation could not execute the Metal compiler.
Its diagnostic reported a missing Metal Toolchain.
No component installation followed this result.
Successful compilation of the existing runner does not establish a clean Metal build.

Before publication later on 2026-12-16, the workspace again passed 128 tests and the independent core passed 39 tests.
Formatting, Clippy including both native targets, both native executable builds without execution, and the three diagnostic regressions passed.
The prerequisite check also passed: the selected Xcode installation could now execute the Metal compiler.
This supersedes the earlier missing-toolchain blocker but does not establish a build from an empty cache.
The maintainer confirmed same-path native configuration recovery separately from these automated checks.

## Completion boundary

Record each new result with its date, build revision, fixture, and observed outcome.
Separate test failures from environmental blockers and unknown results.
Maintain the detailed native history in [native development](native-development.md).

Milestone 7 remains open until the maintainer reviews criterion coverage and the explicit remaining limits.
Packaging as a standalone app, signing, distribution, and a public release require a separate decision.
This documentation does not authorize those activities.
