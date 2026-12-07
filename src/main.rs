//! rust-ide-zed: Zed from the composition, on this machine. Its whole invocation surface is the declaration below.
//! Read top to bottom, `run` is the procedure: what was asked, what the display is, the sizes the rule gives, the
//! settings, then Zed.
use anyhow::{anyhow, bail, Result};
use argenv_resolve::*;
use rust_ide_one::scale::{Rule, Sizes, CHOSEN_RANGE};
use rust_ide_one::{display, launch};
use std::path::{Path, PathBuf};

mod windows;

contract! {
    HELP: bool = Input {
        key: "help",
        ty: Type::Bool,
        default: Some(false),
        arg: Some(Arg::pair("help", 'h')),
        summary: "Show this help and exit",
        ..Input::EMPTY
    };
    /// The folder to open.
    FOLDER: String = Input {
        key: "folder",
        ty: Type::Path,
        arg: Some(Arg { value_name: "FOLDER", ..Arg::positional(0) }),
        summary: "The folder or file to open in Zed",
        ..Input::EMPTY
    };
    /// A font to try.
    FONT: String = Input {
        key: "font",
        ty: Type::String,
        arg: Some(Arg { value_name: "FONT", ..Arg::long("font") }),
        summary: "The font of the whole editor - code text, terminal and interface: lilex, iosevka, iosevka-aile or jetbrains-mono (the try-out), or any installed family; the composition's default when not given",
        ..Input::EMPTY
    };
    /// A font for the interface alone.
    UI_FONT: String = Input {
        key: "ui_font",
        ty: Type::String,
        arg: Some(Arg { value_name: "FONT", ..Arg::long("ui-font") }),
        summary: "The font of the interface alone (menus, panels, tabs), e.g. iosevka-aile, the proportional sibling; the --font choice when not given",
        ..Input::EMPTY
    };
    /// A size to try instead of the one the rule gives.
    SIZE: i64 = Input {
        key: "size",
        ty: Type::Int,
        arg: Some(Arg { value_name: "PX", ..Arg::long("size") }),
        summary: "The buffer text size in px, 6 to 72 (the interface is one more), instead of the size derived from the display",
        ..Input::EMPTY
    };
    /// Trust the folder being opened.
    TRUST: bool = Input {
        key: "trust",
        ty: Type::Bool,
        default: Some(false),
        arg: Some(Arg::long("trust")),
        summary: "For an agent working in FOLDER: record that one folder as trusted in Zed, so no popup waits for it (never its parents, never all folders); the author's own opening keeps Zed's popup",
        ..Input::EMPTY
    };
    /// Open without taking the focus.
    BACKGROUND: bool = Input {
        key: "background",
        ty: Type::Bool,
        default: Some(false),
        arg: Some(Arg::long("background")),
        summary: "For an agent: open Zed without taking the keyboard focus from the window that has it (the desktop's adapter gives the focus back); the author's own opening takes it as usual",
        ..Input::EMPTY
    };
    /// Close the windows this run opened.
    CLOSE_MINE: bool = Input {
        key: "close_mine",
        ty: Type::Bool,
        default: Some(false),
        arg: Some(Arg::long("close-mine")),
        summary: "Close the Zed windows this run (the session named by CLAUDE_CODE_SESSION_ID) opened with rust-ide-zed, and no others - not the author's, not another run's; say which. Run it when the windows are done with, and at the end of a run",
        ..Input::EMPTY
    };
    /// List the windows runs left open.
    WINDOWS: bool = Input {
        key: "windows",
        ty: Type::Bool,
        default: Some(false),
        arg: Some(Arg::long("windows")),
        summary: "Print as JSON the Zed windows that runs opened and that are still open, each with its owner, path and age: what an ended run left (the patrol's view)",
        ..Input::EMPTY
    };
    /// The run that launches.
    OWNER: String = Input {
        key: "owner",
        ty: Type::String,
        env: Some(Env::new("CLAUDE_CODE_SESSION_ID")),
        summary: "The run that owns the windows it opens (an agent's session id, set by the harness); with none, the opening is the author's own and is not recorded",
        ..Input::EMPTY
    };
    /// The desktop.
    DESKTOP: String = Input {
        key: "desktop",
        ty: Type::String,
        env: Some(Env::new("XDG_CURRENT_DESKTOP")),
        summary: "The desktop, which picks its adapter from settings/desktop.json",
        ..Input::EMPTY
    };
    /// Where the record of windows is kept.
    STATE_HOME: String = Input {
        key: "state_home",
        ty: Type::Path,
        env: Some(Env::new("XDG_STATE_HOME")),
        summary: "The user's state home, where rust-ide-one/windows.json records the windows runs opened (default: .local/state in the home)",
        ..Input::EMPTY
    };
    /// The user's home.
    HOME_DIR: String = Input {
        key: "home",
        ty: Type::Path,
        env: Some(Env::new("HOME")),
        summary: "The user's home, where the state home is when it is not given",
        ..Input::EMPTY
    };
    /// Show how his settings stand against the composition's.
    SETTINGS: bool = Input {
        key: "settings",
        ty: Type::Bool,
        default: Some(false),
        arg: Some(Arg::long("settings")),
        summary: "Print as JSON how the author's own settings.json stands against the composition's layer: the keys of his that override a composition setting (his value and ours) and the keys that are only his; start nothing",
        ..Input::EMPTY
    };
    /// A setting of the author's to make the composition's.
    PROMOTE: String = Input {
        key: "promote",
        ty: Type::String,
        arg: Some(Arg { value_name: "KEY", ..Arg::long("promote") }),
        summary: "Make one of the author's settings the composition's: its KEY (a JSON pointer, as --settings prints it) and current value are written into the declaration file given by --into; land that change and install it, and the composition owns the key from then on",
        ..Input::EMPTY
    };
    /// The declaration file --promote writes into.
    INTO: String = Input {
        key: "into",
        ty: Type::Path,
        arg: Some(Arg { value_name: "FILE", ..Arg::long("into") }),
        summary: "With --promote: the composition's declaration file to write the key into (settings/zed.json of a rust-ide-one checkout)",
        ..Input::EMPTY
    };
    /// The kernel's display connectors.
    DRM: String = Input {
        key: "drm",
        ty: Type::Path,
        env: Some(Env::new("RUST_IDE_DRM")),
        summary: "The folder of the kernel's display connectors the size is derived from, each with status, enabled, edid and modes (default: /sys/class/drm); the proofs point it at a captured one, so they do not depend on the machine's display",
        ..Input::EMPTY
    };
    /// Show the derivation and stop.
    EXPLAIN: bool = Input {
        key: "explain",
        ty: Type::Bool,
        default: Some(false),
        arg: Some(Arg::long("explain")),
        summary: "Print what the display is and how the size follows from it - and, with --size, the constant that would make it the automatic size - and do not start Zed",
        ..Input::EMPTY
    };
    /// The launcher's declaration, as rust-ide-compose writes it.
    CONFIG: String = Input {
        key: "config",
        ty: Type::Path,
        env: Some(Env::new("RUST_IDE_ZED_CONFIG")),
        summary: "The JSON file rust-ide-compose writes for the launcher (Zed's path, the composition's settings, the scale rule, the fonts; default: the package's, /usr/lib/rust-ide-one/rust-ide-zed.json)",
        ..Input::EMPTY
    };
}

