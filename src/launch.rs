//! Starting Zed: its data folder with the composition's settings (written fresh at each start, with the font and
//! the sizes chosen), for the nix install the host GPU's userspace made visible to
//! nix's Vulkan loader (the package needs none: Arch's zed uses the system's), then Zed itself.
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
    /// The nix install's GPU workaround, as the flake declares it. The Arch package declares none: Arch's zed uses the
    /// system's Vulkan loader. Goes with the flake (backlog rust-ide-retire-nix-install).
    #[serde(flatten)]
    pub nix_gpu: Option<NixGpu>,
    /// sqlite3, to record a trusted folder in Zed's database.
    pub sqlite3: PathBuf,
    pub scale: Rule,
    /// The desktop side: the class of Zed's windows and the adapter each desktop has.
    pub desktop: crate::desktop::Declared,
    /// Font names the try-out knows -> the family Zed is given.
    pub fonts: std::collections::BTreeMap<String, String>,
}

/// The keys of the GPU workaround, as the flake writes them.
const NIX_GPU_KEYS: [&str; 4] = ["host_icd", "host_libs", "software_icd", "support_libs"];

/// The host GPU as the flake declares it: its Vulkan driver manifest, its userspace folder, the software fallback's
/// manifest, and nix's libraries the host driver needs beside it (libglvnd, X11), as a library path.
#[derive(Deserialize)]
pub struct NixGpu {
    pub host_icd: String,
    pub host_libs: PathBuf,
    pub software_icd: String,
    pub support_libs: String,
}

impl Config {
    pub fn load(path: &Path) -> Result<Config> {
        let text = std::fs::read_to_string(path).with_context(|| format!("{}", path.display()))?;
        Config::parse(&text).with_context(|| format!("{}", path.display()))
    }

    /// The declaration from its text. The GPU workaround is all four keys or none: a partial set (a typo in the flake)
    /// is refused, never read as no workaround (serde's flatten of an Option would read it as None).
    pub fn parse(text: &str) -> Result<Config> {
        let config: Config = serde_json::from_str(text)?;
        let raw: Value = serde_json::from_str(text)?;
        let given = NIX_GPU_KEYS
            .iter()
            .filter(|k| raw.get(**k).is_some())
            .count();
        if config.nix_gpu.is_none() && given > 0 {
            anyhow::bail!("the GPU workaround is declared in part: all of {NIX_GPU_KEYS:?} or none, each of its type");
        }
        Ok(config)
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
pub fn compose_settings(base: &str, sizes: &Sizes, families: &Families) -> Result<Value> {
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
    Ok(settings)
}

/// Zed's data folder: ~/.local/share/rust-ide-one/zed (under XDG_DATA_HOME).
pub fn data_dir() -> Result<PathBuf> {
    let data = match std::env::var_os("XDG_DATA_HOME") {
        Some(d) if !d.is_empty() => PathBuf::from(d),
        _ => PathBuf::from(std::env::var_os("HOME").context("HOME")?).join(".local/share"),
    };
    Ok(data.join("rust-ide-one/zed"))
}

/// The author's settings file: Zed's own, in the data folder.
pub fn settings_file(dir: &Path) -> PathBuf {
    dir.join("config/settings.json")
}

/// The author's file as it is now (empty when Zed has not written one yet).
pub fn read_settings(dir: &Path) -> Result<String> {
    let path = settings_file(dir);
    match std::fs::read_to_string(&path) {
        Ok(text) => Ok(text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(e).with_context(|| format!("{}", path.display())),
    }
}

/// The composition's layer: Zed reads it below the author's settings.json (global_settings.json, beside it).
pub fn global_file(dir: &Path) -> PathBuf {
    dir.join("config/global_settings.json")
}

/// Writes the composition's settings as Zed's global layer (a new file renamed over the old one, so a running Zed never
/// sees it half-written), never touching the author's settings.json - except once, when the layer is new: the old way
/// wrote every declared key into his file, and those copies would shadow the layer for good, so they are taken out
/// (`author_settings::migrate`). For the nix install, also makes the folder's gpu/ hold links to the host driver's userspace libraries: only
/// links it made go, nothing else. Returns the keys the move took out of his file.
pub fn prepare(dir: &Path, config: &Config, declared: &Value) -> Result<Vec<(String, Value)>> {
    std::fs::create_dir_all(dir.join("config"))?;
    // The move comes first and the layer's file last: that file is what says the move is done, so a failure in between
    // (his file not JSON, a write that fails) is met again at the next start, never lost.
    let mut moved = Vec::new();
    let his = read_settings(dir)?;
    let linked = settings_file(dir)
        .symlink_metadata()
        .is_ok_and(|m| m.file_type().is_symlink());
    if !global_file(dir).exists() && !his.trim().is_empty() {
        if linked {
            eprintln!("rust-ide-zed: {} is a link: left as it is; copies of the composition's settings in it shadow the layer until you take them out (`--settings` lists them)", settings_file(dir).display());
        } else {
            let (text, removed) = crate::author_settings::migrate(&his, declared)
                .with_context(|| format!("{}", settings_file(dir).display()))?;
            if !removed.is_empty() {
                let staged = dir.join("config/settings.json.new");
                std::fs::write(&staged, text)?;
                std::fs::rename(&staged, settings_file(dir))?;
            }
            moved = removed;
        }
    }
    let staged = dir.join("config/global_settings.json.new");
    std::fs::write(&staged, crate::author_settings::global_file_text(declared)?)?;
    std::fs::rename(&staged, global_file(dir))?;
    let Some(nix_gpu) = &config.nix_gpu else {
        return Ok(moved);
    };
    let gpu = dir.join("gpu");
    std::fs::create_dir_all(&gpu)?;
    for old in std::fs::read_dir(&gpu)?.flatten() {
        if old.path().symlink_metadata()?.is_symlink() {
            std::fs::remove_file(old.path())?;
        }
    }
    let libs = std::fs::read_dir(&nix_gpu.host_libs)
        .with_context(|| format!("the host GPU's libraries: {}", nix_gpu.host_libs.display()))?;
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
    Ok(moved)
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
    let mut command = Command::new(&config.zed);
    if let Some(gpu) = &config.nix_gpu {
        let mut library_path = format!("{}:{}", dir.join("gpu").display(), gpu.support_libs);
        if let Some(old) = std::env::var_os("LD_LIBRARY_PATH").filter(|v| !v.is_empty()) {
            library_path = format!("{library_path}:{}", old.to_string_lossy());
        }
        command
            .env(
                "VK_DRIVER_FILES",
                format!("{}:{}", gpu.host_icd, gpu.software_icd),
            )
            .env("LD_LIBRARY_PATH", library_path);
    }
    command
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
        let v = out;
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
        let a = aile;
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
            !none.to_string().contains("font_family"),
            "no font asked leaves the composition's own settings"
        );
    }
}

#[cfg(test)]
mod declaration {
    use super::*;

