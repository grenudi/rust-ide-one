//! What only the desktop decides, behind one declared interface (`DesktopAdapter`): which window has the keyboard focus when a
//! new one opens, and which windows a run opened (so that it can close them, and only them).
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
use serde::{Deserialize, Serialize};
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
    /// The journal reader (KWin scripts report through the user's journal; the host's tool).
    pub journalctl: String,
}

/// A window a run opened, as the desktop reported it when it appeared.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Opened {
    pub owner: String,
    pub path: String,
    pub id: String,
    pub pid: u32,
    pub at_ms: u64,
}

/// What a launch asks the desktop to watch for: the next window of the class.
pub struct Watch<'a> {
    pub window_class: &'a str,
    /// Keep the focus where it is.
    pub hold_focus: bool,
    /// The run that opens it and what it opens: reported, so that the run can close it later. None for the author's own.
    pub owner: Option<(&'a str, &'a str)>,
}

/// The interface the desktop answers: watch the next window of a class, say which windows runs opened, close windows.
pub trait DesktopAdapter {
    fn name(&self) -> &'static str;
    fn watch_next_window(&self, watch: &Watch) -> Result<()>;
    /// Every window a run opened that the desktop has reported (the journal keeps them for a while).
    fn reported_opened(&self) -> Result<Vec<Opened>>;
    /// The ids of the windows of the class that exist now.
    fn existing(&self, window_class: &str) -> Result<Vec<String>>;
    /// Asks the windows with these ids (of the class) to close; the ids of those it asked.
    fn close(&self, window_class: &str, ids: &[String]) -> Result<Vec<String>>;
}