fn main() {
    if let Err(e) = run() {
        eprintln!("rust-ide-zed: {e:#}");
        std::process::exit(1);
    }
}

/// One run: what was asked, then the help, the explanation, or Zed.
fn run() -> Result<()> {
    assert!(
        Contract::problems().is_empty(),
        "declaration errors: {:#?}",
        Contract::problems()
    );
    let asked = Contract::parse_and_lint(OnProblems::FailOnError);
    if flag(&Contract::HELP, &asked) {
        print!("{}", usage());
        return Ok(());
    }
    let config = launch::Config::load(&config_path(&asked)?)?;
    if flag(&Contract::CLOSE_MINE, &asked) {
        return windows::close_mine(&config.desktop, &asked);
    }
    if flag(&Contract::WINDOWS, &asked) {
        return windows::list(&config.desktop, &asked);
    }
    if flag(&Contract::SETTINGS, &asked) {
        return show_settings(&config);
    }
    if Contract::INTO
        .get_from_or_default(&asked)
        .is_some_and(|f| !f.is_empty())
        && Contract::PROMOTE
            .get_from_or_default(&asked)
            .is_none_or(|k| k.is_empty())
    {
        bail!("--into goes with --promote KEY");
    }
    if let Some(key) = Contract::PROMOTE
        .get_from_or_default(&asked)
        .filter(|k| !k.is_empty())
    {
        return promote(&config, &asked, &key);
    }
    let drm = Contract::DRM
        .get_from_or_default(&asked)
        .filter(|p| !p.is_empty())
        .unwrap_or_else(|| "/sys/class/drm".into());
    let display = display::active(Path::new(&drm))?;
    let chosen = chosen_size(&asked)?;
    let sizes = config.scale.sizes(&display, chosen);
    if flag(&Contract::EXPLAIN, &asked) {
        print!("{}", explanation(&config.scale, &display, &sizes, chosen));
        return Ok(());
    }
    start_zed(&config, &sizes, &asked)
}

