//! Shared, bounded RON loading for game data stored with the application assets.
use serde::de::DeserializeOwned;
use std::path::{Component, Path};

/// Load a RON document from `assets/data`.
///
/// Only normal relative path components are accepted, so callers cannot escape
/// the data directory. Reads use the same bounded and symlink-aware helper as
/// the save/settings code.
pub fn load_ron<T: DeserializeOwned>(file: &str) -> Result<T, String> {
    let relative = Path::new(file);
    if relative.as_os_str().is_empty()
        || relative.components().any(|part| !matches!(part, Component::Normal(_)))
    {
        return Err(format!("Nieprawidłowa ścieżka danych: {file}"));
    }

    let path = crate::paths::assets().join("data").join(relative);
    let source = crate::paths::read_config(&path)
        .map_err(|error| format!("{}: {error}", path.display()))?;
    ron::from_str(&source).map_err(|error| format!("{}: {error}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loader_rejects_paths_outside_data_directory() {
        assert!(load_ron::<()>("../controls.ron").is_err());
        assert!(load_ron::<()>("").is_err());
        assert!(load_ron::<()>("nested/../../escape.ron").is_err());
    }
}
