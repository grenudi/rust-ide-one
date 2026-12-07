//! Proof `arch-package-declares-its-needs` (decision 2026-12-07-rust-ide-one-is-an-arch-package): rust-ide-one is an Arch
//! package whose every need pacman satisfies. Each server and lint of the one language table (settings/languages.json)
//! names the Arch package that holds it (`arch`), and the package's declaration (packaging/arch/.SRCINFO, what
//! `makepkg --printsrcinfo` prints from the PKGBUILD) depends on each of them, so no program the composition starts is
//! owned by anything but pacman. The conveyor reads packaging/conveyor.toml to publish it.
//!
//! Failing on purpose until backlog rust-ide-arch-package is built: the table has no `arch` names and there is no
//! packaging/ yet. It reads files only; it needs no install.

mod common;
use serde_json::Value;
use std::collections::BTreeSet;

/// Every package the table names: one per server and per lint, from its `arch` field.
fn table_arch_names() -> (BTreeSet<String>, Vec<String>) {
    let text = std::fs::read_to_string(common::checkout().join("settings/languages.json")).expect("the language table");
    let table: Value = serde_json::from_str(&text).expect("the table is JSON");
    let mut names = BTreeSet::new();
    let mut unnamed = Vec::new();
    for section in ["servers", "lints"] {
        for (name, entry) in table[section].as_object().expect("a section of the table") {
            match entry["arch"].as_str() {
                Some(arch) => {
                    names.insert(arch.to_string());
                }
                None => unnamed.push(format!("{section}.{name}")),
            }
        }
    }
    (names, unnamed)
}

/// The packages the declaration depends on, required or optional (an optdepends line is `NAME: why`).
fn srcinfo_needs() -> BTreeSet<String> {
    let path = common::checkout().join("packaging/arch/.SRCINFO");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|_| panic!("{} - the package's declaration", path.display()));
    text.lines()
        .filter_map(|line| line.trim().split_once(" = "))
        .filter(|(key, _)| *key == "depends" || *key == "optdepends")
        .map(|(_, value)| {
            let name = value.split(':').next().unwrap_or(value);
            name.split(|c| c == '<' || c == '>' || c == '=').next().unwrap_or(name).trim().to_string()
        })
        .collect()
}

#[test]
fn every_server_and_lint_names_its_arch_package() {
    let (_, unnamed) = table_arch_names();
    assert!(unnamed.is_empty(), "no Arch package named for: {unnamed:?}");
}

#[test]
fn the_package_depends_on_every_named_package() {
    let (names, _) = table_arch_names();
    let needs = srcinfo_needs();
    let missing: Vec<_> = names.difference(&needs).collect();
    assert!(missing.is_empty(), "named in the table, not declared to pacman: {missing:?}");
}

#[test]
fn the_conveyor_has_the_declaration() {
    let path = common::checkout().join("packaging/conveyor.toml");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|_| panic!("{} - what the conveyor reads", path.display()));
    let declaration: toml::Value = toml::from_str(&text).expect("conveyor.toml is TOML");
    assert_eq!(
        declaration["arch"]["pkgbuild"].as_str(),
        Some("packaging/arch/PKGBUILD"),
        "the conveyor builds the PKGBUILD in this project"
    );
}
