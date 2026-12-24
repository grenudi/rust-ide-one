//! A call that names a symbol and no file (`references`, `definition`): which Rust workspaces it is asked of, and one
//! answer made of theirs. The folder is the caller's at each call, never one kept from an earlier call; every Cargo
//! workspace of its repository whose sources hold the name is asked, wherever its Cargo.toml is; and what no
//! workspace covers (scripts with their manifest inside) is said with the lines where the name stands, so that an
//! answer that found nothing says what it looked at.
use crate::front::rust_root;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

/// The most workspaces one call asks: each may start a rust-analyzer (about 2 GB), and the machine's budget holds four.
pub const MOST_ASKED: usize = 4;

/// How long one call goes on asking the next workspace: the session's other calls wait behind it.
pub const LONGEST: Duration = Duration::from_secs(200);

/// The most lines shown of a word that stands in files as text.
const MOST_LINES: usize = 40;

/// Where a call by name looks.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Scope {
    /// The repository, or the one workspace.
    pub folder: PathBuf,
    /// Only this workspace: the caller named a place inside it.
    pub only: Option<PathBuf>,
}

impl Scope {
    /// The place the caller named: the workspace it is in, else every workspace of its repository.
    pub fn named(path: &Path) -> Option<Scope> {
        match rust_root(path, path) {
            Some(root) => Some(Scope {
                folder: root.clone(),
                only: Some(root),
            }),
            None => Scope::around(path),
        }
    }

    /// The folder a session works in: every workspace of its repository; a Cargo project outside any repository, or in a
    /// place its repository ignores, alone.
    pub fn around(folder: &Path) -> Option<Scope> {
        let project = rust_root(folder, folder);
        let alone = project.clone().filter(|root| is_ignored(root));
        alone
            .or_else(|| repository(folder))
            .or(project)
            .map(|folder| Scope { folder, only: None })
    }
}

/// The repository (or worktree) a place is in.
pub fn repository(place: &Path) -> Option<PathBuf> {
    let place = place.canonicalize().ok()?;
    place
        .ancestors()
        .find(|d| d.join(".git").exists())
        .map(Path::to_path_buf)
}

/// What all worktrees of a repository have in common: its git folder; the place itself outside any repository.
pub fn common_to_worktrees(place: &Path) -> PathBuf {
    Command::new("git")
        .arg("-C")
        .arg(place)
        .args(["rev-parse", "--path-format=absolute", "--git-common-dir"])
        .output()
        .ok()
        .filter(|out| out.status.success())
        .map(|out| PathBuf::from(String::from_utf8_lossy(&out.stdout).trim()))
        .unwrap_or_else(|| place.to_path_buf())
}

/// Where a name stands in the Rust sources of a scope.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Places {
    /// The workspaces to ask, the likeliest first: the one the caller is in, then those that define the name.
    pub workspaces: Vec<PathBuf>,
    /// The files of those workspaces that hold the name.
    pub covered: Vec<PathBuf>,
    /// The files that hold the name and belong to no workspace.
    pub uncovered: Vec<PathBuf>,
}

/// The name a symbol is declared by: the last part of `Type::method`, `module::function`, `Type.method`; a call's `()`
/// and a macro's `!` are not part of it.
pub fn own_name(symbol: &str) -> &str {
    let symbol = symbol.trim();
    let symbol = symbol.strip_suffix("()").unwrap_or(symbol);
    let symbol = symbol.strip_suffix('!').unwrap_or(symbol);
    symbol.rsplit([':', '.']).next().unwrap_or(symbol)
}

/// Whether any Rust source is under the scope.
pub fn has_rust(scope: &Scope) -> anyhow::Result<bool> {
    Ok(!sources(&scope.folder, None)?.is_empty())
}

/// The workspaces and the files whose text holds the name.
pub fn places(scope: &Scope, symbol: &str, caller: &Path) -> anyhow::Result<Places> {
    let name = own_name(symbol);
    let mut defining: BTreeMap<PathBuf, bool> = BTreeMap::new();
    let (mut covered, mut uncovered) = (Vec::new(), Vec::new());
    for file in sources(&scope.folder, Some(name))? {
        let text = String::from_utf8_lossy(&std::fs::read(&file).unwrap_or_default()).into_owned();
        let root = (!is_script(&text))
            .then(|| rust_root(&file, &scope.folder))
            .flatten();
        match root {
            Some(root) if scope.only.as_ref().is_none_or(|only| *only == root) => {
                *defining.entry(root).or_default() |= defines(&text, name);
                covered.push(file);
            }
            Some(_) => {}
            None => uncovered.push(file),
        }
    }
    let here = rust_root(caller, caller);
    let mut workspaces: Vec<(PathBuf, bool)> = defining.into_iter().collect();
    workspaces.sort_by_key(|(root, defines)| (Some(root) != here.as_ref(), !defines));
    Ok(Places {
        workspaces: workspaces.into_iter().map(|(root, _)| root).collect(),
        covered,
        uncovered,
    })
}

