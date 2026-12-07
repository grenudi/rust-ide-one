//! Proof `settings-one-owner` (decision 2026-12-03-one-owner-per-zed-setting): the composition writes Zed's
//! global layer (global_settings.json, read below the author's settings.json) and never his file; his keys override
//! ours per key by Zed's own merge. Proved here: the layer carries the declaration with a header that says whose it is;
//! a launch leaves his settings.json byte for byte as it is; the one-time move out of the old whole-file write takes out
//! only the copies and keeps his keys and comments; `--settings` shows his overrides and his own keys; `--promote` is
//! the deliberate way into a declaration file. Zed's reading order is read from its source (research
//! zed-settings-layers); that Zed shows his key over ours is Zed's merge, not re-proved here. The built launcher runs
//! against the installed composition's declaration, with Zed itself replaced by `true` (a second Zed cannot start
//! while the author's runs: backlog rust-ide-live-zed-under-cargo-test) and a data home of its own.
mod common;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// The declaration the installed command hands the launcher: for the package, the file in the installed place (its
/// programs are built to read it there); for the nix install, read from its wrapper (the one place it is named).
fn installed_config() -> Value {
    if common::is_package() {
        let path = common::installed().join("rust-ide-zed.json");
        return serde_json::from_str(&std::fs::read_to_string(&path).expect("config"))
            .expect("JSON");
    }
    let wrapper =
        std::fs::read_to_string(common::installed().join("bin/rust-ide-zed")).expect("wrapper");
    let line = wrapper
        .lines()
        .find(|l| l.contains("RUST_IDE_ZED_CONFIG-"))
        .expect("the wrapper sets RUST_IDE_ZED_CONFIG");
    let path = line.split('\'').nth(1).expect("quoted path");
    serde_json::from_str(&std::fs::read_to_string(path).expect("config")).expect("JSON")
}

struct Home {
    data: PathBuf,
    config: PathBuf,
}

