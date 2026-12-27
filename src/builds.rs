//! The cargo build folders of agents' rust-analyzers: one per workspace, never shared, and yet not empty at the start.
//!
//! In a folder that two worktrees share, cargo takes what it built in one as fresh in the other: it knows a workspace's own
//! crates by name and place inside the workspace, and judges them by the files' times. A check that passed in one worktree
//! said that another's broken code was clean, and a build script's output went from one to the other (tests/by_name.rs).
//! What third-party crates build is the same for all, and is what a fresh worktree waits for, up to 109 s. So a new folder
//! begins with a sibling's - the fullest of the same repository - third-party builds, and with nothing else: only what
//! cargo says is third-party, in the one layout known here, is copied. Whatever is not recognised is left out, which costs
//! time and never truth (tests/builds.rs).
use crate::by_name::common_to_worktrees;
use crate::front::target_dir;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, SystemTime};

/// In each folder: the workspace it is for. Its time is when it was last used.
const WORKSPACE: &str = ".workspace";

/// How the name of a folder still being made begins.
const BEING_MADE: &str = ".new-";

/// What a cargo is given so that it builds in `folder` alone: its output and, since a repository or a machine may set
/// `build.build-dir` for everything, its intermediates too.
pub fn env_of(folder: &Path) -> [(&'static str, PathBuf); 2] {
    [
        ("CARGO_TARGET_DIR", folder.to_path_buf()),
        ("CARGO_BUILD_BUILD_DIR", folder.to_path_buf()),
    ]
}

/// Where the build folders of a repository's workspaces are, beside each other.
pub fn of_repository(home: &Path, root: &Path) -> PathBuf {
    target_dir(home, "bridge", &common_to_worktrees(root))
}

/// The build folder of the workspace at `root`, under `home`, begun from a sibling's when it is new.
pub fn folder_for(home: &Path, root: &Path) -> std::io::Result<PathBuf> {
    static MADE: AtomicU32 = AtomicU32::new(0);
    let siblings = of_repository(home, root);
    let own = siblings.join(name_of(root));
    if !own.exists() {
        // made under a name of this very call, and given its own name whole
        let n = MADE.fetch_add(1, Ordering::SeqCst);
        let new = siblings.join(format!("{BEING_MADE}{}-{n}", std::process::id()));
        std::fs::create_dir_all(&new)?;
        if begin_from_a_sibling(&siblings, &new, root).is_none() {
            // what a copy that failed left is not whole: begin with nothing
            std::fs::remove_dir_all(&new)?;
            std::fs::create_dir_all(&new)?;
        }
        mark(&new, root)?;
        if let Err(e) = std::fs::rename(&new, &own) {
            let _ = std::fs::remove_dir_all(&new);
            // another start for this workspace was first: its folder is as good
            if !own.join(WORKSPACE).exists() {
                return Err(e);
            }
        }
    }
    mark(&own, root)?;
    Ok(own)
}

fn mark(folder: &Path, root: &Path) -> std::io::Result<()> {
    use std::os::unix::ffi::OsStrExt;
    std::fs::write(folder.join(WORKSPACE), root.as_os_str().as_bytes())
}

/// A folder's name: the workspace's own, for who looks, and a hash of its whole path, since names repeat. The hash is
/// FNV-1a, so that the name is the same whatever compiled this program.
fn name_of(root: &Path) -> String {
    use std::os::unix::ffi::OsStrExt;
    let hash = root
        .as_os_str()
        .as_bytes()
        .iter()
        .fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
            (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
        });
    let name = root.file_name().unwrap_or_default().to_string_lossy();
    let short: String = name.chars().take(40).collect();
    format!("{short}-{hash:016x}")
}

