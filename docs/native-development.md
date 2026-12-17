# Native development

## Status and scope

The native app connects the production GPUI Kit palette to the tested core.
The app uses Rust 1.100.0, GPUI Kit 0.9.1, and macOS desktop services.
The core has no GPUI or macOS dependency.

Headless tests exercise the production view and shell with injected desktop services.
These tests do not register OS shortcuts, activate native windows, or open a browser.
Native acceptance is partial. Compilation does not prove native behavior.
The [acceptance matrix](mvp-acceptance.md) maps product criteria to tests and remaining native checks.

On 2026-12-16, the workspace passed 122 tests, including 36 production-view UI tests and six fixture-preparation tests.
The independent core run passed 39 tests.
Formatting, Clippy, diagnostic-script regressions, and compilation of the existing native harness passed.
The prerequisite check reported that Xcode 27.3 could not execute `metal` because Metal Toolchain was missing.
No component installation occurred.
The existing build results do not establish a clean Metal build.

Verification on 2026-11-16:

- All 74 workspace tests passed, including 15 shell tests and seven production-view UI tests.
- All 39 core tests passed independently.
- Formatting and Clippy with warnings denied passed.
- The prerequisite check and all three diagnostic-script regressions passed.
- The native acceptance target compiled with `--no-run` during automated verification.

The author performed self-review. No independent reviewer participated.

### Manual native evidence

After explicit launch permission, the agent launched the native harness with the temporary linear fixture.
The maintainer confirmed this sequence:

1. Control+Option+Space from another app displayed the palette.
2. The palette accepted typed text.
3. Escape dismissed the palette and returned focus to the previous app.

This is maintainer-reported evidence, not an automated OS test.
The maintainer also confirmed this sequence:

