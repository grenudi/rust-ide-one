//! Proof `no-client-options`: no client carries rust-analyzer options - Zed's settings and the plugin's
//! language-server and bridge declarations only start the wrapper. Reads the files the package composes and the
//! plugin's own files, so a client that sent options (which would beat the one settings file) is caught.

mod common;
use serde_json::Value;

fn json(path: &std::path::Path) -> Value {
    serde_json::from_str(
        &std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display())),
    )
    .expect("JSON")
}

const OPTION_KEYS: &[&str] = &[
    "initialization_options",
    "initializationOptions",
    "settings",
    "env",
    "args",
];

#[test]
fn zed_settings_name_only_the_wrapper() {
    let zed = json(&common::installed().join("zed-settings.json"));
    let analyzer = &zed["lsp"]["rust-analyzer"];
    let wrapper = common::installed().join("bin/rust-ide-analyzer");
    assert_eq!(
        std::fs::canonicalize(analyzer["binary"]["path"].as_str().expect("binary.path"))
            .expect("it exists"),
        std::fs::canonicalize(wrapper).expect("the wrapper is installed"),
        "Zed starts the installed wrapper"
    );
    let keys: Vec<&String> = analyzer.as_object().expect("object").keys().collect();
    assert_eq!(
        keys,
        ["binary"],
        "Zed's rust-analyzer entry holds nothing but its binary: {keys:?}"
    );
    let binary: Vec<&String> = analyzer["binary"]
        .as_object()
        .expect("object")
        .keys()
        .collect();
    assert_eq!(
        binary,
        ["path"],
        "and the binary nothing but its path: {binary:?}"
    );
}

#[test]
fn the_plugin_declares_launchers_and_no_options() {
    let lsp = json(&common::plugin().join(".lsp.json"));
    for (kind, server) in lsp.as_object().expect("servers") {
        let server = server.as_object().expect("a server");
        let keys: Vec<&String> = server.keys().collect();
        assert_eq!(
            keys,
            ["args", "command", "extensionToLanguage"],
            "{kind}: a server is a launcher, the server's name and its files, nothing else"
        );
        assert_eq!(
            server["command"], "${CLAUDE_PLUGIN_ROOT}/bin/rust-ide-server",
            "{kind}"
        );
        assert_eq!(
            server["args"].as_array().map(Vec::len),
            Some(1),
            "{kind}: the argument names the server, no option"
        );
    }

    let mcp = json(&common::plugin().join(".mcp.json"));
    let bridge = mcp["mcpServers"]["rust"].as_object().expect("server rust");
    for key in OPTION_KEYS {
        assert!(!bridge.contains_key(*key), ".mcp.json carries `{key}`");
    }
    assert_eq!(
        bridge["command"],
        "${CLAUDE_PLUGIN_ROOT}/bin/rust-ide-front"
    );
    let manifest = json(&common::plugin().join(".claude-plugin/plugin.json"));
    assert!(
        manifest.get("lspServers").is_none(),
        "lspServers live in .lsp.json, once"
    );
    assert!(
        manifest.get("version").is_none(),
        "the package (packaging/arch/PKGBUILD) owns the version, plugin.json names none"
    );
}

#[test]
fn this_repository_enables_the_plugin_for_its_own_sessions() {
    let settings = json(&common::checkout().join(".claude/settings.json"));
    // The key is the plugin's name, an ASCII at sign and the marketplace's name, byte for byte: a look-alike
    // character (a fullwidth at sign) would never match.
    let plugin = json(&common::plugin().join(".claude-plugin/plugin.json"));
    let marketplace = json(&common::checkout().join(".claude-plugin/marketplace.json"));
    let key = format!(
        "{}\u{40}{}",
        plugin["name"].as_str().expect("name"),
        marketplace["name"].as_str().expect("name")
    );
    assert!(key.is_ascii(), "the key is ASCII: {key}");
    let enabled = settings["enabledPlugins"]
        .as_object()
        .expect("enabledPlugins");
    assert_eq!(
        enabled.keys().collect::<Vec<_>>(),
        [&key],
        "enabledPlugins holds exactly the plugin's key"
    );
    assert_eq!(enabled[&key], true);
    assert_eq!(
        settings["extraKnownMarketplaces"]["rust-ide-one"]["source"]["repo"],
        "grenudi/rust-ide-one"
    );
    assert_eq!(
        marketplace["plugins"][0]["source"], "./plugin",
        "the marketplace points at the plugin's folder"
    );
}
