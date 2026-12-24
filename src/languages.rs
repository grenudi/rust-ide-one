//! The one table of file kinds (settings/languages.json): which server answers for which files, with the project each
//! kind is worked in. Zed's settings are composed from it (src/compose.rs) and the front reads it from here (the same
//! file), and the plugin's `.lsp.json` is rendered from it and held equal by a proof - so what is seen in Zed is what an
//! agent gets, one owner per fact.
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const TABLE: &str = include_str!("../settings/languages.json");

#[derive(Deserialize, Debug, Clone)]
pub struct Kind {
    pub id: String,
    pub language_id: String,
    #[serde(default)]
    pub extensions: Vec<String>,
    #[serde(default)]
    pub file_names: Vec<String>,
    /// File names that begin with one of these (Kconfig.debug): the kernel's habit, a name with no extension of its own.
    #[serde(default)]
    pub file_prefixes: Vec<String>,
    /// Where a project of this kind begins: `cargo` (the Cargo workspace root) or `git` (the repository's root).
    pub root: String,
    /// The server that answers for it, if there is one.
    pub server: Option<String>,
    /// For a kind with no server: the lint program that stands in for diagnostics.
    pub lint: Option<String>,
    /// What gives Zed this kind's grammar and highlighting: the id of the Zed extension that does (installed by Zed from
    /// `auto_install_extensions`, so it never suggests one), or `zed_builtin` when Zed has it without one. A kind
    /// names one or the other (a test holds it). The kind's server may name an extension of its own beside it.
    pub zed_extension: Option<String>,
    #[serde(default)]
    pub zed_builtin: bool,
}

#[derive(Deserialize, Debug, Clone)]
pub struct Zed {
    pub name: String,
    pub language: Option<String>,
    pub language_servers: Option<Vec<String>>,
    pub extension: Option<String>,
    /// True where Zed has no way to attach this server (no extension of its own registers it): only agents get it, and
    /// Zed gets the kind's grammar alone.
    #[serde(default)]
    pub agents_only: bool,
}

#[derive(Deserialize, Debug, Clone)]
pub struct Server {
    /// The Arch package that holds the program (the PKGBUILD depends on it: proof arch-package-declares-its-needs).
    pub arch: String,
    pub binary: String,
    pub args: Vec<String>,
    #[serde(default)]
    pub needs: Vec<String>,
    /// What the broker reckons a bridge of this server needs of the budget before it has measured one (an estimate, not a
    /// measurement: the memory log has the measurements).
    pub memory_mib: u64,
    /// True where the server answers workspace/symbol, so the by-name tools (definition and references take a symbol name)
    /// work: a call that names no file follows the last bridge of such a server, never one that cannot answer it.
    #[serde(default)]
    pub by_name: bool,
    /// True where the plugin's `.lsp.json` (Claude Code's own LSP tool, outside the broker's budget) must not start it: the
    /// server is too heavy to run twice on one tree, and the front is how agents reach it.
    #[serde(default)]
    pub front_only: bool,
    pub zed: Zed,
}

#[derive(Deserialize, Debug, Clone)]
pub struct Lint {
    /// The Arch package that holds the program.
    pub arch: String,
    pub binary: String,
    pub args: Vec<String>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct Table {
    pub kinds: Vec<Kind>,
    pub servers: BTreeMap<String, Server>,
    pub lints: BTreeMap<String, Lint>,
}

impl Table {
    /// The table the program was built with.
    pub fn declared() -> Table {
        serde_json::from_str(TABLE).expect("settings/languages.json is a table (a test holds it)")
    }

    /// The server of the kind whose project is a Cargo workspace (the one a call that names no file goes to).
    pub fn cargo_server(&self) -> Option<&str> {
        self.kinds
            .iter()
            .find(|k| k.root == "cargo")
            .and_then(|k| k.server.as_deref())
    }

