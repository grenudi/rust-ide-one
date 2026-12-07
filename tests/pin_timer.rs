//! Proof `pin-timer`. On Arch (decision 2026-12-07-rust-ide-one-is-an-arch-package) the weekly pin move of the nix
//! install gave way to a weekly proof of the package against current Arch in a clean container
//! (.github/workflows/arch-package.yml): a moved Arch package that breaks the composition shows within a week.

mod common;

#[test]
fn the_package_is_proved_weekly() {
    let text =
        std::fs::read_to_string(common::checkout().join(".github/workflows/arch-package.yml"))
            .expect("the package's workflow");
    // GitHub's schedule: a cron line under `schedule:`, once a week (day-of-week field set)
    let cron = text
        .lines()
        .find_map(|l| l.trim().strip_prefix("- cron: "))
        .expect("a schedule in arch-package.yml");
    let fields: Vec<&str> = cron.trim_matches(['\'', '"']).split_whitespace().collect();
    assert_eq!(fields.len(), 5, "a cron line: {cron}");
    assert!(
        fields[2] == "*" && fields[3] == "*" && fields[4] != "*",
        "weekly: {cron}"
    );
}
