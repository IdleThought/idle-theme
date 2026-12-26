//! Consumer TOML manifest parsing, path/program resolution, and `Cargo.toml` tag rewriting.

use std::fs;
use std::path::{Path, PathBuf};

use toml::Value;

use crate::TaskResult;

/// Canonical Git HTTPS URL used to match `idle-theme` dependencies in consumer `Cargo.toml` files.
pub const IDLE_THEME_GIT_URL: &str = "https://github.com/IdleThought/idle-theme.git";

/// Default gitignored local consumer manifest filename relative to workspace root.
pub const DEFAULT_CONSUMERS_FILE: &str = ".idle-theme-consumers.local.toml";

/// Parsed `[[consumer]]` entry from a local consumers TOML manifest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsumerConfig {
    /// Human-readable consumer repository name.
    pub name: String,
    /// Repository path (absolute or relative to the manifest directory).
    pub path: PathBuf,
    /// Whether to copy `ai/AI_UI_CONTRACT.md` and `ai/manifest.json` from `idle-theme`.
    pub copy_ai: bool,
    /// Commands (argv arrays) executed sequentially after rewriting `Cargo.toml`.
    pub sync_cmds: Vec<Vec<String>>,
    /// Commands (argv arrays) that must all succeed before staging/committing.
    pub verify_cmds: Vec<Vec<String>>,
    /// Explicit repo-relative paths staged after successful verification.
    pub stage_paths: Vec<String>,
    /// Commit changes on success when `true`.
    pub auto_commit: bool,
    /// Push `origin main` after committing when `true`.
    pub auto_push: bool,
}

/// Loads and parses a local consumer TOML manifest file.
pub fn load_consumers(path: &Path) -> TaskResult<Vec<ConsumerConfig>> {
    let text = fs::read_to_string(path)
        .map_err(|e| format!("failed to read consumers file '{}': {e}", path.display()))?;
    parse_consumers_toml(&text)
        .map_err(|e| format!("invalid consumers file '{}': {e}", path.display()))
}

/// Parses `[[consumer]]` entries from TOML text using `toml::Table`.
pub fn parse_consumers_toml(content: &str) -> TaskResult<Vec<ConsumerConfig>> {
    let table: toml::Table = content
        .parse()
        .map_err(|e| format!("TOML parse error: {e}"))?;
    let Some(raw_list) = table.get("consumer") else {
        return Ok(Vec::new());
    };
    let entries = raw_list
        .as_array()
        .ok_or_else(|| "'consumer' must be an array of tables ([[consumer]])".to_string())?;
    let mut out = Vec::with_capacity(entries.len());
    for (idx, val) in entries.iter().enumerate() {
        let tbl = val
            .as_table()
            .ok_or_else(|| format!("consumer[{idx}] must be a table"))?;
        out.push(parse_one_consumer(idx, tbl)?);
    }
    Ok(out)
}

fn parse_one_consumer(idx: usize, tbl: &toml::Table) -> TaskResult<ConsumerConfig> {
    let name = req_non_empty_str(idx, tbl, "name")?;
    let path_str = req_non_empty_str(idx, tbl, "path")?;
    let copy_ai = opt_bool(idx, tbl, "copy_ai", false)?;
    let sync_cmds = opt_cmd_vec(idx, tbl, "sync_cmds")?;
    let verify_cmds = opt_cmd_vec(idx, tbl, "verify_cmds")?;
    let stage_paths = opt_string_vec(idx, tbl, "stage_paths")?
        .unwrap_or_else(|| vec!["Cargo.toml".to_string(), "Cargo.lock".to_string()]);
    let auto_commit = opt_bool(idx, tbl, "auto_commit", true)?;
    let auto_push = opt_bool(idx, tbl, "auto_push", true)?;
    Ok(ConsumerConfig {
        name,
        path: PathBuf::from(path_str),
        copy_ai,
        sync_cmds,
        verify_cmds,
        stage_paths,
        auto_commit,
        auto_push,
    })
}

fn req_non_empty_str(idx: usize, tbl: &toml::Table, key: &str) -> TaskResult<String> {
    let val = tbl
        .get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("consumer[{idx}].{key} must be a string"))?;
    if val.trim().is_empty() {
        return Err(format!("consumer[{idx}].{key} must not be empty"));
    }
    Ok(val.to_string())
}

fn opt_bool(idx: usize, tbl: &toml::Table, key: &str, default: bool) -> TaskResult<bool> {
    match tbl.get(key) {
        None => Ok(default),
        Some(v) => v
            .as_bool()
            .ok_or_else(|| format!("consumer[{idx}].{key} must be a boolean")),
    }
}

fn opt_string_vec(idx: usize, tbl: &toml::Table, key: &str) -> TaskResult<Option<Vec<String>>> {
    let Some(raw) = tbl.get(key) else {
        return Ok(None);
    };
    let arr = raw
        .as_array()
        .ok_or_else(|| format!("consumer[{idx}].{key} must be an array of strings"))?;
    let mut out = Vec::with_capacity(arr.len());
    for (i, item) in arr.iter().enumerate() {
        let s = item
            .as_str()
            .ok_or_else(|| format!("consumer[{idx}].{key}[{i}] must be a string"))?;
        if s.trim().is_empty() {
            return Err(format!("consumer[{idx}].{key}[{i}] must not be empty"));
        }
        out.push(s.to_string());
    }
    Ok(Some(out))
}