    /// Whether a server answers a call that names a symbol and no file.
    pub fn answers_by_name(&self, server: &str) -> bool {
        self.servers.get(server).is_some_and(|s| s.by_name)
    }

    /// The kind a file belongs to: by its name, else its extension.
    pub fn kind_of(&self, path: &Path) -> Option<&Kind> {
        let name = path.file_name()?.to_str()?;
        let lower = name.to_lowercase();
        self.kinds
            .iter()
            .find(|k| k.file_names.iter().any(|n| n == name))
            .or_else(|| {
                self.kinds
                    .iter()
                    .find(|k| k.file_prefixes.iter().any(|p| name.starts_with(p.as_str())))
            })
            .or_else(|| {
                self.kinds.iter().find(|k| {
                    k.extensions
                        .iter()
                        .any(|e| lower.len() > e.len() && lower.ends_with(e.as_str()))
                })
            })
    }

    /// The plugin's `.lsp.json`, rendered from the table: Claude Code's LSP tool starts each server lazily itself, through
    /// the plugin's launcher, which runs the installed wrapper of that server.
    pub fn lsp_json(&self) -> Value {
        let mut servers = serde_json::Map::new();
        for kind in &self.kinds {
            let Some(server) = &kind.server else { continue };
            if self.servers.get(server).is_some_and(|s| s.front_only) {
                continue;
            }
            if kind.extensions.is_empty() {
                continue; // the plugin's map is by extension: a kind known by file name is served by the front alone
            }
            let extensions: serde_json::Map<String, Value> = kind
                .extensions
                .iter()
                .map(|e| (e.clone(), json!(kind.language_id)))
                .collect();
            servers.insert(
                kind.id.clone(),
                json!({"command": "${CLAUDE_PLUGIN_ROOT}/bin/rust-ide-server", "args": [server], "extensionToLanguage": extensions}),
            );
        }
        Value::Object(servers)
    }
}

/// The nearest ancestor (or the folder itself) holding a `.git` (a folder, or a file in a worktree).
pub fn git_root(path: &Path, cwd: &Path) -> Option<PathBuf> {
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        cwd.join(path)
    };
    let mut dir = absolute.as_path();
    while !dir.exists() {
        dir = dir.parent()?;
    }
    let canonical = dir.canonicalize().ok()?;
    let start = if canonical.is_file() {
        canonical.parent()?.to_path_buf()
    } else {
        canonical
    };
    start
        .ancestors()
        .find(|d| d.join(".git").exists())
        .map(Path::to_path_buf)
        .or(Some(start))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_has_its_grammar_from_one_zed_extension_or_from_zed_itself() {
        for k in &Table::declared().kinds {
            assert!(
                k.zed_extension.is_some() != k.zed_builtin,
                "{}: name the Zed extension that gives it a grammar, or say Zed has it (zed_builtin), not both and not neither",
                k.id
            );
        }
    }

    #[test]
    fn the_table_parses_and_every_kind_names_a_server_or_a_lint_that_exists() {
        let t = Table::declared();
        for k in &t.kinds {
            match (&k.server, &k.lint) {
                (Some(s), None) => assert!(t.servers.contains_key(s), "{}: server {s}", k.id),
                (None, Some(l)) => assert!(t.lints.contains_key(l), "{}: lint {l}", k.id),
                _ => panic!(
                    "{}: a kind has a server or a lint, not both and not neither",
                    k.id
                ),
            }
            assert!(k.root == "cargo" || k.root == "git", "{}: {}", k.id, k.root);
        }
        for (name, s) in &t.servers {
            assert!(!s.zed.name.is_empty(), "{name}");
        }
    }

