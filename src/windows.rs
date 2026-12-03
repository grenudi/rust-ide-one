//! The launcher's dealings with the windows it opens: watching the next one (focus, owner), closing the caller's own,
//! listing what runs left. What the desktop does is asked of its adapter (src/desktop.rs); the record is src/owners.rs.
use super::{asked_desktop, flag, Contract};
use anyhow::{anyhow, bail, Context, Result};
use argenv_resolve::*;
use rust_ide_one::desktop::{adapter_for, Declared, DesktopAdapter, Opened, Watch};
use rust_ide_one::owners;
use std::time::{SystemTime, UNIX_EPOCH};

/// The adapter of this desktop, or why there is none.
fn adapter(declared: &Declared, desktop: &str) -> Result<Box<dyn DesktopAdapter>> {
    adapter_for(desktop, declared)?
        .ok_or_else(|| anyhow!("no adapter is declared for the desktop '{desktop}' (settings/desktop.json): its windows cannot be told or closed from here"))
}

/// Before a launch: the desktop's adapter watches for the next Zed window, to keep the focus where it is (an agent's
/// `--background`) and to report the window to its owner. What it could not do is said on standard error; it never
/// stops Zed from starting.
pub fn watch(declared: &Declared, desktop: &str, hold_focus: bool, owner: Option<(&str, &str)>) {
    let adapter = match adapter(declared, desktop) {
        Ok(adapter) => adapter,
        Err(e) => {
            eprintln!("rust-ide-zed: {e:#}: Zed's window may take the focus, and is not recorded as this run's");
            return;
        }
    };
    let watch = Watch {
        window_class: &declared.zed_window_class,
        hold_focus,
        owner,
    };
    if let Err(e) = adapter.watch_next_window(&watch) {
        eprintln!(
            "rust-ide-zed: the {} adapter could not watch the window: {e:#}",
            adapter.name()
        );
    }
}

/// The record with what the desktop has reported added, and only the windows that are still open.
fn current(
    adapter: &dyn DesktopAdapter,
    declared: &Declared,
    asked: &Resolution,
) -> Result<(std::path::PathBuf, Vec<Opened>, Vec<String>)> {
    let file = owners::state_file(
        Contract::STATE_HOME.get_from_or_default(asked).as_deref(),
        Contract::HOME_DIR.get_from_or_default(asked).as_deref(),
    )?;
    let existing = adapter.existing(&declared.zed_window_class)?;
    let all = owners::merge(owners::load(&file)?, adapter.reported_opened()?);
    Ok((file, owners::only_open(all, &existing), existing))
}

/// Closes the windows this run opened and no others; says each, and what it left alone.
pub fn close_mine(declared: &Declared, asked: &Resolution) -> Result<()> {
    let owner = Contract::OWNER
        .get_from_or_default(asked)
        .filter(|o| !o.is_empty())
        .context("CLAUDE_CODE_SESSION_ID is not set: only a run's own windows are closed, and none is known to be this one's")?;
    let adapter = adapter(declared, &asked_desktop(asked))?;
    let (file, open, _) = current(adapter.as_ref(), declared, asked)?;
    let mine: Vec<Opened> = owners::of(&open, &owner).into_iter().cloned().collect();
    let ids: Vec<String> = mine.iter().map(|w| w.id.clone()).collect();
    let asked_to_close = adapter.close(&declared.zed_window_class, &ids)?;
    for window in &mine {
        if asked_to_close.contains(&window.id) {
            println!("closing {} (opened for {})", window.path, window.owner);
        }
    }
    println!(
        "{} window(s) of this run closed; {} of other runs left alone",
        asked_to_close.len(),
        open.len() - mine.len()
    );
    // a window Zed keeps open to ask about unsaved work is not hidden from the record: it stays until it is gone
    let kept: Vec<Opened> = open
        .into_iter()
        .filter(|w| w.owner != owner || !asked_to_close.contains(&w.id))
        .collect();
    owners::save(&file, &kept)
}

/// Prints the windows runs left open, as JSON.
pub fn list(declared: &Declared, asked: &Resolution) -> Result<()> {
    if flag(&Contract::CLOSE_MINE, asked) {
        bail!("--windows lists, --close-mine closes: one at a time");
    }
    let adapter = adapter(declared, &asked_desktop(asked))?;
    let (file, open, _) = current(adapter.as_ref(), declared, asked)?;
    owners::save(&file, &open)?;
    let now_ms = u64::try_from(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_millis()),
    )
    .unwrap_or(0);
    let list: Vec<serde_json::Value> = open
        .iter()
        .map(|w| {
            serde_json::json!({"owner": w.owner, "path": w.path, "id": w.id,
                               "age_seconds": now_ms.saturating_sub(w.at_ms) / 1000})
        })
        .collect();
    println!("{}", serde_json::to_string_pretty(&list)?);
    Ok(())
}
