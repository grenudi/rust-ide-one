//! rust-ide-compdb: the compilation database of a kernel build (src/compdb.rs), written where clangd finds it. Its whole
//! invocation surface is the declaration below.
use anyhow::{anyhow, Result};
use argenv_resolve::*;
use std::path::PathBuf;

contract! {
    HELP: bool = Input {
        key: "help",
        ty: Type::Bool,
        default: Some(false),
        arg: Some(Arg::pair("help", 'h')),
        summary: "Show this help and exit",
        ..Input::EMPTY
    };
    OBJTREE: String = Input {
        key: "objtree",
        ty: Type::Path,
        arg: Some(Arg { value_name: "DIR", ..Arg::long("objtree") }),
        summary: "The object tree of the kernel build (its O= folder, holding .config and kbuild's .NAME.o.cmd records): the database is exactly the config that was built there",
        ..Input::EMPTY
    };
    WRITE: String = Input {
        key: "write",
        ty: Type::Path,
        arg: Some(Arg { value_name: "FILE", ..Arg::long("write") }),
        summary: "The compile_commands.json to write, in the source worktree's root (a new file renamed over the old one); it is not made unless this is given",
        ..Input::EMPTY
    };
}

fn main() {
    if let Err(e) = run() {
        eprintln!("rust-ide-compdb: {e:#}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    assert!(
        Contract::problems().is_empty(),
        "declaration errors: {:#?}",
        Contract::problems()
    );
    let asked = Contract::parse_and_lint(OnProblems::FailOnError);
    if Contract::HELP.get_from_or_default(&asked) == Some(true) {
        print!("{}", usage());
        return Ok(());
    }
    let objtree = Contract::OBJTREE
        .get_from_or_default(&asked)
        .filter(|p| !p.is_empty())
        .ok_or_else(|| anyhow!("--objtree DIR names the kernel build's object tree"))?;
    let write = Contract::WRITE
        .get_from_or_default(&asked)
        .filter(|p| !p.is_empty())
        .map(PathBuf::from)
        .ok_or_else(|| anyhow!("--write FILE names the compile_commands.json to make"))?;
    let entries = rust_ide_one::compdb::database(&PathBuf::from(objtree))?;
    let staged = write.with_extension(format!("json.{}.tmp", std::process::id()));
    std::fs::write(&staged, serde_json::to_string_pretty(&entries)?)?;
    std::fs::rename(&staged, &write)?;
    println!("{}: {} compiles", write.display(), entries.len());
    Ok(())
}

fn usage() -> String {
    let mut text = String::from(
        "usage: rust-ide-compdb --objtree DIR --write FILE\n\nThe compilation database of a kernel build, from kbuild's own records.\n\n",
    );
    for record in Contract::records() {
        text.push_str(&format!(
            "  {:<22} {}\n",
            record.usage(),
            record.summary.as_deref().unwrap_or("")
        ));
    }
    text
}
