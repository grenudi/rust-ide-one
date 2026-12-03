//! Proof `agent-trust`: an agent trusts only the folder it works in - the one row Zed itself writes when the author clicks
//! Trust, for that folder (its canonical path, the one Zed is then given), nothing for its parents or other folders,
//! recorded once, in every channel's database that has the table, the author's own rows left as they are, and a
//! running Zed's write lock waited for. The table's schema is captured from Zed 1.30.2's database on the lab (2026-12-03).

mod common;
use rust_ide_one::launch::trust;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

const SCHEMA: &str = "CREATE TABLE \"trusted_worktrees\" (trust_id INTEGER PRIMARY KEY AUTOINCREMENT, absolute_path TEXT, connection_kind TEXT, host TEXT, user TEXT, port INTEGER) STRICT;";

fn sqlite(db: &Path, sql: &str) -> String {
    let out = Command::new("sqlite3")
        .arg(db)
        .arg(sql)
        .output()
        .expect("sqlite3 runs");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).expect("text")
}

/// A Zed data folder with one channel's database holding the table and one row of the author's.
fn zed_data(base: &Path, channel: &str) -> PathBuf {
    let data = base.join("zed-data");
    let db = data.join("db").join(channel).join("db.sqlite");
    std::fs::create_dir_all(db.parent().expect("folder")).expect("db folder");
    std::fs::create_dir_all(data.join("db/0-global")).expect("global");
    sqlite(&db, SCHEMA);
    sqlite(
        &db,
        "INSERT INTO trusted_worktrees (absolute_path) VALUES ('/home/author/own-choice');",
    );
    data
}

fn rows(db: &Path) -> String {
    sqlite(
        db,
        "SELECT absolute_path FROM trusted_worktrees ORDER BY trust_id;",
    )
}

#[test]
fn only_the_folder_is_recorded_and_only_once() {
    let base = common::lint_workspace("trust");
    let data = zed_data(&base, "0-stable");
    let db = data.join("db/0-stable/db.sqlite");
    let folder = base.join("src");

    let first = trust(Path::new("sqlite3"), &data, &folder).expect("trusted");
    trust(Path::new("sqlite3"), &data, &folder).expect("trusted again");

    let expected = format!("/home/author/own-choice\n{}\n", first.display());
    assert_eq!(
        rows(&db),
        expected,
        "his row stays, ours is one, and no parent is there"
    );
    let local = sqlite(
        &db,
        "SELECT count(*) FROM trusted_worktrees WHERE connection_kind IS NULL AND host IS NULL;",
    );
    assert_eq!(
        local.trim(),
        "2",
        "both are local rows, as Zed writes its own"
    );
}

#[test]
fn a_symlinked_folder_is_recorded_as_the_path_zed_is_given() {
    let base = common::lint_workspace("trust-link");
    let data = zed_data(&base, "0-stable");
    let link = base.join("a link with a ' quote");
    std::os::unix::fs::symlink(base.join("src"), &link).expect("symlink");
    let given = trust(Path::new("sqlite3"), &data, &link).expect("trusted");
    assert_eq!(given, base.join("src").canonicalize().expect("canonical"));
    assert!(rows(&data.join("db/0-stable/db.sqlite")).contains(&given.display().to_string()));
}

#[test]
fn every_channel_with_the_table_gets_the_row_and_one_without_is_left() {
    let base = common::lint_workspace("trust-channels");
    let data = zed_data(&base, "0-stable");
    let preview = zed_data(&base, "0-preview");
    assert_eq!(preview, data);
    let bare = data.join("db/0-nightly/db.sqlite");
    std::fs::create_dir_all(bare.parent().expect("folder")).expect("folder");
    sqlite(&bare, "CREATE TABLE unrelated (x);");
    trust(Path::new("sqlite3"), &data, &base.join("src")).expect("trusted");
    for channel in ["0-stable", "0-preview"] {
        assert!(
            rows(&data.join("db").join(channel).join("db.sqlite")).contains("/src"),
            "{channel}"
        );
    }
    assert_eq!(
        sqlite(&bare, "SELECT count(*) FROM sqlite_master;").trim(),
        "1",
        "the other database is untouched"
    );
}

#[test]
fn a_running_zeds_write_lock_is_waited_for() {
    let base = common::lint_workspace("trust-lock");
    let data = zed_data(&base, "0-stable");
    let db = data.join("db/0-stable/db.sqlite");
    let mut holder = Command::new("sqlite3")
        .arg(&db)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .expect("sqlite3 runs");
    use std::io::Write;
    holder
        .stdin
        .as_mut()
        .expect("stdin")
        .write_all(b"BEGIN IMMEDIATE;\n.system sleep 2\nCOMMIT;\n")
        .expect("script");
    std::thread::sleep(Duration::from_millis(500));
    trust(Path::new("sqlite3"), &data, &base.join("src"))
        .expect("it waited for the lock and trusted");
    holder.wait().expect("holder ends");
    assert!(rows(&db).contains("/src"));
}

#[test]
fn a_single_file_is_recorded_as_itself_and_a_missing_path_is_refused() {
    let base = common::lint_workspace("trust-none");
    let data = zed_data(&base, "0-stable");
    assert!(trust(Path::new("sqlite3"), &data, &base.join("nothing")).is_err());
    let file = trust(Path::new("sqlite3"), &data, &base.join("src/lib.rs")).expect("a single file");
    assert_eq!(
        file,
        base.join("src/lib.rs").canonicalize().expect("canonical")
    );
    let rows = rows(&data.join("db/0-stable/db.sqlite"));
    assert!(
        rows.contains(&format!("{}\n", file.display())),
        "the file itself: {rows}"
    );
    assert!(
        !rows.contains(&format!(
            "{}\n",
            base.join("src")
                .canonicalize()
                .expect("canonical")
                .display()
        )),
        "not its folder: {rows}"
    );
}

#[test]
fn before_zeds_first_start_it_says_so() {
    let base = common::lint_workspace("trust-first");
    let err =
        trust(Path::new("sqlite3"), &base.join("no-zed-data"), &base).expect_err("no database yet");
    assert!(
        format!("{err:#}").contains("Zed has not been started yet"),
        "{err:#}"
    );
}
