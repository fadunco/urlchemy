#[path = "support/native_fixture.rs"]
mod native_fixture;

use native_fixture::NativeFixture;
use std::{
    ffi::OsStr,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};
use urlchemy_app::{Launcher, PaletteCommand as Cmd, PaletteEffect, StartupFailure, StartupState};
use urlchemy_core::{SessionSnapshot, config::configuration_path};

struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "urlchemy-fixture-test-{}-{nonce}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn file(&self) -> PathBuf {
        configuration_path(&self.0)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        // This directory belongs only to this test's fixture.
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn fixture_selection_is_bounded_and_preserves_the_default() {
    assert_eq!(NativeFixture::select(None).unwrap(), NativeFixture::Linear);
    for (name, expected) in [
        ("linear", NativeFixture::Linear),
        ("scroll", NativeFixture::Scroll),
        ("fixed", NativeFixture::Fixed),
        ("branching", NativeFixture::Branching),
        ("review", NativeFixture::Review),
        ("common-review", NativeFixture::CommonReview),
        ("invalid", NativeFixture::Invalid),
        ("missing", NativeFixture::Missing),
    ] {
        assert_eq!(
            NativeFixture::select(Some(OsStr::new(name))).unwrap(),
            expected
        );
    }
    for name in [
        "",
        "LINEAR",
        "../private.yaml",
        "invalid-yaml",
        "https://example.com/config",
    ] {
        assert!(NativeFixture::select(Some(OsStr::new(name))).is_err());
    }
}

#[test]
fn valid_fixtures_prepare_the_expected_catalogs() {
    for (fixture, count, first) in [
        (NativeFixture::Linear, 1, "Open application section"),
        (NativeFixture::Scroll, 30, "Folder 01"),
        (NativeFixture::Fixed, 4, "Tools"),
        (NativeFixture::Branching, 1, "Datadog"),
        (NativeFixture::Review, 1, "Review answers"),
        (NativeFixture::CommonReview, 1, "Review environment"),
    ] {
        let scratch = Scratch::new();
        let StartupState::Ready(catalog) = fixture.prepare(&scratch.file()).unwrap() else {
            panic!("Expected a ready fixture")
        };
        assert_eq!(catalog.roots().len(), count);
        assert_eq!(catalog.roots()[0].label(), first);
        assert!(scratch.file().is_file());
    }
}

#[test]
fn invalid_fixture_preserves_source_aware_diagnostics() {
    let scratch = Scratch::new();
    let path = scratch.file();
    let StartupState::Failed(StartupFailure::Configuration(diagnostics)) =
        NativeFixture::Invalid.prepare(&path).unwrap()
    else {
        panic!("Expected a configuration diagnostic")
    };
    let diagnostic = &diagnostics.items()[0];
    assert_eq!(diagnostic.code(), "E_CONTINUATION");
    assert_eq!(diagnostic.source(), path);
    assert_eq!(
        diagnostic.pointer(),
        "/navigation/0/flow/start/select/options/0/next"
    );
    assert_eq!(diagnostic.location().unwrap().line, 10);
    assert_eq!(
        std::fs::read(&path).unwrap(),
        include_bytes!(
            "../../../docs/superpowers/specs/yaml-url-contract/invalid-missing-continuation.yaml"
        )
    );
}

#[test]
fn missing_fixture_reports_the_isolated_path_without_creating_a_file() {
    let scratch = Scratch::new();
    let path = scratch.file();
    let StartupState::Failed(StartupFailure::Configuration(diagnostics)) =
        NativeFixture::Missing.prepare(&path).unwrap()
    else {
        panic!("Expected a missing-file diagnostic")
    };
    assert_eq!(diagnostics.items()[0].code(), "E_CONFIG_MISSING");
    assert_eq!(diagnostics.items()[0].source(), path);
    assert!(!path.exists());
}

#[test]
fn missing_fixture_does_not_delete_an_existing_configuration() {
    let scratch = Scratch::new();
    let path = scratch.file();
    NativeFixture::Linear.prepare(&path).unwrap();
    let original = std::fs::read(&path).unwrap();
    let Err(error) = NativeFixture::Missing.prepare(&path) else {
        panic!("Expected the existing file to block missing-file preparation")
    };
    assert_eq!(error.kind(), std::io::ErrorKind::AlreadyExists);
    assert_eq!(std::fs::read(&path).unwrap(), original);
}

#[test]
fn a_corrected_fixture_loads_a_fresh_catalog_at_the_same_path() {
    for failed in [NativeFixture::Invalid, NativeFixture::Missing] {
        let scratch = Scratch::new();
        let path = scratch.file();
        assert!(matches!(
            failed.prepare(&path).unwrap(),
            StartupState::Failed(_)
        ));
        let StartupState::Ready(catalog) = NativeFixture::Linear.prepare(&path).unwrap() else {
            panic!("Expected recovery after fixture correction")
        };
        let mut launcher = Launcher::new(catalog, 1);
        assert!(
            matches!(launcher.snapshot().unwrap(), SessionSnapshot::Browsing {folders, ..} if folders.is_empty())
        );
        launcher.dispatch(Cmd::Confirm);
        launcher.dispatch(Cmd::Edited("jobs".into()));
        launcher.dispatch(Cmd::Confirm);
        launcher.dispatch(Cmd::Edited("demo".into()));
        let Some(PaletteEffect::Open { url, .. }) = launcher.dispatch(Cmd::Confirm) else {
            panic!("Expected a URL request")
        };
        assert_eq!(
            url.as_str(),
            "https://idp.example.com/company/engineering/application/demo/jobs?owner=demo&owner=backup"
        );
    }
}
