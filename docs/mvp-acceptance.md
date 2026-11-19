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
| 1. Configuration | [Contract tests](../crates/urlchemy-core/tests/contract.rs): `all_contract_examples_execute`. [File lifecycle](../crates/urlchemy-core/tests/lifecycle.rs): `missing_and_unreadable_files_are_diagnostics`, `bounded_read_and_no_mutation` | [Shell](../crates/urlchemy-app/tests/shell.rs): `invalid_config_remains_reachable_without_a_binding`, `loading_reads_the_supplied_file_once` | Temporary valid fixture catalogs loaded in native runs | Verify startup diagnostics, correction, and restart with isolated invalid files |
| 2. Invocation | [Controller](../crates/urlchemy-app/tests/controller.rs): `back_and_dismiss_preserve_only_committed_history` | Shell: `reopen_and_hotkey_share_fresh_invocation`, `menu_from_a_focused_window_replaces_it` | Global invocation from another app, dismissal, and fresh-root reinvocation | Reinvoke while an unfinished native session remains visible |
| 3. Navigation | [Core navigation](../crates/urlchemy-core/src/session/navigation.rs): `alias_context` | [Journeys](../crates/urlchemy-app/tests/support/journeys.rs): `nested_and_direct_aliases_keep_their_scope`, `navigation_rows_show_configured_metadata`. [Ordinals](../crates/urlchemy-app/tests/support/ordinals.rs): `ordinal_activation_matches_the_displayed_hint` | Root ordinal activation, Back, Tab cycles, viewport renumbering, partial-row exclusion, filtering, and final-row access | Verify nested aliases, emojis, arrows, and mixed pointer/keyboard navigation natively |
| 4. Construction | Contract: fixed, linear, shared-continuation, and branching fixtures | Journeys: `branching_journeys_use_labels_without_substituting_literals`, `common_choice_changes_invalidate_the_shared_suffix` | Linear flow with Section and Application fields | Complete both branches and a shared continuation natively. Check literal text versus selected suggestion values |
| 5. URLs | Contract exact-URL expectations. [Resolver](../crates/urlchemy-core/src/url/resolve.rs): `encoding_and_prefix` | Journeys: `view_preserves_context_specific_url_text` | The browser URL matched the entered values and configured prefix/query | Check a reserved-character value in a native fixture. Inspect the requested URL, not destination-page availability |
| 6. Correction | [Session](../crates/urlchemy-core/src/session/mod.rs): `review_and_invalidation`, `choice_identity_and_common_suffix` | Journeys: `unchanged_answers_preserve_the_committed_suffix`, `back_and_branch_change_discard_only_invalidated_answers` | Back restored an earlier committed value from an unfinished input | Verify committed suffix preservation and invalidation after a changed answer or branch natively |
| 7. Completion | Controller: `literal_and_suggestion_paths_emit_exact_urls`, `opening_retry_is_not_core_confirmation` | Journeys: `fixed_destinations_complete_without_an_input_screen`. Shell: `open_failure_retry_and_start_over`, `pending_opening_blocks_duplicate_submission` | Linear completion opened the browser and closed the palette without recovering focus | Verify direct fixed destinations and terminal options natively. Check opening failure/retry if safely reproducible |
| 8. Cancellation and privacy | Controller: `back_and_dismiss_preserve_only_committed_history`. Core keeps URL construction separate from external services | Shell: `focus_restore_depends_on_close_reason`, `old_completions_do_not_close_new_windows` | Escape returned focus to the previous app. Later invocation discarded the unfinished draft | Verify outside-click dismissal and interruption during a native traversal. No remote data source belongs to the MVP |

Options and suggestions intentionally do not support Command+1 through Command+9.
The maintainer deferred that extension after the navigation checks.
Its absence is not an acceptance failure.

## Next native checkpoints

These are pending checks, not authorization to launch an app or open a browser.
Use only temporary fixture configuration.
Do not edit the maintainer's real launcher data.
Close earlier instances before each new runner to avoid shortcut conflicts.

1. **Fixed and branching journeys.** Check direct completion, both dashboard branches, and a shared continuation.
   Check labels versus stored values and literal text versus explicit suggestions.
2. **Committed-answer correction.** Return across committed steps.
   Confirm unchanged answers preserve the suffix.
   Change an answer or branch and verify later answers require confirmation again.
3. **Configuration failure and recovery.** Check missing and invalid temporary files.
   Confirm the diagnostic identifies the location and no partial catalog appears.
   Correct the fixture and restart.
4. **Visible-session invocation.** Invoke while a native session remains visible.
   Confirm one fresh-root palette replaces the unfinished traversal.
5. **Native recovery and platform limits.** Check a controlled shortcut conflict, Dock/menu recovery, outside dismissal, Spaces, fullscreen, and multiple monitors.
   Record each result separately.
6. **Input and accessibility.** Check OS IME composition and VoiceOver.
   Do not infer either result from headless composition or accessibility snapshots.

The current native runner supplies only a linear fixture and a URL-free scrolling fixture.
Its fixture loader rejects invalid files before installing the shell.
Branching and native startup-diagnostic checks therefore need a separately agreed fixture-harness extension.
Do not change application configuration lookup or use private data to bypass this limitation.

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

## Completion boundary

Record each new result with its date, build revision, fixture, and observed outcome.
Separate test failures from environmental blockers and unknown results.
Maintain the detailed native history in [native development](native-development.md).

Milestone 7 remains open until the maintainer reviews criterion coverage and the explicit remaining limits.
Packaging as a standalone app, signing, distribution, and a public release require a separate decision.
This documentation does not authorize those activities.
