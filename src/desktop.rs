//! What only the desktop decides, behind one declared interface: which window has the keyboard focus when a new one opens.
//! Zed on Linux never asks to be activated (its log says `activate is not implemented on Linux`), so nothing in Zed's
//! settings can stop a window it opens from taking focus - the compositor decides when a window maps. The composition
//! therefore declares a `FocusAdapter`; the launcher chooses one from the desktop it detects (settings/desktop.json
//! maps a desktop to an adapter) and never names a desktop in its own logic. A desktop with no adapter is said, not guessed.
//!
//! KDE Plasma's adapter is a one-shot KWin script, loaded for one launch: it follows the window that has the focus and
//! gives it back when a NEW Zed window takes it and puts that window behind it (keep-below, then released), then unloads itself. A standing KWin window rule was tried first and does
//! not work: KWin 6.8 decides focus on map by the global focus-stealing level and consults a window's rule only above it
//! (research rust-ide-focus-measured).
use anyhow::{bail, Context, Result};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// What the composition declares of the desktop side (settings/desktop.json).
#[derive(Deserialize, Clone, Debug)]
pub struct Declared {
    /// The class (Wayland app id) Zed's windows carry.
    pub zed_window_class: String,
    /// The desktop (XDG_CURRENT_DESKTOP) -> the adapter that serves it.
    pub adapters: BTreeMap<String, String>,
    /// What the KDE adapter needs; absent when no desktop is served by it.
    pub kwin: Option<KwinTools>,
}

#[derive(Deserialize, Clone, Debug)]
pub struct KwinTools {
    /// KWin's DBus client (the host's: it talks to the host's desktop).
    pub qdbus: String,
    /// How long a guard stays loaded if no Zed window comes.
    pub guard_seconds: u64,
}

/// The interface: keep the focus where it is when the next window of a class opens.
pub trait FocusAdapter {
    fn name(&self) -> &'static str;
    fn hold_focus_for_next_window(&self, window_class: &str) -> Result<()>;
}

/// The adapter for a desktop, by the declaration: None when no adapter is declared for it, an error when one is declared
/// that does not exist or lacks what it needs. `desktop` is XDG_CURRENT_DESKTOP, which may list several desktops
/// separated by colons.
pub fn adapter_for(desktop: &str, declared: &Declared) -> Result<Option<Box<dyn FocusAdapter>>> {
    let Some(name) = desktop.split(':').find_map(|d| declared.adapters.get(d)) else {
        return Ok(None);
    };
    match name.as_str() {
        "kwin-focus-guard" => {
            let tools = declared.kwin.clone().context("settings/desktop.json declares the kwin-focus-guard adapter but not its `kwin` tools")?;
            Ok(Some(Box::new(KwinFocusGuard {
                kwin: Box::new(Qdbus { tools }),
                runtime: runtime_dir()?,
                pid: std::process::id(),
            })))
        }
        other => bail!(
            "settings/desktop.json names the adapter '{other}' for {desktop}, which does not exist"
        ),
    }
}

/// Where the guard script is written: the user's runtime directory, which only the user can write. No fallback to a
/// shared directory: KWin runs what it finds there.
fn runtime_dir() -> Result<PathBuf> {
    let dir = std::env::var_os("XDG_RUNTIME_DIR")
        .filter(|d| !d.is_empty())
        .context("XDG_RUNTIME_DIR is not set: the guard script cannot be kept anywhere safe")?;
    Ok(PathBuf::from(dir).join("rust-ide-one"))
}

/// KWin's scripting service.
pub trait Kwin {
    fn load_and_start(&self, script: &Path, name: &str) -> Result<()>;
    /// Arranges for the script to be unloaded (and its file removed) after the declared time, whatever happens to us.
    fn unload_later(&self, script: &Path, name: &str) -> Result<()>;
}

pub struct Qdbus {
    pub tools: KwinTools,
}

