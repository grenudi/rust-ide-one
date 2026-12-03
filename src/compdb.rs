//! The compilation database of a kernel build, made from the build's own record. Kbuild keeps, beside every object it
//! compiled, a `.NAME.o.cmd` file in the object tree whose `savedcmd_` line is the exact command and whose `source_` line
//! names the file: that is the config that was built, nothing re-derived. The kernel's own `gen_compile_commands.py` reads
//! the same files; ours is this module, because our work depends on no Python (practice 21) and `bear` would need the
//! whole kernel built again under it.
//!
//! (kbuild writes `savedcmd_` since Linux 6.9; an older tree is refused as having no records.)
//!
//! clangd reads the database from the source root (or the folder it is told); the build tooling that owns the kernel builds
//! runs `rust-ide-compdb` after a build and puts the file where the source worktree's root is.
use anyhow::{bail, Context, Result};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// One compile of the build: the command as kbuild ran it, from the object tree, and the file it compiled.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Entry {
    pub command: String,
    pub file: PathBuf,
}

/// The first `savedcmd_` and `source_` lines of a `.cmd` file's text: the entry when it is a C or assembly compile,
/// else nothing (linking, archives, host checks, objcopy and the like are not compiles of a source file).
pub fn entry_of(cmd_file: &str, objtree: &Path) -> Option<Entry> {
    let mut command = None;
    let mut source = None;
    for line in cmd_file.lines() {
        if command.is_none() && line.starts_with("savedcmd_") {
            command = line.split_once(" := ").map(|(_, c)| c.trim());
        } else if source.is_none() && line.starts_with("source_") {
            source = line.split_once(" := ").map(|(_, s)| s.trim());
        }
        if command.is_some() && source.is_some() {
            break;
        }
    }
    let (command, source) = (command?, source?);
    // What kbuild chains after the compile (objtool, a fixdep) is not part of it.
    let command = command.split(" ; ").next()?.trim();
    let program = command.split_whitespace().next()?;
    let program = program.rsplit('/').next()?;
    let compiler = program == "cc"
        || program.starts_with("clang")
        || program.starts_with("gcc")
        || program.ends_with("-gcc")
        || program.ends_with("-clang");
    let compiled = source.ends_with(".c") || source.ends_with(".S");
    if !compiler || !compiled {
        return None;
    }
    let file = Path::new(source);
    let file = if file.is_absolute() {
        file.to_path_buf()
    } else {
        objtree.join(file)
    };
    Some(Entry {
        command: command.to_string(),
        file,
    })
}

/// Every `.cmd` file under the object tree (kbuild writes them as `.NAME.o.cmd` beside the objects).
fn cmd_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
    for item in std::fs::read_dir(dir)
        .with_context(|| format!("{}", dir.display()))?
        .flatten()
    {
        let path = item.path();
        let kind = item.file_type()?;
        if kind.is_dir() {
            cmd_files(&path, out)?;
        } else if path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.starts_with('.') && n.ends_with(".o.cmd"))
        {
            out.push(path);
        }
    }
    Ok(())
}