/// The build folders beside each other, the last used first, with the workspace each is for.
fn by_last_use(siblings: &Path) -> Vec<(PathBuf, PathBuf)> {
    use std::os::unix::ffi::OsStringExt;
    let mut found: Vec<(SystemTime, PathBuf, PathBuf)> = folders(siblings)
        .into_iter()
        .filter(|folder| !is_being_made(folder))
        .filter_map(|folder| {
            let mark = folder.join(WORKSPACE);
            let used = std::fs::metadata(&mark).ok()?.modified().ok()?;
            let workspace = std::ffi::OsString::from_vec(std::fs::read(&mark).ok()?);
            Some((used, folder, PathBuf::from(workspace)))
        })
        .collect();
    found.sort();
    found.into_iter().rev().map(|(_, f, w)| (f, w)).collect()
}

/// The build folders beside each other, the one with most built crates first, then the last used: a worktree that was only
/// looked at has nothing checked, and is often the last one used.
fn by_fullness(siblings: &Path) -> Vec<(PathBuf, PathBuf)> {
    let mut found = by_last_use(siblings);
    found.sort_by_cached_key(|(folder, _)| std::cmp::Reverse(built(folder)));
    found
}

/// How many crates a build folder has built or checked: the `.rmeta` files in it.
fn built(folder: &Path) -> usize {
    let mut inside: Vec<PathBuf> = profiles(folder).iter().map(|p| p.join("build")).collect();
    let mut count = 0;
    while let Some(folder) = inside.pop() {
        for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
            if entry.file_type().is_ok_and(|t| t.is_dir()) {
                inside.push(entry.path());
            } else if entry.path().extension().is_some_and(|e| e == "rmeta") {
                count += 1;
            }
        }
    }
    count
}

fn is_being_made(folder: &Path) -> bool {
    folder
        .file_name()
        .is_some_and(|name| name.to_string_lossy().starts_with(BEING_MADE))
}

fn folders(inside: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(inside)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| e.path())
        .collect()
}

/// Copies the third-party builds of the fullest sibling that no cargo is writing to. None when there is nothing to
/// begin from, when it is not known which crates are third-party, or when the copy is not whole.
fn begin_from_a_sibling(siblings: &Path, new: &Path, root: &Path) -> Option<()> {
    let candidates = by_fullness(siblings);
    if candidates.is_empty() {
        return None;
    }
    let third_party = third_party(root)?;
    let (from, _locks) = candidates
        .iter()
        .find_map(|(folder, _)| Some((folder, quiet(folder)?)))?;
    for profile in profiles(from) {
        let to = new.join(profile.strip_prefix(from).ok()?).join("build");
        let builds: Vec<PathBuf> = folders(&profile.join("build"))
            .into_iter()
            .filter(|crate_folder| {
                let name = crate_folder.file_name().and_then(|n| n.to_str());
                let sources = name.and_then(|name| third_party.get(name));
                sources.is_some_and(|sources| is_built_from(crate_folder, from, sources))
            })
            .collect();
        std::fs::create_dir_all(&to).ok()?;
        for some in builds.chunks(200) {
            let copied = Command::new("cp")
                .args(["-a", "--reflink=auto", "-t"])
                .arg(&to)
                .arg("--")
                .args(some)
                .stderr(Stdio::null())
                .status();
            copied.ok().filter(|status| status.success())?;
        }
    }
    Some(())
}

/// Whether every source a crate's builds record is one of the sources this workspace has that crate from, or was made in
/// the build folder itself; and some are recorded. The name alone does not say it: the sibling may have a fork by path in
/// the crate's place. rustc records them beside each build, `PATH:` a line in a `.d` file, a path crate's relative.
fn is_built_from(crate_folder: &Path, build_folder: &Path, sources: &[PathBuf]) -> bool {
    let mut recorded = 0;
    let mut inside = vec![crate_folder.to_path_buf()];
    while let Some(folder) = inside.pop() {
        for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
            let path = entry.path();
            if entry.file_type().is_ok_and(|t| t.is_dir()) {
                inside.push(path);
            } else if path.extension().is_some_and(|e| e == "d") {
                let Ok(text) = std::fs::read_to_string(&path) else {
                    return false;
                };
                for source in text.lines().filter_map(|line| line.strip_suffix(':')) {
                    let source = PathBuf::from(source.replace("\\ ", " "));
                    let known = source.starts_with(build_folder)
                        || sources.iter().any(|from| source.starts_with(from));
                    if !known {
                        return false;
                    }
                    recorded += 1;
                }
            }
        }
    }
    recorded > 0
}

