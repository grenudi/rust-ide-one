//! Starting Zed: its data folder with the composition's settings (written fresh at each start, with the font and
//! the sizes chosen), the host GPU's userspace made visible to nix's Vulkan loader, then Zed itself.
use anyhow::{Context, Result};
use serde::Deserialize;
use serde_json::{json, Value};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::scale::{Rule, Sizes};

/// What the flake declared for the launcher (one JSON file, given by RUST_IDE_ZED_CONFIG).
#[derive(Deserialize)]
pub struct Config {
    /// Zed's binary.
    pub zed: PathBuf,
    /// The composition's zed-settings.json: rust-analyzer's wrapper path and the settings of settings/zed.json.
    pub settings: PathBuf,
    /// The host GPU: its Vulkan driver manifest, its userspace folder, and the software fallback's manifest.
    pub host_icd: String,
    pub host_libs: PathBuf,
    pub software_icd: String,
    /// nix's libraries the host driver needs beside it (libglvnd, X11), as a library path.
    pub support_libs: String,
    pub scale: Rule,
    /// Font names the try-out knows -> the family Zed is given.
    pub fonts: std::collections::BTreeMap<String, String>,
}

impl Config {
    pub fn load(path: &Path) -> Result<Config> {
        let text = std::fs::read_to_string(path).with_context(|| format!("{}", path.display()))?;
        serde_json::from_str(&text).with_context(|| format!("{}", path.display()))
    }

    /// The family for a font name, or the name itself (any installed family may be asked for).
    pub fn family<'a>(&'a self, name: &'a str) -> &'a str {
        self.fonts.get(name).map(String::as_str).unwrap_or(name)
    }
}

/// Zed's settings: the composition's, with the sizes and, when chosen, the font family laid over them.
pub fn compose_settings(base: &str, sizes: &Sizes, family: Option<&str>) -> Result<String> {
    let mut settings: Value =
        serde_json::from_str(base).context("the composition's zed-settings")?;
    let object = settings
        .as_object_mut()
        .context("zed-settings is an object")?;
    object.insert("buffer_font_size".into(), json!(sizes.buffer));
    object.insert("ui_font_size".into(), json!(sizes.ui));
    if let Some(family) = family {
        object.insert("buffer_font_family".into(), json!(family));
    }
    Ok(serde_json::to_string_pretty(&settings)? + "\n")
}

/// Zed's data folder: ~/.local/share/rust-ide-one/zed (under XDG_DATA_HOME).
pub fn data_dir() -> Result<PathBuf> {
    let data = match std::env::var_os("XDG_DATA_HOME") {
        Some(d) if !d.is_empty() => PathBuf::from(d),
        _ => PathBuf::from(std::env::var_os("HOME").context("HOME")?).join(".local/share"),
    };
    Ok(data.join("rust-ide-one/zed"))
}

/// Writes settings.json (a new file renamed over the old one, so a running Zed never sees it half-written) and
/// makes the folder's gpu/ hold links to the host driver's userspace libraries: only links it made go, nothing else.
pub fn prepare(dir: &Path, config: &Config, settings: &str) -> Result<()> {
    std::fs::create_dir_all(dir.join("config"))?;
    let target = dir.join("config/settings.json");
    let staged = dir.join("config/settings.json.new");
    std::fs::write(&staged, settings)?;
    std::fs::rename(&staged, &target)?;
    let gpu = dir.join("gpu");
    std::fs::create_dir_all(&gpu)?;
    for old in std::fs::read_dir(&gpu)?.flatten() {
        if old.path().symlink_metadata()?.is_symlink() {
            std::fs::remove_file(old.path())?;
        }
    }
    let libs = std::fs::read_dir(&config.host_libs)
        .with_context(|| format!("the host GPU's libraries: {}", config.host_libs.display()))?;
    for lib in libs.flatten() {
        let name = lib.file_name().to_string_lossy().to_string();
        let wanted = (name.starts_with("libnvidia-")
            || name.starts_with("libGLX_nvidia.so")
            || name.starts_with("libEGL_nvidia.so"))
            && name.contains(".so");
        if wanted {
            std::os::unix::fs::symlink(lib.path(), gpu.join(&name))?;
        }
    }
    Ok(())
}

/// Replaces this process with Zed, on the host GPU (the software driver listed after it as the fallback).
pub fn exec_zed(dir: &Path, config: &Config, folder: Option<&Path>) -> std::io::Error {
    let mut library_path = format!("{}:{}", dir.join("gpu").display(), config.support_libs);
    if let Some(old) = std::env::var_os("LD_LIBRARY_PATH").filter(|v| !v.is_empty()) {
        library_path = format!("{library_path}:{}", old.to_string_lossy());
    }
    let mut command = Command::new(&config.zed);
    command
        .env(
            "VK_DRIVER_FILES",
            format!("{}:{}", config.host_icd, config.software_icd),
        )
        .env("LD_LIBRARY_PATH", library_path)
        .arg("--user-data-dir")
        .arg(dir);
    if let Some(folder) = folder {
        command.arg(folder);
    }
    command.exec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_and_family_are_laid_over_the_composition_settings() {
        let base = r#"{"auto_update":false,"lsp":{"rust-analyzer":{"binary":{"path":"/x"}}}}"#;
        let out = compose_settings(base, &Sizes { buffer: 17, ui: 18 }, Some("Iosevka"))
            .expect("composes");
        let v: Value = serde_json::from_str(&out).expect("JSON");
        assert_eq!(v["buffer_font_size"], 17);
        assert_eq!(v["ui_font_size"], 18);
        assert_eq!(v["buffer_font_family"], "Iosevka");
        assert_eq!(
            v["lsp"]["rust-analyzer"]["binary"]["path"], "/x",
            "the composition's settings stay"
        );
        let none = compose_settings(base, &Sizes { buffer: 16, ui: 17 }, None).expect("composes");
        assert!(
            !none.contains("buffer_font_family"),
            "no font chosen leaves Zed's own default"
        );
    }
}
