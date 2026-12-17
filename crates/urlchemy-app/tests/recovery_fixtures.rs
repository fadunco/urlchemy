#[path = "support/recovery_fixture.rs"]
mod recovery_fixture;

use recovery_fixture::{RecoveryFixture, RecoveryMode};
use std::{ffi::OsString, io};
use urlchemy_core::config;

#[test]
fn correction_occurs_between_launches_at_the_same_path() {
    let fixture = RecoveryFixture::create().unwrap();
    let original = fixture.path().to_path_buf();
    let mut calls = 0;
    fixture
        .run(|path| {
            assert_eq!(path, original);
            assert!(path.exists());
            calls += 1;
            match calls {
                1 => {
                    let errors = config::load_file(path).unwrap_err();
                    assert_eq!(errors.items()[0].code(), "E_CONTINUATION");
                    assert_eq!(errors.items()[0].source(), path);
                }
                2 => {
                    assert!(config::load_file(path).is_ok());
                    assert_eq!(
                        std::fs::read(path).unwrap(),
                        include_bytes!(
                            "../../../docs/superpowers/specs/yaml-url-contract/linear.yaml"
                        )
                    );
                }
                _ => panic!("Unexpected additional launch"),
            }
            Ok(())
        })
        .unwrap();
    assert_eq!(calls, 2);
}

#[test]
fn failed_first_launch_prevents_correction_and_restart() {
    let fixture = RecoveryFixture::create().unwrap();
    let original = std::fs::read(fixture.path()).unwrap();
    let mut calls = 0;
    let result = fixture.run(|_| {
        calls += 1;
        Err(io::Error::other("Simulated child failure"))
    });
    assert!(result.is_err());
    assert_eq!(calls, 1);
    assert_eq!(std::fs::read(fixture.path()).unwrap(), original);
}

#[test]
fn failed_second_launch_is_reported() {
    let fixture = RecoveryFixture::create().unwrap();
    let mut calls = 0;
    let result = fixture.run(|_| {
        calls += 1;
        if calls == 2 {
            Err(io::Error::other("Simulated child failure"))
        } else {
            Ok(())
        }
    });
    assert!(result.is_err());
    assert_eq!(calls, 2);
}

#[test]
fn cleanup_removes_only_the_owned_home_after_launches() {
    let survivor = RecoveryFixture::create().unwrap();
    let sentinel = survivor.path().parent().unwrap().join("sentinel");
    std::fs::write(&sentinel, b"keep").unwrap();
    let owned_home;
    {
        let fixture = RecoveryFixture::create().unwrap();
        owned_home = fixture.path().ancestors().nth(4).unwrap().to_path_buf();
        assert_ne!(fixture.path(), survivor.path());
        fixture
            .run(|path| {
                assert!(path.exists());
                assert!(owned_home.exists());
                Ok(())
            })
            .unwrap();
        assert!(owned_home.exists());
    }
    assert!(!owned_home.exists());
    assert_eq!(std::fs::read(&sentinel).unwrap(), b"keep");
    assert!(survivor.path().exists());
}

#[test]
fn child_mode_requires_one_absolute_path() {
    assert_eq!(RecoveryMode::parse(&[]).unwrap(), RecoveryMode::Parent);
    let fixture = RecoveryFixture::create().unwrap();
    assert_eq!(
        RecoveryMode::parse(&[
            OsString::from("--recovery-child"),
            fixture.path().as_os_str().to_owned(),
        ])
        .unwrap(),
        RecoveryMode::Child(fixture.path().to_path_buf())
    );
    let before = std::fs::read(fixture.path()).unwrap();
    for args in [
        vec!["--recovery-child"],
        vec!["--unknown"],
        vec!["--recovery-child", ""],
        vec!["--recovery-child", "relative/config.yaml"],
        vec!["--recovery-child", "/config.yaml", "extra"],
    ] {
        let args = args.into_iter().map(OsString::from).collect::<Vec<_>>();
        assert!(RecoveryMode::parse(&args).is_err());
    }
    assert_eq!(std::fs::read(fixture.path()).unwrap(), before);
}

#[cfg(unix)]
#[test]
fn child_exit_status_controls_recovery() {
    use recovery_fixture::wait_for_success;
    use std::process::Command;

    let fixture = RecoveryFixture::create().unwrap();
    let original = std::fs::read(fixture.path()).unwrap();
    let result = fixture.run(|_| wait_for_success(Command::new("/bin/sh").args(["-c", "exit 7"])));
    assert!(result.is_err());
    assert_eq!(std::fs::read(fixture.path()).unwrap(), original);
    assert!(wait_for_success(Command::new("/bin/sh").args(["-c", "exit 0"])).is_ok());
    assert!(
        wait_for_success(&mut Command::new(
            fixture.path().parent().unwrap().join("absent-executable")
        ))
        .is_err()
    );
}
