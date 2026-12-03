//! The customization ladder's third rung, checked: a change to Zed's own source (a topic of grenudi/zed, carried by
//! rhizoid) is allowed only where Zed's settings, keymap, tasks, snippets and themes (rung 1) and an extension
//! through Zed's extension API (rung 2) could not do it, and the declaration says why for both. settings/zed-topics.json
//! lists the topics; each names what it does, why rung 1 was not enough, why rung 2 was not enough, and the
//! upstream item it travels with.
use anyhow::{bail, Result};
use serde::Deserialize;

#[derive(Deserialize, Debug)]
pub struct Topic {
    pub name: String,
    pub does: String,
    pub why_not_settings: String,
    pub why_not_extension: String,
    pub upstream_item: String,
}

/// The declared topics, each with every reason named.
pub fn check(json: &str) -> Result<Vec<Topic>> {
    let topics: Vec<Topic> = serde_json::from_str(json)?;
    for t in &topics {
        for (field, text) in [
            ("does", &t.does),
            ("why_not_settings", &t.why_not_settings),
            ("why_not_extension", &t.why_not_extension),
            ("upstream_item", &t.upstream_item),
        ] {
            if text.trim().len() < 12 {
                bail!("topic {}: `{field}` is not said (the ladder needs the reason each lower rung was not enough)", t.name);
            }
        }
    }
    Ok(topics)
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: &str = r#"[{"name":"acp-lsp-proxy","does":"Zed answers ACP's lsp/servers and lsp/request","why_not_settings":"no setting exposes language servers to an agent","why_not_extension":"extensions cannot add methods to Zed's ACP client side","upstream_item":"rust-ide-zed-lsp-topic"}]"#;

    #[test]
    fn a_topic_that_names_every_reason_passes() {
        assert_eq!(check(GOOD).expect("passes").len(), 1);
        assert!(check("[]").expect("no topics yet").is_empty());
    }

    #[test]
    fn a_topic_without_a_reason_is_refused() {
        let bad = GOOD.replace("extensions cannot add methods to Zed's ACP client side", "");
        let err = check(&bad).expect_err("refused");
        assert!(format!("{err}").contains("why_not_extension"), "{err}");
        let missing = r#"[{"name":"x","does":"something long enough","why_not_settings":"a reason long enough","upstream_item":"an item name here"}]"#;
        assert!(check(missing).is_err(), "a missing field is refused too");
    }
}
