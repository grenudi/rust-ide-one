//! Zed's settings, two layers with one owner each (decision 2026-12-03-one-owner-per-zed-setting, the author's
//! choice: defaults the composition writes, the user's file over them per key, as VS Code's are). Zed reads, in order, its
//! built-in defaults, the extensions', `global_settings.json`, then the user's `settings.json` (v1.30.2,
//! crates/settings `recompute_values`, crates/paths `global_settings_file`): a key in a later file wins, an object merges
//! key by key. The composition writes only `global_settings.json`; `settings.json` is the author's, written by Zed's own
//! UI and by him, and never by the launcher - except the one-time move out of the old way, which wrote every declared key
//! into it (`migrate`).
//!
//! Keys are named by JSON pointer (`/lsp/tombi/binary/path`). A declared value that is not an object (an array
//! included) is one key.
use anyhow::{anyhow, bail, Context, Result};
use jsonc_parser::cst::{CstInputValue, CstObject, CstRootNode};
use jsonc_parser::ParseOptions;
use serde_json::Value;

/// The keys the launcher computes at each start (from the display); a copy of one in the user's file is an old whole-file
/// write's, not a choice, until he changes one himself afterwards.
const COMPUTED: [&str; 2] = ["/buffer_font_size", "/ui_font_size"];

/// What the global file holds: a header that says whose it is, then the declared settings.
pub fn global_file_text(declared: &Value) -> Result<String> {
    Ok(format!(
        "// Written by rust-ide-zed at every start from the composition (grenudi/rust-ide-one: settings/zed.json, the\n\
         // language table, the size rule): do not edit here, it is rewritten. Zed reads it below your settings.json, so any\n\
         // key you set in settings.json wins over the one here. `rust-ide-zed --settings` lists the keys of yours that\n\
         // differ from or are not in the composition; `rust-ide-zed --promote KEY --into settings/zed.json` makes one the\n\
         // composition's.\n{}\n",
        serde_json::to_string_pretty(declared)?
    ))
}

/// The declared keys: every value that is not a non-empty object, with its path.
fn leaves(value: &Value, path: &mut Vec<String>, out: &mut Vec<(Vec<String>, Value)>) {
    match value {
        Value::Object(map) if !map.is_empty() => {
            for (key, inner) in map {
                path.push(key.clone());
                leaves(inner, path, out);
                path.pop();
            }
        }
        other => out.push((path.clone(), other.clone())),
    }
}

fn leaves_of(value: &Value) -> Vec<(Vec<String>, Value)> {
    let mut out = Vec::new();
    leaves(value, &mut Vec::new(), &mut out);
    out
}

pub fn pointer(path: &[String]) -> String {
    path.iter()
        .map(|k| format!("/{}", k.replace('~', "~0").replace('/', "~1")))
        .collect()
}

/// The path a pointer names (`/a/b` -> a, b).
pub fn path_of(pointer: &str) -> Result<Vec<String>> {
    let rest = pointer.strip_prefix('/').ok_or_else(|| {
        anyhow!("a setting is named by a JSON pointer, like /lsp/tombi: got {pointer:?}")
    })?;
    Ok(rest
        .split('/')
        .map(|k| k.replace("~1", "/").replace("~0", "~"))
        .collect())
}

fn input(value: &Value) -> CstInputValue {
    match value {
        Value::Null => CstInputValue::Null,
        Value::Bool(b) => CstInputValue::Bool(*b),
        Value::Number(n) => CstInputValue::Number(n.to_string()),
        Value::String(s) => CstInputValue::String(s.clone()),
        Value::Array(a) => CstInputValue::Array(a.iter().map(input).collect()),
        Value::Object(o) => {
            CstInputValue::Object(o.iter().map(|(k, v)| (k.clone(), input(v))).collect())
        }
    }
}

fn parse(text: &str) -> Result<CstRootNode> {
    let text = if text.trim().is_empty() { "{}" } else { text };
    CstRootNode::parse(text, &ParseOptions::default()).map_err(|e| {
        anyhow!("the settings file is not JSON (comments and trailing commas are allowed): {e}")
    })
}

fn root_object(root: &CstRootNode) -> Result<CstObject> {
    match root.value() {
        Some(node) if node.as_object().is_none() => {
            bail!("the settings file is not an object at the top")
        }
        _ => Ok(root.object_value_or_set()),
    }
}

/// His file as a value (comments dropped: for reading only, never written back).
fn his_object(existing: &str) -> Result<Value> {
    let root = parse(existing)?;
    Ok(root_object(&root)?
        .to_serde_value()
        .unwrap_or(Value::Object(Default::default())))
}