/// Where cargo builds inside a folder: PROFILE, or TRIPLE/PROFILE when a target is set; known by the lock cargo keeps there.
fn profiles(folder: &Path) -> Vec<PathBuf> {
    let first = folders(folder);
    let second: Vec<PathBuf> = first.iter().flat_map(|f| folders(f)).collect();
    first
        .into_iter()
        .chain(second)
        .filter(|f| f.join(".cargo-lock").exists() && f.join("build").is_dir())
        .collect()
}

/// Holds cargo's locks of a build folder, so that nothing is copied half written; None while a cargo has one.
fn quiet(folder: &Path) -> Option<Vec<std::fs::File>> {
    let mut locks = Vec::new();
    for profile in profiles(folder) {
        for file in std::fs::read_dir(profile).ok()?.flatten() {
            let name = file.file_name().to_string_lossy().into_owned();
            if name.starts_with(".cargo") && name.ends_with("lock") {
                let lock = std::fs::File::open(file.path()).ok()?;
                lock.try_lock_shared().ok()?;
                locks.push(lock);
            }
        }
    }
    Some(locks)
}

/// A workspace's third-party crates by name, with the folders cargo has their sources in.
type ThirdParty = HashMap<String, Vec<PathBuf>>;

/// The platform the compiler of a workspace runs on and builds for by itself.
pub fn host(root: &Path) -> Option<String> {
    let told = Command::new("rustc")
        .arg("-vV")
        .current_dir(root)
        .output()
        .ok()?;
    let told = String::from_utf8_lossy(&told.stdout).into_owned();
    let host = told.lines().find_map(|line| line.strip_prefix("host: "))?;
    Some(host.to_string())
}

/// A workspace's third-party crates, as cargo resolves them for this machine: those with a source, that need no crate
/// built from a path (one may be patched in below them), and share their name with none. A macro with a build script is
/// left out: it may keep the path of what the script made, in the sibling's folder.
fn third_party(root: &Path) -> Option<ThirdParty> {
    let host = host(root)?;
    let out = Command::new("timeout")
        .args(["30", "cargo", "metadata", "--offline"])
        .args(["--format-version", "1", "--all-features"])
        // without it, a crate only another system needs, never downloaded here, ends it
        .args(["--filter-platform", &host])
        .current_dir(root)
        .stdin(Stdio::null())
        .output()
        .ok()
        .filter(|out| out.status.success())?;
    third_party_in(&serde_json::from_slice(&out.stdout).ok()?)
}

fn third_party_in(metadata: &serde_json::Value) -> Option<ThirdParty> {
    let text = |value: &serde_json::Value| value.as_str().map(str::to_string);
    let mut names: HashMap<String, String> = HashMap::new();
    let mut ours: HashSet<String> = HashSet::new();
    for package in metadata["packages"].as_array()? {
        let id = text(&package["id"])?;
        if package["source"].is_null() {
            ours.insert(id.clone());
        }
        names.insert(id, text(&package["name"])?);
    }
    let nodes = metadata["resolve"]["nodes"].as_array()?;
    // what needs one of ours is ours too, until nothing more is found
    loop {
        let before = ours.len();
        for node in nodes {
            let needs = node["dependencies"].as_array()?;
            if needs
                .iter()
                .any(|d| d.as_str().is_some_and(|d| ours.contains(d)))
            {
                ours.insert(text(&node["id"])?);
            }
        }
        if ours.len() == before {
            break;
        }
    }
    let our_names: HashSet<&String> = ours.iter().filter_map(|id| names.get(id)).collect();
    let mut found = ThirdParty::new();
    let mut tied = HashSet::new();
    for package in metadata["packages"].as_array()? {
        let name = text(&package["name"])?;
        if our_names.contains(&name) {
            continue;
        }
        let targets = package["targets"].as_array()?;
        let has = |kind: &str| {
            targets.iter().any(|t| {
                t["kind"]
                    .as_array()
                    .is_some_and(|k| k.iter().any(|k| k == kind))
            })
        };
        if has("proc-macro") && has("custom-build") {
            tied.insert(name.clone());
        }
        let manifest = PathBuf::from(package["manifest_path"].as_str()?);
        found
            .entry(name)
            .or_default()
            .push(manifest.parent()?.to_path_buf());
    }
    found.retain(|name, _| !tied.contains(name));
    Some(found)
}

