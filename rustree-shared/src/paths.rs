use std::path::PathBuf;

/// Paths owned by RusTree. Credentials and game files are deliberately outside this crate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LauncherPaths {
    pub data_dir: PathBuf,
    pub versions_file: PathBuf,
}

impl LauncherPaths {
    pub fn discover() -> Self {
        let data_dir = if let Some(app_data) = std::env::var_os("APPDATA") {
            PathBuf::from(app_data).join("RusTree")
        } else if let Some(config_home) = std::env::var_os("XDG_CONFIG_HOME") {
            PathBuf::from(config_home).join("rustree")
        } else if let Some(home) = std::env::var_os("HOME") {
            PathBuf::from(home).join(".config").join("rustree")
        } else {
            std::env::current_dir()
                .unwrap_or_else(|_| std::env::temp_dir())
                .join(".rustree")
        };

        let versions_file = data_dir.join("versions.json");
        Self { data_dir, versions_file }
    }
}