impl Home {
    fn new(name: &str, declared: &Value) -> Home {
        let base = std::env::var_os("AGENT_BUILD")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir)
            .join(format!("settings-owner-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).expect("dir");
        let settings = base.join("declared.json");
        std::fs::write(&settings, declared.to_string()).expect("declared");
        let mut config = installed_config();
        config["zed"] = json!("/usr/bin/true");
        config["settings"] = json!(settings);
        let config_path = base.join("rust-ide-zed.json");
        std::fs::write(&config_path, config.to_string()).expect("config");
        Home {
            data: base,
            config: config_path,
        }
    }

    fn settings_file(&self) -> PathBuf {
        self.data.join("rust-ide-one/zed/config/settings.json")
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_rust-ide-zed"))
            .env("RUST_IDE_ZED_CONFIG", &self.config)
            // the lab's HDMI-A-2 as /sys/class/drm had it on 2026-12-07 (a 23.8-inch monitor), not the machine's
            .env(
                "RUST_IDE_DRM",
                common::checkout().join("tests/fixtures/drm"),
            )
            .env("XDG_DATA_HOME", &self.data)
            .env_remove("CLAUDE_CODE_SESSION_ID")
            .args(args)
            .output()
            .expect("runs")
    }

    fn read(&self) -> String {
        std::fs::read_to_string(self.settings_file()).expect("settings.json")
    }

    fn write(&self, text: &str) {
        std::fs::create_dir_all(self.settings_file().parent().unwrap()).unwrap();
        std::fs::write(self.settings_file(), text).unwrap();
    }
}

fn declared() -> Value {
    json!({
        "auto_update": false,
        "lsp": {"tombi": {"binary": {"path": "/nix/store/n-tombi"}}},
        "auto_install_extensions": {"toml": true}
    })
}

fn launch(home: &Home) -> Output {
    let out = home.run(&["--size", "17", "/tmp"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    out
}

fn global(home: &Home) -> String {
    std::fs::read_to_string(
        home.data
            .join("rust-ide-one/zed/config/global_settings.json"),
    )
    .expect("global_settings.json")
}

fn json_of(text: &str) -> Value {
    let parsed: Option<Value> =
        jsonc_parser::parse_to_serde_value(text, &Default::default()).expect("JSONC");
    parsed.expect("a value")
}

#[test]
fn the_layer_carries_the_declaration_and_says_whose_it_is() {
    let home = Home::new("layer", &declared());
    launch(&home);
    let text = global(&home);
    assert!(text.starts_with("// Written by rust-ide-zed"), "{text}");
    let v = json_of(&text);
    assert_eq!(v["lsp"]["tombi"]["binary"]["path"], "/nix/store/n-tombi");
    assert_eq!(v["auto_install_extensions"]["toml"], true);
    assert_eq!(
        v["buffer_font_size"], 17,
        "the size rule's key is the composition's"
    );
    assert!(
        !home.settings_file().exists(),
        "a launch makes no settings.json of his"
    );
}

#[test]
fn a_launch_leaves_his_settings_file_exactly_as_it_is() {
    let home = Home::new("untouched", &declared());
    launch(&home);
    let his = "// my own\n{\n  \"theme\": \"One Dark\", // I like it\n  \"auto_update\": true,\n  \"vim_mode\": true,\n}\n";
    home.write(his);
    launch(&home);
    launch(&home);
    assert_eq!(
        home.read(),
        his,
        "his file, comments, trailing comma and the key that overrides ours, are his"
    );
}

#[test]
fn the_old_whole_file_write_is_moved_out_of_his_file_once() {
    let home = Home::new("migrate", &declared());
    let old = "// my own\n{\n  \"auto_update\": false,\n  \"buffer_font_size\": 21,\n  \"lsp\": {\"tombi\": {\"binary\": {\"path\": \"/nix/store/old-tombi\"}}},\n  \"theme\": \"One Dark\", // I like it\n  \"auto_install_extensions\": {\"toml\": true}\n}\n";
    home.write(old);
    let out = launch(&home);
    let after = home.read();
    assert!(
        after.contains("// my own") && after.contains("// I like it"),
        "{after}"
    );
    assert_eq!(json_of(&after), json!({"theme": "One Dark"}), "{after}");
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("/lsp/tombi/binary/path"),
        "and it is said: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let him_again = format!(
        "{}\n",
        after
            .trim_end()
            .replace("\"theme\"", "\"auto_update\": true, \"theme\"")
    );
    home.write(&him_again);
    launch(&home);
    assert_eq!(
        home.read(),
        him_again,
        "the move is once: a key he sets after it stays"
    );
}

#[test]
fn what_he_overrides_and_what_is_only_his_is_shown_and_promoting_is_deliberate() {
    let home = Home::new("promote", &declared());
    launch(&home);
    home.write("{\"theme\": \"One Dark\", \"auto_update\": true}\n");
    let shown: Value = serde_json::from_slice(&home.run(&["--settings"]).stdout).expect("JSON");
    assert_eq!(
        shown["not_in_the_composition"],
        json!({"/theme": "One Dark"}),
        "{shown}"
    );
    assert_eq!(
        shown["overrides_the_composition"],
        json!([{"key": "/auto_update", "his": true, "composition": false}]),
        "{shown}"
    );
    let target: &Path = &home.data.join("zed.json");
    std::fs::write(target, "{\n  \"auto_update\": false\n}\n").unwrap();
    let refused = home.run(&["--promote", "/theme"]);
    assert!(!refused.status.success(), "no --into is refused");
    let owned = home.run(&[
        "--promote",
        "/auto_update",
        "--into",
        target.to_str().unwrap(),
    ]);
    assert!(
        !owned.status.success(),
        "a key the composition owns is refused"
    );
    let done = home.run(&["--promote", "/theme", "--into", target.to_str().unwrap()]);
    assert!(
        done.status.success(),
        "{}",
        String::from_utf8_lossy(&done.stderr)
    );
    let written: Value = serde_json::from_str(&std::fs::read_to_string(target).unwrap()).unwrap();
    assert_eq!(written, json!({"auto_update": false, "theme": "One Dark"}));
}

#[test]
fn a_settings_file_that_is_not_json_stops_the_move_and_is_left_as_it_is() {
    let home = Home::new("broken", &declared());
    home.write("{ not json");
    let out = home.run(&["--size", "17", "/tmp"]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("not JSON"));
    assert_eq!(
        home.read(),
        "{ not json",
        "his file is never overwritten to get past that"
    );
}

#[test]
fn the_move_is_met_again_when_his_file_is_mended_after_a_failed_start() {
    let home = Home::new("mend", &declared());
    home.write("{ not json");
    assert!(!home.run(&["--size", "17", "/tmp"]).status.success());
    home.write("{\"auto_update\": false, \"theme\": \"One Dark\"}\n");
    launch(&home);
    assert_eq!(
        json_of(&home.read()),
        json!({"theme": "One Dark"}),
        "the copy goes at the start after the mending"
    );
}