/// In each folder: how the last check in it ended.
const LAST_CHECK: &str = ".last-check";

/// Notes how a check in this folder ended: cargo's exit code, and its first lines of error.
pub fn check_ended(folder: &Path, code: i32, errors: &[String]) {
    let note = serde_json::json!({"code": code, "errors": errors}).to_string();
    let whole = folder.join(format!("{LAST_CHECK}.new"));
    if std::fs::write(&whole, note).is_ok() {
        let _ = std::fs::rename(&whole, folder.join(LAST_CHECK));
    }
}

/// How the last check that ended after `since` ended: its code and errors; None when none did.
pub fn last_check(folder: &Path, since: SystemTime) -> Option<(i64, Vec<String>)> {
    let note = folder.join(LAST_CHECK);
    let ended = note.metadata().and_then(|m| m.modified()).ok()?;
    if ended < since {
        return None;
    }
    let note = std::fs::read_to_string(note).ok()?;
    let note: serde_json::Value = serde_json::from_str(&note).ok()?;
    let errors = note["errors"].as_array()?;
    let errors = errors.iter().filter_map(|e| e.as_str().map(str::to_string));
    Some((note["code"].as_i64()?, errors.collect()))
}

/// Removes the folders of workspaces that are gone, beside the one of `root`, and what a start that was killed left half
/// made. The fullest is kept even when its workspace is gone, for the next worktree to begin from; one a cargo or a copy
/// holds is left for the next time.
pub fn prune(home: &Path, root: &Path) {
    let siblings = of_repository(home, root);
    for (folder, workspace) in by_fullness(&siblings).into_iter().skip(1) {
        let Some(_held) = hold(&folder).filter(|_| !workspace.is_dir()) else {
            continue;
        };
        // out of the others' sight first, while it is held: no copy begins from it meanwhile
        let going = siblings.join(format!("{BEING_MADE}gone-{}", std::process::id()));
        if std::fs::rename(&folder, &going).is_ok() {
            let _ = std::fs::remove_dir_all(&going);
        }
    }
    let an_hour = Duration::from_secs(3600);
    for folder in folders(&siblings).into_iter().filter(|f| is_being_made(f)) {
        let begun = std::fs::metadata(&folder).and_then(|m| m.modified());
        if begun.is_ok_and(|at| at.elapsed().is_ok_and(|age| age > an_hour)) {
            let _ = std::fs::remove_dir_all(folder);
        }
    }
}

