//! XDG config file for the sinfonia MCP server (empty surface).
//!
//! Sinfonia is stateless and has no behaviour settings: there is
//! nothing to configure. The file exists so the estate XDG contract
//! holds uniformly — the server resolves
//! `$XDG_CONFIG_HOME/sinfonia/sinfonia.toml` (env-first, `~/.config`
//! fallback), strictly parses it when present, and refuses to start
//! on a malformed file or an unknown key, so a typo can never be
//! silently ignored. A missing file is not an error: defaults apply.
//! The seeded file documents this schema in comments and carries
//! zero active settings.

use std::path::PathBuf;

use serde::Deserialize;

/// The parsed config file. Zero fields by design (empty surface):
/// any key present in the file is unknown and refused.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileConfig {}

/// Resolve the config file path: `$XDG_CONFIG_HOME/sinfonia/
/// sinfonia.toml` when `XDG_CONFIG_HOME` is set and non-empty, else
/// `$HOME/.config/sinfonia/sinfonia.toml`. `None` when neither home
/// can be determined.
pub fn config_file_path() -> Option<PathBuf> {
    if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME").filter(|v| !v.is_empty()) {
        return Some(PathBuf::from(xdg).join("sinfonia").join("sinfonia.toml"));
    }
    let home = std::env::var_os("HOME").filter(|v| !v.is_empty())?;
    Some(
        PathBuf::from(home)
            .join(".config")
            .join("sinfonia")
            .join("sinfonia.toml"),
    )
}

/// Load the config file at its resolved path. Missing file =
/// defaults; present-but-malformed or unknown-key = error.
pub fn load() -> Result<FileConfig, String> {
    let Some(path) = config_file_path() else {
        return Err(
            "sinfonia: cannot determine config path (neither XDG_CONFIG_HOME nor HOME is set)"
                .to_string(),
        );
    };
    load_from(&path)
}

/// Load the config file at an explicit path (the testable core of
/// [`load`]).
pub fn load_from(path: &std::path::Path) -> Result<FileConfig, String> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(FileConfig::default()),
        Err(e) => {
            return Err(format!(
                "sinfonia: cannot read config {}: {e}",
                path.display()
            ))
        }
    };
    toml::from_str(&text).map_err(|e| format!("sinfonia: invalid config {}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str, contents: Option<&str>) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "sinfonia-config-test-{}-{name}.toml",
            std::process::id()
        ));
        match contents {
            Some(text) => std::fs::write(&path, text).expect("write scratch config"),
            None => {
                let _ = std::fs::remove_file(&path);
            }
        }
        path
    }

    #[test]
    fn missing_file_is_defaults() {
        let path = scratch("missing", None);
        assert!(load_from(&path).is_ok());
    }

    #[test]
    fn unknown_key_is_refused() {
        let path = scratch("unknown", Some("bogus = 1\n"));
        let err = load_from(&path).expect_err("unknown key must refuse");
        assert!(err.contains("bogus"), "error names the field: {err}");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn malformed_toml_is_refused() {
        let path = scratch("malformed", Some("this is = = not toml\n"));
        assert!(load_from(&path).is_err());
        let _ = std::fs::remove_file(&path);
    }
}