/// Takes one key out of the object in place, and the objects it leaves empty on the way up.
fn remove_leaf(object: &CstObject, path: &[String]) {
    let Some((name, rest)) = path.split_first() else {
        return;
    };
    let Some(prop) = object.get(name) else { return };
    if rest.is_empty() {
        prop.remove();
        return;
    }
    if let Some(child) = prop.object_value() {
        remove_leaf(&child, rest);
        if child.properties().is_empty() {
            prop.remove();
        }
    }
}

/// The one-time move out of the old way: from the user's file, the declared keys the old whole-file write put there and the
/// author never chose - a value equal to the declared one, a nix store path (the wrapper of an earlier install), or a
/// computed size. Everything else, comments and formatting included, is left as it is. Returns the new text and the keys
/// taken out; a key of his that differs from the declared one stays, and is his override.
pub fn migrate(existing: &str, declared: &Value) -> Result<(String, Vec<(String, Value)>)> {
    let root = parse(existing)?;
    let object = root_object(&root)?;
    let his = object
        .to_serde_value()
        .unwrap_or(Value::Object(Default::default()));
    let mut removed = Vec::new();
    for (path, ours) in leaves_of(declared) {
        let key = pointer(&path);
        let Some(had) = his.pointer(&key) else {
            continue;
        };
        let store = |v: &Value| v.as_str().is_some_and(|s| s.starts_with("/nix/store/"));
        let store_path = store(had) && store(&ours);
        if *had == ours || store_path || COMPUTED.contains(&key.as_str()) {
            remove_leaf(&object, &path);
            removed.push((key, had.clone()));
        }
    }
    Ok((root.to_string(), removed))
}

/// What differs between his file and the composition: the keys of his that shadow a declared one (his value, ours) and the
/// keys no one declares, each at the highest place that is wholly his.
pub struct View {
    pub shadows: Vec<(String, Value, Value)>,
    pub own: Vec<(String, Value)>,
}

pub fn view(existing: &str, declared: &Value) -> Result<View> {
    let his = his_object(existing)?;
    let shadows = leaves_of(&his)
        .into_iter()
        .filter_map(|(path, value)| {
            let key = pointer(&path);
            let ours = declared.pointer(&key)?;
            let empty = value.as_object().is_some_and(|o| o.is_empty());
            (*ours != value && !empty).then(|| (key, value, ours.clone()))
        })
        .collect();
    let mut own = Vec::new();
    walk(&his, Some(declared), &mut Vec::new(), &mut own);
    Ok(View { shadows, own })
}

fn walk(his: &Value, ours: Option<&Value>, path: &mut Vec<String>, out: &mut Vec<(String, Value)>) {
    match (his, ours) {
        (Value::Object(h), Some(Value::Object(o))) if !o.is_empty() => {
            for (key, inner) in h {
                path.push(key.clone());
                walk(inner, o.get(key), path, out);
                path.pop();
            }
        }
        (_, Some(_)) => {} // declared: shown as a shadow when his differs
        (value, None) => out.push((pointer(path), value.clone())),
    }
}

/// The value the author has at a key (for `--promote`): a key the composition already owns is refused, and one he does
/// not have is an error.
pub fn his_value(existing: &str, declared: &Value, key: &str) -> Result<Value> {
    let path = path_of(key)?;
    if leaves_of(declared)
        .iter()
        .any(|(p, _)| p.starts_with(&path) || path.starts_with(p))
    {
        bail!("{key} is already the composition's: change it in settings/zed.json");
    }
    his_object(existing)?
        .pointer(key)
        .cloned()
        .with_context(|| format!("{key} is not in the author's settings"))
}