/// The Rust files under a folder, all or those that hold `name` as a word: in a repository those git does not ignore (new
/// ones too) and its submodules', elsewhere all but cargo's build output.
fn sources(folder: &Path, name: Option<&str>) -> anyhow::Result<Vec<PathBuf>> {
    if repository(folder).is_none() || is_ignored(folder) {
        return grep(folder, name, &["--no-index"], &BUILD_OUTPUT);
    }
    let mut files = grep(folder, name, &["--untracked"], &BUILD_OUTPUT)?;
    if folder.join(".gitmodules").exists() {
        // git grep reads submodules or untracked files, not both at once
        files.extend(grep(folder, name, &["--recurse-submodules"], &[])?);
        files.sort();
        files.dedup();
    }
    Ok(files)
}

/// What cargo writes under a `target` folder; a module may be named `target`.
const BUILD_OUTPUT: [&str; 3] = [
    ":(exclude,glob)**/target/**/debug/**",
    ":(exclude,glob)**/target/**/release/**",
    ":(exclude,glob)**/target/package/**",
];

/// Whether git ignores a folder of a repository (a crate in an ignored place, a home kept in git that ignores all).
fn is_ignored(folder: &Path) -> bool {
    Command::new("git")
        .arg("-C")
        .arg(folder)
        .args(["check-ignore", "-q", "."])
        .status()
        .is_ok_and(|status| status.success())
}

