//! The agents' tools on the shared rust-analyzer (src/shared.rs): references, definition, hover, diagnostics and
//! rename_symbol, in the words mcp-language-server answered with, which src/by_name.rs reads and agents know. What a
//! server shared by worktrees asks for on top: a place in another agent's worktree is never in an answer, and a rename
//! writes to no file outside the caller's own. `edit_file` asks no server: it changes the file.
use crate::by_name::{own_name, repository, NO_REFERENCES, NO_SYMBOL, WIDER};
use crate::lsp::{Server, Trouble};
use crate::shared::{path_of, uri, Shared};
use gen_lsp_types::{Location, Position, Range, SymbolInformation, TextEdit};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// How long a question about code may take before the server is taken as hung.
const ANSWER: Duration = Duration::from_secs(60);

/// The lines shown on each side of a place.
const AROUND: u32 = 5;

/// One caller's view of the shared server: ready for its workspace, and its worktree's bounds.
struct Asked<'a> {
    server: &'a Server,
    /// The caller's worktree; the workspace itself outside any repository.
    tree: PathBuf,
    /// The other worktrees the server holds.
    others: Vec<PathBuf>,
}

/// Answers one tool call for the workspace at `root`; the text of an answer, or why there is none.
pub fn call(
    shared: &Shared,
    root: &Path,
    tool: &str,
    arguments: &Value,
) -> Result<String, Trouble> {
    let server = shared.ready_for(root)?;
    let tree_of = |root: &Path| repository(root).unwrap_or_else(|| root.to_path_buf());
    let tree = tree_of(root);
    let others: BTreeSet<PathBuf> = shared.holds().1.iter().map(|r| tree_of(r)).collect();
    let asked = Asked {
        server: &server,
        others: others.into_iter().filter(|t| *t != tree).collect(),
        tree,
    };
    match tool {
        "references" => asked.references(text(arguments, "symbolName")?),
        "definition" => asked.definition(text(arguments, "symbolName")?),
        "hover" => asked.hover(&file(arguments)?, position(arguments)?),
        "diagnostics" => asked.diagnostics(
            &file(arguments)?,
            arguments["showLineNumbers"].as_bool().unwrap_or(true),
        ),
        "rename_symbol" => asked.rename(
            &file(arguments)?,
            position(arguments)?,
            text(arguments, "newName")?,
        ),
        other => Err(Trouble::Refused(format!("there is no tool {other}"))),
    }
}

fn text<'a>(arguments: &'a Value, name: &str) -> Result<&'a str, Trouble> {
    arguments[name]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| Trouble::Refused(format!("{name} is needed, a text")))
}

fn file(arguments: &Value) -> Result<PathBuf, Trouble> {
    let path = PathBuf::from(text(arguments, "filePath")?);
    path.canonicalize()
        .map_err(|e| Trouble::Refused(format!("{}: {e}", path.display())))
}

/// The position a call names, counted from 1, as the protocol has it, counted from 0.
fn position(arguments: &Value) -> Result<Position, Trouble> {
    let number = |name: &str| {
        arguments[name]
            .as_f64()
            .filter(|n| *n >= 1.0 && *n < f64::from(u32::MAX))
            .map(|n| n as u32 - 1)
            .ok_or_else(|| Trouble::Refused(format!("{name} is needed, a number from 1")))
    };
    Ok(Position {
        line: number("line")?,
        character: number("column")?,
    })
}

fn read<T: serde::de::DeserializeOwned>(answer: Value) -> Result<T, Trouble> {
    serde_json::from_value(answer).map_err(|e| {
        Trouble::Refused(format!(
            "the language server's answer is not as expected: {e}"
        ))
    })
}

/// A list the server may leave out as null.
fn list<T: serde::de::DeserializeOwned>(answer: Value) -> Result<Vec<T>, Trouble> {
    Ok(read::<Option<Vec<T>>>(answer)?.unwrap_or_default())
}

fn place(location: &Location) -> PathBuf {
    path_of(json!(location.uri).as_str().unwrap_or_default())
}