/// A declaration file with one key put in, in place: for settings/zed.json.
pub fn declare(file_text: &str, key: &str, value: &Value) -> Result<String> {
    let root = parse(file_text)?;
    let mut object = root_object(&root)?;
    let (last, parents) = path_of(key)?
        .split_last()
        .map(|(l, p)| (l.clone(), p.to_vec()))
        .context("a key has a name")?;
    for name in &parents {
        object = object.object_value_or_set(name);
    }
    match object.get(&last) {
        Some(prop) => prop.set_value(input(value)),
        None => {
            object.append(&last, input(value));
        }
    }
    Ok(root.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn declared() -> Value {
        json!({
            "auto_update": false,
            "buffer_font_size": 18,
            "lsp": {"tombi": {"binary": {"path": "/nix/store/new-tombi"}}},
            "languages": {"TOML": {"language_servers": ["tombi", "..."]}},
            "auto_install_extensions": {"toml": true}
        })
    }

    fn value_of(text: &str) -> Value {
        his_object(text).unwrap()
    }

    #[test]
    fn the_global_file_says_whose_it_is_and_holds_the_declared_settings() {
        let text = global_file_text(&declared()).unwrap();
        assert!(text.starts_with("// Written by rust-ide-zed"), "{text}");
        assert!(text.contains("below your settings.json"), "{text}");
        assert_eq!(
            value_of(&text),
            declared(),
            "the header is a comment, the rest the declaration"
        );
    }

    #[test]
    fn the_old_whole_file_write_is_taken_out_of_his_file_and_what_is_his_stays() {
        let his = "// my own\n{\n  \"theme\": \"One Dark\", // I like it\n  \"auto_update\": false,\n  \"buffer_font_size\": 21,\n  \"lsp\": {\"tombi\": {\"binary\": {\"path\": \"/nix/store/old-tombi\"}}, \"mine\": {}},\n  \"languages\": {\"TOML\": {\"language_servers\": [\"mine\"]}},\n  \"auto_install_extensions\": {\"toml\": true, \"html\": true}\n}\n";
        let (text, removed) = migrate(his, &declared()).unwrap();
        assert!(
            text.contains("// my own") && text.contains("// I like it"),
            "{text}"
        );
        let v = value_of(&text);
        assert_eq!(
            v,
            json!({
                "theme": "One Dark",
                "lsp": {"mine": {}},
                "languages": {"TOML": {"language_servers": ["mine"]}},
                "auto_install_extensions": {"html": true}
            }),
            "what he chose stays (a different language_servers is his override), the copies go: {text}"
        );
        assert_eq!(
            removed,
            [
                ("/auto_install_extensions/toml".to_string(), json!(true)),
                ("/auto_update".to_string(), json!(false)),
                ("/buffer_font_size".to_string(), json!(21)),
                (
                    "/lsp/tombi/binary/path".to_string(),
                    json!("/nix/store/old-tombi")
                ),
            ]
        );
    }

    #[test]
    fn migrating_twice_changes_nothing() {
        let (once, _) = migrate("{\"theme\":\"X\",\"auto_update\":false}", &declared()).unwrap();
        let (twice, removed) = migrate(&once, &declared()).unwrap();
        assert_eq!(twice, once);
        assert!(removed.is_empty());
    }

    #[test]
    fn a_file_that_is_not_json_is_refused() {
        let err = migrate("{ this is not json", &declared()).unwrap_err();
        assert!(format!("{err}").contains("not JSON"), "{err}");
    }

    #[test]
    fn his_overrides_and_his_own_keys_are_told_apart() {
        let his = r#"{"auto_update":true,"theme":"X","lsp":{"tombi":{"binary":{"path":"/mine","arguments":[]}},"mine":{"a":1}}}"#;
        let v = view(his, &declared()).unwrap();
        assert_eq!(
            v.shadows,
            vec![
                ("/auto_update".to_string(), json!(true), json!(false)),
                (
                    "/lsp/tombi/binary/path".to_string(),
                    json!("/mine"),
                    json!("/nix/store/new-tombi")
                ),
            ]
        );
        assert_eq!(
            v.own,
            vec![
                ("/lsp/mine".to_string(), json!({"a": 1})),
                ("/lsp/tombi/binary/arguments".to_string(), json!([])),
                ("/theme".to_string(), json!("X")),
            ]
        );
    }

    #[test]
    fn promoting_takes_his_value_and_refuses_a_key_already_declared() {
        let his = r#"{"theme":"X","lsp":{"tombi":{"binary":{"path":"/mine"}}}}"#;
        assert_eq!(his_value(his, &declared(), "/theme").unwrap(), json!("X"));
        let owned = his_value(his, &declared(), "/lsp/tombi/binary/path").unwrap_err();
        assert!(format!("{owned}").contains("already the composition's"));
        let missing = his_value(his, &declared(), "/nothing").unwrap_err();
        assert!(format!("{missing}").contains("not in the author's"));
        let out = declare("{\n  \"auto_update\": false\n}\n", "/theme", &json!("X")).unwrap();
        assert_eq!(value_of(&out), json!({"auto_update": false, "theme": "X"}));
    }

    #[test]
    fn a_store_path_of_his_where_the_composition_has_none_is_his_and_an_equal_value_is_no_override()
    {
        let declared =
            json!({"auto_update": false, "lsp": {"tombi": {"binary": {"path": "/nix/store/new"}}}});
        let his = r#"{"lsp":{"mine":{"binary":{"path":"/nix/store/my-ra"}}},"auto_update":false,"terminal":"x"}"#;
        let (text, removed) = migrate(his, &declared).unwrap();
        assert_eq!(
            value_of(&text)["lsp"]["mine"]["binary"]["path"],
            "/nix/store/my-ra"
        );
        assert_eq!(removed, vec![("/auto_update".to_string(), json!(false))]);
        let declared = json!({"terminal": {"font_family": "I"}, "auto_update": false});
        let v = view(his, &declared).unwrap();
        assert_eq!(
            v.shadows,
            vec![(
                "/terminal".to_string(),
                json!("x"),
                json!({"font_family": "I"})
            )],
            "a scalar over a declared object shows; an equal auto_update does not"
        );
    }
}