fn flag(input: &Input<bool>, asked: &Resolution) -> bool {
    input.get_from_or_default(asked) == Some(true)
}

fn config_path(asked: &Resolution) -> Result<PathBuf> {
    Contract::CONFIG
        .get_from_or_default(asked)
        .filter(|p| !p.is_empty())
        .map(PathBuf::from)
        .or_else(|| rust_ide_one::compose::built_for("rust-ide-zed.json"))
        .ok_or_else(|| anyhow!("RUST_IDE_ZED_CONFIG is not set: run the installed rust-ide-zed"))
}

/// A size asked for with --size, checked at the edge.
fn chosen_size(asked: &Resolution) -> Result<Option<u32>> {
    let Some(n) = Contract::SIZE.get_from_or_default(asked) else {
        return Ok(None);
    };
    match u32::try_from(n) {
        Ok(px) if CHOSEN_RANGE.contains(&px) => Ok(Some(px)),
        _ => bail!(
            "--size {n}: a buffer size is {} to {} px",
            CHOSEN_RANGE.start(),
            CHOSEN_RANGE.end()
        ),
    }
}

fn explanation(
    rule: &Rule,
    display: &rust_ide_one::scale::Display,
    sizes: &Sizes,
    chosen: Option<u32>,
) -> String {
    let mut text = rule.explain(display);
    text.push_str(&format!(
        "sizes: buffer {} px, interface {} px\n",
        sizes.buffer, sizes.ui
    ));
    if let Some(n) = chosen {
        text.push_str(&format!("settings/scale.json comfortable_css_px that makes {n} px the automatic size here: {:.2}\n", rule.constant_for(display, n)));
    }
    text
}

/// Writes the settings and replaces this process with Zed.
fn start_zed(config: &launch::Config, sizes: &Sizes, asked: &Resolution) -> Result<()> {
    let asked_font =
        |input: &Input<String>| input.get_from_or_default(asked).filter(|f| !f.is_empty());
    let (code, ui) = (asked_font(&Contract::FONT), asked_font(&Contract::UI_FONT));
    let base = std::fs::read_to_string(&config.settings)?;
    let families = launch::Families {
        code: code.as_deref().map(|f| config.family(f)),
        ui: ui.as_deref().map(|f| config.family(f)),
    };
    let declared = launch::compose_settings(&base, sizes, &families)?;
    let dir = launch::data_dir()?;
    for (key, had) in launch::prepare(&dir, &declared)? {
        eprintln!("rust-ide-zed: {key} = {had} was a copy of the composition's in your settings.json (the old way wrote it there): taken out, so the composition's layer (global_settings.json) shows through; set it in settings.json to override it");
    }
    let folder = Contract::FOLDER
        .get_from_or_default(asked)
        .filter(|f| !f.is_empty())
        .map(PathBuf::from);
    let folder = if flag(&Contract::TRUST, asked) {
        let named = folder
            .as_deref()
            .ok_or_else(|| anyhow!("--trust names the folder being opened: give FOLDER"))?;
        Some(launch::trust(&config.sqlite3, &dir, named)?)
    } else {
        folder
    };
    let owner = Contract::OWNER
        .get_from_or_default(asked)
        .filter(|o| !o.is_empty());
    if flag(&Contract::BACKGROUND, asked) || owner.is_some() {
        let path = folder
            .as_deref()
            .map(|f| f.display().to_string())
            .unwrap_or_default();
        windows::watch(
            &config.desktop,
            &asked_desktop(asked),
            flag(&Contract::BACKGROUND, asked),
            owner.as_deref().map(|o| (o, path.as_str())),
        );
    }
    Err(anyhow!(launch::exec_zed(
        &dir,
        config,
        folder.as_deref(),
        owner.is_some(),
    )))
}

