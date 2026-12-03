//! Proof `claude-agent-declared`: the Zed settings the composition installs declare the Claude Agent from Zed's
//! ACP registry (`agent_servers.claude-acp`, type `registry`). rust-ide-zed writes Zed's settings.json whole from
//! these on every launch, so an agent the author added in Zed's own settings is dropped unless the composition
//! declares it; without it Zed says "Custom agent server `claude-acp` is not registered" (2026-12-03, research
//! ide-threads-claude-agent-dropped).

mod common;
use serde_json::Value;

#[test]
fn the_installed_zed_settings_declare_the_claude_agent() {
    let path = common::installed().join("zed-settings.json");
    let zed: Value = serde_json::from_str(
        &std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display())),
    )
    .expect("JSON");
    assert_eq!(
        zed["agent_servers"]["claude-acp"]["type"].as_str(),
        Some("registry"),
        "{} does not declare the Claude Agent from the registry: {}",
        path.display(),
        zed["agent_servers"]
    );
}
