//! The process table, read from /proc: who a bridge started, whether they run, what they hold.
use std::path::PathBuf;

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
    Some((name, kb(&status, "VmHWM")?, kb(&rollup, "Pss")?))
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
    fn kb_reads_the_named_key_only() {
        assert_eq!(kb("Pss_Anon:  5 kB\nPss:   7 kB\n", "Pss"), Some(7));
        assert_eq!(kb("Pss_Anon:  5 kB\n", "Pss"), None);
    }
}