    #[test]
    fn a_file_belongs_to_the_kind_its_name_or_extension_says() {
        let t = Table::declared();
        let kind = |p: &str| t.kind_of(Path::new(p)).map(|k| k.id.as_str());
        assert_eq!(kind("/w/src/lib.rs"), Some("rust"));
        assert_eq!(kind("/w/Cargo.toml"), Some("toml"));
        assert_eq!(kind("/w/flake.nix"), Some("nix"));
        assert_eq!(kind("/w/.github/workflows/ci.yml"), Some("yaml"));
        assert_eq!(kind("/w/README.md"), Some("markdown"));
        assert_eq!(kind("/w/bin/x.sh"), Some("shell"));
        assert_eq!(kind("/w/Makefile"), Some("make"));
        assert_eq!(kind("/w/rules.mk"), Some("make"));
        assert_eq!(
            kind("/w/README.MD"),
            Some("markdown"),
            "an extension is matched without regard to case"
        );
        assert_eq!(kind("/w/photo.png"), None);
        assert_eq!(kind("/w/.toml"), None, "an extension alone is not a name");
    }

    #[test]
    fn the_lsp_json_has_every_kind_with_a_server_and_none_without() {
        let v = Table::declared().lsp_json();
        let ids: Vec<&String> = v.as_object().expect("object").keys().collect();
        assert_eq!(
            ids,
            ["dts", "json", "markdown", "nix", "rust", "shell", "toml", "yaml"]
        );
        assert_eq!(v["toml"]["args"], json!(["tombi"]));
        assert_eq!(v["rust"]["extensionToLanguage"], json!({".rs": "rust"}));
        assert!(v.get("make").is_none(), "Make has no server: lint only");
    }

    #[test]
    fn the_git_root_is_the_nearest_repository_above() {
        let dir = std::env::temp_dir().join(format!("lang-root-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("repo/.git")).expect("repo");
        std::fs::create_dir_all(dir.join("repo/sub")).expect("sub");
        std::fs::create_dir_all(dir.join("loose")).expect("loose");
        std::fs::create_dir_all(dir.join("repo/inner/.git"))
            .expect("a repository inside a repository");
        std::fs::create_dir_all(dir.join("worktree/deep")).expect("a worktree");
        std::fs::write(dir.join("worktree/.git"), "gitdir: /elsewhere\n")
            .expect("a worktree's .git is a file");
        let dir = dir.canonicalize().expect("canonical");
        assert_eq!(
            git_root(&dir.join("repo/sub/f.toml"), &dir),
            Some(dir.join("repo"))
        );
        assert_eq!(
            git_root(&dir.join("repo/sub/new.toml"), &dir),
            Some(dir.join("repo"))
        );
        assert_eq!(
            git_root(&dir.join("loose/f.toml"), &dir),
            Some(dir.join("loose")),
            "outside a repository: the file's own folder"
        );
    }

    #[test]
    fn the_kernels_files_are_known_by_extension_or_by_the_name_they_keep() {
        let t = Table::declared();
        let kind = |p: &str| t.kind_of(Path::new(p)).map(|k| k.id.as_str());
        assert_eq!(kind("/w/drivers/soc/qcom/qcom_aoss.c"), Some("c"));
        assert!(
            t.lsp_json().get("c").is_none(),
            "clangd is front only: the plugin does not start it outside the budget"
        );
        assert_eq!(kind("/w/include/linux/kernel.h"), Some("c"));
        assert_eq!(
            kind("/w/arch/arm64/boot/dts/qcom/msm8998.dtsi"),
            Some("dts")
        );
        assert_eq!(kind("/w/arch/arm64/boot/dts/qcom/x.dts"), Some("dts"));
        assert_eq!(kind("/w/drivers/soc/qcom/Kconfig"), Some("kconfig"));
        assert_eq!(kind("/w/lib/Kconfig.debug"), Some("kconfig"));
        assert_eq!(kind("/w/Makefile"), Some("make"));
        assert_eq!(
            kind("/w/Kconfigure.md"),
            Some("markdown"),
            "a prefix of the name, but a Kconfig. one only"
        );
        assert!(
            t.lsp_json().get("kconfig").is_none(),
            "a kind known by name is not in the plugin's extension map"
        );
    }
}
