//! One launch's system-provided path inputs.
//!
//! Every installed path starts from a *system* location, never from the
//! executable or the process working directory. macOS continues to derive the
//! `Library` layout from `HOME`; Windows derives the per-user tree from
//! `LOCALAPPDATA`. Holding the inputs together lets every consumer see the same
//! launch decision instead of consulting the environment separately.

use std::env;
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

pub const APPLICATION_DIR: &str = "WTMedia";
pub const AGENT_COMPONENT_DIR: &str = "Agent";
pub const LOG_FALLBACK_DIR: &str = "wt-media-desktop-logs";

/// The platform whose installed layout this launch uses.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Platform {
    Windows,
    Darwin,
    Unix,
}

/// The system inputs one launch resolves once.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SystemPaths {
    pub platform: Platform,
    pub home: Option<PathBuf>,
    pub local_app_data: Option<PathBuf>,
    pub temp_dir: PathBuf,
}

/// Why a system path could not be resolved.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SystemPathError {
    NoHome,
    NoLocalAppData,
}

impl fmt::Display for SystemPathError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoHome => {
                write!(
                    f,
                    "HOME is not set, so the installed layout has no directory"
                )
            }
            Self::NoLocalAppData => write!(
                f,
                "LOCALAPPDATA is not set, so the Windows user layout has no directory"
            ),
        }
    }
}

impl std::error::Error for SystemPathError {}

static SYSTEM_PATHS: OnceLock<SystemPaths> = OnceLock::new();

impl SystemPaths {
    pub fn from_parts(
        platform: Platform,
        home: Option<PathBuf>,
        local_app_data: Option<PathBuf>,
        temp_dir: PathBuf,
    ) -> Self {
        Self {
            platform,
            home,
            local_app_data,
            temp_dir,
        }
    }

    /// The directory from which this platform's installed layout is built.
    pub fn production_base(&self) -> Result<&Path, SystemPathError> {
        match self.platform {
            Platform::Windows => self
                .local_app_data
                .as_deref()
                .ok_or(SystemPathError::NoLocalAppData),
            Platform::Darwin | Platform::Unix => {
                self.home.as_deref().ok_or(SystemPathError::NoHome)
            }
        }
    }

    /// The Agent's installed data root for the same platform.
    pub fn agent_default_data_dir(&self) -> Result<PathBuf, SystemPathError> {
        let base = self.production_base()?;
        Ok(match self.platform {
            Platform::Windows => base.join(APPLICATION_DIR).join(AGENT_COMPONENT_DIR),
            Platform::Darwin | Platform::Unix => base
                .join("Library")
                .join("Application Support")
                .join(APPLICATION_DIR)
                .join(AGENT_COMPONENT_DIR),
        })
    }

    /// The only fallback when the normal system root cannot be resolved.
    pub fn log_fallback(&self) -> PathBuf {
        self.temp_dir.join(LOG_FALLBACK_DIR)
    }

    /// Read the launch environment once. Tests should use `from_parts` instead.
    pub fn from_current_env() -> Self {
        Self::from_parts(
            Self::current_platform(),
            env::var_os("HOME").map(PathBuf::from),
            env::var_os("LOCALAPPDATA").map(PathBuf::from),
            env::temp_dir(),
        )
    }

    /// Install the launch value and return it. Later calls get the same value.
    pub fn init_from_env() -> Self {
        let paths = Self::from_current_env();
        let _ = SYSTEM_PATHS.set(paths.clone());
        paths
    }

    /// The value initialized at startup, or a best-effort value before that.
    pub fn current() -> Self {
        SYSTEM_PATHS
            .get()
            .cloned()
            .unwrap_or_else(Self::from_current_env)
    }

    pub const fn current_platform() -> Platform {
        if cfg!(target_os = "windows") {
            Platform::Windows
        } else if cfg!(target_os = "macos") {
            Platform::Darwin
        } else {
            Platform::Unix
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(platform: Platform, home: Option<&str>, local: Option<&str>) -> SystemPaths {
        SystemPaths::from_parts(
            platform,
            home.map(PathBuf::from),
            local.map(PathBuf::from),
            PathBuf::from("/tmp"),
        )
    }

    #[test]
    fn windows_production_base_is_local_app_data() {
        let paths = paths(Platform::Windows, Some("/home"), Some("/local"));
        let got = paths.production_base().expect("local app data");
        assert_eq!(got, Path::new("/local"));
    }

    #[test]
    fn macos_production_base_is_home() {
        let paths = paths(Platform::Darwin, Some("/home"), Some("/local"));
        let got = paths.production_base().expect("home");
        assert_eq!(got, Path::new("/home"));
    }

    #[test]
    fn missing_windows_local_app_data_is_an_error() {
        assert_eq!(
            paths(Platform::Windows, Some("/home"), None).production_base(),
            Err(SystemPathError::NoLocalAppData)
        );
    }

    #[test]
    fn missing_macos_home_is_an_error() {
        assert_eq!(
            paths(Platform::Darwin, None, Some("/local")).production_base(),
            Err(SystemPathError::NoHome)
        );
    }

    #[test]
    fn windows_agent_default_is_under_wt_media() {
        let got = paths(Platform::Windows, Some("/home"), Some("/local"))
            .agent_default_data_dir()
            .expect("agent default");
        assert_eq!(got, PathBuf::from("/local/WTMedia/Agent"));
    }

    #[test]
    fn macos_agent_default_keeps_the_library_layout() {
        let got = paths(Platform::Darwin, Some("/home"), Some("/local"))
            .agent_default_data_dir()
            .expect("agent default");
        assert_eq!(
            got,
            PathBuf::from("/home/Library/Application Support/WTMedia/Agent")
        );
    }

    #[test]
    fn log_fallback_is_an_explicit_temporary_tree() {
        assert_eq!(
            paths(Platform::Windows, None, None).log_fallback(),
            PathBuf::from("/tmp/wt-media-desktop-logs")
        );
    }

}