fn at(p: &Position) -> String {
    format!("L{}:C{}", p.line + 1, p.character + 1)
}

impl Asked<'_> {
    /// Whether a place may be in this caller's answer: it is in no other agent's worktree, and it is there (a file
    /// deleted a moment ago may still be known to the server).
    fn ours(&self, path: &Path) -> bool {
        (path.starts_with(&self.tree) || !self.others.iter().any(|t| path.starts_with(t)))
            && path.is_file()
    }

    /// The symbols a name means, and a note when they are wider than the name says.
    fn symbols(&self, asked: &str) -> Result<(Vec<SymbolInformation>, String), Trouble> {
        let name = own_name(asked);
        let answer = self
            .server
            .ask("workspace/symbol", json!({"query": name}), ANSWER)?;
        let named: Vec<SymbolInformation> = list::<SymbolInformation>(answer)?
            .into_iter()
            .filter(|s| s.base_symbol_information.name == name && self.ours(&place(&s.location)))
            .collect();
        let Some(container) = container(asked) else {
            return Ok((named, String::new()));
        };
        let (inside, elsewhere): (Vec<_>, Vec<_>) =
            named.into_iter().partition(|s| is_inside(s, container));
        if inside.is_empty() && !elsewhere.is_empty() {
            let note = format!(
                "{WIDER}`{name}` inside `{container}`; this is every symbol named `{name}`.\n\n"
            );
            return Ok((elsewhere, note));
        }
        Ok((inside, String::new()))
    }

    fn no_symbol(&self, asked: &str) -> String {
        format!("{NO_SYMBOL}{asked} is indexed in this workspace (struct fields, local names and names a macro makes are not){}", self.warned())
    }

    /// The server's warning about its workspaces, for an answer that found nothing.
    fn warned(&self) -> String {
        let status = self.server.status();
        let message = without_known_settings(status.message.as_deref().unwrap_or_default());
        if status.health != "warning" || message.is_empty() {
            return String::new();
        }
        format!("\nThe server did not load this workspace whole: {message}")
    }

    fn references(&self, asked: &str) -> Result<String, Trouble> {
        let (symbols, note) = self.symbols(asked)?;
        if symbols.is_empty() {
            return Ok(self.no_symbol(asked));
        }
        let mut by_file: BTreeMap<PathBuf, BTreeSet<(u32, u32)>> = BTreeMap::new();
        for symbol in &symbols {
            let found = self.server.ask(
                "textDocument/references",
                json!({"textDocument": {"uri": symbol.location.uri}, "position": symbol.location.range.start,
                       "context": {"includeDeclaration": false}}),
                ANSWER,
            )?;
            for location in list::<Location>(found)? {
                let path = place(&location);
                if self.ours(&path) {
                    let start = location.range.start;
                    by_file
                        .entry(path)
                        .or_default()
                        .insert((start.line, start.character));
                }
            }
        }
        if by_file.is_empty() {
            let defined: Vec<String> = symbols
                .iter()
                .map(|s| {
                    let line = s.location.range.start.line + 1;
                    format!("{}:{line}", place(&s.location).display())
                })
                .collect();
            return Ok(format!(
                "{note}{NO_REFERENCES}{asked} (defined at {}; nothing in this workspace refers to it){}",
                defined.join(", "),
                self.warned()
            ));
        }
        let mut blocks = Vec::new();
        for (path, places) in by_file {
            let places: Vec<Position> = places
                .into_iter()
                .map(|(line, character)| Position { line, character })
                .collect();
            let shown: Vec<String> = places.iter().map(at).collect();
            blocks.push(format!(
                "---\n\n{}\nReferences in File: {}\nAt: {}\n\n{}",
                path.display(),
                places.len(),
                shown.join(", "),
                self.shown_around(&path, &places)?
            ));
        }
        Ok(note + &blocks.join("\n"))
    }

    fn definition(&self, asked: &str) -> Result<String, Trouble> {
        let (symbols, note) = self.symbols(asked)?;
        if symbols.is_empty() {
            return Ok(self.no_symbol(asked));
        }
        let mut text = note;
        for symbol in symbols {
            let path = place(&symbol.location);
            let source = std::fs::read_to_string(&path).unwrap_or_default();
            let whole = self
                .items(&path)?
                .into_iter()
                .filter(|item| holds(item, &symbol.location.range.start))
                .min_by_key(size)
                .unwrap_or(symbol.location.range);
            let (from, to) = (whole.start.line, whole.end.line);
            let info = &symbol.base_symbol_information;
            let container = info
                .container_name
                .as_ref()
                .map_or(String::new(), |c| format!("Container Name: {c}\n"));
            text += &format!(
                "---\n\nSymbol: {}\nFile: {}\nKind: {}\n{container}Range: L{}:C1 - {}\n\n{}\n",
                info.name,
                path.display(),
                kind_name(&json!(info.kind)),
                from + 1,
                at(&whole.end),
                numbered(&source, &(from..=to).collect()),
            );
        }
        Ok(text)
    }

    fn hover(&self, path: &Path, position: Position) -> Result<String, Trouble> {
        let answer = self.server.ask(
            "textDocument/hover",
            json!({"textDocument": {"uri": uri(path)}, "position": position}),
            ANSWER,
        )?;
        match answer["contents"]["value"].as_str() {
            Some(value) if !value.is_empty() => Ok(value.to_string()),
            _ => {
                let source = std::fs::read_to_string(path).unwrap_or_default();
                let line = source.lines().nth(position.line as usize).unwrap_or("");
                Ok(format!("No hover information available for this position on the following line:\n{line}"))
            }
        }
    }

    /// The server's own findings for a file and, from a check of its crate asked for now, the compiler's.
    fn diagnostics(&self, path: &Path, lines: bool) -> Result<String, Trouble> {
        let uri = uri(path);
        let own = self.server.ask(
            "textDocument/diagnostic",
            json!({"textDocument": {"uri": uri}}),
            ANSWER,
        )?;
        let incomplete =
            self.server
                .check(&uri, Duration::from_secs(15), Duration::from_secs(120))?;
        // what the check found is published just after its end
        std::thread::sleep(Duration::from_secs(1));
        let mut found: Vec<Value> = own["items"].as_array().cloned().unwrap_or_default();
        found.extend(self.server.diagnostics(&uri).iter().map(|d| json!(d)));
        let note = incomplete.map_or(String::new(), |why| format!("\nNOT COMPLETE: {why}"));
        if found.is_empty() {
            return Ok(format!("No diagnostics found for {}{note}", path.display()));
        }
        let mut said = BTreeMap::new();
        for d in &found {
            let start: Position = read(d["range"]["start"].clone())?;
            // the server and the compiler may find the same
            said.insert((start.line, start.character, finding(d, &start)), start);
        }
        let places: Vec<Position> = said.values().copied().collect();
        let findings: Vec<String> = said.into_keys().map(|(_, _, text)| text).collect();
        let mut text = format!(
            "{}\nDiagnostics in File: {}\n{}\n",
            path.display(),
            findings.len(),
            findings.join("\n")
        );
        if lines {
            text += &format!("\n{}", self.shown_around(path, &places)?);
        }
        Ok(text + &note)
    }

    fn rename(&self, path: &Path, position: Position, to: &str) -> Result<String, Trouble> {
        let answer = self.server.ask(
            "textDocument/rename",
            json!({"textDocument": {"uri": uri(path)}, "position": position, "newName": to}),
            ANSWER,
        )?;
        let (changes, moves) = changes_of(answer)?;
        let occurrences: usize = changes.values().map(Vec::len).sum();
        if occurrences == 0 && moves.is_empty() {
            return Ok("Failed to rename symbol. 0 occurrences found.".into());
        }
        let ends = moves.iter().flat_map(|(from, to)| [from, to]);
        if let Some(path) = changes
            .keys()
            .chain(ends)
            .find(|p| !p.starts_with(&self.tree))
        {
            return Err(Trouble::Refused(format!(
                "the rename would change {}, outside your worktree {}: nothing was changed",
                path.display(),
                self.tree.display()
            )));
        }
        if let Some((_, taken)) = moves.iter().find(|(_, to)| to.exists()) {
            return Err(Trouble::Refused(format!(
                "{} is there already: nothing was changed",
                taken.display()
            )));
        }
        let refused = |path: &Path, e| Trouble::Refused(format!("{}: {e}", path.display()));
        // every file is made anew before the first is written: a rename is whole or not at all
        let mut written = Vec::new();
        let mut said = String::new();
        for (path, edits) in &changes {
            let source = std::fs::read_to_string(path).map_err(|e| refused(path, e))?;
            written.push((path, edited(&source, edits)?));
            let places: Vec<String> = edits.iter().map(|e| at(&e.range.start)).collect();
            said += &format!("{}: {}\n", uri(path), places.join(", "));
        }
        for (path, text) in &written {
            std::fs::write(path, text).map_err(|e| refused(path, e))?;
        }
        for (from, to) in &moves {
            if let Some(folder) = to.parent() {
                std::fs::create_dir_all(folder).map_err(|e| refused(folder, e))?;
            }
            std::fs::rename(from, to).map_err(|e| refused(from, e))?;
            said += &format!("moved {} to {}\n", from.display(), to.display());
        }
        Ok(format!(
            "Successfully renamed symbol to '{to}'.\nUpdated {occurrences} occurrences across {} files:\n{said}",
            changes.len()
        ))
    }

    /// The ranges of a file's items (functions, types, impls, modules).
    fn items(&self, path: &Path) -> Result<Vec<Range>, Trouble> {
        let answer = self.server.ask(
            "textDocument/documentSymbol",
            json!({"textDocument": {"uri": uri(path)}}),
            ANSWER,
        )?;
        let items: Vec<SymbolInformation> = list(answer)?;
        Ok(items.into_iter().map(|i| i.location.range).collect())
    }

    /// The lines around some places of a file, each within the innermost item it is in, whose first line is shown too.
    fn shown_around(&self, path: &Path, places: &[Position]) -> Result<String, Trouble> {
        let source = std::fs::read_to_string(path).unwrap_or_default();
        let items = self.items(path)?;
        let mut lines = BTreeSet::new();
        for p in places {
            let item = items.iter().filter(|i| holds(i, p)).min_by_key(|i| size(i));
            let (first, last) = item.map_or((0, u32::MAX), |i| (i.start.line, i.end.line));
            if item.is_some() {
                lines.insert(first);
            }
            let from = p.line.saturating_sub(AROUND).max(first);
            lines.extend(from..=p.line.saturating_add(AROUND).min(last));
        }
        Ok(numbered(&source, &lines))
    }
}

