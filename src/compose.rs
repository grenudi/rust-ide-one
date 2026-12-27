//! The composition's installed files, composed from this repository's settings/ for a package (decision
//! 2026-12-07-rust-ide-one-is-an-arch-package), composed once at the
//! package's build into the place the package installs (`root`, /usr/lib/rust-ide-one), naming the system's programs in
//! `bin` (/usr/bin) - Arch's zed, rust-analyzer and servers, and the pieces of ours. Its shape:
//! `bin/` (each server's wrapper, the analyzer and the bridge), `zed-settings.json`, and the launcher's and the front's
//! declarations, so every client starts a server the same way and the proofs ask one place.
use anyhow::{Context, Result};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::languages::Table;

/// Where the composition is installed and where the system's programs are.
pub struct Places {
    /// The installed place the files name (/usr/lib/rust-ide-one).
    pub root: PathBuf,
    /// The system's programs (/usr/bin).
    pub bin: PathBuf,
}

/// A declaration the package installed, when this program was built for one: the PKGBUILD builds with
/// RUST_IDE_ONE_ROOT set to the installed place, so the installed programs need no environment of their own. None for a
/// build without it (the proofs', which give each file by its environment variable).
pub fn built_for(file: &str) -> Option<PathBuf> {
    option_env!("RUST_IDE_ONE_ROOT")
        .filter(|root| !root.is_empty())
        .map(|root| Path::new(root).join(file))
}

/// The table's binary that is ours, the wrapper of rust-analyzer composed into `root/bin`, not a program of the system.
const ANALYZER_WRAPPER: &str = "rust-ide-analyzer";

/// The wrapper agents' servers run instead: the same settings with rust-analyzer-agents.toml laid over them.
const AGENTS_ANALYZER_WRAPPER: &str = "rust-ide-analyzer-agents";

/// One settings text laid over another: a table merges, any other value of `over` replaces.
pub fn overlaid(base: &str, over: &str) -> Result<String> {
    fn lay(base: &mut toml::Table, over: toml::Table) {
        for (key, value) in over {
            match (base.get_mut(&key), value) {
                (Some(toml::Value::Table(inner)), toml::Value::Table(more)) => lay(inner, more),
                (_, value) => {
                    base.insert(key, value);
                }
            }
        }
    }
    let mut merged: toml::Table = base.parse().context("rust-analyzer.toml")?;
    lay(
        &mut merged,
        over.parse().context("rust-analyzer-agents.toml")?,
    );
    Ok(toml::to_string(&merged)?)
}

/// The fonts the try-out knows (FEATURES.md) -> the family Zed is given; the packages are the PKGBUILD's depends.
const FONTS: [(&str, &str); 4] = [
    ("lilex", "Lilex"),
    ("iosevka", "Iosevka"),
    ("iosevka-aile", "Iosevka Aile"),
    ("jetbrains-mono", "JetBrains Mono"),
];

/// One composed file: its path under the installed place, its text, and whether it is a program.
pub struct File {
    pub path: PathBuf,
    pub text: String,
    pub program: bool,
}

