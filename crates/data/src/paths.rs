use std::path::{Path, PathBuf};

/// Where GimFerro keeps its database, backups, covers and settings.
///
/// Resolution order: an explicit root, the `GIMFERROR_HOME` environment
/// variable, a `data` folder next to the executable (portable mode), then
/// `%LOCALAPPDATA%\GimFerro`.
#[derive(Debug, Clone)]
pub struct DataPaths {
    root: PathBuf,
}

impl DataPaths {
    pub const DATABASE_FILE: &'static str = "gimferro.db";

    pub fn from_root(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// Resolve the active data root for this process.
    pub fn resolve() -> Self {
        if let Some(root) = std::env::var_os("GIMFERROR_HOME").filter(|v| !v.is_empty()) {
            return Self::from_root(PathBuf::from(root));
        }

        if let Some(portable) = portable_root() {
            return Self::from_root(portable);
        }

        let local = std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        Self::from_root(local.join("GimFerro"))
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn database(&self) -> PathBuf {
        self.root.join(Self::DATABASE_FILE)
    }

    pub fn backups_dir(&self) -> PathBuf {
        self.root.join("backups")
    }

    pub fn covers_dir(&self) -> PathBuf {
        self.root.join("covers")
    }

    pub fn screenshots_dir(&self) -> PathBuf {
        self.root.join("screenshots")
    }

    pub fn settings_file(&self) -> PathBuf {
        self.root.join("settings.json")
    }

    pub fn log_file(&self) -> PathBuf {
        self.root.join("gimferro.log")
    }

    pub fn ensure_dirs(&self) -> std::io::Result<()> {
        std::fs::create_dir_all(&self.root)?;
        std::fs::create_dir_all(self.backups_dir())?;
        Ok(())
    }
}

fn portable_root() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?.join("data");
    dir.is_dir().then_some(dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_hang_off_the_root() {
        let paths = DataPaths::from_root("C:/tmp/gimferro-test");
        assert!(paths.database().ends_with("gimferro.db"));
        assert!(paths.backups_dir().ends_with("backups"));
        assert!(paths.settings_file().ends_with("settings.json"));
    }
}
