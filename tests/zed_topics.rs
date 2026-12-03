//! Proof `zed-topics-name-their-reason`: every topic grenudi/zed carries for us is declared in settings/zed-topics.json with
//! why Zed's settings and an extension were not enough (none exist yet, so the list is empty and the check holds).

mod common;
use rust_ide_one::topics::check;

#[test]
fn every_declared_topic_names_why_the_lower_rungs_were_not_enough() {
    let text = std::fs::read_to_string(common::checkout().join("settings/zed-topics.json"))
        .expect("settings/zed-topics.json");
    check(&text).unwrap_or_else(|e| panic!("{e:#}"));
}