/// What a qualified name is written inside of; a word that says where the reader stands is no container.
fn container(asked: &str) -> Option<&str> {
    let path = asked.trim().strip_suffix(own_name_as_written(asked))?;
    let container = path
        .trim_end_matches([':', '.'])
        .rsplit([':', '.'])
        .next()?;
    Some(container).filter(|c| !matches!(*c, "" | "crate" | "self" | "super"))
}

/// The last part of a name with the `()` or `!` it may be written with.
fn own_name_as_written(asked: &str) -> &str {
    asked.trim().rsplit([':', '.']).next().unwrap_or(asked)
}

/// Whether a symbol is written inside `container`: the server's own container name (an impl's or a module's), the file or
/// folder of that module, or the folder of that crate.
fn is_inside(symbol: &SymbolInformation, container: &str) -> bool {
    let named = symbol.base_symbol_information.container_name.as_deref();
    let in_words = named
        .unwrap_or_default()
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .any(|word| word == container);
    let path = place(&symbol.location).display().to_string();
    in_words
        || path.ends_with(&format!("/{container}.rs"))
        || path.ends_with(&format!("/{container}/mod.rs"))
        || path
            .replace('-', "_")
            .contains(&format!("/{container}/src/"))
}

fn holds(range: &Range, p: &Position) -> bool {
    let key = |p: &Position| (p.line, p.character);
    key(&range.start) <= key(p) && key(p) < key(&range.end)
}

