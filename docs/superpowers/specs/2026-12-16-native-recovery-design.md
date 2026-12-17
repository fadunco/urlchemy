# Native configuration recovery check

## Intent and approval

The maintainer approved a test-only recovery runner on 2026-12-16.
It must correct one temporary configuration file and restart the native application at the same path.
Execution stays in the current checkout and session, without subagents.

## Acceptance

1. Create an exclusively owned temporary home with the production configuration path suffix.
2. Write the existing invalid-continuation fixture.
3. Start the production shell with `StartupState::Loading`.
4. Show the configuration diagnostic through the production background loader.
5. After the first application exits successfully, replace the same file with the existing linear fixture.
6. Start a fresh application process with the same configuration path and background loader.
7. Verify manually that the valid catalog appears and accepts navigation.
8. Remove only the runner-owned temporary home after both child processes exit.

Process exit alone does not prove either visible result.
The manual check does not require browser opening.

## Approaches

- Prepared startup states: least code, but bypasses the loading behavior under examination. Rejected for this check.
- Test-only path substitution with production loading: selected approach. It isolates user data and exercises the relevant loading path.
- Changing native home discovery or production configuration behavior: outside scope.

## Implementation decisions

Use a separate feature-gated native executable so existing fixture selection remains unchanged.
A parent process owns the temporary home and launches two sequential application child processes.
A test-only `DesktopServices` adapter returns the temporary configuration path.
It delegates all other desktop operations to `MacDesktopServices`.
Children never own or remove the temporary directory.
The parent must wait for each child before modifying or removing its files.
A failed first child prevents automatic correction and the second launch.

## Boundaries

Do not modify production sources, dependencies, real configuration, or native home discovery.
Do not install Metal Toolchain or request OS permissions.
Native launch needs separate authorization after implementation and automated verification.
No commit, push, PR update, or merge is included in this approval.
The test verifies invalid-to-valid recovery, not every configuration error or native home-directory discovery.