/// What the composition declares, for the views: the settings of the declaration with this display's sizes, no font asked.
fn declared_for_view(config: &launch::Config) -> Result<serde_json::Value> {
    let base = std::fs::read_to_string(&config.settings)?;
    // The sizes follow the display at each start: they are not part of this view (a headless host has no display).
    let mut declared = launch::compose_settings(
        &base,
        &Sizes { buffer: 0, ui: 0 },
        &launch::Families {
            code: None,
            ui: None,
        },
    )?;
    if let Some(object) = declared.as_object_mut() {
        object.remove("buffer_font_size");
        object.remove("ui_font_size");
    }
    Ok(declared)
}

/// `--settings`: how his file stands against the composition.
fn show_settings(config: &launch::Config) -> Result<()> {
    let declared = declared_for_view(config)?;
    let dir = launch::data_dir()?;
    let his = launch::read_settings(&dir)?;
    let view = rust_ide_one::author_settings::view(&his, &declared)?;
    let shadows: Vec<_> = view
        .shadows
        .into_iter()
        .map(|(key, his, ours)| serde_json::json!({"key": key, "his": his, "composition": ours}))
        .collect();
    let own: serde_json::Map<String, serde_json::Value> = view.own.into_iter().collect();
    println!(
        "{}",
        serde_json::to_string_pretty(&serde_json::json!({
            "file": launch::settings_file(&dir),
            "overrides_the_composition": shadows,
            "not_in_the_composition": own,
        }))?
    );
    Ok(())
}

/// `--promote KEY --into FILE`: his value of KEY into the declaration file.
fn promote(config: &launch::Config, asked: &Resolution, key: &str) -> Result<()> {
    let into = Contract::INTO
        .get_from_or_default(asked)
        .filter(|f| !f.is_empty())
        .ok_or_else(|| {
            anyhow!("--promote names the declaration file it writes: give --into settings/zed.json")
        })?;
    let declared = declared_for_view(config)?;
    let dir = launch::data_dir()?;
    let value =
        rust_ide_one::author_settings::his_value(&launch::read_settings(&dir)?, &declared, key)?;
    let file = std::fs::read_to_string(&into)?;
    std::fs::write(
        &into,
        rust_ide_one::author_settings::declare(&file, key, &value)?,
    )?;
    println!("{key} = {value} written into {into}: land that change and install it, and the composition owns the key");
    Ok(())
}

/// Usage text, generated from the declaration.
fn usage() -> String {
    let mut text = String::from(
        "usage: rust-ide-zed [OPTIONS] [FOLDER]\n\nZed from the composition, on this machine.\n\n",
    );
    for record in Contract::records() {
        text.push_str(&format!(
            "  {:<22} {}\n",
            record.usage(),
            record.summary.as_deref().unwrap_or("")
        ));
        if !record.env_names().is_empty() {
            text.push_str(&format!(
                "  {:<22} (or set {})\n",
                "",
                record.env_names().join(", ")
            ));
        }
    }
    text
}

fn asked_desktop(asked: &Resolution) -> String {
    Contract::DESKTOP
        .get_from_or_default(asked)
        .unwrap_or_default()
}