/// The Rust files `git grep` finds, whatever the person's own git settings are.
fn grep(
    folder: &Path,
    name: Option<&str>,
    which: &[&str],
    without: &[&str],
) -> anyhow::Result<Vec<PathBuf>> {
    let mut command = Command::new("timeout");
    command.args(["30", "git", "-C"]).arg(folder);
    command.args(["-c", "grep.fullName=false", "grep", "--no-color"]);
    command.args(which).args(["-l", "-z", "-I"]);
    match name {
        Some(name) => command.args(["-w", "-F", "-e", name]),
        None => command.args(["-e", ""]),
    };
    let out = command.args(["--", "*.rs"]).args(without).output()?;
    // git grep ends with 1 when nothing matched
    if !matches!(out.status.code(), Some(0 | 1)) {
        anyhow::bail!(
            "the sources under {} could not be searched: {}",
            folder.display(),
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    use std::os::unix::ffi::OsStrExt;
    Ok(out
        .stdout
        .split(|b| *b == 0)
        .filter(|p| !p.is_empty())
        .map(|p| folder.join(std::ffi::OsStr::from_bytes(p)))
        .collect())
}

/// A script with its manifest inside (rust-script's `cargo` block, or cargo's own `---` frontmatter): it starts with a
/// `#!` line that is no inner attribute, or with the frontmatter. rust-analyzer reads neither without its own manifest.
pub fn is_script(text: &str) -> bool {
    (text.starts_with("#!") && !text[2..].trim_start().starts_with('[')) || text.starts_with("---")
}

/// Whether a source declares an item of this name, as far as its text tells.
fn defines(text: &str, name: &str) -> bool {
    const KEYWORDS: [&str; 10] = [
        "fn",
        "struct",
        "enum",
        "trait",
        "type",
        "const",
        "static",
        "mod",
        "union",
        "macro_rules!",
    ];
    text.lines().any(|line| {
        let words: Vec<&str> = line.split_whitespace().collect();
        words
            .windows(2)
            .any(|w| KEYWORDS.contains(&w[0]) && starts_with_word(w[1], name))
    })
}

fn starts_with_word(text: &str, name: &str) -> bool {
    text.strip_prefix(name)
        .is_some_and(|rest| !rest.starts_with(in_a_word))
}

fn in_a_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn holds_word(line: &str, name: &str) -> bool {
    !name.is_empty()
        && line.match_indices(name).any(|(at, _)| {
            !line[..at].ends_with(in_a_word) && !line[at + name.len()..].starts_with(in_a_word)
        })
}

// What our bridge (packaging/arch/mcp-language-server, know-the-workspace.patch) begins an answer with that found
// nothing, or something other than was asked.
pub(crate) const NO_SYMBOL: &str = "No symbol named ";
pub(crate) const NO_REFERENCES: &str = "No references found for symbol: ";
pub(crate) const WIDER: &str = "The server knows no ";

/// What one workspace's server said.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Said {
    /// It found something: its text.
    Found(String),
    /// It has no such symbol where the name says, and gave every other symbol of the name: its text.
    Wider(String),
    /// It knows no such symbol, or one nothing refers to: its words.
    Nothing(String),
    /// It gave no answer (not ready yet, not loaded, no budget): why.
    NoAnswer(String),
}

impl Said {
    /// A tool's answer of the bridge.
    pub fn read(is_error: bool, text: &str) -> Said {
        if is_error || text.is_empty() {
            return Said::NoAnswer(text.to_string());
        }
        let wider = text.starts_with(WIDER);
        let answer = match text.split_once("\n\n") {
            Some((_, answer)) if wider => answer,
            _ => text,
        };
        // a bridge before 0.1.1-3 did not wait for its server: what it says when it finds nothing is no answer
        let old = (answer.starts_with(NO_REFERENCES) && !answer.contains("(defined at "))
            || (answer.ends_with(" not found") && !answer.contains('\n'));
        if old {
            Said::NoAnswer(format!(
                "{answer} - said by an older bridge that does not wait for its server: ask again"
            ))
        } else if answer.starts_with(NO_SYMBOL) || answer.starts_with(NO_REFERENCES) {
            Said::Nothing(text.to_string())
        } else if wider {
            Said::Wider(text.to_string())
        } else {
            Said::Found(text.to_string())
        }
    }
}

/// One answer made of every workspace's: whether it is an error, and its text. It is an error when nothing was found
/// and some workspace gave no answer - "not ready" is never "none".
pub fn compose(
    scope: &Scope,
    symbol: &str,
    said: &[(PathBuf, Said)],
    not_asked: &[PathBuf],
    places: &Places,
) -> (bool, String) {
    let short = |p: &Path| match p.strip_prefix(&scope.folder) {
        Ok(rest) if rest.as_os_str().is_empty() => ".".to_string(),
        Ok(rest) => rest.display().to_string(),
        Err(_) => p.display().to_string(),
    };
    let asked: Vec<String> = said.iter().map(|(root, _)| short(root)).collect();
    let mut parts = vec![if asked.is_empty() {
        format!(
            "No Cargo workspace under {} holds the word `{}`, so none was asked. Is it the folder you work in? `path` names another.",
            scope.folder.display(),
            own_name(symbol)
        )
    } else {
        format!(
            "Asked in {} of the Cargo workspace {}",
            scope.folder.display(),
            asked.join(", ")
        )
    }];
    let exact = said.iter().any(|(_, s)| matches!(s, Said::Found(_)));
    let mut blocks = BTreeSet::new();
    for (_, said) in said {
        let text = match said {
            Said::Found(text) => text,
            Said::Wider(text) if !exact => text,
            _ => continue,
        };
        // a crate two workspaces share is answered by both: each block (a file's) once
        for block in text.split("---\n\n").map(str::trim_end) {
            if block.is_empty() || !blocks.insert(block.to_string()) {
                continue;
            }
            if block.starts_with(WIDER) {
                parts.push(block.to_string());
            } else {
                parts.push(format!("---\n\n{block}"));
            }
        }
    }
    let found = !blocks.is_empty();
    let mut unanswered = false;
    let mut unindexed = false;
    for (root, said) in said {
        match said {
            Said::NoAnswer(why) => {
                unanswered = true;
                parts.push(format!("{} gave NO ANSWER: {why}", short(root)));
            }
            Said::Nothing(words) if !found => {
                unindexed |= words.starts_with(NO_SYMBOL);
                parts.push(format!("{}: {words}", short(root)));
            }
            Said::Wider(_) if exact => parts.push(format!(
                "{} has only other symbols of that name, left out here",
                short(root)
            )),
            _ => {}
        }
    }
    if !not_asked.is_empty() {
        let names: Vec<String> = not_asked.iter().map(|p| short(p)).collect();
        parts.push(format!(
            "NOT ASKED, though their sources hold the word (one call asks at most {MOST_ASKED}, for at most {} s; name one with `path`): {}",
            LONGEST.as_secs(),
            names.join(", ")
        ));
    }
    if unindexed && !places.covered.is_empty() {
        parts.push(format!(
            "As text the word `{}` stands at:\n{}",
            own_name(symbol),
            lines_of(&places.covered, own_name(symbol))
        ));
    }
    if !places.uncovered.is_empty() {
        parts.push(format!(
            "The language server does not read these files (scripts with their manifest inside, or in no Cargo project); the word `{}` stands in them at:\n{}",
            own_name(symbol),
            lines_of(&places.uncovered, own_name(symbol))
        ));
    }
    (!found && unanswered, parts.join("\n\n"))
}

fn lines_of(files: &[PathBuf], name: &str) -> String {
    let mut lines = Vec::new();
    for file in files {
        let text = String::from_utf8_lossy(&std::fs::read(file).unwrap_or_default()).into_owned();
        for (n, line) in text
            .lines()
            .enumerate()
            .filter(|(_, l)| holds_word(l, name))
        {
            let line: String = line.trim().chars().take(200).collect();
            lines.push(format!("{}:{}: {line}", file.display(), n + 1));
        }
    }
    let more = lines.len().saturating_sub(MOST_LINES);
    lines.truncate(MOST_LINES);
    if more > 0 {
        lines.push(format!("... and {more} lines more"));
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCRIPT: &str = "#!/usr/bin/env rust-script\n//! ```cargo\n//! [dependencies]\n//! ```\nfn main() { steps::boot_image() }\n";

    /// A lab as google-walleye-lab is: no Cargo.toml at its root, a workspace in procedures/steps, tools of their own
    /// that depend on it, and scripts with their manifest inside.
    fn lab(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("by-name-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let write = |file: &str, text: &str| {
            let path = dir.join(file);
            std::fs::create_dir_all(path.parent().expect("parent")).expect("folder");
            std::fs::write(path, text).expect("file");
        };
        write(
            "procedures/steps/Cargo.toml",
            "[package]\nname = \"steps\"\n",
        );
        write(
            "procedures/steps/src/lib.rs",
            "pub fn boot_image() {}\npub fn boot_image_twice() {}\n",
        );
        write("tools/dtb/Cargo.toml", "[package]\nname = \"dtb\"\n");
        write(
            "tools/dtb/src/main.rs",
            "fn main() { steps::boot_image() }\n",
        );
        write("tools/other/Cargo.toml", "[package]\nname = \"other\"\n");
        write(
            "tools/other/src/main.rs",
            "fn main() { boot_image_twice() }\n",
        );
        write("procedures/boot.rs", SCRIPT);
        write("target/debug/build/gen.rs", "fn boot_image() {}\n");
        let made = Command::new("git")
            .args(["init", "-q"])
            .arg(&dir)
            .status()
            .expect("git");
        assert!(made.success());
        dir.canonicalize().expect("canonical")
    }

    #[test]
    fn every_workspace_of_a_lab_that_holds_the_name_is_found_the_defining_one_first() {
        let lab = lab("places");
        for from in ["", "procedures", "tools"] {
            let caller = lab.join(from);
            let scope = Scope::around(&caller).expect("a repository");
            assert_eq!(scope.folder, lab);
            let found = places(&scope, "steps::boot_image", &caller).expect("searched");
            assert_eq!(
                found.workspaces,
                [lab.join("procedures/steps"), lab.join("tools/dtb")]
            );
            assert_eq!(found.uncovered, [lab.join("procedures/boot.rs")]);
            assert_eq!(found.covered.len(), 2);
        }
        let caller = lab.join("tools/dtb/src");
        let scope = Scope::around(&caller).expect("a repository");
        let found = places(&scope, "boot_image", &caller).expect("searched");
        assert_eq!(
            found.workspaces[0],
            lab.join("tools/dtb"),
            "the caller's own workspace first"
        );
    }

    #[test]
    fn a_named_place_inside_a_workspace_is_that_workspace_alone() {
        let lab = lab("named");
        let scope = Scope::named(&lab.join("tools/dtb/src/main.rs")).expect("a workspace");
        let found = places(&scope, "boot_image", &lab).expect("searched");
        assert_eq!(found.workspaces, [lab.join("tools/dtb")]);
        assert_eq!(found.uncovered, Vec::<PathBuf>::new());
        let whole = Scope::named(&lab.join("procedures")).expect("the repository");
        assert_eq!((whole.folder, whole.only), (lab, None));
    }

    #[test]
    fn a_cargo_project_outside_any_repository_is_searched_and_its_target_is_not() {
        let lab = lab("no-git");
        std::fs::remove_dir_all(lab.join(".git")).expect("no repository");
        let crate_dir = lab.join("procedures/steps");
        std::fs::create_dir_all(crate_dir.join("target/debug")).expect("target");
        std::fs::write(crate_dir.join("target/debug/g.rs"), "fn made() {}\n").expect("generated");
        let scope = Scope::around(&crate_dir).expect("a Cargo project");
        assert_eq!(scope.folder, crate_dir);
        assert!(has_rust(&scope).expect("searched"));
        let found = places(&scope, "boot_image", &crate_dir).expect("searched");
        assert_eq!(found.workspaces, std::slice::from_ref(&crate_dir));
        let made = places(&scope, "made", &crate_dir).expect("searched");
        assert_eq!(made, Places::default(), "target/ is no source");
        assert_eq!(Scope::around(&lab), None, "a plain folder is no scope");
    }

    #[test]
    fn a_script_is_told_from_an_inner_attribute() {
        assert!(is_script(SCRIPT));
        assert!(is_script("---\n[dependencies]\n---\nfn main() {}\n"));
        assert!(!is_script("#![allow(dead_code)]\nfn main() {}\n"));
        assert!(!is_script("fn main() {}\n"));
    }

    #[test]
    fn a_server_that_was_not_ready_is_never_none() {
        let lab = lab("not-ready");
        let scope = Scope::around(&lab).expect("a repository");
        let places = places(&scope, "boot_image", &lab).expect("searched");
        let (a, b) = (lab.join("procedures/steps"), lab.join("tools/dtb"));
        let nothing = Said::read(false, "No symbol named boot_image is indexed");
        let late = Said::read(true, "not ready yet: the language server is still reading");
        let ask = |said: &[(PathBuf, Said)], not_asked: &[PathBuf]| {
            compose(&scope, "boot_image", said, not_asked, &places)
        };
        let (error, text) = ask(
            &[(a.clone(), nothing.clone()), (b.clone(), late.clone())],
            &[],
        );
        assert!(error, "{text}");
        assert!(
            text.contains("tools/dtb gave NO ANSWER: not ready yet"),
            "{text}"
        );
        let (error, text) = ask(&[(a.clone(), nothing)], &[]);
        assert!(!error, "{text}");
        assert!(
            text.contains("procedures/steps: No symbol named boot_image")
                && text.contains("tools/dtb/src/main.rs:1: fn main()"),
            "a name the server does not index is shown where it stands as text: {text}"
        );
        let found = Said::read(false, "---\n\n/lab/s/lib.rs\nReferences in File: 1\n");
        let (error, text) = ask(
            &[
                (a, found.clone()),
                (b, late),
                (lab.join("tools/other"), found),
            ],
            &[lab.join("tools/last")],
        );
        assert!(!error, "something was found: {text}");
        assert_eq!(text.matches("/lab/s/lib.rs").count(), 1, "once: {text}");
        assert!(text.contains("tools/dtb gave NO ANSWER"), "{text}");
        assert!(
            text.contains("NOT ASKED") && text.contains("tools/last"),
            "{text}"
        );
    }

    fn git(folder: &Path, args: &[&str]) {
        let done = Command::new("git")
            .arg("-C")
            .arg(folder)
            .args(["-c", "protocol.file.allow=always"])
            .args(["-c", "user.name=t", "-c", "user.email=t@localhost"])
            .args(args)
            .output()
            .expect("git");
        assert!(done.status.success(), "git {args:?}: {done:?}");
    }

    #[test]
    fn submodules_a_module_named_target_and_an_ignored_crate_are_searched() {
        let lab = lab("corners");
        let find = |name: &str, caller: &Path| {
            let scope = Scope::around(caller).expect("a scope");
            places(&scope, name, caller).expect("searched").workspaces
        };
        let steps = lab.join("procedures/steps");
        std::fs::create_dir_all(steps.join("src/target")).expect("folder");
        std::fs::write(steps.join("src/target/mod.rs"), "fn in_target() {}\n").expect("file");
        assert_eq!(find("in_target", &lab), std::slice::from_ref(&steps));

        let other = lab.with_extension("vendor");
        let _ = std::fs::remove_dir_all(&other);
        std::fs::create_dir_all(other.join("src")).expect("folder");
        std::fs::write(other.join("Cargo.toml"), "[package]\nname = \"v\"\n").expect("file");
        std::fs::write(other.join("src/lib.rs"), "fn vendored() {}\n").expect("file");
        git(&other, &["init", "-q"]);
        git(&other, &["add", "."]);
        git(&other, &["commit", "-qm", "v"]);
        let from = other.display().to_string();
        let tree = lab.with_extension("tree");
        let _ = std::fs::remove_dir_all(&tree);
        git(
            &other,
            &["worktree", "add", "-q", &tree.display().to_string()],
        );
        assert_eq!(
            common_to_worktrees(&tree.join("src")),
            common_to_worktrees(&other),
            "a fresh worktree builds where its repository's others have"
        );
        assert_ne!(common_to_worktrees(&lab), common_to_worktrees(&other));
        git(&lab, &["submodule", "--quiet", "add", &from, "vendor"]);
        assert_eq!(find("vendored", &lab), [lab.join("vendor")]);

        std::fs::write(lab.join(".gitignore"), "tools/\n").expect("file");
        let dtb = lab.join("tools/dtb");
        assert_eq!(
            find("boot_image", &dtb.join("src")),
            [dtb],
            "an ignored crate the caller is in is searched alone"
        );
        git(&lab, &["config", "color.ui", "always"]);
        git(&lab, &["config", "grep.fullName", "true"]);
        assert_eq!(
            find("boot_image", &lab),
            [steps],
            "the person's git settings change nothing"
        );
    }

    #[test]
    fn the_bridges_words_are_read_as_what_they_say() {
        for nothing in [
            "No symbol named x is indexed in this workspace",
            "No references found for symbol: x (defined at /w/l.rs:1; nothing in this workspace refers to it)",
        ] {
            assert_eq!(Said::read(false, nothing), Said::Nothing(nothing.into()));
        }
        for old in ["No references found for symbol: x", "x not found"] {
            assert!(
                matches!(Said::read(false, old), Said::NoAnswer(_)),
                "a bridge before 0.1.1-3 said this of a workspace it had not read"
            );
        }
        let quoting =
            "---\n\n/w/l.rs\nReferences in File: 1\n1|\"No references found for symbol: \"";
        assert_eq!(
            Said::read(false, quoting),
            Said::Found(quoting.into()),
            "a source that holds the words is no such answer"
        );
        let wider = format!("{WIDER}`x` inside `T`; this is every symbol named `x`.\n\n");
        assert!(matches!(
            Said::read(false, &format!("{wider}{quoting}")),
            Said::Wider(_)
        ));
        assert!(matches!(
            Said::read(
                false,
                &format!("{wider}No references found for symbol: T::x (defined at /w/l.rs:1)")
            ),
            Said::Nothing(_)
        ));
    }

    #[test]
    fn other_symbols_of_the_name_are_not_mixed_into_an_exact_answer() {
        let scope = Scope {
            folder: PathBuf::from("/lab"),
            only: None,
        };
        let exact = Said::read(false, "---\n\n/lab/a/lib.rs\nReferences in File: 1\n");
        let wider = Said::read(
            false,
            &format!("{WIDER}`x` inside `T`; every symbol named `x`.\n\n---\n\n/lab/b/lib.rs\nReferences in File: 9\n"),
        );
        let ask =
            |said: &[(PathBuf, Said)]| compose(&scope, "T::x", said, &[], &Places::default()).1;
        let (a, b) = (PathBuf::from("/lab/a"), PathBuf::from("/lab/b"));
        let text = ask(&[(a, exact), (b.clone(), wider.clone())]);
        assert!(
            text.contains("/lab/a/lib.rs") && !text.contains("/lab/b/lib.rs"),
            "{text}"
        );
        let text = ask(&[(b, wider)]);
        assert!(
            text.contains("/lab/b/lib.rs") && text.contains("inside `T`"),
            "alone it is given, said to be wider: {text}"
        );
    }

    #[test]
    fn a_script_is_shown_by_the_lines_that_hold_the_word() {
        let lab = lab("lines");
        let text = lines_of(&[lab.join("procedures/boot.rs")], "boot_image");
        assert!(
            text.ends_with("boot.rs:5: fn main() { steps::boot_image() }"),
            "{text}"
        );
        assert!(!holds_word("boot_image_twice()", "boot_image"));
    }
}