fn opt_cmd_vec(idx: usize, tbl: &toml::Table, key: &str) -> TaskResult<Vec<Vec<String>>> {
    let Some(raw) = tbl.get(key) else {
        return Ok(Vec::new());
    };
    let arr = raw
        .as_array()
        .ok_or_else(|| format!("consumer[{idx}].{key} must be an array of argv arrays"))?;
    let mut cmds = Vec::with_capacity(arr.len());
    for (c_idx, item) in arr.iter().enumerate() {
        let argv_raw = item
            .as_array()
            .ok_or_else(|| format!("consumer[{idx}].{key}[{c_idx}] must be an array of strings"))?;
        if argv_raw.is_empty() {
            return Err(format!("consumer[{idx}].{key}[{c_idx}] must not be empty"));
        }
        let mut argv = Vec::with_capacity(argv_raw.len());
        for (a_idx, arg) in argv_raw.iter().enumerate() {
            let s = arg.as_str().ok_or_else(|| {
                format!("consumer[{idx}].{key}[{c_idx}][{a_idx}] must be a string")
            })?;
            if s.is_empty() {
                return Err(format!(
                    "consumer[{idx}].{key}[{c_idx}][{a_idx}] must not be empty"
                ));
            }
            argv.push(s.to_string());
        }
        cmds.push(argv);
    }
    Ok(cmds)
}

/// Resolves a consumer repository path relative to `base_dir` unless already absolute.
#[must_use]
pub fn resolve_consumer_path(base_dir: &Path, raw: &Path) -> PathBuf {
    if raw.is_absolute() {
        raw.to_path_buf()
    } else {
        base_dir.join(raw)
    }
}

/// Maps `npm`/`npx` to `.cmd` shims on Windows so external commands spawn without a shell.
#[must_use]
pub fn resolve_program(program: &str) -> &str {
    #[cfg(windows)]
    {
        match program {
            "npm" => "npm.cmd",
            "npx" => "npx.cmd",
            other => other,
        }
    }
    #[cfg(not(windows))]
    {
        program
    }
}

/// Rewrites `tag = "v..."` only on non-comment lines referencing `IDLE_THEME_GIT_URL` (LF-only).
pub fn rewrite_consumer_cargo_toml(content: &str, target_tag: &str) -> TaskResult<(String, usize)> {
    if !target_tag.starts_with('v') || target_tag.len() < 2 {
        return Err(format!(
            "target tag '{target_tag}' must start with 'v' (e.g. v0.1.3)"
        ));
    }
    let mut out = Vec::new();
    let mut replaced = 0usize;
    let mut saw_url = false;
    for line in content.lines() {
        let code = strip_toml_comment(line);
        if code.contains(IDLE_THEME_GIT_URL) {
            saw_url = true;
            if let Some(updated) = rewrite_tag_on_line(line, code.len(), target_tag) {
                replaced += 1;
                out.push(updated);
                continue;
            }
        }
        out.push(line.to_string());
    }
    if saw_url && replaced == 0 {
        return Err(format!(
            "found '{IDLE_THEME_GIT_URL}' in Cargo.toml but no inline tag = \"v...\" to rewrite"
        ));
    }
    let mut rendered = out.join("\n");
    if content.ends_with('\n') {
        rendered.push('\n');
    }
    Ok((rendered, replaced))
}

fn strip_toml_comment(line: &str) -> &str {
    let mut in_quote = None;
    let mut escaped = false;
    for (idx, ch) in line.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match in_quote {
            Some('"') if ch == '\\' => escaped = true,
            Some(q) if ch == q => in_quote = None,
            Some(_) => {}
            None if ch == '"' || ch == '\'' => in_quote = Some(ch),
            None if ch == '#' => return &line[..idx],
            None => {}
        }
    }
    line
}

fn rewrite_tag_on_line(line: &str, code_len: usize, target_tag: &str) -> Option<String> {
    let code = &line[..code_len];
    let bytes = code.as_bytes();
    let mut i = 0usize;
    while i + 3 < bytes.len() {
        if &bytes[i..i + 3] == b"tag" {
            let prev_ok = i == 0 || matches!(bytes[i - 1], b'{' | b',' | b' ' | b'\t');
            let after_key = bytes[i + 3..]
                .iter()
                .take_while(|b| **b == b' ' || **b == b'\t')
                .count();
            let eq_pos = i + 3 + after_key;
            if prev_ok && bytes.get(eq_pos) == Some(&b'=') {
                let after_eq = bytes[eq_pos + 1..]
                    .iter()
                    .take_while(|b| **b == b' ' || **b == b'\t')
                    .count();
                let quote_start = eq_pos + 1 + after_eq;
                if bytes.get(quote_start) == Some(&b'"')
                    && let Some(rel_end) = code[quote_start + 1..].find('"')
                {
                    let val_start = quote_start + 1;
                    let val_end = val_start + rel_end;
                    if code[val_start..val_end].starts_with('v') {
                        let mut out = String::with_capacity(line.len() + target_tag.len());
                        out.push_str(&line[..val_start]);
                        out.push_str(target_tag);
                        out.push_str(&line[val_end..]);
                        return Some(out);
                    }
                }
            }
        }
        i += 1;
    }
    None
}