    /// A declaration as rust-ide-compose writes it (the package's: no GPU keys), with `extra` laid over it.
    fn declared(extra: Value) -> String {
        let settings = Path::new(env!("CARGO_MANIFEST_DIR")).join("settings");
        let read = |name: &str| -> Value {
            serde_json::from_str(&std::fs::read_to_string(settings.join(name)).expect(name))
                .expect(name)
        };
        let mut config = json!({
            "zed": "/usr/bin/zeditor", "settings": "/usr/lib/rust-ide-one/zed-settings.json", "sqlite3": "/usr/bin/sqlite3",
            "scale": read("scale.json"), "desktop": read("desktop.json"), "fonts": {"iosevka": "Iosevka"},
        });
        for (key, value) in extra.as_object().expect("an object") {
            config[key] = value.clone();
        }
        config.to_string()
    }

    #[test]
    fn the_package_declares_no_gpu_workaround() {
        assert!(Config::parse(&declared(json!({})))
            .expect("parses")
            .nix_gpu
            .is_none());
    }

    #[test]
    fn the_flake_declares_all_four_keys() {
        // the keys flake.nix writes into rust-ide-zed.json
        let gpu = json!({"host_icd": "/usr/share/vulkan/icd.d/nvidia_icd.json", "host_libs": "/usr/lib",
                         "software_icd": "/nix/store/x-mesa/lvp.json", "support_libs": "/nix/store/x-libglvnd/lib"});
        let config = Config::parse(&declared(gpu)).expect("parses");
        assert_eq!(
            config.nix_gpu.expect("the workaround").host_libs,
            Path::new("/usr/lib")
        );
    }

    #[test]
    fn a_partial_or_mistyped_workaround_is_refused() {
        assert!(Config::parse(&declared(json!({"host_icd": "/x.json"}))).is_err());
        let mistyped =
            json!({"host_icd": "a", "host_libs": 5, "software_icd": "b", "support_libs": "c"});
        assert!(Config::parse(&declared(mistyped)).is_err());
    }
}