fn size(range: &Range) -> (u32, u32) {
    (range.end.line - range.start.line, range.end.character)
}

/// LSP 3.17, SymbolKind.
fn kind_name(kind: &Value) -> &'static str {
    const KINDS: [&str; 26] = [
        "File",
        "Module",
        "Namespace",
        "Package",
        "Class",
        "Method",
        "Property",
        "Field",
        "Constructor",
        "Enum",
        "Interface",
        "Function",
        "Variable",
        "Constant",
        "String",
        "Number",
        "Boolean",
        "Array",
        "Object",
        "Key",
        "Null",
        "EnumMember",
        "Struct",
        "Event",
        "Operator",
        "TypeParameter",
    ];
    kind.as_u64()
        .and_then(|k| KINDS.get((k as usize).checked_sub(1)?))
        .unwrap_or(&"Symbol")
}

fn finding(d: &Value, start: &Position) -> String {
    let severity = match d["severity"].as_u64() {
        Some(1) => "ERROR",
        Some(2) => "WARNING",
        Some(3) => "INFO",
        Some(4) => "HINT",
        _ => "UNKNOWN",
    };
    let code = d["code"]
        .as_str()
        .map(str::to_string)
        .or_else(|| d["code"].as_i64().map(|c| c.to_string()));
    let from = match (d["source"].as_str(), code) {
        (Some(source), Some(code)) => format!(" (Source: {source}, Code: {code})"),
        (Some(source), None) => format!(" (Source: {source})"),
        (None, Some(code)) => format!(" (Code: {code})"),
        (None, None) => String::new(),
    };
    let message = d["message"].as_str().unwrap_or_default();
    format!("{severity} at {}: {message}{from}", at(start))
}