/// The adapter for a desktop, by the declaration: None when no adapter is declared for it, an error when one is declared
/// that does not exist or lacks what it needs. `desktop` is XDG_CURRENT_DESKTOP, which may list several desktops
/// separated by colons.
pub fn adapter_for(desktop: &str, declared: &Declared) -> Result<Option<Box<dyn DesktopAdapter>>> {
    let Some(name) = desktop.split(':').find_map(|d| declared.adapters.get(d)) else {
        return Ok(None);
    };
    match name.as_str() {
        "kwin-windows" => {
            let tools = declared.kwin.clone().context(
                "settings/desktop.json declares the kwin-windows adapter but not its `kwin` tools",
            )?;
            Ok(Some(Box::new(KwinWindows {
                kwin: Box::new(Qdbus { tools }),
                runtime: runtime_dir()?,
                pid: std::process::id(),
                nonce: nonce(),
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
    /// The lines the scripts reported (to the user's journal) that contain `text`, from the last `since_seconds`.
    fn reported(&self, text: &str, since_seconds: u64) -> Result<Vec<String>>;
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

    fn reported(&self, text: &str, since_seconds: u64) -> Result<Vec<String>> {
        let out = Command::new(&self.tools.journalctl)
            .args(["--user", "--no-pager", "-o", "cat", "--since"])
            .arg(format!("-{since_seconds}s"))
            // only what KWin itself said: another process cannot write a line that passes for it
            .arg("_COMM=kwin_wayland")
            .arg("--grep")
            .arg(text)
            .output()
            .with_context(|| self.tools.journalctl.clone())?;
        // journalctl says "no entries" with a failure status when nothing matches: that is an empty answer
        Ok(String::from_utf8_lossy(&out.stdout)
            .lines()
            .filter(|l| l.contains(text))
            .map(str::to_string)
            .collect())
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

/// The words a script reports an opened window with (the journal line is these, then a JSON object).
pub const OPENED_MARK: &str = "rust-ide-one window opened ";

/// The guard script, for one launch: it follows the window that has the focus; when a window of the class that did not
/// exist at the start becomes the active one, it reports the window (when a run opened it) and, when asked, gives the
/// focus back to the window that had it just before and puts the new one behind it; then it unloads.
pub fn guard_script(watch: &Watch, name: &str) -> Result<String> {
    let class = serde_json::to_string(watch.window_class)?;
    let name = serde_json::to_string(name)?;
    let hold = watch.hold_focus;
    let owner = serde_json::to_string(&watch.owner.map(|(o, _)| o))?;
    let path = serde_json::to_string(&watch.owner.map(|(_, p)| p))?;
    Ok(format!(
        r#"// rust-ide-one: a Zed window opened for an agent: reported to its run, and not to take the keyboard focus (one launch, then it unloads itself)
const wanted = {class};
const holdFocus = {hold};
const owner = {owner};
const path = {path};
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
    if (owner !== null) {{
        console.info("{mark}" + JSON.stringify({{owner: owner, path: path, id: window.internalId.toString(), pid: window.pid, at_ms: Date.now()}}));
    }}
    if (holdFocus && previous && !previous.deleted) {{
        // he keeps the window he works in, and it stays on top of the new one: give it the focus and raise it above
        workspace.activeWindow = previous;
        workspace.raiseWindow(previous);
        console.info("rust-ide-one focus guard: gave the focus back to " + previous.resourceClass + " and raised it above the new window");
    }}
    release();
}}
workspace.windowActivated.connect(onActivated);
"#,
        mark = OPENED_MARK
    ))
}

/// A one-shot script that reports the ids of the windows of a class (`rust-ide-one windows NONCE id id ...`).
pub fn listing_script(window_class: &str, nonce: &str, name: &str) -> Result<String> {
    let class = serde_json::to_string(window_class)?;
    let nonce = serde_json::to_string(nonce)?;
    let name = serde_json::to_string(name)?;
    Ok(format!(
        r#"// rust-ide-one: which windows of a class exist (reported once, then unloaded)
const ids = workspace.windowList().filter(w => w.resourceClass === {class}).map(w => w.internalId.toString());
console.info("rust-ide-one windows " + {nonce} + " " + ids.join(" "));
callDBus("org.kde.KWin", "/Scripting", "org.kde.kwin.Scripting", "unloadScript", {name});
"#
    ))
}

/// A one-shot script that asks the listed windows of a class to close and reports each one it asked
/// (`rust-ide-one closing NONCE id`).
pub fn closing_script(
    window_class: &str,
    ids: &[String],
    nonce: &str,
    name: &str,
) -> Result<String> {
    let class = serde_json::to_string(window_class)?;
    let ids = serde_json::to_string(ids)?;
    let nonce = serde_json::to_string(nonce)?;
    let name = serde_json::to_string(name)?;
    Ok(format!(
        r#"// rust-ide-one: close the windows a run opened (only these ids, only of this class), then unload
const wanted = {ids};
for (const w of workspace.windowList()) {{
    if (w.resourceClass === {class} && wanted.includes(w.internalId.toString())) {{
        w.closeWindow();
        console.info("rust-ide-one closing " + {nonce} + " " + w.internalId.toString());
    }}
}}
callDBus("org.kde.KWin", "/Scripting", "org.kde.kwin.Scripting", "unloadScript", {name});
"#
    ))
}

/// What the journal's lines say was opened: the windows of the lines that carry the mark and a JSON object.
pub fn parse_opened(lines: &[String]) -> Vec<Opened> {
    lines
        .iter()
        .filter_map(|l| {
            let at = l.find(OPENED_MARK)? + OPENED_MARK.len();
            serde_json::from_str::<Opened>(l[at..].trim()).ok()
        })
        .collect()
}

/// The words after `mark NONCE` of the journal's lines that carry it.
fn after_nonce(lines: &[String], mark: &str, nonce: &str) -> Vec<String> {
    let key = format!("{mark} {nonce}");
    lines
        .iter()
        .filter_map(|l| Some(l[l.find(&key)? + key.len()..].trim().to_string()))
        .collect()
}

/// A word no other call of any run has used: the process and the nanosecond.
fn nonce() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::SystemTime::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    format!("n{}x{nanos}", std::process::id())
}

/// KDE Plasma's adapter.
pub struct KwinWindows {
    pub kwin: Box<dyn Kwin>,
    pub runtime: PathBuf,
    pub pid: u32,
    /// A word that no other call of this program has used (so that a call reads only its own lines).
    pub nonce: String,
}

impl KwinWindows {
    /// Runs a one-shot script and gives back the lines it reported with `mark` and this call's nonce.
    fn run_once(&self, script_text: &str, name: &str, mark: &str) -> Result<Vec<String>> {
        std::fs::create_dir_all(&self.runtime)?;
        let script = self.runtime.join(format!("{name}.js"));
        std::fs::write(&script, script_text)?;
        self.kwin.unload_later(&script, name)?;
        self.kwin.load_and_start(&script, name)?;
        // the script reports to the journal, which shows the line a moment later
        for _ in 0..20 {
            std::thread::sleep(std::time::Duration::from_millis(250));
            let lines = self.kwin.reported(&format!("{mark} {}", self.nonce), 120)?;
            if !lines.is_empty() {
                return Ok(after_nonce(&lines, mark, &self.nonce));
            }
        }
        bail!("KWin did not report within 5 s (script {name}): what the desktop holds is not known, so nothing was assumed")
    }
}

impl DesktopAdapter for KwinWindows {
    fn name(&self) -> &'static str {
        "kwin-windows"
    }

    fn watch_next_window(&self, watch: &Watch) -> Result<()> {
        let name = format!("rust-ide-one-focus-guard-{}", self.pid);
        std::fs::create_dir_all(&self.runtime)?;
        let script = self.runtime.join(format!("{name}.js"));
        std::fs::write(&script, guard_script(watch, &name)?)?;
        // the unloader first: whatever fails after this, the script and its file go
        self.kwin.unload_later(&script, &name)?;
        self.kwin.load_and_start(&script, &name)
    }

    fn reported_opened(&self) -> Result<Vec<Opened>> {
        // the journal keeps what KWin said for as long as the user's journal does: two days are read
        Ok(parse_opened(
            &self.kwin.reported(OPENED_MARK, 2 * 24 * 3600)?,
        ))
    }

    fn existing(&self, window_class: &str) -> Result<Vec<String>> {
        let name = format!("rust-ide-one-windows-{}", self.pid);
        let script = listing_script(window_class, &self.nonce, &name)?;
        let said = self.run_once(&script, &name, "rust-ide-one windows")?;
        Ok(said
            .first()
            .map(|l| l.split_whitespace().map(str::to_string).collect())
            .unwrap_or_default())
    }

    fn close(&self, window_class: &str, ids: &[String]) -> Result<Vec<String>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let name = format!("rust-ide-one-closing-{}", self.pid);
        let script = closing_script(window_class, ids, &self.nonce, &name)?;
        self.run_once(&script, &name, "rust-ide-one closing")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    #[derive(Default, Clone)]
    struct Recorded {
        calls: Rc<RefCell<Vec<String>>>,
        /// What the journal holds: every line the scripts reported.
        journal: Rc<RefCell<Vec<String>>>,
    }

    impl Kwin for Recorded {
        fn load_and_start(&self, script: &Path, name: &str) -> Result<()> {
            self.calls
                .borrow_mut()
                .push(format!("load {} as {name}", script.display()));
            Ok(())
        }
        fn unload_later(&self, _script: &Path, name: &str) -> Result<()> {
            self.calls.borrow_mut().push(format!("unload {name} later"));
            Ok(())
        }
        fn reported(&self, text: &str, _since_seconds: u64) -> Result<Vec<String>> {
            Ok(self
                .journal
                .borrow()
                .iter()
                .filter(|l| l.contains(text))
                .cloned()
                .collect())
        }
    }

    fn declared() -> Declared {
        serde_json::from_str(include_str!("../settings/desktop.json"))
            .expect("settings/desktop.json")
    }

    fn watch<'a>(hold: bool, owner: Option<(&'a str, &'a str)>) -> Watch<'a> {
        Watch {
            window_class: "dev.zed.Zed",
            hold_focus: hold,
            owner,
        }
    }

    fn adapter(recorded: &Recorded, dir: &Path) -> KwinWindows {
        KwinWindows {
            kwin: Box::new(recorded.clone()),
            runtime: dir.to_path_buf(),
            pid: 7,
            nonce: "n0nce".into(),
        }
    }

    #[test]
    fn the_script_follows_the_focus_and_acts_only_for_a_new_window_of_the_class() {
        let s = guard_script(&watch(true, None), "guard-1").expect("script");
        assert!(s.contains(r#"const wanted = "dev.zed.Zed";"#), "{s}");
        assert!(s.contains("const holdFocus = true;"));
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
        assert!(
            s.contains("const owner = null;"),
            "no owner: nothing reported"
        );
    }

    #[test]
    fn a_window_a_run_opens_is_reported_with_its_owner_path_and_id() {
        let s = guard_script(&watch(false, Some(("sess-1", "/p/a.rs"))), "g").expect("script");
        assert!(s.contains(r#"const owner = "sess-1";"#), "{s}");
        assert!(s.contains(r#"const path = "/p/a.rs";"#));
        assert!(s.contains("const holdFocus = false;"));
        assert!(s.contains(r#"console.info("rust-ide-one window opened " + JSON.stringify("#));
        assert!(s.contains("id: window.internalId.toString()"));
    }

    #[test]
    fn a_class_with_quotes_stays_a_javascript_string() {
        let w = Watch {
            window_class: "a\"b",
            hold_focus: true,
            owner: None,
        };
        let s = guard_script(&w, "n").expect("script");
        assert!(s.contains(r#"const wanted = "a\"b";"#), "{s}");
    }

    #[test]
    fn the_unloader_is_armed_before_the_script_is_loaded() {
        let recorded = Recorded::default();
        let dir = std::env::temp_dir().join(format!("focus-guard-{}", std::process::id()));
        adapter(&recorded, &dir)
            .watch_next_window(&watch(true, None))
            .expect("held");
        assert_eq!(
            recorded.calls.borrow().clone(),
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
    fn the_journals_lines_give_back_the_windows_that_were_reported() {
        let lines = vec![
            r#"rust-ide-one window opened {"owner":"s1","path":"/p","id":"{a}","pid":9,"at_ms":5}"#
                .to_string(),
            "something else".to_string(),
            r#"rust-ide-one window opened {"owner":"s2","path":"/q","id":"{b}","pid":9,"at_ms":6}"#
                .to_string(),
            "rust-ide-one window opened not json".to_string(),
        ];
        let got = parse_opened(&lines);
        assert_eq!(
            got.iter()
                .map(|o| (o.owner.as_str(), o.id.as_str()))
                .collect::<Vec<_>>(),
            [("s1", "{a}"), ("s2", "{b}")]
        );
    }

    #[test]
    fn a_listing_and_a_close_read_only_their_own_calls_lines() {
        let recorded = Recorded::default();
        let dir = std::env::temp_dir().join(format!("windows-{}", std::process::id()));
        recorded.journal.borrow_mut().extend([
            "rust-ide-one windows other {x} {y}".to_string(),
            "rust-ide-one windows n0nce {a} {b}".to_string(),
            "rust-ide-one closing n0nce {a}".to_string(),
        ]);
        let adapter = adapter(&recorded, &dir);
        assert_eq!(
            adapter.existing("dev.zed.Zed").expect("listed"),
            vec!["{a}".to_string(), "{b}".to_string()]
        );
        assert_eq!(
            adapter
                .close("dev.zed.Zed", &["{a}".to_string()])
                .expect("closed"),
            vec!["{a}".to_string()]
        );
        let sent = std::fs::read_to_string(dir.join("rust-ide-one-closing-7.js")).expect("script");
        assert!(sent.contains(r#"const wanted = ["{a}"];"#), "{sent}");
        assert!(sent.contains("w.resourceClass === \"dev.zed.Zed\""));
        assert!(
            adapter
                .close("dev.zed.Zed", &[])
                .expect("nothing")
                .is_empty(),
            "no ids, no script"
        );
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
            "kwin-windows"
        );
        assert_eq!(
            adapter_for("ubuntu:KDE", &d)
                .expect("fine")
                .expect("one of several")
                .name(),
            "kwin-windows"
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