/// Every file of the composition, from the settings folder of a checkout.
pub fn compose(settings: &Path, places: &Places) -> Result<Vec<File>> {
    let read = |name: &str| {
        std::fs::read_to_string(settings.join(name))
            .with_context(|| format!("{}", settings.join(name).display()))
    };
    let table: Table = serde_json::from_str(&read("languages.json")?).context("languages.json")?;
    let zed_base: Value = serde_json::from_str(&read("zed.json")?).context("zed.json")?;
    let scale: Value = serde_json::from_str(&read("scale.json")?).context("scale.json")?;
    let desktop: Value = serde_json::from_str(&read("desktop.json")?).context("desktop.json")?;
    let root = &places.root;
    let analyzer = root.join("bin").join(ANALYZER_WRAPPER);
    let agents_analyzer = root.join("bin").join(AGENTS_ANALYZER_WRAPPER);
    let bridge_program = places.bin.join("mcp-language-server");

    let mut files = vec![
        File {
            path: "config/rust-analyzer/rust-analyzer.toml".into(),
            text: read("rust-analyzer.toml")?,
            program: false,
        },
        // rust-analyzer reading the one settings file; XDG_CONFIG_HOME also reaches what it spawns (cargo, rustc)
        // (backlog rust-ide-effective-config).
        program(
            ANALYZER_WRAPPER,
            &format!(
                "XDG_CONFIG_HOME={} exec {} \"$@\"",
                path_word(&root.join("config"))?,
                path_word(&places.bin.join("rust-analyzer"))?
            ),
        ),
        // the same, with what differs for agents laid over it
        File {
            path: "config-agents/rust-analyzer/rust-analyzer.toml".into(),
            text: overlaid(
                &read("rust-analyzer.toml")?,
                &read("rust-analyzer-agents.toml")?,
            )?,
            program: false,
        },
        program(
            AGENTS_ANALYZER_WRAPPER,
            &format!(
                "CARGO={} XDG_CONFIG_HOME={} exec {} \"$@\"",
                path_word(&root.join("bin/rust-ide-cargo"))?,
                path_word(&root.join("config-agents"))?,
                path_word(&places.bin.join("rust-analyzer"))?
            ),
        ),
        program(
            "rust-ide-bridge",
            &format!(
                "exec {} --lsp {} \"$@\"",
                path_word(&bridge_program)?,
                path_word(&agents_analyzer)?
            ),
        ),
    ];

    let mut wrappers = BTreeMap::new();
    for (name, server) in &table.servers {
        let target = if server.binary == ANALYZER_WRAPPER {
            // these wrappers are the front's and the broker's: agents'
            agents_analyzer.clone()
        } else {
            places.bin.join(&server.binary)
        };
        // A server's `needs` (shellcheck for bash) are depends of the package, in
        // /usr/bin, which every PATH holds.
        let mut line = format!("exec {}", path_word(&target)?);
        for arg in &server.args {
            line.push(' ');
            line.push_str(&quote(arg));
        }
        line.push_str(" \"$@\"");
        let wrapper = format!("rust-ide-ls-{name}");
        wrappers.insert(name.clone(), root.join("bin").join(&wrapper));
        files.push(program(&wrapper, &line));
    }
    let lints: BTreeMap<_, _> = table
        .lints
        .iter()
        .map(|(name, lint)| (name.clone(), places.bin.join(&lint.binary)))
        .collect();
    files.push(json_file(
        "rust-ide-front.json",
        &json!({ "mcp_language_server": bridge_program, "servers": wrappers, "lints": lints }),
    )?);

    let mut zed = zed_base;
    merge(&mut zed, zed_from_table(&table, &wrappers));
    merge(
        &mut zed,
        json!({ "lsp": { "rust-analyzer": { "binary": { "path": analyzer } } } }),
    );
    files.push(json_file("zed-settings.json", &zed)?);

    let fonts: Map<String, Value> = FONTS
        .iter()
        .map(|(k, v)| (k.to_string(), json!(v)))
        .collect();
    files.push(json_file(
        "rust-ide-zed.json",
        &json!({
            "zed": places.bin.join("zeditor"),
            "settings": root.join("zed-settings.json"),
            "sqlite3": places.bin.join("sqlite3"),
            "scale": scale,
            "desktop": desktop,
            "fonts": fonts,
        }),
    )?);
    Ok(files)
}

/// Zed's side of the table: each server's wrapper as its binary (no arguments of Zed's own), the language-server order
/// and the extension where the table names them; rust-analyzer keeps its own entry.
fn zed_from_table(table: &Table, wrappers: &BTreeMap<String, PathBuf>) -> Value {
    let mut lsp = Map::new();
    let mut languages = Map::new();
    let mut extensions = Map::new();
    for kind in &table.kinds {
        if let Some(id) = &kind.zed_extension {
            extensions.insert(id.clone(), json!(true));
        }
    }
    for (name, server) in &table.servers {
        if let Some(id) = &server.zed.extension {
            extensions.insert(id.clone(), json!(true));
        }
        if let Some(language) = &server.zed.language {
            languages.insert(
                language.clone(),
                json!({ "language_servers": server.zed.language_servers }),
            );
        }
        if name == "rust-analyzer" || server.zed.agents_only {
            continue;
        }
        lsp.insert(
            server.zed.name.clone(),
            json!({ "binary": { "path": wrappers[name], "arguments": [] } }),
        );
    }
    json!({ "lsp": lsp, "languages": languages, "auto_install_extensions": extensions })
}

/// `over` laid over `base`: objects merged key by key, anything else replaced (as nix's recursiveUpdate does).
fn merge(base: &mut Value, over: Value) {
    match (base, over) {
        (Value::Object(base), Value::Object(over)) => {
            for (key, value) in over {
                merge(base.entry(key).or_insert(Value::Null), value);
            }
        }
        (base, over) => *base = over,
    }
}

fn program(name: &str, line: &str) -> File {
    File {
        path: Path::new("bin").join(name),
        text: format!("#!/bin/sh\n{line}\n"),
        program: true,
    }
}

fn json_file(name: &str, value: &Value) -> Result<File> {
    Ok(File {
        path: name.into(),
        text: serde_json::to_string_pretty(value)? + "\n",
        program: false,
    })
}