/// The given lines of a source (from 0) with their numbers (from 1), `...` where some are left out.
fn numbered(source: &str, lines: &BTreeSet<u32>) -> String {
    let source: Vec<&str> = source.split('\n').collect();
    let shown: Vec<usize> = lines
        .iter()
        .map(|l| *l as usize)
        .filter(|l| *l < source.len())
        .collect();
    let width = shown.last().map_or(1, |l| (l + 1).to_string().len());
    let mut text = String::new();
    let mut last = None;
    for line in shown {
        if last.is_some_and(|l| l + 1 < line) {
            text += "...\n";
        }
        text += &format!("{:>width$}|{}\n", line + 1, source[line]);
        last = Some(line);
    }
    text
}

/// WORKAROUND(ra-user-file-fields): rust-analyzer says of every workspace-level setting in its user file that it is
/// unexpected, though it applies it. It says nothing of the workspace.
fn without_known_settings(message: &str) -> String {
    let lines = message.lines().filter(|line| {
        let line = line.trim();
        !(line == ";"
            || line.ends_with(": unexpected field")
            || line.starts_with("invalid config value"))
    });
    lines.collect::<Vec<_>>().join("\n").trim().to_string()
}

/// The edits of each file, and the files that move.
type Changes = (BTreeMap<PathBuf, Vec<TextEdit>>, Vec<(PathBuf, PathBuf)>);

/// A workspace edit in either of its two forms (LSP 3.17: `documentChanges`, or `changes`); a module's rename moves its
/// file. What it asks for beyond that is refused, never left out unsaid.
fn changes_of(edit: Value) -> Result<Changes, Trouble> {
    let (mut edits, mut moves): Changes = Default::default();
    let by_uri: Option<BTreeMap<String, Vec<TextEdit>>> = read(edit["changes"].clone())?;
    for (uri, more) in by_uri.unwrap_or_default() {
        edits.entry(path_of(&uri)).or_default().extend(more);
    }
    for change in edit["documentChanges"].as_array().into_iter().flatten() {
        let path = |name: &str| path_of(change[name].as_str().unwrap_or_default());
        match change["kind"].as_str() {
            None => {
                let uri = change["textDocument"]["uri"].as_str().unwrap_or_default();
                let more: Vec<TextEdit> = read(change["edits"].clone())?;
                edits.entry(path_of(uri)).or_default().extend(more);
            }
            Some("rename") => moves.push((path("oldUri"), path("newUri"))),
            Some(other) => {
                return Err(Trouble::Refused(format!(
                    "the rename asks to {other} a file, which this tool does not do: nothing was changed"
                )))
            }
        }
    }
    Ok((edits, moves))
}

