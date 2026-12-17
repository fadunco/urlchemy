#![forbid(unsafe_code)]

#[cfg(target_os = "macos")]
#[path = "support/recovery_fixture.rs"]
mod recovery_fixture;

#[cfg(target_os = "macos")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use recovery_fixture::{RecoveryFixture, RecoveryMode, wait_for_success};
    use std::process::Command;

    let args = std::env::args_os().skip(1).collect::<Vec<_>>();
    match RecoveryMode::parse(&args)? {
        RecoveryMode::Parent => {
            let fixture = RecoveryFixture::create()?;
            let executable = std::env::current_exe()?;
            let mut phase = 0;
            fixture.run(|path| {
                phase += 1;
                if phase == 1 {
                    eprintln!("Phase 1/2: inspect the configuration diagnostic. Quit with Command+Q to correct the temporary file and restart.");
                } else {
                    eprintln!("Phase 2/2: inspect the valid catalog at the same path. Test navigation without completing a URL. Quit with Command+Q.");
                }
                wait_for_success(
                    Command::new(&executable)
                        .arg("--recovery-child")
                        .arg(path),
                )
            })?;
            eprintln!(
                "Both application processes exited. Visible results require maintainer confirmation."
            );
        }
        RecoveryMode::Child(path) => native::run(path),
    }
    Ok(())
}

#[cfg(target_os = "macos")]
mod native {
    use gpui_kit::{App, Bounds, Pixels, Task};
    use std::{path::PathBuf, rc::Rc};
    use urlchemy_app::{
        AppShell, DesktopError, DesktopServices, OpenLauncher, RegisteredHotkey, StartupState,
        native::MacDesktopServices,
    };
    use urlchemy_core::{ResolvedUrl, Shortcut};

    struct RecoveryDesktop {
        path: PathBuf,
        desktop: MacDesktopServices,
    }

    impl DesktopServices for RecoveryDesktop {
        fn configuration_path(&self) -> Result<PathBuf, DesktopError> {
            Ok(self.path.clone())
        }
        fn register_invocation(
            &self,
            shortcut: &Shortcut,
        ) -> Result<RegisteredHotkey, DesktopError> {
            self.desktop.register_invocation(shortcut)
        }
        fn open_url(&self, url: &ResolvedUrl, cx: &App) -> Task<Result<(), DesktopError>> {
            self.desktop.open_url(url, cx)
        }
        fn remember_frontmost(&self, invocation: u64) {
            self.desktop.remember_frontmost(invocation);
        }
        fn restore_frontmost(&self, invocation: u64) {
            self.desktop.restore_frontmost(invocation);
        }
        fn discard_frontmost(&self, invocation: u64) {
            self.desktop.discard_frontmost(invocation);
        }
        fn is_launcher_frontmost(&self) -> bool {
            self.desktop.is_launcher_frontmost()
        }
        fn work_area(&self, cx: &App) -> Result<Bounds<Pixels>, DesktopError> {
            self.desktop.work_area(cx)
        }
        fn shutdown(&self) {
            self.desktop.shutdown();
        }
    }

    pub fn run(path: PathBuf) {
        let application = gpui_kit::application().with_assets(gpui_kit::assets::Assets);
        application.on_reopen(|cx| cx.dispatch_action(&OpenLauncher));
        application.run(move |cx| {
            gpui_kit::init(cx);
            AppShell::install(
                StartupState::Loading,
                Rc::new(RecoveryDesktop {
                    path,
                    desktop: MacDesktopServices::new(),
                }),
                cx,
            );
        });
    }
}

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("Native recovery requires macOS.");
}
