use std::{
    ffi::OsString,
    io,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

pub fn wait_for_success(command: &mut Command) -> io::Result<()> {
    let status = command.status()?;
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other(format!(
            "The recovery child failed with status {status}."
        )))
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum RecoveryMode {
    Parent,
    Child(PathBuf),
}

impl RecoveryMode {
    pub fn parse(args: &[OsString]) -> io::Result<Self> {
        match args {
            [] => Ok(Self::Parent),
            [mode, path] if mode == "--recovery-child" && Path::new(path).is_absolute() => {
                Ok(Self::Child(PathBuf::from(path)))
            }
            _ => Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Run without arguments. Internal child mode requires one absolute configuration path.",
            )),
        }
    }
}

pub struct RecoveryFixture {
    home: PathBuf,
    path: PathBuf,
}

impl RecoveryFixture {
    pub fn create() -> io::Result<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(io::Error::other)?
            .as_nanos();
        let home = std::env::temp_dir().join(format!(
            "urlchemy-recovery-{}-{nonce}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&home)?;
        let fixture = Self {
            path: urlchemy_core::config::configuration_path(&home),
            home,
        };
        std::fs::create_dir_all(fixture.path.parent().ok_or_else(|| {
            io::Error::other("The recovery configuration path requires a parent directory.")
        })?)?;
        std::fs::write(
            &fixture.path,
            include_bytes!(
                "../../../../docs/superpowers/specs/yaml-url-contract/invalid-missing-continuation.yaml"
            ),
        )?;
        Ok(fixture)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn run(&self, mut launch: impl FnMut(&Path) -> io::Result<()>) -> io::Result<()> {
        launch(self.path())?;
        std::fs::write(
            self.path(),
            include_bytes!("../../../../docs/superpowers/specs/yaml-url-contract/linear.yaml"),
        )?;
        launch(self.path())
    }
}

impl Drop for RecoveryFixture {
    fn drop(&mut self) {
        // Only this instance's exclusively created temporary home is removed.
        let _ = std::fs::remove_dir_all(&self.home);
    }
}