/// The byte a position stands at: its character counts UTF-16 units (LSP 3.17, position encoding).
fn byte_at(source: &str, p: &Position) -> Option<usize> {
    let line_start = match p.line {
        0 => 0,
        n => source.match_indices('\n').nth(n as usize - 1)?.0 + 1,
    };
    let line = source[line_start..].split('\n').next()?;
    let mut units = 0;
    for (byte, c) in line.char_indices() {
        if units >= p.character {
            return Some(line_start + byte);
        }
        units += c.len_utf16() as u32;
    }
    Some(line_start + line.len())
}

/// A source with edits made to it, all of them or none.
fn edited(source: &str, edits: &[TextEdit]) -> Result<String, Trouble> {
    let mut spans = Vec::new();
    for edit in edits {
        let (from, to) = (
            byte_at(source, &edit.range.start),
            byte_at(source, &edit.range.end),
        );
        match (from, to) {
            (Some(from), Some(to)) if from <= to => spans.push((from, to, edit.new_text.as_str())),
            _ => {
                return Err(Trouble::Refused(
                    "an edit is outside the file as it is now: nothing was changed, ask again"
                        .into(),
                ))
            }
        }
    }
    spans.sort();
    if spans.windows(2).any(|w| w[1].0 < w[0].1) {
        return Err(Trouble::Refused(
            "two edits overlap: nothing was changed".into(),
        ));
    }
    let mut text = source.to_string();
    for (from, to, new) in spans.into_iter().rev() {
        text.replace_range(from..to, new);
    }
    Ok(text)
}

