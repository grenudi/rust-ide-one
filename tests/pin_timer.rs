//! Proof `pin-timer`. On Arch (decision 2026-12-07-rust-ide-one-is-an-arch-package) the weekly pin move gives way to a
//! weekly proof of the package against current Arch in a clean container (.github/workflows/arch-package.yml); the
//! nix install's proofs below hold until it retires (backlog rust-ide-retire-nix-install). For the nix install: the
//! composition keeps a weekly user timer for the pin move, the units are valid to systemd, the
//! service runs the installed job, and the install app has linked them (enabling the timer is one command, and
//! `systemctl --user list-timers` says whether it is on). The job itself is proved by its first scheduled run.

mod common;
use std::process::Command;

fn unit(name: &str) -> String {
    std::fs::read_to_string(common::installed().join("share/systemd/user").join(name))
        .unwrap_or_else(|e| panic!("{name}: {e}"))
}

#[test]
fn the_timer_is_weekly_and_catches_up() {
    if common::is_package() {
        return; // the nix install's timer: on Arch, the_package_is_proved_weekly
    }
    let timer = unit("rust-ide-pin-move.timer");
    assert!(timer.contains("OnCalendar=Mon "), "weekly: {timer}");
    assert!(
        timer.contains("Persistent=true"),
        "a missed week runs at the next start: {timer}"
    );
    assert!(timer.contains("WantedBy=timers.target"));
}

#[test]
fn the_service_runs_the_installed_job_and_the_job_exists() {
    if common::is_package() {
        return; // the nix install's timer: on Arch, the_package_is_proved_weekly
    }
    let service = unit("rust-ide-pin-move.service");
    let declared =
        std::fs::read_to_string(common::plugin().join("install-root")).expect("install-root");
    assert!(
        service.contains(&format!(
            "ExecStart=%h/.local/share/{}/bin/rust-ide-pin-move",
            declared.trim()
        )),
        "{service}"
    );
    assert!(
        common::installed().join("bin/rust-ide-pin-move").exists(),
        "the job is in the install"
    );
}

#[test]
fn systemd_accepts_the_units() {
    if common::is_package() {
        return; // the nix install's timer: on Arch, the_package_is_proved_weekly
    }
    // the units as installed, with the job's path (a file of the real install) swapped for one that exists anywhere
    let dir = common::checkout().join("target/pin-timer-units");
    std::fs::create_dir_all(&dir).expect("folder");
    let service = unit("rust-ide-pin-move.service")
        .lines()
        .map(|l| {
            if l.starts_with("ExecStart=") {
                "ExecStart=/bin/true"
            } else {
                l
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    std::fs::write(dir.join("rust-ide-pin-move.service"), service).expect("service");
    std::fs::write(
        dir.join("rust-ide-pin-move.timer"),
        unit("rust-ide-pin-move.timer"),
    )
    .expect("timer");
    let out = Command::new("systemd-analyze")
        .args(["--user", "verify"])
        .arg(dir.join("rust-ide-pin-move.service"))
        .arg(dir.join("rust-ide-pin-move.timer"))
        .output()
        .expect("systemd-analyze runs");
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success() && !said.contains("rust-ide-pin-move"),
        "{said}"
    );
}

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
