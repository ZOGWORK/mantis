//! Cross-platform user directories for Mantis.

use std::path::PathBuf;

fn non_empty_env(name: &str) -> Option<PathBuf> {
    std::env::var_os(name)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
}

/// The user's home directory (`HOME` on Unix, `USERPROFILE` or `HOME` on Windows).
pub fn user_home() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        non_empty_env("USERPROFILE").or_else(|| non_empty_env("HOME"))
    }
    #[cfg(not(windows))]
    {
        non_empty_env("HOME")
    }
}

/// Application data directory (`~/Library/Application Support/Mantis` on macOS,
/// `%LOCALAPPDATA%\Mantis` on Windows, `~/.local/share/Mantis` on Linux).
pub fn app_data_dir() -> PathBuf {
    #[cfg(target_os = "macos")]
    {
        user_home()
            .unwrap_or_else(std::env::temp_dir)
            .join("Library/Application Support/Mantis")
    }
    #[cfg(target_os = "windows")]
    {
        non_empty_env("LOCALAPPDATA")
            .or_else(|| user_home().map(|h| h.join("AppData/Local")))
            .unwrap_or_else(std::env::temp_dir)
            .join("Mantis")
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        non_empty_env("XDG_DATA_HOME")
            .or_else(|| user_home().map(|h| h.join(".local/share")))
            .unwrap_or_else(std::env::temp_dir)
            .join("Mantis")
    }
}

/// Cache directory (`~/Library/Caches/Mantis` on macOS, `%LOCALAPPDATA%\Mantis\Cache` on Windows).
pub fn cache_dir() -> PathBuf {
    #[cfg(target_os = "macos")]
    {
        user_home()
            .unwrap_or_else(std::env::temp_dir)
            .join("Library/Caches/Mantis")
    }
    #[cfg(target_os = "windows")]
    {
        app_data_dir().join("Cache")
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        non_empty_env("XDG_CACHE_HOME")
            .or_else(|| user_home().map(|h| h.join(".cache")))
            .unwrap_or_else(std::env::temp_dir)
            .join("Mantis")
    }
}

/// Configuration directory (`~/.config/mantis` on Unix, `%APPDATA%\mantis` on Windows).
pub fn config_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        non_empty_env("APPDATA")
            .or_else(|| user_home().map(|h| h.join("AppData/Roaming")))
            .map(|p| p.join("mantis"))
    }
    #[cfg(not(windows))]
    {
        user_home().map(|h| h.join(".config/mantis"))
    }
}

/// Default folder for user projects and exports (`~/Mantis`).
pub fn projects_home() -> PathBuf {
    user_home()
        .unwrap_or_else(std::env::temp_dir)
        .join("Mantis")
}