/// The database of the build in `objtree`, sorted by file, as clangd reads it (command form, run from the object tree).
pub fn database(objtree: &Path) -> Result<Vec<Value>> {
    let objtree = objtree
        .canonicalize()
        .with_context(|| format!("{}", objtree.display()))?;
    if !objtree.join(".config").is_file() {
        bail!(
            "{} holds no .config: it is not the object tree of a kernel build (O=...)",
            objtree.display()
        );
    }
    let mut files = Vec::new();
    cmd_files(&objtree, &mut files)?;
    let mut entries: Vec<Entry> = Vec::new();
    for file in &files {
        let text = std::fs::read_to_string(file).with_context(|| format!("{}", file.display()))?;
        entries.extend(entry_of(&text, &objtree));
    }
    if entries.is_empty() {
        bail!(
            "{} has no compile records (.NAME.o.cmd): was a kernel built there?",
            objtree.display()
        );
    }
    // A source compiled more than once (lib/fdt_ro.c for the kernel, the EFI stub and the early boot code) keeps every compile:
    // clangd takes the first entry of a file and the order here is the same at every run.
    entries.sort_by(|a, b| (&a.file, &a.command).cmp(&(&b.file, &b.command)));
    entries.dedup();
    Ok(entries
        .into_iter()
        .map(|e| json!({"directory": objtree, "command": e.command, "file": e.file}))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    // Captured from a walleye build (out-drv, the first lines of kbuild's own records).
    const C: &str = include_str!("../tests/fixtures/kbuild/.qcom_aoss.o.cmd");
    const S: &str = include_str!("../tests/fixtures/kbuild/.head.o.cmd");
    const ARCHIVE: &str = include_str!("../tests/fixtures/kbuild/.built-in.a.cmd");

    #[test]
    fn a_c_compile_is_an_entry_with_the_command_kbuild_ran_and_its_source() {
        let e = entry_of(C, Path::new("/o")).expect("an entry");
        assert!(
            e.command
                .starts_with("clang -Wp,-MMD,drivers/soc/qcom/.qcom_aoss.o.d"),
            "{}",
            e.command
        );
        assert!(e.command.contains("--target=aarch64-linux-gnu"));
        assert!(
            e.file.ends_with("drivers/soc/qcom/qcom_aoss.c"),
            "{}",
            e.file.display()
        );
        assert!(e.file.is_absolute());
    }

    #[test]
    fn an_assembly_compile_is_one_too_and_an_archive_is_not() {
        assert!(entry_of(S, Path::new("/o")).is_some_and(|e| e.file.ends_with("head.S")));
        assert_eq!(entry_of(ARCHIVE, Path::new("/o")), None);
    }

    #[test]
    fn what_kbuild_chains_after_the_compile_is_cut_off() {
        let text = "savedcmd_x.o := clang -c -o x.o /s/x.c ; ./tools/objtool/objtool --hacks x.o\n\nsource_x.o := /s/x.c\n";
        assert_eq!(
            entry_of(text, Path::new("/o")).unwrap().command,
            "clang -c -o x.o /s/x.c"
        );
    }

    #[test]
    fn a_relative_source_is_the_object_trees() {
        let text = "savedcmd_x.o := gcc -c x.c\nsource_x.o := gen/x.c\n";
        assert_eq!(
            entry_of(text, Path::new("/o")).unwrap().file,
            Path::new("/o/gen/x.c")
        );
    }

    #[test]
    fn a_folder_that_is_no_kernel_build_is_refused() {
        let err = database(&std::env::temp_dir()).unwrap_err();
        assert!(format!("{err}").contains("no .config"), "{err}");
    }

    #[test]
    fn a_source_compiled_twice_keeps_both_and_the_order_is_the_same_every_run() {
        let tree = std::env::temp_dir().join(format!("compdb-twice-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tree);
        std::fs::create_dir_all(tree.join("lib")).unwrap();
        std::fs::create_dir_all(tree.join("arch/pi")).unwrap();
        std::fs::write(tree.join(".config"), "CONFIG_ARM64=y\n").unwrap();
        std::fs::write(tree.join("lib/.fdt_ro.o.cmd"), "savedcmd_lib/fdt_ro.o := clang -c -o lib/fdt_ro.o /s/lib/fdt_ro.c\nsource_lib/fdt_ro.o := /s/lib/fdt_ro.c\n").unwrap();
        std::fs::write(tree.join("arch/pi/.lib-fdt_ro.o.cmd"), "savedcmd_arch/pi/lib-fdt_ro.o := clang-21 -ffreestanding -c -o arch/pi/lib-fdt_ro.o /s/lib/fdt_ro.c\nsource_arch/pi/lib-fdt_ro.o := /s/lib/fdt_ro.c\n").unwrap();
        std::fs::write(
            tree.join("lib/.x.o.cmd"),
            "savedcmd_lib/x.o := clang -c /s/lib/x.c\nsource_lib/x.o := /s/lib/x.c\n",
        )
        .unwrap();
        let first = database(&tree).unwrap();
        assert_eq!(first.len(), 3, "both compiles of fdt_ro.c stay: {first:?}");
        assert_eq!(first, database(&tree).unwrap());
        let _ = std::fs::remove_dir_all(&tree);
    }
}
