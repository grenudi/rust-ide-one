//! rust-ide-compose: the composition's installed files (src/compose.rs), composed from a checkout's settings/ at a
//! package's build. Its whole invocation surface is the declaration below.
use anyhow::{anyhow, Result};
use argenv_resolve::*;
use rust_ide_one::compose::{compose, write, Places};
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
    SETTINGS: String = Input {
        key: "settings",
        ty: Type::Path,
        arg: Some(Arg { value_name: "DIR", ..Arg::long("settings") }),
        summary: "The checkout's settings folder (languages.json, zed.json, rust-analyzer.toml, scale.json, desktop.json)",
        ..Input::EMPTY
    };
    ROOT: String = Input {
        key: "root",
        ty: Type::Path,
        arg: Some(Arg { value_name: "DIR", ..Arg::long("root") }),
        summary: "The place the package installs the composition (/usr/lib/rust-ide-one): what the files name",
        ..Input::EMPTY
    };
    BIN: String = Input {
        key: "bin",
        ty: Type::Path,
        arg: Some(Arg { value_name: "DIR", ..Arg::long("bin") }),
        summary: "The system's programs: zeditor, rust-analyzer, every server and lint (/usr/bin)",
        ..Input::EMPTY
    };
    OUT: String = Input {
        key: "out",
        ty: Type::Path,
        arg: Some(Arg { value_name: "DIR", ..Arg::long("out") }),
        summary: "Where the files are written: the package's copy of --root ($pkgdir/usr/lib/rust-ide-one)",
        ..Input::EMPTY
    };
}

fn main() {
    if let Err(e) = run() {
        eprintln!("rust-ide-compose: {e:#}");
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
    let path = |input: &Input<String>, name: &str| {
        input
            .get_from_or_default(&asked)
            .filter(|p| !p.is_empty())
            .map(PathBuf::from)
            .ok_or_else(|| anyhow!("--{name} DIR is needed"))
    };
    let places = Places {
        root: path(&Contract::ROOT, "root")?,
        bin: path(&Contract::BIN, "bin")?,
    };
    let files = compose(&path(&Contract::SETTINGS, "settings")?, &places)?;
    let out = path(&Contract::OUT, "out")?;
    write(&files, &out)?;
    println!("{}: {} files", out.display(), files.len());
    Ok(())
}

fn usage() -> String {
    let mut text = String::from(
        "usage: rust-ide-compose --settings DIR --root DIR --bin DIR --out DIR\n\nThe composition's installed files, composed from settings/.\n\n",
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
