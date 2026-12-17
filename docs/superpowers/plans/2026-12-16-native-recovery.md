# Native Recovery Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Verify native restart after correction of the same isolated configuration file.

**Architecture:** A test-only parent owns a temporary home and launches two sequential native children. Children use production background loading with an injected configuration path. No production source changes are required.

**Tech Stack:** Existing Rust toolchain, standard library, GPUI Kit `=0.9.1`, and existing desktop-service interfaces.

**Spec:** `docs/superpowers/specs/2026-12-16-native-recovery-design.md`

## Global Constraints

- Execute inline in the current checkout, without subagents.
- Preserve existing documentation changes and existing native fixture selection.
- Change test support, test-target registration, and documentation only.
- Do not add dependencies or modify production configuration lookup.
- Native launches, commits, and publication require separate approval.
- Record Metal Toolchain prerequisite failures without installing components.

## Review Focus

- The first child must exit before correction or cleanup.
- A failed first child must prevent the second launch.
- Both children must receive the identical configuration path.
- Cleanup must affect only an exclusively created runner-owned directory.
- Invalid child arguments must fail before native startup or configuration mutation.

## File responsibilities

- Create `crates/urlchemy-app/tests/support/recovery_fixture.rs`: owned temporary directory, two-phase preparation, and sequential orchestration.
- Create `crates/urlchemy-app/tests/recovery_fixtures.rs`: automated lifecycle and ordering tests without desktop effects.
- Create `crates/urlchemy-app/tests/native_recovery.rs`: parent/child entry points and native desktop-service adapter.
- Modify `crates/urlchemy-app/Cargo.toml`: register `native_recovery` with `harness = false` and required feature `native-acceptance`.
- Modify `docs/native-development.md` and `docs/mvp-acceptance.md`: exact launch instructions and evidence boundaries.

### Task 1: Test-only recovery lifecycle

**Interfaces:**
- `RecoveryFixture::create() -> io::Result<Self>` creates an exclusive temporary home and writes the invalid fixture.
- `RecoveryFixture::path(&self) -> &Path` exposes its configuration path.
- `RecoveryFixture::run(&self, launch: impl FnMut(&Path) -> io::Result<()>) -> io::Result<()>` launches once, corrects the file, then launches again.
- `Drop` removes only the owned home after synchronous child waits complete.

- [x] Write `recovery_fixtures` tests asserting the first launch reads `E_CONTINUATION`, the second loads a valid catalog, and both paths match.
- [x] Add tests asserting first-launch failure leaves the invalid file unchanged and prevents a second call.
- [x] Add tests for distinct owned homes, cleanup after scope exit, and preservation of an unrelated sentinel.
- [x] Run `cargo test -p urlchemy-app --test recovery_fixtures --locked` and record the expected missing-module/API failure.
- [x] Implement the helper with existing invalid and linear fixtures and exclusive directory creation.
- [x] Repeat the focused command and require all tests to pass.

### Task 2: Native parent and child wiring

**Interfaces:**
- Parent calls `RecoveryFixture::run`. Each launch invokes `current_exe()` as a child and waits synchronously for successful exit.
- Child mode accepts exactly one explicit configuration path via private command arguments.
- Child installs `AppShell` with `StartupState::Loading`.
- Test-only desktop adapter overrides `configuration_path` and delegates the remaining `DesktopServices` methods unchanged.

- [x] Add argument-parser tests rejecting missing paths, extra arguments, and unknown modes before any native effects.
- [x] Run the focused parser tests and record RED evidence before implementing parsing.
- [x] Implement the parent/child executable and register its feature-gated Cargo target.
- [x] Add clear phase messages distinguishing the first diagnostic window from the second valid-catalog window.
- [x] Verify child failure propagates to the parent without correction or another launch.
- [x] Compile with `cargo test -p urlchemy-app --features native-acceptance --test native_recovery --no-run --locked`.
- [x] Do not execute the native target until separately authorized.

### Task 3: Documentation, verification, and author review

- [x] Document two windows in sequence: inspect the diagnostic, quit with Command+Q, then inspect the valid catalog and quit.
- [x] State that the adapter bypasses native home discovery but uses production background configuration loading.
- [x] Run `sh scripts/doctor.sh` and `sh scripts/test-doctor.sh`. Report their actual outcomes separately.
- [x] Run `cargo fmt --all -- --check`.
- [x] Run `cargo clippy --workspace --all-targets --features urlchemy-app/native-acceptance --locked -- -D warnings`.
- [x] Run `cargo test --workspace --locked`.
- [x] Compile both native targets with `--no-run`.
- [x] Review the diff for private paths, unintended production changes, lifecycle ordering, and preservation of existing work.
- [x] Check changed English prose and run `git diff --check`.
- [x] Report changed files, executed checks, and blockers. Request native-launch approval without claiming manual acceptance.

No commit or publication step is authorized by this plan.
