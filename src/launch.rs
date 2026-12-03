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
    /// sqlite3, to record a trusted folder in Zed's database.
    pub sqlite3: PathBuf,
    pub scale: Rule,
    /// The desktop side: the class of Zed's windows and the adapter each desktop has.
    pub desktop: crate::desktop::Declared,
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

/// The families a run asks for: `code` is the code text and the terminal, `ui` the interface; a code family alone
/// is the interface's too, so one choice makes the whole editor follow it.
pub struct Families<'a> {
    pub code: Option<&'a str>,
    pub ui: Option<&'a str>,
}

/// Zed's settings: the composition's, with the sizes and, when chosen, the font families laid over them.
pub fn compose_settings(base: &str, sizes: &Sizes, families: &Families) -> Result<String> {
    let mut settings: Value =
        serde_json::from_str(base).context("the composition's zed-settings")?;
    let object = settings
        .as_object_mut()
        .context("zed-settings is an object")?;
    object.insert("buffer_font_size".into(), json!(sizes.buffer));
    object.insert("ui_font_size".into(), json!(sizes.ui));
    if let Some(code) = families.code {
        object.insert("buffer_font_family".into(), json!(code));
        let terminal = object.entry("terminal").or_insert_with(|| json!({}));
        terminal
            .as_object_mut()
            .context("terminal is an object")?
            .insert("font_family".into(), json!(code));
    }
    if let Some(ui) = families.ui.or(families.code) {
        object.insert("ui_font_family".into(), json!(ui));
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
/// `new_window`: a window of its own (Zed's `--new`), never the folder added to a window that is open - the window of a run
/// is then its own, and the one the author works in is left as it is.
pub fn exec_zed(
    dir: &Path,
    config: &Config,
    folder: Option<&Path>,
    new_window: bool,
) -> std::io::Error {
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
        .args(zed_arguments(dir, folder, new_window))
        // Zed's command reads its standard input when that is a pipe (it opens what it reads as a buffer): an agent's
        // launch, with a pipe there, would wait for an end that never comes. It is given none.
        .stdin(std::process::Stdio::null());
    command.exec()
}

/// What Zed is given: its data folder, then (for a run's window) `--new`, then what to open.
pub fn zed_arguments(
    dir: &Path,
    folder: Option<&Path>,
    new_window: bool,
) -> Vec<std::ffi::OsString> {
    let mut arguments = vec!["--user-data-dir".into(), dir.into()];
    if new_window {
        arguments.push("--new".into());
    }
    arguments.extend(folder.map(Into::into));
    arguments
}

/// Zed's databases under its data folder: every release channel's db.sqlite (not the global one) that has the
/// trusted_worktrees table.
fn zed_databases(sqlite3: &Path, data: &Path) -> Result<Vec<PathBuf>> {
    let dbs = data.join("db");
    let entries = std::fs::read_dir(&dbs).with_context(|| {
        format!(
            "Zed has not been started yet ({} is missing): its first start shows the trust popup",
            dbs.display()
        )
    })?;
    let mut found = Vec::new();
    for entry in entries.flatten() {
        let db = entry.path().join("db.sqlite");
        if entry.file_name() == "0-global" || !db.exists() {
            continue;
        }
        let tables = Command::new(sqlite3)
            .arg(&db)
            .arg("SELECT name FROM sqlite_master WHERE name = 'trusted_worktrees';")
            .output()
            .context("sqlite3")?;
        if String::from_utf8_lossy(&tables.stdout).trim() == "trusted_worktrees" {
            found.push(db);
        }
    }
    anyhow::ensure!(
        !found.is_empty(),
        "no Zed database with a trusted_worktrees table under {}: start Zed once",
        dbs.display()
    );
    Ok(found)
}

/// A text as an SQL literal.
fn sql_text(text: &str) -> String {
    format!("'{}'", text.replace('\'', "''"))
}

/// WORKAROUND(rust-ide-zed-trust-upstream): Zed offers no supported way to trust a path from outside (no flag, no setting but
/// trust-all); this writes the row its own Trust button writes (crates/project/src/trusted_worktrees.rs, Zed 1.30.2), which
/// depends on its internal schema and is read only when Zed starts. It ends when Zed offers a way.
///
/// Records exactly the path Zed will open - a folder, or a single file (Zed makes a file its own worktree, named by the
/// file, and asks about it as such: "Trust all single files") - as trusted in Zed's own database: the row Zed writes when
/// the author clicks Trust, so that no popup waits for an agent. Only that path, never its parents, never all folders or
/// all single files; a path already recorded is not recorded twice; waits up to 5 s for a running Zed's write lock. Returns the folder's
/// canonical path: the one to open, so that what is trusted is what Zed is given.
pub fn trust(sqlite3: &Path, data: &Path, folder: &Path) -> Result<PathBuf> {
    let folder = folder
        .canonicalize()
        .with_context(|| format!("{}", folder.display()))?;
    let text = folder
        .to_str()
        .with_context(|| format!("{} is not UTF-8", folder.display()))?;
    let path = sql_text(text);
    let sql = format!(
        "INSERT INTO trusted_worktrees (absolute_path) SELECT {path} WHERE NOT EXISTS (SELECT 1 FROM trusted_worktrees WHERE absolute_path = {path} AND connection_kind IS NULL);"
    );
    for db in zed_databases(sqlite3, data)? {
        let out = Command::new(sqlite3)
            .arg("-cmd")
            .arg(".timeout 5000")
            .arg(&db)
            .arg(&sql)
            .output()
            .context("sqlite3")?;
        anyhow::ensure!(
            out.status.success(),
            "sqlite3 on {}: {}",
            db.display(),
            String::from_utf8_lossy(&out.stderr)
        );
    }
    Ok(folder)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_runs_window_is_a_new_one_and_the_authors_opening_is_as_zed_does_it() {
        let (dir, folder) = (Path::new("/d"), Path::new("/p"));
        assert_eq!(
            zed_arguments(dir, Some(folder), true),
            ["--user-data-dir", "/d", "--new", "/p"]
        );
        assert_eq!(
            zed_arguments(dir, Some(folder), false),
            ["--user-data-dir", "/d", "/p"]
        );
        assert_eq!(zed_arguments(dir, None, false), ["--user-data-dir", "/d"]);
    }

    #[test]
    fn sizes_and_family_are_laid_over_the_composition_settings() {
        let base = r#"{"auto_update":false,"lsp":{"rust-analyzer":{"binary":{"path":"/x"}}}}"#;
        let out = compose_settings(
            base,
            &Sizes { buffer: 17, ui: 18 },
            &Families {
                code: Some("Iosevka"),
                ui: None,
            },
        )
        .expect("composes");
        let v: Value = serde_json::from_str(&out).expect("JSON");
        assert_eq!(v["buffer_font_size"], 17);
        assert_eq!(v["ui_font_size"], 18);
        assert_eq!(v["buffer_font_family"], "Iosevka");
        assert_eq!(
            v["terminal"]["font_family"], "Iosevka",
            "the terminal follows the code font"
        );
        assert_eq!(
            v["ui_font_family"], "Iosevka",
            "a code font alone is the interface's too"
        );
        let aile = compose_settings(
            base,
            &Sizes { buffer: 17, ui: 18 },
            &Families {
                code: Some("Iosevka"),
                ui: Some("Iosevka Aile"),
            },
        )
        .expect("composes");
        let a: Value = serde_json::from_str(&aile).expect("JSON");
        assert_eq!(a["ui_font_family"], "Iosevka Aile");
        assert_eq!(a["buffer_font_family"], "Iosevka");
        assert_eq!(
            v["lsp"]["rust-analyzer"]["binary"]["path"], "/x",
            "the composition's settings stay"
        );
        let none = compose_settings(
            base,
            &Sizes { buffer: 16, ui: 17 },
            &Families {
                code: None,
                ui: None,
            },
        )
        .expect("composes");
        assert!(
            !none.contains("font_family"),
            "no font asked leaves the composition's own settings"
        );
    }
}