/// A path as a word for sh: a wrapper names it exactly, so a path that is not UTF-8 is refused.
fn path_word(path: &Path) -> Result<String> {
    Ok(quote(path.to_str().with_context(|| {
        format!("{} is not UTF-8", path.display())
    })?))
}

/// A word for sh, single-quoted.
fn quote(word: &str) -> String {
    format!("'{}'", word.replace('\'', r"'\''"))
}

/// Writes the files under `out` (the package's copy of the installed place).
pub fn write(files: &[File], out: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    for file in files {
        let path = out.join(&file.path);
        std::fs::create_dir_all(path.parent().context("a file has a folder")?)?;
        std::fs::write(&path, &file.text).with_context(|| format!("{}", path.display()))?;
        let mode = if file.program { 0o755 } else { 0o644 };
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn composed() -> Vec<File> {
        let settings = Path::new(env!("CARGO_MANIFEST_DIR")).join("settings");
        let places = Places {
            root: "/usr/lib/rust-ide-one".into(),
            bin: "/usr/bin".into(),
        };
        compose(&settings, &places).expect("the checkout's settings compose")
    }

    fn text<'a>(files: &'a [File], path: &str) -> &'a str {
        &files
            .iter()
            .find(|f| f.path == Path::new(path))
            .unwrap_or_else(|| panic!("{path} composed"))
            .text
    }

    #[test]
    fn every_server_has_a_wrapper_naming_the_system_program_with_its_arguments() {
        let files = composed();
        // settings/languages.json: tombi's args are ["lsp"]
        assert_eq!(
            text(&files, "bin/rust-ide-ls-tombi"),
            "#!/bin/sh\nexec '/usr/bin/tombi' 'lsp' \"$@\"\n"
        );
        // the rust-analyzer server is our wrapper, which runs the system's rust-analyzer
        assert_eq!(
            text(&files, "bin/rust-ide-ls-rust-analyzer"),
            "#!/bin/sh\nexec '/usr/lib/rust-ide-one/bin/rust-ide-analyzer-agents' \"$@\"\n"
        );
        for wrapper in ["bin/rust-ide-analyzer", "bin/rust-ide-analyzer-agents"] {
            assert!(text(&files, wrapper).contains("exec '/usr/bin/rust-analyzer'"));
        }
    }

    #[test]
    fn agents_servers_read_the_one_settings_file_with_no_check_of_their_own() {
        let files = composed();
        let settings = |path: &str| -> toml::Table { text(&files, path).parse().expect("TOML") };
        let zed = settings("config/rust-analyzer/rust-analyzer.toml");
        let mut agents = settings("config-agents/rust-analyzer/rust-analyzer.toml");
        assert!(text(&files, "bin/rust-ide-analyzer-agents").contains("config-agents"));
        assert_eq!(zed.get("checkOnSave"), None, "Zed checks on save");
        assert_eq!(agents.remove("checkOnSave"), Some(false.into()));
        let check = agents["check"].as_table_mut().expect("check");
        assert_eq!(check.remove("workspace"), Some(false.into()));
        assert_eq!(agents, zed, "all else is the one file's");
    }

    #[test]
    fn zed_gets_the_wrappers_and_the_front_the_same_ones() {
        let files = composed();
        let zed: Value = serde_json::from_str(text(&files, "zed-settings.json")).unwrap();
        let front: Value = serde_json::from_str(text(&files, "rust-ide-front.json")).unwrap();
        assert_eq!(
            zed["lsp"]["tombi"]["binary"]["path"],
            front["servers"]["tombi"]
        );
        assert_eq!(
            zed["lsp"]["rust-analyzer"]["binary"]["path"],
            "/usr/lib/rust-ide-one/bin/rust-ide-analyzer"
        );
        // settings/zed.json's own keys are kept under the table's
        assert_eq!(zed["auto_update"], false);
        assert_eq!(front["lints"]["checkmake"], "/usr/bin/checkmake");
        assert_eq!(front["mcp_language_server"], "/usr/bin/mcp-language-server");
    }

    #[test]
    fn the_launcher_starts_arch_s_zed_with_no_gpu_workaround() {
        let files = composed();
        let launcher: Value = serde_json::from_str(text(&files, "rust-ide-zed.json")).unwrap();
        // Arch's zed package installs /usr/bin/zeditor (pacman -Fl zed, 2026-12-07)
        assert_eq!(launcher["zed"], "/usr/bin/zeditor");
        assert!(
            launcher.get("host_icd").is_none(),
            "Arch's zed uses the system's Vulkan loader"
        );
    }
}