1. The flow accepted `jobs` in Section.
2. Command+[ from an unfinished Application input returned to Section with `jobs` selected for replacement.
3. Escape followed by invocation displayed a fresh root without the unfinished draft.

On 2026-11-17, after separate browser-opening permission, the maintainer confirmed the completed linear flow.
The browser received the fixture URL. The palette closed without URLchemy regaining focus.
This confirms the observed opening behavior, not that the destination page loaded.
The harness process then completed without an error in its reported output.
Shortcut conflicts and the other native scenarios below still require manual checks.

### Journey-first increment

The implementation branch adds headless coverage for fixed destinations, nested navigation, aliases, both dashboard branches, and shared continuations.
It also covers committed-answer review, suffix invalidation, exact URL escaping, mixed input, focus traversal, and context help.
Navigation rows show configured emojis and aliases.
Destination errors and browser-request states no longer display an editable flow.
Long action labels leave space for footer feedback at smaller window sizes.

The journey-first verification passed 98 tests, including 24 production-view UI tests and 16 shell tests.
The core and native adapter dependencies did not change.
The initial journey-first gate compiled the updated native harness without executing it.
The earlier manual evidence applies to the original vertical slice.
Later manual checks appear in the native follow-up section below.

### Viewport-numbered navigation

The ordinal increment adds Command+1 through Command+9 for navigation entries.
Only the first nine fully visible rows receive hints.
Filtering, scrolling, resizing, and base-font changes recompute the numbers.
Partial and offscreen rows receive no hint.
Options and suggestions do not receive navigation shortcuts.

The list now owns a viewport that fits its body region.
This prevents rows from extending beneath the footer in smaller windows.
Headless regressions also verify that scrolling can reach the final row.

At PR #7, the workspace suite passed 115 tests, including 35 production-view UI tests and 18 shell tests.
Four pure tests cover ordinal geometry and stale mappings.
Eleven UI tests cover ordinal presentation, activation, event boundaries, and the native scroll fixture.
Painted-text records verify shortcut content without screenshots.
These records do not establish pixel appearance or VoiceOver behavior.

Verification commands:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo test -p urlchemy-core --locked
cargo test -p urlchemy-app --features native-acceptance --test native_acceptance --no-run --locked
sh scripts/doctor.sh
sh scripts/test-doctor.sh
```

The independent core run passes 39 tests.
The native harness compiles without execution.
The diagnostic regressions pass all three cases.

### Native follow-up and reverse traversal

The maintainer authorized fixture launches after the ordinal implementation.
One run showed a shortcut registration error and a root without an ordinal.
The subsequent process check found no earlier matching process.
Two headless shell regressions verify ordinals after compact resizing and registration failure.
Both pass, but neither reproduces the initial native observation.
The owner of the shortcut conflict remains unknown.

During a controlled run, the maintainer confirmed root ordinal activation, Back, dismissal, and fresh root invocation.
The maintainer then reported that Shift+Tab did not move from the input to Close.
An expanded headless test reproduced this failure.
The input container and editor registered the same focus handle twice.
Removing the container's duplicate registration makes the complete forward and reverse cycles pass.
The workspace suite, formatting, and Clippy pass after this correction.
The maintainer then confirmed native traversal cycles in both directions with the corrected build.
The maintainer also confirmed browser opening and focus behavior with a URL that matched the entered values.
With the 30-folder fixture, the maintainer confirmed native ordinal renumbering after scrolling and filtering.
Partial rows showed no shortcut, and Command+1 entered the indicated fully visible folder.
Filtering for `Folder 2` assigned Command+1 to `Folder 20`.
The maintainer also confirmed that scrolling could reach `Folder 30`.
These are manual observations, not automated OS acceptance results.
VoiceOver remains unverified.

On 2026-11-18, the maintainer checked the `fixed` fixture with the extended runner.
Tools → Service status opened `https://status.example.com/company/overview?view=summary` immediately.
Choose status page → Overview opened `https://status.example.com/company/overview` immediately.
Neither journey displayed an input or an additional confirmation screen.
The maintainer confirmed palette closure without recovering focus from the browser in both cases.

During the branching checks, the maintainer reported the expected HTTP Traffic URL with `from=accounts` and `to=billing`.
On 2026-12-16, the maintainer confirmed the User Activity branch in a newly authorized run.
Only User identifier appeared, without the source and destination application fields.
Entering `alice` opened `https://app.datadog.com/company/9d32-users?userID=alice`.
The maintainer also confirmed palette closure without focus recovery.
The maintainer then confirmed HTTP Traffic with literal `acc`, without explicitly selecting Accounts.
It opened `https://app.datadog.com/company/8c21-http?from=acc&to=billing`.
This distinguishes literal text from the configured Accounts suggestion value.
The maintainer also confirmed that an unchanged Y answer preserved the committed Z answer in the review fixture.
The reported final review URL matched Y=`two` and the newly entered Z=`new-three`.
This run does not establish changed-Y invalidation because Y remained unchanged.

On 2026-12-16, the maintainer checked the `common-review` fixture.
After choosing Staging and confirming Application=`accounts`, the maintainer returned to Environment and chose Production.
Application became empty.
Completing Application=`billing` and Review=`checked` opened `https://review.example.com/production/application/billing?review=checked`.
This confirms the shared continuation and invalidation of the committed application after an environment change.

On 2026-12-16, the maintainer supplied a screenshot of the `invalid` fixture diagnostic.
It showed the temporary configuration filename, location 10:15, and pointer `/navigation/0/flow/start/select/options/0/next`.
It also showed the continuation error message, restart guidance, and Close, without executable flows.
The shell displays descriptive messages rather than internal diagnostic codes.
The maintainer also supplied a screenshot of the `missing` fixture.
It showed the expected configuration path, a file-creation message, restart guidance, and Close.
It showed no line or column and no executable flows.
At that stage, native correction and restart of the same configuration file remained unverified.

The maintainer then checked invocation while the linear fixture palette remained open.
After typing an unconfirmed Section draft, another Control+Option+Space invocation showed a single fresh-root palette.
The root query was empty and the unfinished draft did not persist.
The maintainer also confirmed that clicking another application dismissed the unfinished palette without recovering focus.
The next invocation showed an empty root.

On 2026-12-16, the maintainer checked reserved characters with the linear fixture at commit `ffe02e0`.
Section=`jobs` and Application=`a/b&c` opened the exact expected URL:
`https://idp.example.com/company/engineering/application/a%2Fb%26c/jobs?owner=a%2Fb%26c&owner=backup`.
The browser URL preserved the configured prefix and duplicate query keys.
It encoded the input slash and ampersand in both the path and query.

The maintainer confirmed invocation, text input, and Escape dismissal in another Space and over a fullscreen application.
Focus remained in the Space where URLchemy was invoked.
The maintainer also reported a transient display when changing Spaces with the palette already open.
The palette briefly appeared in the destination Space before it closed.
The maintainer accepted deferring this visual issue.
Its cause and a correction remain uninvestigated.

The maintainer also confirmed five rapid invocation/Escape cycles with the linear fixture.
The final invocation showed one palette that accepted text without unexpected dismissal.
This bounded manual check does not establish exhaustive race coverage.

In a later authorized review run, the maintainer changed committed Y from `two` to `new-two`.
The maintainer confirmed that Z became empty.
Completing Z=`new-three` and W=`four` opened `https://review.example.com/x/one/y/new-two/z/new-three/w/four`.
This run confirms native invalidation after changing a committed free-text answer.

The maintainer then checked branch correction with the branching fixture.
The scoped `dd` and `dashboards` aliases, arrow selection, and pointer activation worked as requested.
After confirming Source application=`accounts`, the maintainer returned to Dashboard and changed HTTP Traffic to User Activity.
Only an empty User identifier appeared.
Completing it with `alice` opened `https://app.datadog.com/company/9d32-users?userID=alice`.
This confirms the representative native branch-correction journey.

## Configure and launch the app

The following procedure launches a visible native application.
Agents must obtain permission before they run it.

1. Run `sh scripts/doctor.sh`.
2. Create `~/Library/Application Support/URLchemy/config.yaml`.
3. Use the [YAML contract](superpowers/specs/2026-11-14-yaml-url-contract-design.md) to define that single file.
4. Run `cargo run -p urlchemy-app --locked`.

The app reads that path once at startup. It does not search the current directory.
Restart URLchemy after you change the configuration or resolve a shortcut conflict.
Invalid configuration produces source-aware diagnostics instead of a partial catalog.

The defaults are Control+Option+Space for invocation and Enter for confirmation.
An optional `shortcuts` mapping replaces either default:

```yaml
shortcuts:
  invoke: ctrl-alt-space
  launch: cmd-enter
```

With this example, Enter does not confirm an answer. Command+Enter confirms it.
Custom global letter shortcuts use physical US-layout key positions.
The default Space shortcut avoids this letter-layout limitation.

Use the Dock or **Open launcher…** in the application menu if registration fails.
The diagnostic identifies the configured combination. The app does not register a fallback combination.
Valid flows remain available through the palette.

Each invocation discards the unfinished session and opens a fresh root.
Escape or Close dismisses the palette without quitting URLchemy.
Explicit dismissal requests restoration of the previous application if URLchemy remains frontmost.
Outside dismissal and successful browser opening do not request that restoration.
**Quit URLchemy** or Command+Q releases the registration and quits the app.

A failed browser request offers Retry, Start over, and Close.
Retry repeats the completed URL request. It does not confirm the core session again.
A successful request means macOS accepted the request, not that the page loaded.

## Automated verification

Run these commands without launching the native executable:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo test -p urlchemy-core --locked
sh scripts/test-doctor.sh
```

If Cargo is absent from PATH, use `$HOME/.cargo/bin/cargo`.
The app tests cover controller transitions, desktop mapping, production-view interaction, and shell lifecycle.
The diagnostic script tests use command stubs and require no credentials or network.

## Gated native acceptance

Compilation alone has no visible native effects:

```sh
cargo test -p urlchemy-app --features native-acceptance --test native_acceptance --no-run --locked
```

The following command **launches the native app and registers a real global shortcut**.
Run it only after explicit permission:

```sh
cargo test -p urlchemy-app --features native-acceptance --test native_acceptance --locked
```

This separate executable creates a temporary fixture home with the production configuration path suffix.
By default, it loads the public linear fixture and passes its catalog to the production shell.
It never reads or changes the user's launcher configuration.
Normal workspace tests exclude this target.
The harness removes the fixture directory after a normal exit.
Forced termination can leave it in the OS temporary directory.

After permission, check the following with the maintainer:

1. Invoke from another app with Control+Option+Space.
2. Check initial text focus, Back, Escape, Close, and fresh repeated invocation.
3. Complete the Section and Application inputs.
4. Obtain separate permission before confirming the fixture's browser destination.
5. Check browser-request failure and recovery where reproducible.
6. Test a shortcut conflict with a temporary fixture variant.
7. Check Dock and application-menu recovery without changing OS shortcuts.
8. Check another Space, fullscreen, multiple monitors, and an IME session with the maintainer.

The supplied native fixture uses default shortcuts.
Custom confirmation and controlled conflict scenarios need a temporary fixture variant, not a change to private configuration.

### Scroll-only native fixture

Set `URLCHEMY_NATIVE_FIXTURE=scroll` to use 30 empty folders instead of the linear fixture.
This variant contains no flows or URLs.
Ordinal activation enters the indicated folder without opening a browser.
The default fixture remains unchanged when the variable is absent.
Unknown fixture names stop the harness before application startup.

After permission, close previous URLchemy instances and run:

```sh
URLCHEMY_NATIVE_FIXTURE=scroll cargo test -p urlchemy-app --features native-acceptance --test native_acceptance --locked
```

Check numbering after partial-row scrolling and filtering.
Compare the folder entered through an ordinal with the row that displayed that shortcut.
Use Back to return to the root.
Verify that the final folder remains reachable by scrolling.

The compiled harness is not an automated OS acceptance suite.
Record observed results separately from headless results.

### Additional acceptance fixtures

`URLCHEMY_NATIVE_FIXTURE` selects only the names below.
It does not accept file paths or URLs.
Every run creates its own temporary home.
The app's production configuration lookup remains unchanged.

| Value | Contents | Native check |
| --- | --- | --- |
| Absent or `linear` | Section and Application inputs | Literal text, suggestions, escaping, browser opening |
| `scroll` | 30 empty folders | Viewport ordinals without browser opening |
| `fixed` | Tools, direct destinations, and terminal options | Completion without an input or review screen |
| `branching` | Datadog dashboard branches | Different required inputs and configured values |
| `review` | Four inputs: X, Y, Z, W | Preserve or invalidate committed later answers |
| `common-review` | Environment choice followed by shared inputs | Invalidate a shared continuation after changing the choice |
| `invalid` | An option without a continuation | Source-aware startup diagnostic |
| `missing` | No configuration file | Missing-file startup diagnostic |

For example, after separate launch permission:

```sh
URLCHEMY_NATIVE_FIXTURE=branching cargo test -p urlchemy-app --features native-acceptance --test native_acceptance --locked
```

Before every run, quit the earlier instance with Command+Q.
Do not use Escape as a substitute for quitting.
Obtain browser-opening permission before activating a fixed destination, terminal option, or final answer.
The scroll, invalid, and missing fixtures cannot execute a flow that opens a browser.

#### Fixed and branching checks

1. With `fixed`, enter Tools and activate Service status.
   Expect `https://status.example.com/company/overview?view=summary` without an input screen.
2. Invoke again and enter Choose status page.
   Choose Overview and expect `https://status.example.com/company/overview` immediately.
3. With `branching`, enter the direct alias `open-dd`.
   Choose HTTP Traffic and check that only its Source application and Destination application inputs appear.
4. Type `acc` and explicitly select Accounts.
   Confirm that answer, enter `billing`, and confirm the final answer.
   Expect `https://app.datadog.com/company/8c21-http?from=accounts&to=billing`.
5. Invoke again, enter `open-dd`, and choose User Activity.
   Enter `alice`.
   Expect `https://app.datadog.com/company/9d32-users?userID=alice`.
6. Repeat HTTP Traffic without explicitly selecting Accounts after typing `acc`.
   Expect the final URL to contain `from=acc`, not `from=accounts`.

Each completed flow should close the palette without returning focus from the browser.
Destination-page availability is not part of these checks.

#### Committed-answer checks

1. With `review`, confirm `one`, `two`, and `three` for X, Y, and Z.
2. Leave W unfinished.
3. Use Back twice to return to Y.
4. Confirm Y without changing it.
   Z should retain `three`.
5. Return to Y and replace `two` with `new-two`.
   Confirm Y.
   Z should now be empty.
6. Confirm `new-three` for Z and `four` for W.
   Expect `https://review.example.com/x/one/y/new-two/z/new-three/w/four`.

With `common-review`, choose Staging and confirm `accounts` for Application.
Leave Review unfinished.
Return to Environment and choose Production.
Application and the later Review draft should be empty.
Complete them with `billing` and `checked`.
Expect `https://review.example.com/production/application/billing?review=checked`.

#### Diagnostic checks and limits

The `invalid` fixture produces internal diagnostic `E_CONTINUATION`.
The shell shows its descriptive message and a temporary source path, not the internal code.
Its pointer is `/navigation/0/flow/start/select/options/0/next`, at line 10, column 15.
The `missing` fixture produces internal diagnostic `E_CONFIG_MISSING`.
Expect its descriptive missing-file message and the temporary configuration path.
Neither state should display executable navigation entries.
Check dismissal and application-menu recovery without a registered invocation shortcut.

The `native_acceptance` runner passes these failures to the real shell as prepared configuration diagnostics.
It does not use `StartupState::Loading` or the native service's real home-directory lookup.
Switching from `invalid` or `missing` to `linear` starts a new temporary home.
It therefore does not prove correction and restart of the same native file.
The automated `native_fixtures` target checks correction at the same temporary path without a native window.

Run preparation checks without native effects:

```sh
cargo test -p urlchemy-app --test native_fixtures --locked
cargo test -p urlchemy-app --features native-acceptance --test native_acceptance --no-run --locked
```

The additional fixture names are test support, not new product behavior.
Their availability is not evidence that the pending native checks passed.

### Recovery at the same configuration path

The separate `native_recovery` runner uses one temporary configuration path across two application processes.
It starts each shell with `StartupState::Loading` and uses the production background configuration loader.
A test-only desktop adapter substitutes the temporary path and delegates other desktop operations to the native implementation.
This does not test native home-directory discovery.
It does not read or modify the user's launcher configuration.

After launch permission, quit all earlier URLchemy instances.
Run:

```sh
cargo test -p urlchemy-app --features native-acceptance --test native_recovery --locked
```

1. Inspect the first window.
   Expect the continuation diagnostic at line 10, column 15.
   Record the temporary configuration path.
2. Quit with Command+Q.
   Do not use Close or Escape instead of quitting.
3. The parent corrects that file and starts the second application automatically.
   Expect the valid root containing Open application section, without the configuration diagnostic.
4. Enter the flow.
   Expect the Section input.
   Do not complete a URL.
5. Quit with Command+Q.
6. Confirm both visible results to the maintainer.

The parent waits for the first process before correction.
A failed child stops the sequence with an error.
After both processes exit, the parent removes only its exclusively created temporary home.
Abnormal termination of the parent can leave that temporary home behind.
Successful process exits do not prove either visible result.
On 2026-12-16, the maintainer authorized both windows without browser opening.
The maintainer confirmed the configuration diagnostic first and the functional catalog after correction and restart.
The parent process exited with code 0.
This establishes manual evidence for the representative same-path recovery through production background loading.
It does not establish native home-directory discovery or every configuration failure mode.

Automated lifecycle checks do not open windows, register shortcuts, or open URLs:

```sh
cargo test -p urlchemy-app --test recovery_fixtures --locked
cargo test -p urlchemy-app --features native-acceptance --test native_recovery --no-run --locked
```

Recovery-runner verification on 2026-12-16 passed 128 workspace tests, including six recovery lifecycle and argument tests.
Formatting, Clippy including native targets, both native executable builds without execution, and all three diagnostic-script regressions passed.
The prerequisite check still reported the missing Metal Toolchain.
These results do not establish native recovery acceptance or a clean Metal build.

The later publication check on 2026-12-16 again passed 128 workspace tests and 39 independent core tests.
Formatting, Clippy including native targets, both native executable builds, and diagnostic regressions passed.
The prerequisite check now passed, including Metal compiler execution.
The earlier missing-toolchain blocker no longer appeared.
No build from an empty cache was performed.

## Remaining limits

- Command+1…9 applies only to navigation entries. Options and suggestions do not have ordinal activation.
- Non-ordinal journeys have headless coverage. The full native branch-correction matrix remains incomplete.
- The maintainer confirmed global invocation, typing, Escape dismissal, focus restoration, Back, and a fresh root after dismissal and invocation.
- Invocation and Escape dismissal in another Space and over a fullscreen application have manual evidence. Changing Spaces with an open palette briefly displays it in the destination Space before dismissal. This visual issue is deferred.
- Exhaustive invocation/dismissal race coverage, other focus scenarios, controlled shortcut conflicts, multiple monitors, and OS IME behavior remain unverified.
- VoiceOver completeness, screenshot regression baselines, packaging, and signing remain later work.
- A registration-diagnostic banner uses a bounded window instead of automatic compact-height sizing.
- The hotkey bridge can add up to 100ms of idle backoff after an empty wait.
- Headless accessibility queries do not prove complete native accessibility or visual rendering.

The [testing probe](testing-probe.md) describes the verified testing APIs and their limits.