impl Kwin for Qdbus {
    fn load_and_start(&self, script: &Path, name: &str) -> Result<()> {
        let loaded = Command::new(&self.tools.qdbus)
            .args([
                "org.kde.KWin",
                "/Scripting",
                "org.kde.kwin.Scripting.loadScript",
            ])
            .arg(script)
            .arg(name)
            .output()
            .with_context(|| self.tools.qdbus.clone())?;
        if !loaded.status.success() || String::from_utf8_lossy(&loaded.stdout).trim() == "-1" {
            bail!(
                "KWin did not load {}: {}",
                script.display(),
                String::from_utf8_lossy(&loaded.stderr)
            );
        }
        let started = Command::new(&self.tools.qdbus)
            .args(["org.kde.KWin", "/Scripting", "org.kde.kwin.Scripting.start"])
            .output()
            .with_context(|| self.tools.qdbus.clone())?;
        if !started.status.success() {
            bail!(
                "KWin did not start its scripts: {}",
                String::from_utf8_lossy(&started.stderr)
            );
        }
        Ok(())
    }

    fn unload_later(&self, script: &Path, name: &str) -> Result<()> {
        // detached by setsid, so that neither the caller's group nor its terminal ends it, and not our child (we become
        // Zed, which would never reap it): something else has to remember to unload
        let status = Command::new("setsid")
            .args(["-f", "sh", "-c", r#"sleep "$1"; "$2" org.kde.KWin /Scripting org.kde.kwin.Scripting.unloadScript "$3"; rm -f "$4""#, "rust-ide-one-focus-guard"])
            .arg(self.tools.guard_seconds.to_string())
            .arg(&self.tools.qdbus)
            .arg(name)
            .arg(script)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .context("setsid")?;
        if !status.success() {
            bail!("setsid could not detach the guard's unloader");
        }
        Ok(())
    }
}

/// The guard script: follow the window that has the focus; when a window of the class that did not exist at the start
/// becomes the active one, give the focus back to the window that had it just before; then unload.
pub fn guard_script(window_class: &str, name: &str) -> Result<String> {
    let class = serde_json::to_string(window_class)?;
    let name = serde_json::to_string(name)?;
    Ok(format!(
        r#"// rust-ide-one: a Zed window opened for an agent must not take the keyboard focus (one launch, then it unloads itself)
const wanted = {class};
const existing = workspace.windowList().map(w => w.internalId.toString());
let previous = workspace.activeWindow;
function release() {{
    workspace.windowActivated.disconnect(onActivated);
    callDBus("org.kde.KWin", "/Scripting", "org.kde.kwin.Scripting", "unloadScript", {name});
}}
function onActivated(window) {{
    if (!window) {{
        return;
    }}
    const isNewZed = window.resourceClass === wanted && !existing.includes(window.internalId.toString());
    if (!isNewZed) {{
        previous = window;
        return;
    }}
    if (previous && !previous.deleted) {{
        // he keeps the window he works in, and it stays on top of the new one: give it the focus and raise it above
        workspace.activeWindow = previous;
        workspace.raiseWindow(previous);
        console.info("rust-ide-one focus guard: gave the focus back to " + previous.resourceClass + " and raised it above the new window");
    }}
    release();
}}
workspace.windowActivated.connect(onActivated);
"#
    ))
}

/// KDE Plasma's adapter.
pub struct KwinFocusGuard {
    pub kwin: Box<dyn Kwin>,
    pub runtime: PathBuf,
    pub pid: u32,
}

impl FocusAdapter for KwinFocusGuard {
    fn name(&self) -> &'static str {
        "kwin-focus-guard"
    }

    fn hold_focus_for_next_window(&self, window_class: &str) -> Result<()> {
        let name = format!("rust-ide-one-focus-guard-{}", self.pid);
        std::fs::create_dir_all(&self.runtime)?;
        let script = self.runtime.join(format!("{name}.js"));
        std::fs::write(&script, guard_script(window_class, &name)?)?;
        // the unloader first: whatever fails after this, the script and its file go
        self.kwin.unload_later(&script, &name)?;
        self.kwin.load_and_start(&script, &name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    #[derive(Default, Clone)]
    struct Recorded(Rc<RefCell<Vec<String>>>);

    impl Kwin for Recorded {
        fn load_and_start(&self, script: &Path, name: &str) -> Result<()> {
            self.0
                .borrow_mut()
                .push(format!("load {} as {name}", script.display()));
            Ok(())
        }
        fn unload_later(&self, _script: &Path, name: &str) -> Result<()> {
            self.0.borrow_mut().push(format!("unload {name} later"));
            Ok(())
        }
    }

    fn declared() -> Declared {
        serde_json::from_str(include_str!("../settings/desktop.json"))
            .expect("settings/desktop.json")
    }

    #[test]
    fn the_script_follows_the_focus_and_acts_only_for_a_new_window_of_the_class() {
        let s = guard_script("dev.zed.Zed", "guard-1").expect("script");
        assert!(s.contains(r#"const wanted = "dev.zed.Zed";"#), "{s}");
        assert!(
            s.contains("const existing = workspace.windowList()"),
            "windows that exist at the start are not the new one"
        );
        assert!(s.contains("let previous = workspace.activeWindow;"));
        assert!(
            s.contains("previous = window;"),
            "the remembered window follows the user"
        );
        assert!(s.contains("workspace.activeWindow = previous;"));
        assert!(
            s.contains("workspace.raiseWindow(previous);"),
            "the new window is put behind the one he works in"
        );
        assert!(
            s.contains("focus guard: gave the focus back"),
            "the guard says when it acted"
        );
        assert!(s.contains(r#""unloadScript", "guard-1""#));
    }

    #[test]
    fn a_class_with_quotes_stays_a_javascript_string() {
        let s = guard_script("a\"b", "n").expect("script");
        assert!(s.contains(r#"const wanted = "a\"b";"#), "{s}");
    }

    #[test]
    fn the_unloader_is_armed_before_the_script_is_loaded() {
        let recorded = Recorded::default();
        let dir = std::env::temp_dir().join(format!("focus-guard-{}", std::process::id()));
        let adapter = KwinFocusGuard {
            kwin: Box::new(recorded.clone()),
            runtime: dir.clone(),
            pid: 7,
        };
        adapter
            .hold_focus_for_next_window("dev.zed.Zed")
            .expect("held");
        let calls = recorded.0.borrow().clone();
        assert_eq!(
            calls,
            vec![
                "unload rust-ide-one-focus-guard-7 later".to_string(),
                format!(
                    "load {}/rust-ide-one-focus-guard-7.js as rust-ide-one-focus-guard-7",
                    dir.display()
                )
            ]
        );
        let written = std::fs::read_to_string(dir.join("rust-ide-one-focus-guard-7.js"))
            .expect("script written");
        assert!(written.contains("dev.zed.Zed"));
    }

    #[test]
    fn the_adapter_is_chosen_from_the_declaration_not_named_in_the_launcher() {
        let d = declared();
        std::env::set_var("XDG_RUNTIME_DIR", std::env::temp_dir());
        assert_eq!(
            adapter_for("KDE", &d)
                .expect("fine")
                .expect("served")
                .name(),
            "kwin-focus-guard"
        );
        assert_eq!(
            adapter_for("ubuntu:KDE", &d)
                .expect("fine")
                .expect("one of several")
                .name(),
            "kwin-focus-guard"
        );
        assert!(
            adapter_for("GNOME", &d).expect("fine").is_none(),
            "no adapter declared: said, not guessed"
        );
        assert!(adapter_for("", &d).expect("fine").is_none());
    }

    #[test]
    fn a_declared_adapter_that_does_not_exist_or_lacks_its_tools_is_an_error() {
        let mut d = declared();
        d.adapters.insert("SWAY".into(), "sway-guard".into());
        assert!(
            format!("{:#}", adapter_for("SWAY", &d).err().expect("error"))
                .contains("does not exist")
        );
        d.kwin = None;
        assert!(format!("{:#}", adapter_for("KDE", &d).err().expect("error")).contains("tools"));
    }
}