/// `edit_file`: whole lines (from 1, the last included) replaced by a text, or removed when it is empty; a start past the
/// end adds after the last line. The file is written once, with every edit or with none.
pub fn edit_file(path: &Path, arguments: &Value) -> Result<String, String> {
    let source = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let edits = arguments["edits"]
        .as_array()
        .ok_or("edits must be an array")?;
    let mut lines: Vec<String> = source.split_inclusive('\n').map(str::to_string).collect();
    let count = lines.len();
    let newline = if source.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let mut asked = Vec::new();
    for edit in edits {
        let number = |name: &str| {
            edit[name]
                .as_f64()
                .filter(|n| *n >= 1.0)
                .map(|n| n as usize)
                .ok_or_else(|| format!("{name} must be a number from 1"))
        };
        let (from, to) = (number("startLine")?, number("endLine")?);
        if to < from {
            return Err(format!("endLine {to} is before startLine {from}"));
        }
        asked.push((from, to, edit["newText"].as_str().unwrap_or_default()));
    }
    asked.sort();
    if let Some(w) = asked.windows(2).find(|w| w[1].0 <= w[0].1) {
        return Err(format!(
            "the edits of lines {}-{} and {}-{} overlap: nothing was changed",
            w[0].0, w[0].1, w[1].0, w[1].1
        ));
    }
    let (mut removed, mut added) = (0, 0);
    let mut parts: Vec<String> = Vec::new();
    for (from, to, new) in asked.iter().rev() {
        added += if new.is_empty() {
            0
        } else {
            new.matches('\n').count() + 1
        };
        if *from > count {
            parts.push((*new).to_string());
            continue;
        }
        let to = (*to).min(count);
        removed += to - from + 1;
        let ended = lines[to - 1].ends_with('\n');
        let replacement = match new.is_empty() {
            true => String::new(),
            false if ended => format!("{new}{newline}"),
            false => (*new).to_string(),
        };
        lines.splice(from - 1..to, [replacement]);
    }
    let mut text: String = lines.concat();
    for part in parts.into_iter().rev().filter(|p| !p.is_empty()) {
        if !text.is_empty() && !text.ends_with('\n') {
            text += newline;
        }
        text += part.strip_prefix('\n').unwrap_or(&part);
        text += newline;
    }
    std::fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(format!(
        "Successfully applied text edits. {removed} lines removed, {added} lines added."
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn edit(from: (u32, u32), to: (u32, u32), new: &str) -> TextEdit {
        let p = |(line, character)| Position { line, character };
        TextEdit {
            range: Range {
                start: p(from),
                end: p(to),
            },
            new_text: new.into(),
        }
    }

    #[test]
    fn an_edit_lands_right_after_letters_wider_than_a_byte() {
        // é is 2 bytes and 1 unit, 𝄞 is 4 bytes and 2 units
        let source = "let é = 1;\n/* 𝄞 */ boot();\n";
        let edits = [edit((1, 9), (1, 13), "start"), edit((0, 4), (0, 5), "e")];
        assert_eq!(
            edited(source, &edits),
            Ok("let e = 1;\n/* 𝄞 */ start();\n".into())
        );
        assert!(edited(source, &[edit((9, 0), (9, 1), "")]).is_err());
        let twice = [edit((0, 0), (0, 5), "a"), edit((0, 3), (0, 6), "b")];
        assert!(edited(source, &twice).is_err(), "overlapping");
    }

    #[test]
    fn a_name_is_taken_apart_as_it_is_written() {
        for (asked, within) in [
            ("boot", None),
            ("Phone::ready", Some("Phone")),
            ("steps::Phone.ready()", Some("Phone")),
            ("crate::boot", None),
            ("steps::mk!", Some("steps")),
        ] {
            assert_eq!(container(asked), within, "{asked}");
        }
    }

    #[test]
    fn lines_are_shown_with_their_numbers_and_the_gaps_between() {
        let source = (1..=12)
            .map(|n| format!("l{n}"))
            .collect::<Vec<_>>()
            .join("\n");
        let lines = BTreeSet::from([0, 8, 9, 40]);
        assert_eq!(numbered(&source, &lines), " 1|l1\n...\n 9|l9\n10|l10\n");
    }

    #[test]
    fn our_settings_are_no_warning() {
        let said = "invalid config values:\ncheck/command: unexpected field\n;\ncheckOnSave: unexpected field\n;";
        assert_eq!(without_known_settings(said), "");
        let more = format!("{said}\nFailed to read Cargo metadata.\n");
        assert_eq!(
            without_known_settings(&more),
            "Failed to read Cargo metadata."
        );
    }

    fn edited_file(source: &str, edits: Value) -> (Result<String, String>, String) {
        static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let path = std::env::temp_dir().join(format!("edit-{}-{n}.rs", std::process::id()));
        std::fs::write(&path, source).expect("file");
        let said = edit_file(&path, &json!({"edits": edits}));
        let text = std::fs::read_to_string(&path).expect("file");
        let _ = std::fs::remove_file(&path);
        (said, text)
    }

    #[test]
    fn lines_are_replaced_removed_and_added_whole() {
        let one = |from, to, new: &str| json!({"startLine": from, "endLine": to, "newText": new});
        let (said, text) = edited_file("a\nb\nc\nd\n", json!([one(1, 1, "A\nA2"), one(3, 4, "")]));
        assert_eq!(text, "A\nA2\nb\n", "removed lines leave no blank one");
        assert_eq!(
            said,
            Ok("Successfully applied text edits. 3 lines removed, 2 lines added.".into())
        );
        assert_eq!(edited_file("a\nb", json!([one(2, 9, "B")])).1, "a\nB");
        assert_eq!(edited_file("a\n", json!([one(5, 5, "z")])).1, "a\nz\n");
        assert_eq!(
            edited_file("a\r\nb\r\n", json!([one(1, 1, "A")])).1,
            "A\r\nb\r\n"
        );
        for bad in [
            json!([one(1, 2, "x"), one(2, 3, "y")]),
            json!([one(3, 1, "x")]),
            json!([one(0, 1, "x")]),
        ] {
            let (said, text) = edited_file("a\nb\nc\n", bad);
            assert!(said.is_err(), "{said:?}");
            assert_eq!(text, "a\nb\nc\n", "refused: the file is as it was");
        }
    }
}
