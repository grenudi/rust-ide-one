//! The process table, read from /proc: who a bridge started, whether they run, what they hold.
use std::path::{Path, PathBuf};
use std::process::Command;

/// How many jobs each cargo that an agent's language server starts may run at once.
const CARGO_JOBS: &str = "2";

/// A program to start for agents so that the machine's person never waits for it: it and all it starts run at the
/// lowest CPU priority and the idle I/O class, and each cargo it starts builds with two jobs, not one per core. The
/// programs a session starts stand ahead of the person's own (ananicy gives the desktop app's -8), hence a step of 40:
/// a smaller one would leave them level or ahead. `nice` and `ionice` become the program, so its pid is the child's.
pub fn below_the_desk(program: &Path) -> Command {
    let mut command = Command::new("nice");
    command
        .args(["-n", "40", "ionice", "-c", "3"])
        .arg(program)
        .env("CARGO_BUILD_JOBS", CARGO_JOBS);
    command
}

/// A process's nice value.
pub fn nice_of(pid: u32) -> Option<i32> {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    // after the name, which may hold spaces: the state is field 3, the nice value field 19
    stat.rsplit(") ")
        .next()?
        .split_whitespace()
        .nth(16)?
        .parse()
        .ok()
}

/// Running: its /proc entry exists and is not a zombie (an exited child waits for its parent to collect it).
pub fn alive(pid: u32) -> bool {
    let Ok(stat) = std::fs::read_to_string(format!("/proc/{pid}/stat")) else {
        return false;
    };
    stat.rsplit(") ")
        .next()
        .is_some_and(|rest| !rest.starts_with('Z'))
}

/// Every process whose parent is a thread of `pid`.
fn children(pid: u32) -> Vec<u32> {
    let mut found = Vec::new();
    for task in std::fs::read_dir(format!("/proc/{pid}/task"))
        .into_iter()
        .flatten()
        .flatten()
    {
        let text = std::fs::read_to_string(task.path().join("children")).unwrap_or_default();
        found.extend(
            text.split_whitespace()
                .filter_map(|p| p.parse::<u32>().ok()),
        );
    }
    found
}

/// `pid` and everything it started, as /proc shows it now.
pub fn family(pid: u32) -> Vec<u32> {
    let mut family = vec![pid];
    let mut i = 0;
    while i < family.len() {
        let more = children(family[i]);
        family.extend(more);
        i += 1;
    }
    family
}

/// The number after `key:` in a /proc status-like file, in kB; a missing key is None.
fn kb(text: &str, key: &str) -> Option<u64> {
    let prefix = format!("{key}:");
    text.lines().find(|l| l.starts_with(&prefix))?[prefix.len()..]
        .split_whitespace()
        .next()?
        .parse()
        .ok()
}

/// One process's name, peak resident size (VmHWM) and proportional set size (Pss), in kB.
pub fn memory_of(pid: u32) -> Option<(String, u64, u64)> {
    let status = std::fs::read_to_string(format!("/proc/{pid}/status")).ok()?;
    let rollup = std::fs::read_to_string(format!("/proc/{pid}/smaps_rollup")).ok()?;
    let name = status
        .lines()
        .next()
        .unwrap_or("")
        .trim_start_matches("Name:")
        .trim()
        .to_string();
    Some((name, kb(&status, "VmHWM")?, held_kb(&rollup)?))
}

/// What a process holds of the machine's memory, in RAM and in swap: a server left idle on a full machine is all in swap
/// (0.3 MB resident and 1.7 GB swapped, seen 2026-12-24), and counted by RAM alone it held nothing of the budget.
fn held_kb(rollup: &str) -> Option<u64> {
    Some(kb(rollup, "Pss")? + kb(rollup, "SwapPss").unwrap_or(0))
}

/// The sums over a family: peak resident (an upper bound of a simultaneous peak), proportional, and the processes.
pub fn family_memory(pid: u32) -> (u64, u64, usize, PathBuf) {
    let (mut peak, mut pss, mut n) = (0, 0, 0);
    for p in family(pid) {
        if let Some((_, hwm, p)) = memory_of(p) {
            peak += hwm;
            pss += p;
            n += 1;
        }
    }
    (peak, pss, n, PathBuf::from(format!("/proc/{pid}")))
}

/// Ends the process group `pid` leads, with everything in it. A group exists while its leader is not yet collected, so
/// the pid is not another process's while its owner has not waited for it.
pub fn kill_group(pid: u32) {
    let _ = std::process::Command::new("kill")
        .arg("-KILL")
        .arg("--")
        .arg(format!("-{pid}"))
        .status();
}

/// Ends the group `pid` leads and those of everything it started: rust-analyzer runs its check in a session of its own.
/// Of these too only the living are named, so none of the numbers is another's by now but by the chance of a moment.
pub fn kill_family(pid: u32) {
    let groups = family(pid).into_iter().map(|p| format!("-{p}"));
    let _ = std::process::Command::new("kill")
        .args(["-KILL", "--"])
        .args(groups)
        .stderr(std::process::Stdio::null())
        .status();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn this_process_is_alive_and_has_memory() {
        let me = std::process::id();
        assert!(alive(me));
        let (name, hwm, pss) = memory_of(me).expect("read");
        assert!(!name.is_empty() && hwm > 0 && pss > 0);
        assert!(family(me).contains(&me));
        assert!(!alive(u32::MAX - 1));
    }

    #[test]
    fn a_program_below_the_desk_and_what_it_starts_yield_and_build_with_two_jobs() {
        let out = below_the_desk(Path::new("sh"))
            .args(["-c", "nice; ionice; echo jobs $CARGO_BUILD_JOBS; echo $$"])
            .stdout(std::process::Stdio::piped())
            .spawn()
            .expect("started");
        let pid = out.id();
        let out = out.wait_with_output().expect("ended");
        assert_eq!(
            String::from_utf8_lossy(&out.stdout),
            format!("19\nidle\njobs 2\n{pid}\n"),
            "the program itself is the child, so ending the child ends it"
        );
        assert!(nice_of(std::process::id()).is_some_and(|n| (-20..=19).contains(&n)));
    }

    #[test]
    fn a_server_in_swap_is_held_as_much_as_one_in_ram() {
        // /proc/4039349/smaps_rollup, a rust-analyzer idle for minutes on the lab, 2026-12-24
        let swapped = "Pss:                 334 kB\nPss_Dirty:             4 kB\nPss_Anon:              4 kB\nPss_File:            330 kB\nPss_Shmem:             0 kB\nSwapPss:         1741092 kB\n";
        assert_eq!(held_kb(swapped), Some(1_741_426));
        assert_eq!(held_kb("Pss:   7 kB\n"), Some(7), "a kernel with no swap");
    }

    #[test]
    fn kb_reads_the_named_key_only() {
        assert_eq!(kb("Pss_Anon:  5 kB\nPss:   7 kB\n", "Pss"), Some(7));
        assert_eq!(kb("Pss_Anon:  5 kB\n", "Pss"), None);
    }
}
