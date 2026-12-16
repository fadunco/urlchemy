use std::{ffi::OsStr, io, path::Path, rc::Rc};
use urlchemy_app::{StartupFailure, StartupState};
use urlchemy_core::config;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeFixture {
    Linear,
    Scroll,
    Fixed,
    Branching,
    Review,
    CommonReview,
    Invalid,
    Missing,
}

impl NativeFixture {
    pub fn select(name: Option<&OsStr>) -> Result<Self, &'static str> {
        let Some(name) = name else {
            return Ok(Self::Linear);
        };
        match name.to_str() {
            Some("linear") => Ok(Self::Linear),
            Some("scroll") => Ok(Self::Scroll),
            Some("fixed") => Ok(Self::Fixed),
            Some("branching") => Ok(Self::Branching),
            Some("review") => Ok(Self::Review),
            Some("common-review") => Ok(Self::CommonReview),
            Some("invalid") => Ok(Self::Invalid),
            Some("missing") => Ok(Self::Missing),
            _ => Err(
                "Unknown native fixture. Use linear, scroll, fixed, branching, review, common-review, invalid, or missing.",
            ),
        }
    }

    /// Writes only to the caller-owned temporary fixture path.
    /// Expected configuration failures become diagnostic startup states.
    pub fn prepare(self, path: &Path) -> io::Result<StartupState> {
        if self == Self::Missing && path.try_exists()? {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "The missing-file fixture requires an absent configuration file.",
            ));
        }
        let parent = path.parent().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "The fixture path requires a parent directory.",
            )
        })?;
        std::fs::create_dir_all(parent)?;
        let source: Option<&[u8]> = match self {
            Self::Linear => Some(include_bytes!(
                "../../../../docs/superpowers/specs/yaml-url-contract/linear.yaml"
            )),
            Self::Scroll => Some(include_bytes!("../fixtures/native_scroll.yaml")),
            Self::Fixed => Some(include_bytes!(
                "../../../../docs/superpowers/specs/yaml-url-contract/fixed.yaml"
            )),
            Self::Branching => Some(include_bytes!(
                "../../../../docs/superpowers/specs/yaml-url-contract/branching.yaml"
            )),
            Self::Review => Some(include_bytes!("../fixtures/four_inputs.yaml")),
            Self::CommonReview => Some(include_bytes!("../fixtures/common_review.yaml")),
            Self::Invalid => Some(include_bytes!(
                "../../../../docs/superpowers/specs/yaml-url-contract/invalid-missing-continuation.yaml"
            )),
            Self::Missing => None,
        };
        if let Some(source) = source {
            std::fs::write(path, source)?;
        }
        Ok(match config::load_file(path) {
            Ok(catalog) => StartupState::Ready(Rc::new(catalog)),
            Err(diagnostics) => StartupState::Failed(StartupFailure::Configuration(diagnostics)),
        })
    }
}