/// Holds a build folder against every cargo and every copy; None while one has it.
fn hold(folder: &Path) -> Option<Vec<std::fs::File>> {
    let locks = profiles(folder).into_iter().map(|profile| {
        let lock = std::fs::File::open(profile.join(".cargo-lock")).ok()?;
        lock.try_lock().ok().map(|()| lock)
    });
    locks.collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("builds-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("folder");
        dir.canonicalize().expect("canonical")
    }

    fn write(path: &Path, text: &str) {
        std::fs::create_dir_all(path.parent().expect("a folder")).expect("folder");
        std::fs::write(path, text).expect("file");
    }

    #[test]
    fn third_party_is_what_has_a_source_and_needs_nothing_of_ours() {
        let package = |id: &str, name: &str, source: Option<&str>| {
            json!({"id": id, "name": name, "source": source, "manifest_path": format!("/r/{id}/Cargo.toml"),
                   "targets": [{"kind": ["lib"]}]})
        };
        let mut made = package("made", "made", Some("registry+x"));
        made["targets"] = json!([{"kind": ["proc-macro"]}, {"kind": ["custom-build"]}]);
        let node = |id: &str, needs: &[&str]| json!({"id": id, "dependencies": needs});
        let from = Some("registry+x");
        let metadata = json!({
            "packages": [
                package("steps", "steps", None),
                package("patched", "patched", None),
                package("serde", "serde", from),
                package("above", "above", from),
                package("above-that", "above-that", from),
                package("steps-1", "steps", from),
                package("serde-2", "serde", from),
                made,
            ],
            "resolve": {"nodes": [
                node("above-that", &["above"]),
                node("steps", &["above-that", "serde", "steps-1"]),
                node("above", &["patched"]),
                node("patched", &[]), node("serde", &[]), node("steps-1", &[]),
            ]}
        });
        let found = third_party_in(&metadata).expect("resolved");
        let serde = vec![PathBuf::from("/r/serde"), PathBuf::from("/r/serde-2")];
        assert_eq!(found, HashMap::from([("serde".to_string(), serde)]));
        assert_eq!(third_party_in(&json!({"packages": []})), None);
    }

    #[test]
    fn a_folder_being_built_in_is_neither_copied_nor_removed() {
        for profile in ["debug", "x86_64-unknown-linux-gnu/debug"] {
            let folder = scratch("quiet");
            write(&folder.join(profile).join(".cargo-lock"), "");
            std::fs::create_dir_all(folder.join(profile).join("build")).expect("folder");
            assert!(quiet(&folder).is_some());
            assert!(hold(&folder).is_some());
            let lock = std::fs::File::open(folder.join(profile).join(".cargo-lock"));
            let building = lock.expect("lock");
            building.lock().expect("cargo's own hold");
            assert!(
                quiet(&folder).is_none() && hold(&folder).is_none(),
                "{profile}"
            );
        }
    }

    #[test]
    fn a_name_is_short_the_same_everywhere_and_told_apart_by_the_whole_path() {
        // FNV-1a of "/a" by its definition: ((basis ^ 0x2f) * prime ^ 0x61) * prime
        let step = |hash: u64, byte: u64| (hash ^ byte).wrapping_mul(0x0100_0000_01b3);
        let hash = step(step(0xcbf2_9ce4_8422_2325, 0x2f), 0x61);
        assert_eq!(name_of(Path::new("/a")), format!("a-{hash:016x}"));
        assert_ne!(
            name_of(Path::new("/a/steps")),
            name_of(Path::new("/b/steps"))
        );
        assert!(name_of(&PathBuf::from("/").join("é".repeat(120))).len() < 100);
    }

    #[test]
    fn a_gone_workspaces_folder_goes_but_the_last_used_stays_to_begin_from() {
        let base = scratch("prune");
        let home = base.join("home");
        let roots = ["one", "two", "three"].map(|name| base.join(name));
        std::fs::create_dir_all(&roots[0]).expect("a workspace");
        // outside any repository each workspace stands alone: their folders are put beside each other here
        let siblings = target_dir(&home, "bridge", &common_to_worktrees(&roots[0]));
        for (n, root) in roots.iter().enumerate() {
            let folder = siblings.join(name_of(root));
            write(&folder.join(WORKSPACE), &root.display().to_string());
            let used = SystemTime::UNIX_EPOCH + Duration::from_secs(1000 + n as u64);
            let mark = std::fs::File::options()
                .write(true)
                .open(folder.join(WORKSPACE));
            mark.expect("mark").set_modified(used).expect("time");
        }
        std::fs::create_dir_all(siblings.join(".new-1-1")).expect("being made now");
        prune(&home, &roots[0]);
        let left = |n: usize| siblings.join(name_of(&roots[n])).exists();
        assert_eq!([left(0), left(1), left(2)], [true, false, true]);
        assert!(siblings.join(".new-1-1").exists(), "not an hour old");
    }
}
