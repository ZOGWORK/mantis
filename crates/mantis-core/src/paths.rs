//! Cross-platform user directories for Mantis.

use std::path::PathBuf;

/// The user's home directory (`HOME` on Unix, `USERPROFILE` or `HOME` on Windows).
pub fn user_home() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        std::env::var_os("USERPROFILE")
            .or_else(|| std::env::var_os("HOME"))
            .map(PathBuf::from)
    }
    #[cfg(not(windows))]
    {
        std::env::var_os("HOME").map(PathBuf::from)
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
        std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .or_else(|| user_home().map(|h| h.join("AppData/Local")))
            .unwrap_or_else(std::env::temp_dir)
            .join("Mantis")
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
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
        std::env::var_os("XDG_CACHE_HOME")
            .map(PathBuf::from)
            .or_else(|| user_home().map(|h| h.join(".cache")))
            .unwrap_or_else(std::env::temp_dir)
            .join("Mantis")
    }
}

/// Configuration directory (`~/.config/mantis` on Unix, `%APPDATA%\mantis` on Windows).
pub fn config_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        std::env::var_os("APPDATA")
            .map(PathBuf::from)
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
