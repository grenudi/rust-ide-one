//! Whose windows are open: the record of the Zed windows runs opened (practice 48: what a run starts, it ends or hands on
//! by name). The desktop's adapter reports each window a run opens - its owner (the session or run that launched it),
//! the path it opened, the window's id - and this file keeps them until the window is closed or gone, so that
//! `rust-ide-zed --close-mine` closes the windows of its caller and no others, and the patrol can see what an ended run
//! left. The author's own windows have no owner and are never listed.
use crate::desktop::Opened;
use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

/// The record's file: `rust-ide-one/windows.json` under the state home (else `.local/state` in the home).
pub fn state_file(state_home: Option<&str>, home: Option<&str>) -> Result<PathBuf> {
    let base = match state_home.filter(|s| !s.is_empty()) {
        Some(s) => PathBuf::from(s),
        None => PathBuf::from(home.filter(|h| !h.is_empty()).context(
            "neither XDG_STATE_HOME nor HOME is set: there is nowhere to keep the windows' record",
        )?)
        .join(".local/state"),
    };
    Ok(base.join("rust-ide-one/windows.json"))
}

/// The record; a missing file is an empty record.
pub fn load(file: &Path) -> Result<Vec<Opened>> {
    match std::fs::read_to_string(file) {
        Ok(text) => serde_json::from_str(&text)
            .with_context(|| format!("{} is not the record", file.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(e).with_context(|| file.display().to_string()),
    }
}

/// The record replaced whole (a reader never sees half of it).
pub fn save(file: &Path, windows: &[Opened]) -> Result<()> {
    if let Some(parent) = file.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let temporary = file.with_extension(format!("json.{}.tmp", std::process::id()));
    std::fs::write(&temporary, serde_json::to_string_pretty(windows)?)?;
    std::fs::rename(&temporary, file)?;
    Ok(())
}

/// What is known with what the desktop reported: one entry per window id, oldest first.
pub fn merge(known: Vec<Opened>, reported: Vec<Opened>) -> Vec<Opened> {
    let mut all = known;
    for window in reported {
        if !all
            .iter()
            .any(|w| w.id == window.id && w.owner == window.owner)
        {
            all.push(window);
        }
    }
    all.sort_by_key(|w| w.at_ms);
    all
}

/// The windows an owner opened.
/// A window two owners claimed is nobody's: it is ambiguous whose it is, and closing it could close another run's.
pub fn of<'a>(all: &'a [Opened], owner: &str) -> Vec<&'a Opened> {
    all.iter()
        .filter(|w| w.owner == owner)
        .filter(|w| !all.iter().any(|o| o.id == w.id && o.owner != owner))
        .collect()
}

/// The record without the windows that are not open any more (their ids are not among `existing`).
pub fn only_open(all: Vec<Opened>, existing: &[String]) -> Vec<Opened> {
    all.into_iter()
        .filter(|w| existing.contains(&w.id))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn window(owner: &str, id: &str, at_ms: u64) -> Opened {
        Opened {
            owner: owner.into(),
            path: "/p".into(),
            id: id.into(),
            pid: 1,
            at_ms,
        }
    }

    #[test]
    fn the_record_is_under_the_state_home_or_the_home() {
        assert_eq!(
            state_file(Some("/s"), Some("/h")).expect("file"),
            PathBuf::from("/s/rust-ide-one/windows.json")
        );
        assert_eq!(
            state_file(None, Some("/h")).expect("file"),
            PathBuf::from("/h/.local/state/rust-ide-one/windows.json")
        );
        assert!(state_file(Some(""), None).is_err());
    }

    #[test]
    fn what_is_reported_joins_what_is_known_once_per_window_oldest_first() {
        let merged = merge(
            vec![window("a", "{1}", 20)],
            vec![window("b", "{2}", 10), window("a", "{1}", 20)],
        );
        assert_eq!(
            merged.iter().map(|w| w.id.as_str()).collect::<Vec<_>>(),
            ["{2}", "{1}"]
        );
    }

    #[test]
    fn an_owner_has_only_its_own_windows_and_a_closed_window_leaves_the_record() {
        let all = vec![
            window("a", "{1}", 1),
            window("b", "{2}", 2),
            window("a", "{3}", 3),
        ];
        assert_eq!(
            of(&all, "a")
                .iter()
                .map(|w| w.id.as_str())
                .collect::<Vec<_>>(),
            ["{1}", "{3}"]
        );
        assert!(of(&all, "nobody").is_empty());
        let left = only_open(all, &["{2}".to_string(), "{3}".to_string()]);
        assert_eq!(
            left.iter().map(|w| w.id.as_str()).collect::<Vec<_>>(),
            ["{2}", "{3}"]
        );
    }

    #[test]
    fn a_window_two_owners_claimed_is_closed_by_neither() {
        let all = merge(
            vec![window("a", "{1}", 1)],
            vec![window("b", "{1}", 2), window("b", "{2}", 3)],
        );
        assert!(of(&all, "a").is_empty());
        assert_eq!(
            of(&all, "b")
                .iter()
                .map(|w| w.id.as_str())
                .collect::<Vec<_>>(),
            ["{2}"]
        );
    }

    #[test]
    fn the_record_is_saved_whole_and_read_back_and_a_missing_one_is_empty() {
        let dir = std::env::temp_dir().join(format!("owners-{}", std::process::id()));
        let file = dir.join("rust-ide-one/windows.json");
        assert!(load(&file).expect("missing is empty").is_empty());
        save(&file, &[window("a", "{1}", 1)]).expect("saved");
        assert_eq!(load(&file).expect("read"), vec![window("a", "{1}", 1)]);
        std::fs::write(&file, "not json").expect("write");
        assert!(load(&file).is_err(), "a broken record is said, not emptied");
        let _ = std::fs::remove_dir_all(dir);
    }
}
